//! The window's chrome: the menu bar's row (the menus, the Ribbon's tabs, the window's
//! buttons) and the top bar over the views.

use super::*;
use crate::options::WindowLayout;

/// Every widget of `role` on screen, its name (or value) and where it is.
fn widgets(h: &mut Harness, role: egui::accesskit::Role) -> Vec<(String, Rect)> {
    let tree = h.accessibility_tree();
    tree.nodes
        .iter()
        .filter(|(_, n)| n.role() == role)
        .filter_map(|(_, n)| {
            let b = n.bounds()?;
            #[allow(clippy::cast_possible_truncation)]
            let rect = Rect::from_min_max(
                egui::pos2(b.x0 as f32, b.y0 as f32),
                egui::pos2(b.x1 as f32, b.y1 as f32),
            );
            let name = n.label().or_else(|| n.value()).unwrap_or_default();
            Some((name.to_owned(), rect))
        })
        .collect()
}

/// A few frames at `width`, the window as tall as it was.
fn at_width(h: &mut Harness, width: f32) {
    h.window.x = width;
    for _ in 0..4 {
        h.frame(vec![]);
    }
}

/// The window's own buttons, by name, in the menu bar's row.
fn window_buttons(h: &mut Harness) -> Vec<(String, Rect)> {
    let row = h.text_at("File").expect("the File menu").y;
    widgets(h, egui::accesskit::Role::Button)
        .into_iter()
        .filter(|(n, r)| {
            ["Minimize", "Maximize", "Close"].contains(&n.as_str()) && r.y_range().contains(row)
        })
        .collect()
}

/// Whether the Ribbon's Toolpaths tab is in the menus' row (the Toolpaths menu is there
/// either way).
fn tabs_in_the_menus_row(h: &Harness) -> bool {
    let row = h.text_at("File").expect("the File menu").y;
    let in_row = h
        .texts_at("Toolpaths")
        .into_iter()
        .filter(|p| (p.y - row).abs() < 1.0)
        .count();
    in_row == 2
}

#[test]
fn ribbon_tabs_take_a_row_of_their_own_while_the_menu_bar_has_no_room_for_them() {
    let mut h = Harness::new();
    h.given_options(|o| {
        o.general.layout = WindowLayout::Ribbon;
        o.appearance.tabs_in_menu_bar = true;
    });
    at_width(&mut h, 1280.0);
    assert!(tabs_in_the_menus_row(&h), "room enough: after the menus");
    assert!(h.app.header_in_menu_bar(&h.ctx).is_some());
    // just past the menus' end: the menus and the window's buttons fit, the tabs too would not
    let help = h.text_at("Help").expect("the Help menu");
    let narrow = help.x + 260.0;
    at_width(&mut h, narrow);
    assert!(!tabs_in_the_menus_row(&h), "a row of their own at {narrow}");
    let row = h.text_at("File").expect("the File menu").y;
    assert!(
        h.texts_at("Toolpaths")
            .iter()
            .any(|p| p.y > row + 1.0 && p.y < row + 80.0),
        "the tab is still there, in its own row under the menus: {:?}",
        h.texts_at("Toolpaths")
    );
    let buttons = window_buttons(&mut h);
    assert_eq!(buttons.len(), 3, "{buttons:?}");
    for (name, rect) in &buttons {
        assert!(
            rect.left() > help.x && rect.right() <= narrow + 0.5,
            "{name} after the menus, in the window: {rect:?} of {narrow}"
        );
    }
    // it stays put frame after frame, and comes back once there is room again
    for _ in 0..4 {
        h.frame(vec![]);
        assert!(h.app.header_in_menu_bar(&h.ctx).is_none());
    }
    at_width(&mut h, 1280.0);
    assert!(tabs_in_the_menus_row(&h), "back after the menus");
    for _ in 0..4 {
        h.frame(vec![]);
        assert!(h.app.header_in_menu_bar(&h.ctx).is_some());
    }
}

/// Whether the top bar shows the 2D and 3D views' long names (its full width).
fn top_bar_in_full(h: &Harness) -> bool {
    match (h.text_at("2D View").is_some(), h.text_at("2D").is_some()) {
        (true, false) => true,
        (false, true) => false,
        both => panic!("one of 2D View and 2D: {both:?}"),
    }
}

fn name_sheet(h: &mut Harness, name: &str) {
    let name = name.to_owned();
    h.given_document(move |d| d.sheets[0].name = name);
    for _ in 0..4 {
        h.frame(vec![]);
    }
}

const LONG_SHEET: &str = "Front panel, birch ply 18 mm, the one with the long hinge cut-out \
                          and the shelf pin holes";

#[test]
fn the_top_bar_goes_back_to_full_names_once_a_long_name_is_gone() {
    let mut h = Harness::new();
    name_sheet(&mut h, "Sheet 1");
    assert!(top_bar_in_full(&h), "room for everything in full");
    name_sheet(&mut h, LONG_SHEET);
    assert!(!top_bar_in_full(&h), "short names for a long sheet name");
    name_sheet(&mut h, "Sheet 1");
    assert!(top_bar_in_full(&h), "full again once the name is short");
    // and it settles: the same frame after frame
    for _ in 0..4 {
        h.frame(vec![]);
        assert!(top_bar_in_full(&h));
    }
}

#[test]
fn a_long_sheet_name_never_covers_the_snapping_toggles() {
    let mut h = Harness::new();
    name_sheet(&mut h, LONG_SHEET);
    let geometry = h.app.tool_label("toggle_geometry_snapping");
    let toggle = widgets(&mut h, egui::accesskit::Role::Button)
        .into_iter()
        .find(|(n, _)| *n == geometry)
        .map(|(_, r)| r)
        .expect("the geometry snapping toggle");
    let left = widgets(&mut h, egui::accesskit::Role::Button)
        .into_iter()
        .find(|(n, _)| *n == h.app.tool_label("split_picture"))
        .map(|(_, r)| r)
        .expect("the picture-in-picture split");
    let drop_downs: Vec<Rect> = widgets(&mut h, egui::accesskit::Role::ComboBox)
        .into_iter()
        // the snap bar sits with the toggles, named by its tooltip
        .filter(|(n, _)| *n != powerwhittle_i18n::tr!("views-snaps.tooltip"))
        // and the Constraints drop-down beside it
        .filter(|(n, _)| *n != powerwhittle_i18n::tr!("views-rules.tooltip"))
        .map(|(_, r)| r)
        .filter(|r| r.y_range().contains(toggle.center().y))
        .collect();
    assert_eq!(
        drop_downs.len(),
        3,
        "sheet, layer and level: {drop_downs:?}"
    );
    for rect in &drop_downs {
        assert!(
            rect.right() <= toggle.left() && rect.left() >= left.right(),
            "between the ends: {rect:?}, the toggles from {}, the splits to {}",
            toggle.left(),
            left.right()
        );
    }
    // and a click on the toggle toggles snapping, not a drop-down
    let before = h.options().snapping.geometry_snapping;
    h.click(toggle.center(), Modifiers::NONE);
    h.frame(vec![]);
    assert_ne!(h.options().snapping.geometry_snapping, before);
}

#[test]
fn a_menu_is_as_wide_as_its_longest_item_not_the_room_it_is_given() {
    let mut h = Harness::new();
    h.frame(vec![]);
    let file = h.text_at("File").expect("the File menu");
    h.frame(vec![Event::PointerMoved(file)]);
    h.press(file, true, Modifiers::NONE);
    h.press(file, false, Modifiers::NONE);
    h.frame(vec![]);
    h.frame(vec![]);
    let open = h.text_at("Open…").expect("the File menu is open");
    let item = widgets(&mut h, egui::accesskit::Role::Button)
        .into_iter()
        .map(|(_, rect)| rect)
        .find(|rect| rect.contains(open))
        .expect("Open… is a button");
    // egui gives a menu `menu_width` (400 points); the File menu's longest item and its
    // shortcut need far less
    let room = h.ctx.global_style().spacing.menu_width;
    assert!(
        item.width() < 0.6 * room,
        "the menu is {} wide, of the {room} it is given",
        item.width()
    );
}

#[test]
fn a_new_message_shows_in_the_status_bar_over_the_drawing_s_hint_for_a_while() {
    // #993: OK in Machine Configuration closes it over the drawing, whose hint took the bar
    // at once, so "Machines saved" never showed
    let mut h = Harness::new();
    let over = egui::pos2(700.0, 450.0);
    h.frame(vec![Event::PointerMoved(over)]);
    h.frame(vec![]);
    let hint = h
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(t) if t.pos.y > 700.0 && t.pos.x < 400.0 => {
                Some(t.galley.text().to_owned())
            }
            _ => None,
        })
        .expect("the bar says something");
    h.app.status.set_message("Machines saved");
    h.frame(vec![]);
    assert!(
        status_text(&h, "Machines saved").is_some(),
        "the new message, not the hint {hint:?}"
    );
    // the harness's frames are a tenth of a second apart
    for _ in 0..20 {
        h.frame(vec![]);
    }
    assert!(
        status_text(&h, "Machines saved").is_some(),
        "still there 2 s on"
    );
    for _ in 0..60 {
        h.frame(vec![]);
    }
    assert!(
        status_text(&h, "Machines saved").is_none(),
        "the hint back a few seconds on"
    );
}
