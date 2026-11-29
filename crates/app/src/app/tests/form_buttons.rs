//! A form's buttons never sit on top of each other, however narrow the form: Cancel and
//! Close are icons, and Job Setup's Set as Default has a row of its own under OK or Apply.

use super::*;
use crate::options::WindowLayout;

/// Every text size Options offers a button row, from smallest to largest.
const TEXT_SCALES: [f32; 4] = [1.0, 1.15, 1.5, 2.0];

/// The Canvas layout, whose floating form is the narrowest a form gets, with text
/// `text_scale` times its size.
fn canvas_at(mut h: Harness, text_scale: f32) -> Harness {
    h.given_options(|o| o.general.layout = WindowLayout::Canvas);
    readable(&h.ctx, text_scale);
    h.frame(vec![]);
    h.frame(vec![]);
    h
}

/// The Canvas layout at the text size PowerWhittle starts with.
fn canvas(h: Harness) -> Harness {
    canvas_at(h, 1.15)
}

/// A form's tool opened, and laid out.
fn open(h: &mut Harness, id: &str) {
    h.invoke(id);
    for _ in 0..3 {
        h.frame(vec![]);
    }
}

/// The form's own buttons: those named as a form's buttons are.
fn form_buttons(h: &mut Harness) -> Vec<(String, Rect)> {
    let names = [
        "OK",
        "Apply",
        "Create",
        "Calculate",
        "Import",
        "Next",
        "Reset",
        "Cancel",
        "Close",
        "Set as Default",
    ];
    // the title bar's Close is the window's, not the form's
    let top = h.window.y * 0.1;
    h.buttons()
        .into_iter()
        .filter(|(name, rect)| names.contains(&name.as_str()) && rect.top() > top)
        .collect()
}

fn assert_apart(scene: &str, found: &[(String, Rect)]) {
    for (i, (a, ra)) in found.iter().enumerate() {
        for (b, rb) in &found[i + 1..] {
            assert!(
                !ra.shrink(0.5).intersects(rb.shrink(0.5)),
                "{scene}: {a} {ra:?} overlaps {b} {rb:?} (all: {found:?})"
            );
        }
    }
}

#[test]
fn job_setup_buttons_sit_apart_in_the_canvas_form() {
    for scale in TEXT_SCALES {
        let mut h = canvas_at(Harness::new(), scale);
        open(&mut h, "job_setup");
        let found = form_buttons(&mut h);
        let names: Vec<_> = found.iter().map(|(n, _)| n.as_str()).collect();
        for name in ["Set as Default", "Cancel", "Close"] {
            assert!(names.contains(&name), "{name} shown at {scale}×: {names:?}");
        }
        assert_apart(&format!("Job Setup at {scale}× text"), &found);
    }
}

#[test]
fn set_as_default_has_a_row_of_its_own_under_the_others() {
    let mut h = canvas(Harness::new());
    open(&mut h, "job_setup");
    let found = form_buttons(&mut h);
    let at = |name: &str| found.iter().find(|(n, _)| n == name).map(|(_, r)| *r);
    let default = at("Set as Default").expect("Set as Default");
    let close = at("Close").expect("Close");
    assert!(
        default.top() >= close.bottom(),
        "under the row: {default:?} {close:?}"
    );
}

#[test]
fn a_new_jobs_setup_buttons_sit_apart_in_the_canvas_form() {
    let mut h = canvas(Harness::at_classic_start());
    open(&mut h, "new");
    let found = form_buttons(&mut h);
    let names: Vec<_> = found.iter().map(|(n, _)| n.as_str()).collect();
    for name in ["OK", "Set as Default", "Cancel"] {
        assert!(names.contains(&name), "{name} shown: {names:?}");
    }
    assert_apart("new job", &found);
}

#[test]
fn every_kind_of_form_keeps_its_buttons_apart_in_the_canvas_form() {
    for scale in TEXT_SCALES {
        let mut h = canvas_at(Harness::new(), scale);
        h.rectangle(10.0, 10.0, 50.0, 50.0);
        h.app.invoke(&h.ctx, "select_all_vectors");
        for form in [
            "profile_toolpath",
            "pocket_toolpath",
            "offset_vectors",
            "draw_text",
            "draw_circle",
            "embellish",
        ] {
            open(&mut h, form);
            let found = form_buttons(&mut h);
            assert!(
                found.iter().any(|(n, _)| n == "Close"),
                "{form} at {scale}×: a Close button: {found:?}"
            );
            assert_apart(&format!("{form} at {scale}× text"), &found);
            h.close_form();
        }
    }
}

#[test]
fn import_buttons_sit_apart_in_the_canvas_form() {
    let mut h = canvas(Harness::new());
    let file = pyramid_stl("form-buttons");
    h.import(&file);
    h.frame(vec![]);
    h.frame(vec![]);
    let found = form_buttons(&mut h);
    let names: Vec<_> = found.iter().map(|(n, _)| n.as_str()).collect();
    for name in ["Import", "Cancel"] {
        assert!(names.contains(&name), "{name} shown: {names:?}");
    }
    assert_apart("Import 3D Model", &found);
}

#[test]
fn cancel_and_close_are_icons_named_for_screen_readers() {
    let mut h = canvas(Harness::new());
    open(&mut h, "profile_toolpath");
    assert!(h.text_at("Close").is_none(), "Close is an icon, not words");
    let found = form_buttons(&mut h);
    assert!(found.iter().any(|(n, _)| n == "Close"), "{found:?}");
    assert!(found.iter().any(|(n, _)| n == "Cancel"), "{found:?}");
}
