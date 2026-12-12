//! The ribbon: its groups wrap in order, fit as many tools as there is room for, and leave
//! off a group with no tool for this machine.

use super::*;

#[test]
fn ribbon_groups_wrap_onto_more_rows_in_order() {
    use super::layouts::wrap_rows;
    // all fit: one row
    assert_eq!(wrap_rows(&[100.0, 100.0, 100.0], 400.0), [vec![0, 1, 2]]);
    // a group that does not fit goes to the next row whole, the order kept
    assert_eq!(
        wrap_rows(&[100.0, 100.0, 100.0, 100.0], 250.0),
        [vec![0, 1], vec![2, 3]]
    );
    // a group wider than the window has a row to itself
    assert_eq!(
        wrap_rows(&[100.0, 500.0, 100.0], 250.0),
        [vec![0], vec![1], vec![2]]
    );
    assert_eq!(wrap_rows(&[], 250.0), [] as [Vec<usize>; 0]);
}

#[test]
fn a_ribbon_group_shows_as_many_tools_as_fit_under_its_name_until_pinned() {
    use super::layouts::{on_ribbon, starter_columns};
    // two columns at least, more while its name is wider
    assert_eq!(starter_columns(50.0, 60.0), 2);
    assert_eq!(starter_columns(200.0, 60.0), 3);
    let tools = ["a", "b", "c", "d", "e", "f"];
    let mut pins = std::collections::BTreeMap::new();
    assert_eq!(on_ribbon("", &tools, &pins, 4), tools[..4]);
    // pinned by hand, in its place; unpinned by hand, gone
    pins.insert("f".to_owned(), true);
    pins.insert("b".to_owned(), false);
    assert_eq!(on_ribbon("", &tools, &pins, 4), ["a", "c", "d", "f"]);
    // the Library shows in the Design tab's File Operations from the start, in the last of its
    // starting places (the group no wider for it), not in Import too nor on the Toolpaths tab;
    // unpinned by hand, the place is the next tool's again
    let file = ["new", "open", "save", "export", "x", "clipart_library"];
    let none = std::collections::BTreeMap::new();
    let shown = |place: &str, pins| on_ribbon(place, &file, pins, 4);
    let first = ["new", "open", "save", "export"];
    assert_eq!(
        shown("Design/File Operations", &none),
        ["new", "open", "save", "clipart_library"]
    );
    assert_eq!(shown("Design/Import", &none), first);
    assert_eq!(shown("Toolpaths/File Operations", &none), first);
    let off = [("clipart_library".to_owned(), false)].into();
    assert_eq!(shown("Design/File Operations", &off), first);
}

#[test]
fn a_ribbon_tab_fits_in_two_rows_of_groups_and_each_name_lists_and_pins_every_tool() {
    let mut h = Harness::new();
    h.given_options(|o| o.general.layout = crate::options::WindowLayout::Ribbon);
    for tab in &RIBBON_TABS[..3] {
        h.show_ribbon_tab(tab);
        h.frame(vec![]);
        h.frame(vec![]);
        // nothing folded away: every group of the tab is there under its own name, in
        // order, a second row taking what the first has no room for
        let (groups, _) = h.ribbon_groups();
        let rows: Vec<f32> = groups
            .iter()
            .filter(|g| g.tools.iter().any(|id| h.offered(id)))
            .map(|g| {
                h.text_at(&format!("{} ▾", g.name))
                    .unwrap_or_else(|| panic!("{} not shown", g.name))
                    .y
            })
            .collect();
        assert!(rows.windows(2).all(|w| w[0] <= w[1] + 0.5), "{rows:?}");
        let mut distinct = rows.clone();
        distinct.dedup_by(|a, b| (*a - *b).abs() < 0.5);
        assert!(
            distinct.len() <= 2,
            "tab {tab}: {} rows of groups",
            distinct.len()
        );
        // and the view still has most of the window
        assert!(
            rows.iter().all(|&y| y < 0.5 * h.window.y),
            "tab {tab}: the ribbon is too tall: {rows:?}"
        );
    }
    // a group's name lists every tool in it by name, those off the ribbon too
    h.show_ribbon_tab(RIBBON_TABS[0]);
    h.frame(vec![]);
    let (groups, _) = h.ribbon_groups();
    let group = *groups
        .iter()
        .find(|g| g.tools.len() > 6)
        .expect("a group with more tools than are pinned");
    let first = h.tool_label(group.tools[0]);
    let last = h.tool_label(group.tools.last().unwrap());
    let at = h.text_at(&format!("{} ▾", group.name)).unwrap();
    h.click(at, Modifiers::NONE);
    h.frame(vec![]);
    assert!(h.text_at(&first).is_some(), "{} lists {first}", group.name);
    assert!(h.text_at(&last).is_some(), "{} lists {last}", group.name);
    // and a pin puts a tool on the ribbon or takes it off, kept in the options
    let pin = |on: &str, id: &str| [gui::RIBBON_PIN, on, ":", id].concat();
    h.invoke(&pin("off", group.tools[0]));
    assert_eq!(h.options().ribbon_pins.get(group.tools[0]), Some(&false));
    let late = *group.tools.last().unwrap();
    h.invoke(&pin("on", late));
    assert_eq!(h.options().ribbon_pins.get(late), Some(&true));
    h.frame(vec![]);
    h.frame(vec![]);
}

#[test]
fn every_tool_on_the_ribbon_is_a_setting_compact_by_default() {
    use crate::options::RibbonIcons;
    let mut h = Harness::new();
    h.given_options(|o| o.general.layout = crate::options::WindowLayout::Ribbon);
    assert_eq!(h.options().general.ribbon_icons, RibbonIcons::Compact);
    h.frame(vec![]);
    h.frame(vec![]);
    let (groups, _) = h.ribbon_groups();
    let last = groups.last().unwrap().name;
    let compact = h.text_at(&format!("{last} ▾")).unwrap().y;
    // every tool: the groups need more room, so the last goes further down, or out of
    // sight where the Ribbon, kept to 40% of the window, scrolls
    h.given_options(|o| o.general.ribbon_icons = RibbonIcons::EveryTool);
    h.frame(vec![]);
    h.frame(vec![]);
    let full = h.text_at(&format!("{last} ▾")).map(|p| p.y);
    assert!(full.is_none_or(|y| y > compact), "{full:?} below {compact}");
    let first = h.text_at(&format!("{} ▾", groups[0].name)).unwrap().y;
    assert!(first < 0.4 * h.window.y, "the first row shows");
}

#[test]
fn at_1920_wide_every_ribbon_tab_is_one_row_of_groups() {
    let mut h = Harness::new();
    h.given_options(|o| o.general.layout = crate::options::WindowLayout::Ribbon);
    h.window = vec2(1920.0, 1080.0);
    for tab in &RIBBON_TABS[..3] {
        h.show_ribbon_tab(tab);
        h.frame(vec![]);
        h.frame(vec![]);
        let (groups, _) = h.ribbon_groups();
        let groups: Vec<_> = groups
            .iter()
            .filter(|g| g.tools.iter().any(|id| h.offered(id)))
            .collect();
        let rows: Vec<f32> = groups
            .iter()
            .filter_map(|g| h.text_at(&format!("{} ▾", g.name)).map(|p| p.y))
            .collect();
        assert_eq!(rows.len(), groups.len(), "tab {tab}");
        assert!(
            rows.iter().all(|y| (y - rows[0]).abs() < 0.5),
            "tab {tab}: {rows:?}"
        );
    }
}

#[test]
fn a_ribbon_group_with_no_tool_for_this_machine_is_left_off() {
    let mut h = Harness::new();
    h.given_options(|o| o.general.layout = crate::options::WindowLayout::Ribbon);
    h.window = vec2(1920.0, 1080.0);
    h.show_ribbon_tab(RIBBON_TABS[2]);
    h.given_machine();
    h.edit_machine(|m| m.controller = "grblHAL".into());
    let laser = |h: &mut Harness, fitted: bool| {
        h.edit_machine(|m| m.laser = fitted);
        h.frame(vec![]);
        h.frame(vec![]);
        h.text_at("Laser ▾").is_some()
    };
    assert!(
        laser(&mut h, true),
        "a machine with a laser has the Laser group"
    );
    assert!(
        !laser(&mut h, false),
        "one without has no empty Laser group"
    );
    assert!(h.text_at("Holes ▾").is_some(), "the other groups stay");
}

/// Whether the place called `mark` is drawn now, a step after it was brought into sight
/// and a frame for a list opened then to draw.
fn revealed(h: &mut Harness, mark: &str) -> bool {
    crate::marks::forget(&h.ctx, mark);
    h.reveal(mark);
    for _ in 0..3 {
        h.frame(vec![]);
    }
    crate::marks::get(&h.ctx, mark).is_some()
}

#[test]
fn a_tool_is_shown_on_the_ribbon_tab_that_holds_it_its_group_list_opened_if_need_be() {
    let mut h = Harness::new();
    h.given_options(|o| o.general.layout = crate::options::WindowLayout::Ribbon);
    crate::marks::switch_on(&h.ctx);
    h.frame(vec![]);
    // on another tab: the Ribbon turns to it
    assert!(revealed(&mut h, "tool:pocket_toolpath"));
    assert_eq!(h.ribbon_tab(), "Toolpaths");
    assert!(revealed(&mut h, "tool:sculpt"));
    assert_eq!(h.ribbon_tab(), "Model");
    // among its group's icons: no list opens over the window
    assert!(revealed(&mut h, "tool:draw_rectangle"));
    assert_eq!(h.ribbon_tab(), "Design");
    assert!(!egui::Popup::is_any_open(&h.ctx));
    // a tool past the icons its group has room for: the group's list opens, the tool in it
    let tools = h.group_tools("Create Vectors");
    let late = tools
        .iter()
        .rev()
        .find(|id| h.offered(id))
        .expect("Create Vectors");
    crate::marks::forget(&h.ctx, &format!("tool:{late}"));
    h.frame(vec![]);
    h.frame(vec![]);
    assert!(
        crate::marks::get(&h.ctx, &format!("tool:{late}")).is_none(),
        "{late} is not on the ribbon until its list opens"
    );
    assert!(revealed(&mut h, &format!("tool:{late}")));
    assert!(egui::Popup::is_any_open(&h.ctx), "its group's list is open");
    assert!(h.text_at(&h.tool_label(late)).is_some());
}

#[test]
fn a_row_is_shown_with_the_browser_open_on_its_list() {
    let mut h = Harness::new();
    h.given_options(|o| o.general.layout = crate::options::WindowLayout::Ribbon);
    crate::marks::switch_on(&h.ctx);
    h.frame(vec![]);
    let layer = format!("layer:{}", h.first_layer_name());
    assert!(revealed(&mut h, &layer));
    assert_eq!(h.inspector_tab(), "Layers");
    assert!(revealed(&mut h, "tool:add_sheet"));
    assert_eq!(h.inspector_tab(), "Sheets");
    // a list's own tab, with its list open
    assert!(revealed(&mut h, "list:Components"));
    assert_eq!(h.inspector_tab(), "Components");
    // the toolpath list's buttons are in its list too
    assert!(revealed(&mut h, "button:toolpaths_new_group"));
    assert_eq!(h.inspector_tab(), "Toolpaths");
}

/// A harness in the Ribbon layout on the Design tab, its Create Vectors list open: the list
/// and the middle of that group's name.
fn create_vectors_open() -> (Harness, Pos2) {
    let mut h = Harness::new();
    h.given_options(|o| o.general.layout = crate::options::WindowLayout::Ribbon);
    h.show_ribbon_tab(RIBBON_TABS[0]);
    h.frame(vec![]);
    h.frame(vec![]);
    let name = h
        .text_at(&super::layouts::group_label("Create Vectors"))
        .expect("Create Vectors is on the Design tab");
    h.click(name, Modifiers::NONE);
    // a popup takes a pass or two to size itself
    h.frame(vec![]);
    h.frame(vec![]);
    (h, name)
}

/// The pinned-tools note, as the status bar and the list's own words would show it.
fn pins_note() -> String {
    powerwhittle_i18n::tr!("layouts-ribbon-pins-note")
}

#[test]
fn a_ribbon_group_list_is_as_wide_as_its_tools_and_pins_not_the_pin_note() {
    let (h, _) = create_vectors_open();
    let tools = h.group_tools("Create Vectors");
    let labels: Vec<String> = tools
        .iter()
        .filter(|id| h.offered(id))
        .map(|id| h.tool_label(id))
        .collect();
    let first = h.text_at(&labels[0]).expect("the list shows its tools");
    let layer = h.ctx.layer_id_at(first).expect("the list's layer");
    let list = h
        .ctx
        .memory(|m| m.area_rect(layer.id))
        .expect("the list's area");
    // the widest tool name, and room beside it for its icon, its pin and the margins
    let widest = h
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(t) if labels.contains(&t.galley.text().to_owned()) => {
                Some(t.galley.size().x)
            }
            _ => None,
        })
        .fold(0.0, f32::max);
    let row = h.ctx.global_style().spacing.interact_size.y;
    assert!(
        list.width() <= widest + 4.0 * row + 48.0,
        "the list is {} wide for names {widest} wide",
        list.width()
    );
    // and nowhere near the note's one long line
    let font = egui::TextStyle::Body.resolve(&h.ctx.global_style());
    let note = h
        .ctx
        .fonts_mut(|f| f.layout_no_wrap(pins_note(), font, egui::Color32::PLACEHOLDER))
        .size()
        .x;
    assert!(
        list.width() < 0.6 * note,
        "the list is {} wide, the note {note}",
        list.width()
    );
    assert!(
        h.text_at(&pins_note()).is_none() || status_text(&h, &pins_note()).is_some(),
        "the note is not in the list"
    );
}

#[test]
fn the_pin_note_is_in_the_status_bar_while_a_ribbon_group_list_is_open() {
    let (mut h, name) = create_vectors_open();
    // the status bar may cut a long line short: its first sentence is enough
    let note = pins_note();
    let start = note.split('.').next().unwrap().to_owned();
    assert!(egui::Popup::is_any_open(&h.ctx), "the list is open");
    assert!(
        status_text(&h, &start).is_some(),
        "the note is in the status bar while the list is open"
    );
    // closed again: the note goes
    h.click(name, Modifiers::NONE);
    h.frame(vec![]);
    h.frame(vec![]);
    assert!(!egui::Popup::is_any_open(&h.ctx), "the list is closed");
    assert!(
        status_text(&h, &start).is_none(),
        "the note is gone once the list closes"
    );
}

#[test]
fn a_ribbon_group_name_has_a_frame_at_rest_so_it_reads_as_a_button() {
    let mut h = Harness::new();
    h.given_options(|o| o.general.layout = crate::options::WindowLayout::Ribbon);
    h.show_ribbon_tab(RIBBON_TABS[0]);
    h.frame(vec![Event::PointerMoved(Pos2::new(1.0, 990.0))]);
    h.frame(vec![]);
    let name = h
        .text_at(&super::layouts::group_label("Create Vectors"))
        .expect("Create Vectors is on the Design tab");
    let framed = h.shapes.iter().any(|clipped| match &clipped.shape {
        egui::Shape::Rect(r) => {
            r.rect.contains(name)
                && r.rect.width() < 400.0
                && r.stroke.width > 0.0
                && r.stroke.color.a() > 0
        }
        _ => false,
    });
    assert!(framed, "Create Vectors ▾ has a visible frame at rest");
    assert!(!egui::Popup::is_any_open(&h.ctx));
}
