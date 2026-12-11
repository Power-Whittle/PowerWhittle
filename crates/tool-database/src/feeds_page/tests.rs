use super::*;
use eframe::egui;
use powerwhittle_core::document::Units;
use powerwhittle_core::feeds_source::FeedsFrom;

const LIMITS: SpindleLimits = SpindleLimits {
    min_rpm: 8000.0,
    max_rpm: 24000.0,
    max_feed: 6000.0,
    power_kw: 1.5,
    rated_rpm: 24000.0,
};

fn stores() -> (MaterialLibrary, ToolDatabase) {
    (MaterialLibrary::starter(), ToolDatabase::starter())
}

fn one(name: &str) -> Pick {
    Pick::Materials(vec![name.into()])
}

/// The library's material `name`, to change.
fn material<'a>(
    library: &'a mut MaterialLibrary,
    name: &str,
) -> &'a mut powerwhittle_core::material_library::Material {
    library
        .materials
        .iter_mut()
        .find(|m| m.name == name)
        .unwrap()
}

#[test]
fn it_opens_with_nothing_waiting_on_the_jobs_material() {
    let (lib, tools) = stores();
    let page = FeedsPage::new(&lib, &tools, "Brass");
    assert!(!page.dirty());
    assert_eq!(page.pick, one("Brass"));
    assert_eq!(page.class, MaterialClass::Metals);
    assert!(page.tool(&tools).is_some(), "a bit to try");
    assert_eq!(FeedsPage::new(&lib, &tools, "").pick, Pick::None);
}

#[test]
fn only_what_it_changed_goes_onto_the_library_as_it_is_now() {
    let (lib, tools) = stores();
    let mut page = FeedsPage::new(&lib, &tools, "");
    material(&mut page.library, "Walnut").sfm = Some(777.0);
    material(&mut page.library, "Cherry").chip_factor = 0.9;
    page.library
        .add_custom("Osage", MaterialClass::Wood)
        .unwrap();
    page.library.defaults_mut(MaterialClass::Plastics).sfm = [600.0, 400.0];
    assert!(page.dirty());
    // meanwhile, in the Materials Library: one changed, one added and one deleted
    let mut now = lib.clone();
    material(&mut now, "Ash").sfm = Some(555.0);
    now.add_custom("Theirs", MaterialClass::Wood).unwrap();
    now.materials.retain(|m| m.name != "Cherry");
    now.rpm_margin = 0.1;
    let merged = page.library_onto(&now);
    assert_eq!(merged.get("Walnut").unwrap().sfm, Some(777.0));
    assert!(merged.get("Osage").unwrap().custom);
    assert_eq!(merged.defaults(MaterialClass::Plastics).sfm, [600.0, 400.0]);
    assert_eq!(merged.get("Ash").unwrap().sfm, Some(555.0), "theirs stays");
    assert!(merged.get("Theirs").is_some());
    assert!(merged.get("Cherry").is_none(), "deleted stays deleted");
    assert!((merged.rpm_margin - 0.1).abs() < 1e-12, "not changed here");
    page.applied(&merged);
    assert!(!page.dirty());
}

#[test]
fn a_change_elsewhere_shows_here_unless_changes_wait() {
    let (lib, tools) = stores();
    let mut page = FeedsPage::new(&lib, &tools, "");
    let mut now = lib.clone();
    now.rpm_margin = 0.2;
    page.refresh(&now);
    assert!((page.library.rpm_margin - 0.2).abs() < 1e-12 && !page.dirty());
    material(&mut page.library, "Walnut").sfm = Some(777.0);
    page.refresh(&lib);
    assert_eq!(page.library.get("Walnut").unwrap().sfm, Some(777.0));
}

#[test]
fn a_bits_chip_load_and_the_spindle_wait_for_apply_and_put_back_are_no_change() {
    let (lib, tools) = stores();
    let mut page = FeedsPage::new(&lib, &tools, "Hard Maple");
    let before = page.test(&tools, LIMITS).unwrap();
    let chip = page.tool(&tools).unwrap().bit_cut().chip_target;
    page.set_bit_chips(&tools, [chip * 0.8, 0.0, 0.0]);
    assert!(page.dirty() && page.bits_changed());
    let after = page.test(&tools, LIMITS).unwrap();
    assert!(
        after.tool.feed_rate < before.tool.feed_rate,
        "tried at once"
    );
    let saved = page.tools_onto(&tools);
    assert!((saved.get(&page.bit).unwrap().chip_target - chip * 0.8).abs() < 1e-12);
    let own = tools.get(&page.bit).unwrap();
    page.set_bit_chips(&tools, [own.chip_target, own.chip_min, own.chip_max]);
    assert!(!page.dirty());

    let slow = Spindle {
        max_rpm: 12000.0,
        ..Spindle::of(LIMITS)
    };
    page.set_spindle(LIMITS, slow);
    assert!(page.dirty());
    assert!(page.test(&tools, LIMITS).unwrap().tool.spindle_speed <= 12000.0);
    assert!((page.limits(LIMITS).max_feed - 6000.0).abs() < 1e-9, "kept");
    page.set_spindle(LIMITS, Spindle::of(LIMITS));
    assert!(!page.dirty());
}

#[test]
fn the_tester_gives_what_picking_the_bit_for_a_toolpath_gives() {
    let (lib, tools) = stores();
    let mut page = FeedsPage::new(&lib, &tools, "");
    for pick in [
        Pick::None,
        Pick::Class(MaterialClass::Wood),
        one("Hard Maple"),
        one("Unobtainium"),
    ] {
        page.pick = pick.clone();
        let tested = page.test(&tools, LIMITS).unwrap();
        let picked = tools
            .pick_in(&page.bit, Some(&pick), &lib, LIMITS, None)
            .unwrap();
        assert_eq!(tested.tool, picked, "{pick:?}");
        let source = tools.feeds_source(&page.bit, Some(&pick), &lib, LIMITS);
        assert_eq!(Some(tested.source), source, "{pick:?}");
    }
}

#[test]
fn the_chart_lists_the_class_softest_first_with_each_feed() {
    let (lib, tools) = stores();
    let page = FeedsPage::new(&lib, &tools, "");
    let chart = page.chart(&tools, LIMITS);
    let names: Vec<&str> = chart.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!((names[0], names[names.len() - 1]), ("Balsa", "Ironwood"));
    let maple = chart.iter().find(|(n, _)| n == "Hard Maple").unwrap().1;
    let picked = tools
        .pick_in(&page.bit, Some(&one("Hard Maple")), &lib, LIMITS, None)
        .unwrap();
    assert!((maple - picked.feed_rate).abs() < 1e-9);
}

#[test]
fn reset_puts_back_the_starter_numbers_and_keeps_your_own_materials() {
    let (mut lib, tools) = stores();
    lib.add_custom("Osage", MaterialClass::Wood).unwrap();
    material(&mut lib, "Osage").sfm = Some(640.0);
    let walnut = material(&mut lib, "Walnut");
    walnut.sfm = Some(777.0);
    walnut.notes = "from Bob".into();
    lib.rpm_margin = 0.2;
    lib.defaults_mut(MaterialClass::Wood).sfm = [1.0, 2.0];
    let mut page = FeedsPage::new(&lib, &tools, "");
    page.reset();
    let starter = MaterialLibrary::starter();
    assert_eq!(page.library.get("Walnut").unwrap().sfm, None);
    assert_eq!(page.library.get("Walnut").unwrap().notes, "from Bob");
    assert_eq!(page.library.get("Osage").unwrap().sfm, Some(640.0));
    assert_eq!(page.library.classes, starter.classes);
    assert!((page.library.rpm_margin - starter.rpm_margin).abs() < 1e-12);
    assert!(page.dirty(), "waits for Apply like any change");
}

#[test]
fn every_source_is_said_in_words_of_its_own() {
    let line = |from: FeedsFrom, active| source_line(&FeedsSource { from, active });
    let category = || FeedsFrom::Category {
        class: MaterialClass::Wood,
        material: "Ironwood".into(),
    };
    assert_eq!(
        line(FeedsFrom::NoMaterial, false),
        "No material set: using this bit's own feeds and speeds"
    );
    assert_eq!(
        line(category(), false),
        "Category only: using the most conservative material in Wood (Ironwood)"
    );
    assert_eq!(
        line(FeedsFrom::Material("Pine".into()), true),
        "No material set in this job: using Pine, picked in the Bit Library"
    );
    assert_eq!(
        line(FeedsFrom::Unknown("Steel".into()), false),
        "Steel is not in the Materials Library: using this bit's own feeds and speeds"
    );
}

/// Every word drawn on one frame of the page.
fn drawn(page: &mut FeedsPage, tools: &ToolDatabase, blocked: bool) -> String {
    drawn_in(page, tools, blocked, Units::Mm)
}

/// The same, in `units`.
fn drawn_in(page: &mut FeedsPage, tools: &ToolDatabase, blocked: bool, units: Units) -> String {
    fn words(shape: &egui::Shape, out: &mut String) {
        match shape {
            egui::Shape::Text(t) => {
                out.push_str(t.galley.text());
                out.push('\n');
            }
            egui::Shape::Vec(all) => all.iter().for_each(|s| words(s, out)),
            _ => {}
        }
    }
    let ctx = egui::Context::default();
    let look = Look {
        tools,
        limits: LIMITS,
        machine: Some("Shop Router"),
        units,
        blocked,
    };
    let input = || egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1400.0, 4000.0),
        )),
        ..egui::RawInput::default()
    };
    let mut text = String::new();
    // the first frame only measures
    for _ in 0..2 {
        let mut out = ctx.run_ui(input(), |ui| show(ui, page, &look));
        out.textures_delta.clear();
        text.clear();
        out.shapes.iter().for_each(|s| words(&s.shape, &mut text));
    }
    text
}

#[test]
fn the_page_says_when_no_material_is_set_and_drawing_it_changes_nothing() {
    let (lib, tools) = stores();
    for class in MaterialClass::ALL {
        let mut page = FeedsPage::new(&lib, &tools, "");
        page.class = class;
        page.numbers = true;
        let text = drawn(&mut page, &tools, false);
        assert!(
            text.contains("No material set: using this bit's own"),
            "{text}"
        );
        assert!(text.contains("Shop Router"), "{text}");
        assert!(!page.dirty(), "{class:?}");
    }
}

#[test]
fn while_another_library_window_is_open_it_says_to_close_it_first() {
    let (lib, tools) = stores();
    let mut page = FeedsPage::new(&lib, &tools, "");
    let text = drawn(&mut page, &tools, true);
    assert!(text.contains("Close the"), "{text}");
}

#[test]
fn with_no_material_the_tester_uses_the_active_one_as_a_toolpath_would() {
    let (lib, mut tools) = stores();
    tools.material = "Hard Maple".into();
    let page = FeedsPage::new(&lib, &tools, "");
    let tested = page.test(&tools, LIMITS).unwrap();
    assert_eq!(
        tested.tool,
        tools.pick_in(&page.bit, None, &lib, LIMITS, None).unwrap()
    );
    let source = tools.feeds_source(&page.bit, None, &lib, LIMITS);
    assert_eq!(Some(tested.source), source);
    assert!(source_line(&source.unwrap()).contains("picked in the Bit Library"));
}

#[test]
fn a_spindle_changed_stays_with_its_own_machine() {
    let (lib, tools) = stores();
    let mut page = FeedsPage::new(&lib, &tools, "");
    page.machine = "Small Router".into();
    let slow = Spindle {
        max_rpm: 12000.0,
        ..Spindle::of(LIMITS)
    };
    page.set_spindle(LIMITS, slow);
    page.machine = "Big Router".into();
    assert!((page.limits(LIMITS).max_rpm - 24000.0).abs() < 1e-9);
    assert_eq!(page.spindles_changed().get("Small Router"), Some(&slow));
    assert_eq!(page.spindles_changed().len(), 1);
}

#[test]
fn the_chart_says_why_its_bars_match_when_the_spindle_can_go_no_faster_or_slower() {
    let (lib, tools) = stores();
    let said = "the end of its speed range";
    let mut page = FeedsPage::new(&lib, &tools, "");
    page.bit = "3 mm End Mill".into();
    assert!(page.held_by_spindle(&tools, LIMITS));
    assert!(drawn(&mut page, &tools, false).contains(said));
    page.bit = "12 mm End Mill".into();
    assert!(
        page.held_by_spindle(&tools, LIMITS),
        "wants slower than it turns"
    );
    // a spindle with every speed: each bar its own length, nothing to explain
    let fast = SpindleLimits {
        min_rpm: 1.0,
        max_rpm: 900_000.0,
        max_feed: 0.0,
        ..LIMITS
    };
    assert!(!page.held_by_spindle(&tools, fast));
}

#[test]
fn the_safe_zone_is_drawn_with_its_key() {
    let (lib, tools) = stores();
    let mut page = FeedsPage::new(&lib, &tools, "Hard Maple");
    page.bit = "1/4 in End Mill".into();
    let said = drawn(&mut page, &tools, false);
    for words in [
        "Safe zone for 1/4 in End Mill",
        "target chip load",
        "machine's slowest",
        "machine's fastest",
        "After the safety margin",
        "Spindle speed, rpm",
    ] {
        assert!(said.contains(words), "{words}: {said}");
    }
}

#[test]
fn the_page_reads_in_the_jobs_units_with_none_of_the_other() {
    let (lib, tools) = stores();
    let mut page = FeedsPage::new(&lib, &tools, "Hard Maple");
    page.bit = "1/4 in End Mill".into();
    page.numbers = true;
    let metric = drawn_in(&mut page, &tools, false, Units::Mm);
    for words in ["m/min", "mm/min", "Janka (N)"] {
        assert!(metric.contains(words), "{words}");
    }
    for words in ["ft/min", " in\n", "in/min", "lbf"] {
        assert!(!metric.contains(words), "{words}");
    }
    let inches = drawn_in(&mut page, &tools, false, Units::Inch);
    for words in ["ft/min", "in/min", " in\n", "Janka (lbf)"] {
        assert!(inches.contains(words), "{words}");
    }
    for words in ["mm/min", " m/min", " mm\n", "(N)"] {
        assert!(!inches.contains(words), "{words}");
    }
    assert!(!page.dirty(), "looking in other units changes nothing");
}
