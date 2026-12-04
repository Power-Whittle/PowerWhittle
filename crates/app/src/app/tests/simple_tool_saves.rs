//! A drawing tool's saved settings are hidden until switched on in Options ▸ Advanced ▸ YAGNI
//! features; a toolpath's always show. Clicking Close with the wheel (Close and keep these
//! settings) keeps a form's settings for next time and switches its tool on. Holding keys says
//! what they do in the status bar.

use super::*;
use crate::form::form_tabs::FormTab;
use crate::shortcut::CLOSE_KEEP;

/// A form's tool opened, and laid out.
fn open(h: &mut Harness, id: &str) {
    h.invoke(id);
    for _ in 0..3 {
        h.frame(vec![]);
    }
}

/// This test's own `templates` folder, for saved settings, empty.
fn templates(test: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("pw-simple-saves-{test}-{}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(&dir).unwrap();
    crate::form_sets::use_folder(&dir);
    dir
}

/// A click on the form's Close with `button` and `held`.
fn click_close(h: &mut Harness, button: PointerButton, held: Modifiers) {
    let close = h.button_at("Close").expect("the form's Close");
    h.frame_holding(held, vec![Event::PointerMoved(close)]);
    for pressed in [true, false] {
        let event = Event::PointerButton {
            pos: close,
            button,
            pressed,
            modifiers: held,
        };
        h.frame_holding(held, vec![event]);
    }
    h.frame(vec![]);
}

#[test]
fn a_drawing_tools_saved_settings_show_only_once_switched_on() {
    let t = templates("shown");
    let mut h = Harness::new();
    open(&mut h, "draw_circle");
    assert!(h.text_at("Saved settings").is_none(), "hidden at first");
    h.given_options(|o| o.yagni.switch_on("draw_circle"));
    h.frame(vec![]);
    assert!(h.text_at("Saved settings").is_some(), "switched on");
    // the master switch hides it again, keeping the tool's own switch
    h.given_options(|o| o.yagni.on = false);
    h.frame(vec![]);
    assert!(h.text_at("Saved settings").is_none(), "master off");
    assert!(h.options().yagni.form_saves.contains("draw_circle"));
    // another tool keeps its own switch: off
    h.given_options(|o| o.yagni.on = true);
    h.close_form();
    open(&mut h, "draw_ellipse");
    assert!(h.text_at("Saved settings").is_none());
    std::fs::remove_dir_all(&t).ok();
}

#[test]
fn a_toolpath_always_has_its_saved_settings() {
    templates("toolpath");
    let mut h = Harness::new();
    open(&mut h, "profile_toolpath");
    h.form_tab(FormTab::Defaults);
    assert!(h.text_at("Saved settings").is_some());
}

#[test]
fn a_long_drawing_form_loses_its_defaults_tab_while_switched_off() {
    let mut h = Harness::new();
    h.rectangle(10.0, 10.0, 20.0, 20.0);
    open(&mut h, "array_copy");
    assert!(!h.app.form_tabs_shown().contains(&FormTab::Defaults));
    h.given_options(|o| o.yagni.switch_on("array_copy"));
    assert_eq!(h.app.form_tabs_shown().last(), Some(&FormTab::Defaults));
}

#[test]
fn a_wheel_click_on_close_keeps_the_settings_and_switches_the_tool_on() {
    let t = templates("wheel");
    let mut h = Harness::new();
    open(&mut h, "draw_star");
    h.edit_form(|p| p["points"] = 9.into());
    click_close(&mut h, PointerButton::Middle, Modifiers::NONE);
    assert_eq!(h.form_id(), None, "closed");
    assert!(crate::form_sets::has_default(&t, "draw_star"), "kept");
    assert!(h.options().yagni.form_saves("draw_star"), "switched on");
    assert!(
        h.status_message().contains("next time"),
        "{}",
        h.status_message()
    );
    open(&mut h, "draw_star");
    assert_eq!(
        h.form_value("points"),
        &serde_json::json!(9),
        "opens with them"
    );
    // switched off, it opens with PowerWhittle's own again; the saved file stays
    h.close_form();
    h.given_options(|o| o.yagni.on = false);
    open(&mut h, "draw_star");
    assert_ne!(h.form_value("points"), &serde_json::json!(9));
    assert!(crate::form_sets::has_default(&t, "draw_star"));
    std::fs::remove_dir_all(&t).ok();
}

#[test]
fn close_and_keep_can_be_set_to_a_click_with_a_key_held() {
    let t = templates("alt-click");
    let mut h = Harness::new();
    h.given_options(|o| {
        o.controls
            .shortcuts
            .insert(CLOSE_KEEP.to_owned(), vec!["Alt+Click".to_owned()]);
    });
    open(&mut h, "draw_star");
    // a plain click on Close just closes
    click_close(&mut h, PointerButton::Primary, Modifiers::NONE);
    assert_eq!(h.form_id(), None);
    assert!(!crate::form_sets::has_default(&t, "draw_star"));
    // the wheel no longer keeps them
    open(&mut h, "draw_star");
    click_close(&mut h, PointerButton::Middle, Modifiers::NONE);
    assert!(!crate::form_sets::has_default(&t, "draw_star"));
    // Alt and a click does
    h.close_form();
    open(&mut h, "draw_star");
    click_close(&mut h, PointerButton::Primary, Modifiers::ALT);
    assert_eq!(h.form_id(), None);
    assert!(crate::form_sets::has_default(&t, "draw_star"));
    std::fs::remove_dir_all(&t).ok();
}

#[test]
fn holding_alt_over_close_says_what_it_does_when_close_and_keep_is_set_to_it() {
    templates("held-close");
    let mut h = Harness::new();
    h.given_options(|o| {
        o.controls
            .shortcuts
            .insert(CLOSE_KEEP.to_owned(), vec!["Alt+Click".to_owned()]);
    });
    open(&mut h, "draw_star");
    let close = h.button_at("Close").expect("the form's Close");
    h.frame_holding(Modifiers::ALT, vec![Event::PointerMoved(close)]);
    h.frame_holding(Modifiers::ALT, vec![]);
    let said = powerwhittle_bug_report::hint::held(&h.ctx).unwrap_or_default();
    assert!(said.contains("Alt+Click: close"), "{said}");
}

#[test]
fn holding_alt_while_drawing_a_rectangle_says_it_draws_from_the_centre() {
    let mut h = Harness::new();
    open(&mut h, "draw_rectangle");
    let over = h.at(50.0, 50.0);
    h.frame(vec![Event::PointerMoved(over)]);
    h.frame_holding(Modifiers::ALT, vec![]);
    h.frame_holding(Modifiers::ALT, vec![]);
    let said = powerwhittle_bug_report::hint::held(&h.ctx).unwrap_or_default();
    assert!(
        said.contains("Alt+drag: draw it out from its centre"),
        "{said}"
    );
    h.frame_holding(Modifiers::SHIFT, vec![]);
    let said = powerwhittle_bug_report::hint::held(&h.ctx).unwrap_or_default();
    assert!(said.contains("Shift+drag: keep its sides equal"), "{said}");
    h.frame_holding(Modifiers::CTRL | Modifiers::COMMAND, vec![]);
    let said = powerwhittle_bug_report::hint::held(&h.ctx).unwrap_or_default();
    assert!(said.contains("snapping off while held"), "{said}");
    h.frame(vec![]);
    assert_eq!(
        powerwhittle_bug_report::hint::held(&h.ctx),
        None,
        "nothing held"
    );
}

#[test]
fn a_keep_whose_switch_cannot_be_saved_says_so_and_leaves_the_form_open() {
    let t = templates("unsaved-switch");
    let mut h = Harness::new();
    // the options "file" is a folder: writing it fails
    h.app.options_path = Some(t.clone());
    open(&mut h, "draw_star");
    click_close(&mut h, PointerButton::Middle, Modifiers::NONE);
    assert_eq!(h.form_id(), Some("draw_star"), "left open");
    assert!(
        !h.status_message().contains("next time"),
        "{}",
        h.status_message()
    );
    std::fs::remove_dir_all(&t).ok();
}
