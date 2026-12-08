//! Options ▸ Mouse and Shortcuts' list: its groups, the Show buttons, finding an action by
//! its name or its key, and pressing a key to see what it runs.

use super::shortcut_groups::{Grouping, ShortcutGroup};
use super::shortcuts_page::Show;
use super::*;

#[test]
fn every_action_has_a_group_from_its_tab_or_menu() {
    let h = Harness::new();
    let grouping = Grouping::new();
    let lost: Vec<String> = (h.shortcut_rows("").into_iter())
        .filter(|r| grouping.placed(&r.id).is_none())
        .map(|r| format!("{} ({})", r.id, r.label))
        .collect();
    assert!(
        lost.is_empty(),
        "on no Ribbon tab and in no menu, so in no group: {lost:?}"
    );
}

#[test]
fn actions_go_in_the_group_a_beginner_would_look_in() {
    let h = Harness::new();
    let group = |id: &str| {
        (h.shortcut_rows("").into_iter())
            .find(|r| r.id == id)
            .unwrap_or_else(|| panic!("{id} is listed"))
            .group
    };
    assert_eq!(group(shortcut::PAN_DRAG), ShortcutGroup::View);
    assert_eq!(group("zoom_to_drawing"), ShortcutGroup::View);
    assert_eq!(group("view_3d"), ShortcutGroup::View);
    assert_eq!(group("save"), ShortcutGroup::File);
    assert_eq!(group("open"), ShortcutGroup::File);
    assert_eq!(group("undo"), ShortcutGroup::Edit);
    assert_eq!(group("paste_in_place"), ShortcutGroup::Edit);
    assert_eq!(group("delete"), ShortcutGroup::Edit);
    assert_eq!(group("draw_circle"), ShortcutGroup::Drawing);
    assert_eq!(group("move"), ShortcutGroup::Drawing);
    assert_eq!(group("quick_engrave_toolpath"), ShortcutGroup::Toolpaths);
    assert_eq!(group("machine_configuration"), ShortcutGroup::Machine);
    assert_eq!(group("tool_help"), ShortcutGroup::Windows);
}

#[test]
fn show_narrows_to_those_with_a_shortcut_or_those_changed() {
    let mut h = Harness::new();
    let all = h.shortcut_rows_showing("", Show::All);
    let keyed = h.shortcut_rows_showing("", Show::WithShortcut);
    assert!(keyed.len() < all.len() / 3, "most actions have no key");
    assert!(keyed.iter().all(|r| !r.shortcuts.is_empty()));
    assert!(keyed.iter().any(|r| r.id == "save"));
    assert!(h.shortcut_rows_showing("", Show::Changed).is_empty());
    h.add_shortcut("draw_circle", shortcut::parse_trigger("F8").unwrap());
    let changed = h.shortcut_rows_showing("", Show::Changed);
    let ids: Vec<&str> = changed.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, ["draw_circle"]);
    // and with words typed too
    assert_eq!(h.shortcut_rows_showing("circle", Show::Changed).len(), 1);
    assert!(h.shortcut_rows_showing("save", Show::Changed).is_empty());
}

#[test]
fn a_whole_shortcut_typed_finds_only_that_shortcut() {
    let h = Harness::new();
    let ids = |search: &str| -> Vec<String> {
        (h.shortcut_rows(search).into_iter())
            .filter(|r| !r.shortcuts.is_empty())
            .map(|r| r.id)
            .collect()
    };
    assert_eq!(ids("Ctrl+S"), ["save"], "not Ctrl+Shift+V as well");
    assert_eq!(ids("ctrl+shift+v"), ["paste_in_place"], "in any case");
    assert!(ids("F1").contains(&"tool_help".to_owned()));
    assert!(!ids("F1").contains(&"design_layout".to_owned()), "not F11");
    // part of one still finds every shortcut it starts
    assert!(ids("Ctrl+Shift").contains(&"paste_in_place".to_owned()));
    assert!(h.shortcut_free("Ctrl+S").is_none(), "Save has it");
    assert_eq!(
        h.shortcut_free("Ctrl+Shift+B").as_deref(),
        Some("Ctrl+Shift+B")
    );
    assert!(h.shortcut_free("circle").is_none(), "words are no key");
}

#[test]
fn press_a_key_finds_what_it_runs() {
    let mut h = Harness::new();
    // the explanations under the settings make the pages taller than the usual window
    h.window = egui::vec2(1280.0, 1600.0);
    h.open_shortcut_options();
    h.frame(vec![]);
    h.look_up_a_key();
    h.frame(vec![key_with(
        Key::V,
        Modifiers::COMMAND | Modifiers::SHIFT,
    )]);
    assert_eq!(h.shortcut_search(), "Ctrl+Shift+V");
    h.frame(vec![]);
    assert!(
        h.texts().iter().any(|t| t == "Paste in Place"),
        "its group opens: {:?}",
        h.texts()
    );
    // the key ran nothing while it was looked up
    assert!(h.doc().vectors.is_empty());
    // Ctrl+C comes as a copy, and is looked up as Ctrl+C
    h.look_up_a_key();
    h.frame(vec![Event::Copy]);
    assert_eq!(h.shortcut_search(), "Ctrl+C");
    // Esc stops, leaving the search as it was
    h.look_up_a_key();
    h.frame(vec![key(Key::Escape)]);
    assert_eq!(h.shortcut_search(), "Ctrl+C");
    assert!(!h.looking_up_a_key());
    assert!(h.options_window_open(), "Esc did not close Options");
}

#[test]
fn the_groups_start_folded_but_mouse_and_view() {
    let mut h = Harness::new();
    // the explanations under the settings make the pages taller than the usual window
    h.window = egui::vec2(1280.0, 1600.0);
    h.open_shortcut_options();
    h.frame(vec![]);
    h.frame(vec![]);
    let texts = h.texts();
    assert!(texts.iter().any(|t| t == "Mouse and view"), "{texts:?}");
    assert!(
        texts.iter().any(|t| t == "Pan (hold and drag)"),
        "open: {texts:?}"
    );
    // Close All: every group a line of its own
    h.fold_shortcut_groups(false);
    h.frame(vec![]);
    h.frame(vec![]);
    let texts = h.texts();
    assert!(
        !texts.iter().any(|t| t == "Pan (hold and drag)"),
        "{texts:?}"
    );
    for name in ["File", "Edit and select", "Drawing tools", "Toolpath tools"] {
        assert!(texts.iter().any(|t| t == name), "{name}: {texts:?}");
    }
    assert!(
        !texts.iter().any(|t| t == "Draw Circle"),
        "folded: {texts:?}"
    );
    // typing opens the groups with matches
    h.search_shortcuts("circle");
    h.frame(vec![]);
    h.frame(vec![]);
    assert!(
        h.texts().iter().any(|t| t == "Draw Circle"),
        "{:?}",
        h.texts()
    );
}

#[test]
fn one_list_shows_every_action_with_no_groups() {
    let mut h = Harness::new();
    // the explanations under the settings make the pages taller than the usual window
    h.window = egui::vec2(1280.0, 1600.0);
    h.given_options(|o| o.controls.shortcut_list = crate::options::ShortcutLayout::OneList);
    h.open_shortcut_options();
    h.frame(vec![]);
    h.frame(vec![]);
    let texts = h.texts();
    assert!(!texts.iter().any(|t| t == "Drawing tools"), "{texts:?}");
    assert!(texts.iter().any(|t| t == "Pan (hold and drag)"));
}
