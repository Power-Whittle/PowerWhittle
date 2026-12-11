use super::*;
use crate::feeds_speeds::{Limit, Source};

const SPINDLE: SpindleLimits = SpindleLimits {
    min_rpm: 8000.0,
    max_rpm: 24000.0,
    max_feed: 6000.0,
    power_kw: 1.5,
    rated_rpm: 24000.0,
};

fn bit() -> Tool {
    Tool {
        name: "Quarter".into(),
        diameter: 6.35,
        flutes: 2,
        feed_rate: 1800.0,
        spindle_speed: 18000.0,
        pass_depth: 3.0,
        stepover: 0.5,
        plunge_rate: 500.0,
        ..Tool::default()
    }
}

fn one(name: &str) -> Pick {
    Pick::Materials(vec![name.into()])
}

#[test]
fn the_starter_list_has_every_class_each_softest_first_by_hardness() {
    let lib = MaterialLibrary::starter();
    for class in MaterialClass::ALL {
        let names: Vec<&str> = lib
            .in_class(class)
            .iter()
            .map(|m| m.name.as_str())
            .collect();
        assert!(names.len() >= 4, "{class:?}");
        assert_eq!(lib.class_of(names[0]), Some(class), "{}", names[0]);
    }
    let wood: Vec<&str> = lib
        .in_class(MaterialClass::Wood)
        .iter()
        .map(|m| m.name.as_str())
        .collect();
    assert_eq!(wood.first(), Some(&"Balsa"), "not alphabetical: Janka");
    assert_eq!(wood.last(), Some(&"Ironwood"));
    // no steel or titanium: a hobby router does not cut them
    assert!(lib.get("Mild Steel").is_none() && lib.get("Titanium Grade 5").is_none());
    assert_eq!(lib.classes.len(), 4);
    assert!((lib.rpm_margin - 0.03).abs() < 1e-12);
    // every starter number is safe-leaning and sensible
    for m in &lib.materials {
        let cut = lib.cut(&m.name).unwrap();
        assert!(
            cut.sfm > 100.0 && cut.sfm <= 1500.0,
            "{}: {}",
            m.name,
            cut.sfm
        );
        assert!(
            cut.chip_factor > 0.0 && cut.chip_factor <= 1.5,
            "{}",
            m.name
        );
        assert!(cut.energy > 0.0 && cut.energy <= 2.0, "{}", m.name);
        assert!(!m.custom);
    }
}

#[test]
fn a_material_without_its_own_surface_speed_takes_its_class_s_by_hardness() {
    let mut lib = MaterialLibrary::starter();
    let [soft, hard] = lib.defaults(MaterialClass::Wood).sfm;
    let at = |lib: &MaterialLibrary, n: &str| lib.cut(n).unwrap();
    assert!((at(&lib, "Balsa").sfm - soft).abs() < 1e-9, "the softest");
    assert!(
        (at(&lib, "Ironwood").sfm - hard).abs() < 1e-9,
        "the hardest"
    );
    let t = (1450.0 - 100.0) / (3260.0 - 100.0);
    assert!((at(&lib, "Hard Maple").sfm - (soft + (hard - soft) * t)).abs() < 1e-9);
    assert!(at(&lib, "Hard Maple").sfm_from_hardness);
    // its own wins
    assert!(!at(&lib, "Aluminium 6061").sfm_from_hardness);
    assert!((at(&lib, "Aluminium 6061").sfm - 500.0).abs() < 1e-9);
    // no hardness: mid-class
    lib.add_custom("Mystery Board", MaterialClass::Wood)
        .unwrap();
    assert!((at(&lib, "Mystery Board").sfm - f64::midpoint(soft, hard)).abs() < 1e-9);
    // the class's defaults are editable
    lib.defaults_mut(MaterialClass::Wood).sfm = [1000.0, 1000.0];
    assert!((at(&lib, "Hard Maple").sfm - 1000.0).abs() < 1e-9);
    assert_eq!(lib.cut("Unobtainium"), None);
}

#[test]
fn a_custom_material_needs_only_a_name() {
    let mut lib = MaterialLibrary::starter();
    assert_eq!(
        lib.add_custom("  ", MaterialClass::Plastics),
        Err(AddError::NoName)
    );
    assert_eq!(
        lib.add_custom("hdpe", MaterialClass::Plastics),
        Err(AddError::Taken)
    );
    lib.add_custom("UHMW", MaterialClass::Plastics).unwrap();
    let m = lib.get("uhmw").unwrap();
    assert!(m.custom && m.sfm.is_none() && m.energy.is_none() && m.hardness == 0.0);
    assert!((m.chip_factor - 1.0).abs() < 1e-12);
    assert!(lib.cut("UHMW").is_some());
}

#[test]
fn the_library_saves_and_loads() {
    let mut lib = MaterialLibrary::starter();
    lib.add_custom("UHMW", MaterialClass::Plastics).unwrap();
    lib.rpm_margin = 0.05;
    assert_eq!(MaterialLibrary::from_json(&lib.to_json()).unwrap(), lib);
}

#[test]
fn a_six_class_library_is_made_over_into_the_four_classes() {
    let old = br#"{"materials": [
        {"name": "Pine", "class": "softwoods", "hardness": 380.0},
        {"name": "Walnut", "class": "hardwoods", "hardness": 1010.0, "notes": "from Bob"},
        {"name": "Hard Maple", "class": "hardwoods", "hardness": 1450.0},
        {"name": "Ipe", "class": "hardwoods", "hardness": 3510.0},
        {"name": "Extruded Acrylic", "class": "acrylics", "hardness": 80.0},
        {"name": "Glow Acrylic", "class": "acrylics", "hardness": 92.0},
        {"name": "Cork", "class": "composites", "hardness": 50.0},
        {"name": "Mild Steel", "class": "hard_metals", "hardness": 120.0},
        {"name": "Tool Steel", "class": "hard_metals", "hardness": 250.0},
        {"name": "Bronze", "class": "soft_metals", "hardness": 70.0}
    ]}"#;
    let lib = MaterialLibrary::from_json(old).unwrap();
    assert_eq!(lib.version, LIBRARY_VERSION);
    // the starter list as it is now, with a starter's notes kept
    assert_eq!(lib.get("Walnut").unwrap().notes, "from Bob");
    assert!(!lib.get("Walnut").unwrap().custom);
    assert!(lib.get("Cast Acrylic").is_some() && lib.get("Carbon Fibre").is_some());
    // the user's own, in their new classes, custom
    let ipe = lib.get("Ipe").unwrap();
    assert_eq!(
        (ipe.class, ipe.hardness, ipe.custom),
        (MaterialClass::Wood, 3510.0, true)
    );
    let pine = lib.get("Pine").unwrap();
    assert_eq!(
        (pine.class, pine.custom),
        (MaterialClass::Wood, true),
        "not a starter name now"
    );
    // a hardness on a scale the new class does not use is cleared
    let glow = lib.get("Glow Acrylic").unwrap();
    assert_eq!((glow.class, glow.hardness), (MaterialClass::Plastics, 0.0));
    let cork = lib.get("Cork").unwrap();
    assert_eq!(
        (cork.class, cork.hardness),
        (MaterialClass::Composites, 0.0)
    );
    assert_eq!(lib.get("Bronze").unwrap().class, MaterialClass::Metals);
    // an old starter material left as it was is dropped; hard metals kept aside, not lost
    assert!(lib.get("Extruded Acrylic").is_none());
    assert!(lib.get("Mild Steel").is_none() && lib.get("Tool Steel").is_none());
    assert_eq!(
        lib.retired.len(),
        1,
        "the starter's Mild Steel dropped, Tool Steel kept"
    );
    assert_eq!(lib.retired[0]["name"], "Tool Steel");
    // and it saves as a four-class library that loads the same
    assert_eq!(MaterialLibrary::from_json(&lib.to_json()).unwrap(), lib);
}

#[test]
fn a_bit_cuts_a_material_with_feeds_worked_out_for_it() {
    let lib = MaterialLibrary::starter();
    let tool = bit().for_pick(&one("Hard Maple"), &lib, SPINDLE);
    let maple = lib.cut("Hard Maple").unwrap();
    let rpm = crate::feeds_speeds::rpm_for_sfm(maple.sfm, 6.35);
    // its target chip load from its own feed and speed: 1800 / (18000 × 2)
    assert!((tool.feed_rate - (rpm * 2.0 * 0.05).floor()).abs() < 1e-6);
    assert!((tool.spindle_speed - (rpm * 0.97).floor()).abs() < 1e-6);
    let plunge = (500.0 * (tool.feed_rate / 1800.0).min(1.0)).floor();
    assert!((tool.plunge_rate - plunge).abs() < 1e-9);
    // its own data for a material wins, as typed
    let mut own = bit();
    own.set_cutting(CuttingData {
        material: "Walnut".into(),
        feed_rate: 1234.0,
        spindle_speed: 15000.0,
        ..own.cutting("")
    });
    let r = own.recommend(&one("Walnut"), &lib, SPINDLE, None);
    assert_eq!(r.source, Source::BitMaterialData("Walnut".into()));
    assert!((r.feed - 1234.0).abs() < 1e-9);
    // never another material's: Cherry is worked out, not Walnut's data
    let r = own.recommend(&one("Cherry"), &lib, SPINDLE, None);
    assert_eq!(r.source, Source::Calculated("Cherry".into()));
    // no material: its own
    let r = own.recommend(&Pick::None, &lib, SPINDLE, None);
    assert_eq!(r.source, Source::BitOwn);
    assert!((r.feed - 1800.0).abs() < 1e-9);
    // a laser keeps its own
    let laser = Tool::laser().for_pick(&one("Hard Maple"), &lib, SPINDLE);
    assert!((laser.feed_rate - Tool::laser().feed_rate).abs() < 1e-9);
}

#[test]
fn a_nudge_tunes_one_bit_for_one_material() {
    let lib = MaterialLibrary::starter();
    let mut tool = bit();
    let before = tool.recommend(&one("Walnut"), &lib, SPINDLE, None).feed;
    tool.nudge_mut("walnut")
        .report(crate::feeds_speeds::CutResult::BurnOrDust, 1);
    assert!((tool.nudge("Walnut") - 1.1).abs() < 1e-12);
    let after = tool.recommend(&one("Walnut"), &lib, SPINDLE, None).feed;
    assert!((after / before - 1.1).abs() < 1e-9);
    assert!(
        (tool.nudge("Cherry") - 1.0).abs() < 1e-12,
        "only that material"
    );
    // kept with the bit
    let back: Tool = serde_json::from_value(serde_json::to_value(&tool).unwrap()).unwrap();
    assert_eq!(back.nudges, tool.nudges);
}

#[test]
fn a_bit_saved_with_class_feeds_still_loads_and_keeps_them() {
    let mut value = serde_json::to_value(bit()).unwrap();
    value["class_feeds"] = serde_json::json!([{
        "class": "hard_metals",
        "softest": {"material": "", "pass_depth": 1.0, "stepover": 0.4, "feed_rate": 500.0,
                    "plunge_rate": 100.0, "spindle_speed": 12000.0},
        "hardest": {"material": "", "pass_depth": 1.0, "stepover": 0.4, "feed_rate": 300.0,
                    "plunge_rate": 100.0, "spindle_speed": 12000.0}
    }]);
    let tool: Tool = serde_json::from_value(value.clone()).unwrap();
    assert_eq!(tool.class_feeds.len(), 1);
    assert_eq!(
        serde_json::to_value(&tool).unwrap()["class_feeds"],
        value["class_feeds"]
    );
}

#[test]
fn a_toolpath_cuts_the_materials_its_vectors_are_on() {
    let mut doc = crate::testing::two_layers();
    let ids: Vec<_> = doc.vectors.keys().copied().collect();
    // nothing named anywhere: as before materials, the active material
    assert_eq!(doc.cutting_pick(ids.clone()), None);
    // a layer naming no material cuts Job Setup's
    doc.sheets[0].material = "Pine".into();
    assert_eq!(doc.cutting_pick(ids.clone()), Some(one("Pine")));
    // every layer named: each, the slowest taken later
    let second = doc.layers[1].id;
    doc.vector_layers.insert(ids[0], second);
    doc.layers[0].material = "Pine".into();
    doc.layers[1].material = "Hard Maple".into();
    let Some(Pick::Materials(mut names)) = doc.cutting_pick(ids.clone()) else {
        panic!("materials")
    };
    names.sort();
    assert_eq!(names, ["Hard Maple", "Pine"]);
    assert_eq!(doc.cutting_pick(ids[1..].to_vec()), Some(one("Pine")));
    // no vectors (a toolpath over the model): the job's material, else none
    assert_eq!(doc.cutting_pick([]), Some(one("Pine")));
    // one layer left unnamed beside a named one: Job Setup's and the named one's
    doc.layers[0].material.clear();
    let Some(Pick::Materials(mut names)) = doc.cutting_pick(ids.clone()) else {
        panic!("materials")
    };
    names.sort();
    assert_eq!(names, ["Hard Maple", "Pine"]);
    // Job Setup's empty too: no material for what is on that layer, so for the whole
    // toolpath; one on the named layer alone still cuts its own
    doc.sheets[0].material.clear();
    assert_eq!(doc.cutting_pick(ids.clone()), Some(Pick::None));
    assert_eq!(doc.cutting_pick([ids[0]]), Some(one("Hard Maple")));
    assert_eq!(doc.cutting_pick([]), Some(Pick::None));
}

#[test]
fn a_bit_is_picked_for_the_material_named_else_the_active_one() {
    let lib = MaterialLibrary::starter();
    let mut db = crate::toolpath::ToolDatabase::default();
    let mut tool = bit();
    tool.name = "Bit".into();
    tool.set_cutting(CuttingData {
        material: "MDF".into(),
        feed_rate: 2500.0,
        ..tool.cutting("")
    });
    db.tools.push(tool);
    let feed = |db: &crate::toolpath::ToolDatabase, p: Option<&Pick>| {
        db.pick_in("Bit", p, &lib, SPINDLE, None).unwrap().feed_rate
    };
    assert!((feed(&db, Some(&one("MDF"))) - 2500.0).abs() < 1e-9);
    assert!(
        (feed(&db, None) - 1800.0).abs() < 1e-9,
        "no active material: its own"
    );
    db.material = "MDF".into();
    assert!(
        (feed(&db, None) - 2500.0).abs() < 1e-9,
        "else the active material"
    );
    let slow = feed(&db, Some(&Pick::Class(MaterialClass::Wood)));
    let r = db.tools[0].recommend(&Pick::Class(MaterialClass::Wood), &lib, SPINDLE, None);
    assert_eq!(
        r.source,
        Source::Calculated("Ironwood".into()),
        "the class's slowest"
    );
    assert!((slow - r.feed.floor()).abs() < 1e-9, "rounded down");
    assert!(!r.limits.iter().any(|l| matches!(l, Limit::Assumed(_))));
}

#[test]
fn a_toolpath_s_feeds_are_whole_numbers_for_a_full_width_cut_with_the_plunge_in_step() {
    let lib = MaterialLibrary::starter();
    let tool = bit().for_pick(&one("Aluminium 6061"), &lib, SPINDLE);
    // rounded down, never up: 14820.47 r.p.m. looks like a slip
    assert!((tool.feed_rate - tool.feed_rate.floor()).abs() < 1e-12);
    assert!((tool.spindle_speed - tool.spindle_speed.floor()).abs() < 1e-12);
    let r = bit().recommend(&one("Aluminium 6061"), &lib, SPINDLE, None);
    assert!(tool.feed_rate <= r.feed && r.feed - tool.feed_rate < 1.0);
    // the plunge comes down with the feed: in step with the bit's own 500 of 1800
    let plunge = (500.0 * tool.feed_rate / 1800.0).floor();
    assert!(
        (tool.plunge_rate - plunge).abs() < 1e-9,
        "{}",
        tool.plunge_rate
    );
    // and a bit stored with a thin stepover is not sped up for it: a profile or
    // engraving cuts its full width, so no chip thinning until the form's stepover is used
    let thin = Tool {
        stepover: 0.1,
        ..bit()
    };
    let wide = bit().for_pick(&one("Hard Maple"), &lib, SPINDLE);
    let narrow = thin.for_pick(&one("Hard Maple"), &lib, SPINDLE);
    assert!((wide.feed_rate - narrow.feed_rate).abs() < 1e-9);
    // a faster material never plunges faster than the bit's own plunge
    let slow = Tool {
        feed_rate: 600.0,
        spindle_speed: 6000.0,
        ..bit()
    };
    let tool = slow.for_pick(&one("Balsa"), &lib, SPINDLE);
    assert!(tool.plunge_rate <= 500.0);
}

#[test]
fn the_checks_compare_a_worked_out_feed_with_what_picking_the_bit_gives() {
    let lib = MaterialLibrary::starter();
    let mut db = crate::toolpath::ToolDatabase::default();
    db.catalogues.push("Makers/Acme".into());
    let maker = Tool {
        name: "Bit".into(),
        group: "Makers/Acme".into(),
        manufacturer: "Acme".into(),
        ..bit()
    };
    // my copy, with the chip load the help asks for: its feeds differ from the catalogue's
    let mine = Tool {
        group: String::new(),
        chip_target: 0.08,
        ..maker.clone()
    };
    db.tools.push(maker);
    db.tools.push(mine);
    let maple = one("Hard Maple");
    let picked = db
        .pick_in("Bit", Some(&maple), &lib, SPINDLE, None)
        .unwrap();
    let compared = db
        .compared_with("Bit", Some(&maple), &lib, SPINDLE, None)
        .unwrap();
    assert!((compared.feed_rate - picked.feed_rate).abs() < 1e-9);
    assert!((compared.spindle_speed - picked.spindle_speed).abs() < 1e-9);
    assert!((compared.plunge_rate - picked.plunge_rate).abs() < 1e-9);
    // still the maker's bit, for the checks of who made it
    assert_eq!(compared.manufacturer, "Acme");
    // with no material, the maker's own figures, as before
    let own = db
        .compared_with("Bit", Some(&Pick::None), &lib, SPINDLE, None)
        .unwrap();
    assert!((own.feed_rate - 1800.0).abs() < 1e-9);
    assert!(
        db.compared_with("Nothing", None, &lib, SPINDLE, None)
            .is_none()
    );
}
