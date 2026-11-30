use super::*;

fn bit(stepover: f64, finish: f64) -> Tool {
    Tool {
        stepover,
        finish_stepover: finish,
        ..Tool::default()
    }
}

#[test]
fn a_form_steps_over_by_the_stepover_its_toolpath_cuts_with() {
    assert_eq!(steps("pocket_toolpath"), [Step::Clearing]);
    assert_eq!(steps("3d_finishing_toolpath"), [Step::Finishing]);
    assert_eq!(
        steps("vcarve_engrave_toolpath"),
        [Step::Clearing, Step::Finishing]
    );
    assert_eq!(steps("profile_toolpath"), []);
}

#[test]
fn the_bit_library_stepover_is_the_most_a_toolpath_can_step() {
    let listed = bit(0.4, 0.1);
    let mut tool = bit(0.4, 0.1);
    set(Step::Clearing, &mut tool, &listed, 0.3);
    assert!((tool.stepover - 0.3).abs() < 1e-9, "lowered");
    set(Step::Clearing, &mut tool, &listed, 0.6);
    assert!(
        (tool.stepover - 0.4).abs() < 1e-9,
        "never above the library's"
    );
    set(Step::Finishing, &mut tool, &listed, 0.5);
    assert!((tool.finish_stepover - 0.1).abs() < 1e-9);
}

#[test]
fn lowering_the_clearing_stepover_keeps_a_finishing_one_that_followed_it() {
    // a bit whose finishing stepover is "same as clearing" (0)
    let listed = bit(0.4, 0.0);
    let mut tool = bit(0.4, 0.0);
    set(Step::Clearing, &mut tool, &listed, 0.2);
    assert!((tool.stepover - 0.2).abs() < 1e-9);
    assert!((tool.finishing_stepover() - 0.4).abs() < 1e-9);
    assert!((most(Step::Finishing, &listed) - 0.4).abs() < 1e-9);
}

#[test]
fn a_stepover_over_a_bit_library_lowered_since_comes_down_to_it() {
    let listed = bit(0.3, 0.08);
    let mut tool = bit(0.4, 0.1);
    assert!(held_to_most(
        &mut tool,
        &listed,
        steps("vcarve_engrave_toolpath")
    ));
    assert!((tool.stepover - 0.3).abs() < 1e-9);
    assert!((tool.finish_stepover - 0.08).abs() < 1e-9);
    assert!(!held_to_most(
        &mut tool,
        &listed,
        steps("vcarve_engrave_toolpath")
    ));
    // one under it stays
    let mut lower = bit(0.2, 0.05);
    assert!(!held_to_most(
        &mut lower,
        &listed,
        steps("vcarve_engrave_toolpath")
    ));
    assert!((lower.stepover - 0.2).abs() < 1e-9);
}

#[test]
fn a_stepover_shows_what_it_is_on_the_bit_in_the_jobs_units() {
    let eighth = Tool {
        diameter: 3.175,
        ..Tool::default()
    };
    assert_eq!(distance(40.0, &eighth, Units::Mm), "1.27 mm");
    assert_eq!(distance(40.0, &eighth, Units::Inch), "0.05 in");
    assert_eq!(distance(26.0, &eighth, Units::Mm), "0.826 mm");
}

/// Typing a stepover never moves what follows it: the distance has one width for every
/// percentage up to the most, and each one's words fit it whole (a 6.35 mm bit's 33 %,
/// `= 2.096 mm`, is longer than its 40 %, `= 2.54 mm`).
#[test]
fn the_stepover_distance_keeps_one_place_whatever_is_typed() {
    let quarter = Tool {
        diameter: 6.35,
        ..Tool::default()
    };
    let ctx = egui::Context::default();
    for units in [Units::Mm, Units::Inch] {
        let mut widths = vec![];
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            for tenth in 0..=400 {
                let percent = f64::from(tenth) / 10.0;
                ui.horizontal(|ui| {
                    let shown = distance_label(ui, percent, 40.0, &quarter, units);
                    let words = tr!(
                        "bit-stepover-distance",
                        distance = distance(percent, &quarter, units)
                    );
                    let font = egui::TextStyle::Body.resolve(ui.style());
                    let needed = ui
                        .painter()
                        .layout_no_wrap(words.clone(), font, egui::Color32::PLACEHOLDER)
                        .size()
                        .x;
                    assert!(
                        needed <= shown.rect.width() + 0.01,
                        "{units:?} {percent} %: {words} fits its place"
                    );
                    widths.push(shown.rect.width());
                });
            }
        });
        out.textures_delta.clear();
        let (least, most) = widths
            .iter()
            .fold((f32::MAX, 0.0_f32), |(l, m), w| (l.min(*w), m.max(*w)));
        assert!(
            most - least < 0.01,
            "{units:?}: one width for every percentage: {least}..{most}"
        );
    }
}
