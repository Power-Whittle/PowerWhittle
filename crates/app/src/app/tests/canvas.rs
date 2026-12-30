//! The Canvas layout: the view has the whole window, and the tools, the open form and
//! the job's lists float over it.

use super::*;
use crate::options::WindowLayout;

fn canvas() -> Harness {
    let mut h = Harness::new();
    h.given_options(|o| o.general.layout = WindowLayout::Canvas);
    h.frame(vec![]);
    h.frame(vec![]);
    h
}

fn click_text(h: &mut Harness, text: &str) {
    let at = h
        .text_at(text)
        .unwrap_or_else(|| panic!("{text} not shown"));
    h.frame(vec![Event::PointerMoved(at)]);
    h.press(at, true, Modifiers::NONE);
    h.press(at, false, Modifiers::NONE);
    h.frame(vec![]);
}

#[test]
fn the_view_has_the_whole_width() {
    let h = canvas();
    let view = h.text_at("2D View").expect("the view's own bar");
    assert!(
        view.x < 0.1 * h.window.x,
        "no side panel pushes the view over: {view:?}"
    );
}

#[test]
fn a_palette_group_lists_its_tools_and_a_pick_floats_its_form() {
    let mut h = canvas();
    assert!(h.text_at("Draw Circle").is_none(), "no list open at first");
    h.open_canvas_group_list("Create Vectors");
    // a box that just opened is measured first, then drawn
    h.frame(vec![]);
    h.frame(vec![]);
    click_text(&mut h, "Draw Circle");
    assert_eq!(h.form_id(), Some("draw_circle"));
    assert!(h.open_canvas_group().is_none(), "the list closes on a pick");
    let form = h
        .text_at("Draw Circle")
        .expect("the form floats over the view");
    assert!(
        form.x < 0.5 * h.window.x,
        "beside the modeling bar it was picked from, on the left: {form:?}"
    );
}

/// Canvas with `id` picked from the Create Vectors list, a few frames on: the modeling bar's
/// box and the form's.
fn form_picked_from_create_vectors(
    h: &mut Harness,
    id: &str,
    name: &str,
) -> (egui::Rect, egui::Rect) {
    h.open_canvas_group_list("Create Vectors");
    h.frame(vec![]);
    h.frame(vec![]);
    click_text(h, name);
    assert_eq!(h.form_id(), Some(id));
    for _ in 0..3 {
        h.frame(vec![]);
    }
    let bar = h.palette_rect().expect("the modeling bar is drawn");
    let form = h.canvas_form_rect().expect("the form is open");
    (bar, form)
}

/// A drawing tool picked from the modeling bar keeps its form beside that bar, not the
/// toolpaths bar (Matthew, 2026-12-03: "if the tool launches from menu x, stay on menu x").
#[test]
fn a_form_floats_beside_the_bar_its_tool_was_picked_from() {
    let mut h = canvas();
    let (bar, form) = form_picked_from_create_vectors(&mut h, "draw_arc", "Draw Arc");
    assert!(form.left() >= bar.right(), "on its right: {form:?} {bar:?}");
    assert!(
        form.left() - bar.right() < 12.0,
        "stuck to it: {form:?} {bar:?}"
    );
}

/// A tool opened without a list (its shortcut, Find a Tool) goes by the bar its kind is on.
#[test]
fn a_form_opened_another_way_floats_beside_the_bar_its_kind_is_on() {
    let mut h = canvas();
    h.invoke("draw_arc");
    for _ in 0..3 {
        h.frame(vec![]);
    }
    let bar = h.palette_rect().expect("the modeling bar is drawn");
    let form = h.canvas_form_rect().expect("the form is open");
    assert!(
        form.left() >= bar.right() && form.left() - bar.right() < 12.0,
        "a drawing tool beside the modeling bar: {form:?} {bar:?}"
    );
    h.invoke("pocket_toolpath");
    for _ in 0..3 {
        h.frame(vec![]);
    }
    let bar = h.toolpaths_bar_rect().expect("the toolpaths bar is drawn");
    let form = h.canvas_form_rect().expect("the form is open");
    assert!(
        form.right() <= bar.left() && bar.left() - form.right() < 12.0,
        "a toolpath beside the toolpaths bar: {form:?} {bar:?}"
    );
}

/// Options ▸ General ▸ Canvas forms open beside ▸ The toolpaths bar keeps every form there.
#[test]
fn every_form_can_open_beside_the_toolpaths_bar() {
    let mut h = canvas();
    h.given_options(|o| {
        o.general.canvas_form_beside = crate::options::CanvasFormBeside::TheToolpathsBar;
    });
    let _ = form_picked_from_create_vectors(&mut h, "draw_arc", "Draw Arc");
    let bar = h.toolpaths_bar_rect().expect("the toolpaths bar is drawn");
    let form = h.canvas_form_rect().expect("the form is open");
    assert!(
        form.right() <= bar.left() && bar.left() - form.right() < 12.0,
        "{form:?} {bar:?}"
    );
}

#[test]
fn a_chip_opens_its_list_over_the_view_and_closes_again() {
    let mut h = canvas();
    assert!(h.open_canvas_chip().is_none());
    click_text(&mut h, "Layers");
    let layers = INSPECTOR_TABS.iter().position(|t| *t == "Layers");
    assert_eq!(h.open_canvas_chip(), layers);
    assert!(h.text_at("Layer 1").is_some(), "the layer list shows");
    let chip = h
        .texts_at("Layers")
        .into_iter()
        .max_by(|a, b| a.y.total_cmp(&b.y))
        .unwrap();
    h.frame(vec![Event::PointerMoved(chip)]);
    h.press(chip, true, Modifiers::NONE);
    h.press(chip, false, Modifiers::NONE);
    h.frame(vec![]);
    assert!(h.open_canvas_chip().is_none());
}

#[test]
fn find_a_tool_is_in_the_header_and_enter_runs_the_first_match() {
    let mut h = canvas();
    let hint = format!("{} (Ctrl+K)", powerwhittle_i18n::tr!("layouts-canvas-find"));
    assert!(h.text_at(&hint).is_some(), "the box shows in the header");
    h.invoke("find_tool");
    h.frame(vec![]);
    h.frame(vec![Event::Text("circle".into())]);
    h.frame(vec![]);
    assert!(h.text_at("Draw Circle").is_some(), "matches drop down");
    assert!(
        h.text_at(&powerwhittle_i18n::tr!("layouts-find-tool"))
            .is_none(),
        "no Find Tool window in this layout"
    );
    h.frame(vec![Event::Key {
        key: Key::Enter,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }]);
    h.frame(vec![]);
    assert_eq!(h.form_id(), Some("draw_circle"));
    assert!(!h.finding_a_tool());
}

#[test]
fn enter_in_an_empty_find_box_runs_nothing() {
    let mut h = canvas();
    h.invoke("find_tool");
    h.frame(vec![]);
    h.frame(vec![key(Key::Enter)]);
    h.frame(vec![]);
    assert!(h.form_id().is_none(), "{:?}", h.form_id());
}

#[test]
fn the_components_and_toolpaths_actions_open_their_chips() {
    let mut h = canvas();
    for (id, tab) in [
        ("component_levels", "Components"),
        ("show_toolpaths_tab", "Toolpaths"),
    ] {
        h.invoke(id);
        let chip = INSPECTOR_TABS.iter().position(|t| *t == tab);
        assert_eq!(h.open_canvas_chip(), chip, "{id}");
        h.frame(vec![]);
    }
}

#[test]
fn every_palette_group_can_be_reached_in_a_short_window() {
    let mut h = canvas();
    h.window = egui::vec2(h.window.x, 420.0);
    h.frame(vec![]);
    h.frame(vec![]);
    let palette = h
        .ctx
        .memory(|m| m.area_rect(egui::Id::unique("canvas_palette")))
        .expect("the palette is drawn");
    assert!(
        palette.bottom() <= 420.0,
        "the palette scrolls within the window: {palette:?}"
    );
}

/// The palette's place on screen.
fn palette(h: &Harness) -> egui::Rect {
    h.palette_rect().expect("the palette is drawn")
}

/// The palette's first group's icon, under its grip.
fn first_group(h: &Harness) -> egui::Pos2 {
    palette(h).left_top() + egui::vec2(20.0, 30.0)
}

#[test]
fn pointing_at_a_palette_group_lists_its_tools_and_moving_away_closes_them() {
    let mut h = canvas();
    assert_eq!(
        h.options().general.canvas_flyouts,
        crate::options::CanvasFlyouts::OnHover
    );
    let first = first_group(&h);
    h.frame(vec![Event::PointerMoved(first)]);
    h.frame(vec![]);
    let group = h.canvas_groups()[0].name;
    assert_eq!(h.open_canvas_group(), Some(group), "no click needed");
    h.frame(vec![]);
    let far = egui::pos2(0.6 * h.window.x, 0.5 * h.window.y);
    h.frame(vec![Event::PointerMoved(far)]);
    h.frame(vec![]);
    assert!(h.open_canvas_group().is_none(), "the list closes");
}

#[test]
fn on_click_a_palette_group_waits_for_its_click() {
    let mut h = canvas();
    h.given_options(|o| o.general.canvas_flyouts = crate::options::CanvasFlyouts::OnClick);
    let first = first_group(&h);
    h.frame(vec![Event::PointerMoved(first)]);
    h.frame(vec![]);
    assert!(h.open_canvas_group().is_none(), "pointing opens nothing");
    h.press(first, true, Modifiers::NONE);
    h.press(first, false, Modifiers::NONE);
    h.frame(vec![]);
    assert_eq!(h.open_canvas_group(), Some(h.canvas_groups()[0].name));
}

#[test]
fn a_tall_enough_window_shows_the_palette_in_one_column() {
    let mut h = canvas();
    h.frame(vec![]);
    h.frame(vec![]);
    let tall = palette(&h);
    h.window = egui::vec2(h.window.x, 420.0);
    h.frame(vec![]);
    h.frame(vec![]);
    let short = palette(&h);
    assert!(
        short.width() > 1.5 * tall.width(),
        "{tall:?} then {short:?}"
    );
}

#[test]
fn a_long_favourites_list_in_a_short_window_stays_inside_it() {
    let mut h = canvas();
    let every: Vec<String> = h
        .canvas_groups()
        .iter()
        .flat_map(|group| group.tools.iter().map(|id| (*id).to_string()))
        .collect();
    assert!(every.len() > 20, "{}", every.len());
    h.given_options(|o| {
        o.favourites.design = every;
        o.favourites.bar = crate::bars::Place::Layout;
    });
    h.show_ribbon_tab("Favorites");
    h.window = egui::vec2(900.0, 420.0);
    h.frame(vec![]);
    h.frame(vec![]);
    let list = h
        .ctx
        .memory(|m| m.area_rect(egui::Id::unique("canvas_flyout")))
        .expect("the favorites are listed");
    assert!(
        list.right() <= 900.0 && list.bottom() <= 420.0,
        "the extra columns scroll sideways: {list:?}"
    );
}

#[test]
fn the_palette_is_a_bar_its_grip_moves_snaps_and_turns() {
    let mut h = canvas();
    let start = palette(&h);
    assert!(start.height() > start.width(), "a column at first");
    // its grip, the dots along its top, moves it
    let grip = egui::pos2(start.center().x, start.top() + 7.0);
    h.drag(grip, grip + egui::vec2(200.0, 60.0));
    h.frame(vec![]);
    let moved = palette(&h);
    assert!(
        (moved.left() - start.left() - 200.0).abs() < 2.0,
        "{start:?} to {moved:?}"
    );
    assert!(matches!(
        h.options().canvas_palette,
        crate::bars::Place::Floating(f) if f.offset.is_some() && f.down
    ));
    // turned, it runs across
    h.invoke("toolbar:palette:turn");
    h.frame(vec![]);
    h.frame(vec![]);
    let across = palette(&h);
    assert!(across.width() > across.height(), "{across:?}");
    // snapped to the left, the drawing makes room for it
    let before = h.view_rect();
    h.invoke("toolbar:palette:snap:left");
    h.frame(vec![]);
    h.frame(vec![]);
    assert!(h.view_rect().left() > before.left() + 10.0, "pushed over");
    // and its groups still list their tools beside it
    h.open_canvas_group_list("Create Vectors");
    h.frame(vec![]);
    h.frame(vec![]);
    let circle = h.text_at("Draw Circle").expect("listed");
    assert!(
        circle.x > h.view_rect().left(),
        "beside the palette, over the drawing"
    );
}

/// A left-click on a shape while the view's right-click menu is open shuts the menu
/// (issue #783, seen in this layout).
#[test]
fn clicking_a_shape_while_the_right_click_menu_is_open_closes_it() {
    let mut h = canvas();
    h.rectangle(10.0, 10.0, 40.0, 40.0);
    h.right_click(h.at(150.0, 150.0));
    assert!(
        h.text_at("Report a Bug Here…").is_some(),
        "the menu is open"
    );
    h.click(h.at(10.0, 30.0), Modifiers::NONE);
    assert!(
        h.text_at("Report a Bug Here…").is_none(),
        "the menu is shut"
    );
}

/// A bar that comes to hold more grows to show it, rather than scrolling in the size it had:
/// the palette, squeezed into a short window, is one long column again in a tall one (it
/// stayed squeezed, a scrollbar on its first group, Matthew 2026-11-27).
#[test]
fn a_bar_grows_back_when_the_window_does() {
    let mut h = canvas();
    h.frame(vec![]);
    let tall = palette(&h);
    h.window = egui::vec2(h.window.x, 420.0);
    h.frame(vec![]);
    h.frame(vec![]);
    let window = h.window;
    h.window = egui::vec2(window.x, 1000.0);
    for _ in 0..3 {
        h.frame(vec![]);
    }
    let again = palette(&h);
    assert!(
        (again.height() - tall.height()).abs() < 2.0 && (again.width() - tall.width()).abs() < 2.0,
        "{tall:?} then {again:?}"
    );
}

/// The modeling and toolpath tools each have a bar of their own, both shown at once: no
/// header tab swaps one for the other.
#[test]
fn the_toolpaths_have_a_bar_of_their_own_beside_the_modeling_bar() {
    let mut h = canvas();
    let modeling = palette(&h);
    let toolpaths = h.toolpaths_bar_rect().expect("the toolpaths bar is drawn");
    assert!(modeling.center().x < 0.5 * h.window.x, "{modeling:?}");
    assert!(toolpaths.center().x > 0.5 * h.window.x, "{toolpaths:?}");
    let names =
        |groups: Vec<gui::ToolGroup>| -> Vec<&str> { groups.iter().map(|g| g.name).collect() };
    let modeling_groups = names(h.canvas_groups());
    assert!(modeling_groups.contains(&"Create Vectors"));
    assert!(
        modeling_groups.contains(&"Export Model"),
        "Model's groups too"
    );
    let toolpath_groups = names(h.canvas_toolpath_groups());
    assert!(toolpath_groups.contains(&"Cut Out and Clear"));
    assert!(toolpath_groups.contains(&"Save for the Machine"));
    // a toolpath group lists its tools beside its bar, on the drawing's side
    h.open_canvas_group_list("Holes");
    h.frame(vec![]);
    h.frame(vec![]);
    let drilling = h.text_at("Drilling Toolpath").expect("Holes is listed");
    assert!(
        drilling.x < toolpaths.left(),
        "{drilling:?} left of {toolpaths:?}"
    );
    assert!(
        palette(&h).width() < modeling.width() + 1.0,
        "the modeling bar stays as it was"
    );
}

#[test]
fn the_header_has_no_design_model_or_toolpaths_tab() {
    let mut h = canvas();
    // the header's row is the Find a Tool box's, the menus' own row: the Model and
    // Toolpaths menus are there, but no tab after them; the chip along the foot is the one
    // Toolpaths left
    let find = h
        .text_at(&format!(
            "{} (Ctrl+K)",
            powerwhittle_i18n::tr!("layouts-canvas-find")
        ))
        .expect("the header");
    for (name, menus) in [("Design", 0), ("Model", 1), ("Toolpaths", 1)] {
        let row: Vec<_> = h
            .texts_at(name)
            .into_iter()
            .filter(|p| (p.y - find.y).abs() < 4.0)
            .collect();
        assert_eq!(row.len(), menus, "{name}: {row:?}");
    }
    // nor does an old Toolpaths tab, kept from before, hide either bar
    h.show_ribbon_tab("Toolpaths");
    h.frame(vec![]);
    h.frame(vec![]);
    assert!(h.palette_rect().is_some() && h.toolpaths_bar_rect().is_some());
}

#[test]
fn either_bar_can_be_hidden_in_options() {
    for (modeling, toolpaths) in [(true, false), (false, true)] {
        let mut h = Harness::new();
        h.given_options(|o| {
            o.general.layout = WindowLayout::Canvas;
            o.general.canvas_modeling_bar = modeling;
            o.general.canvas_toolpaths_bar = toolpaths;
        });
        h.frame(vec![]);
        h.frame(vec![]);
        assert_eq!(h.palette_rect().is_some(), modeling);
        assert_eq!(h.toolpaths_bar_rect().is_some(), toolpaths);
    }
}

#[test]
fn the_toolpaths_bar_snaps_like_any_bar() {
    let mut h = canvas();
    h.invoke("toolbar:toolpaths_bar:snap:right");
    assert_eq!(
        h.options().canvas_toolpaths,
        crate::bars::Place::Snapped {
            side: crate::bars::Side::Right
        }
    );
    assert!(
        h.options().canvas_palette.is_column(),
        "the modeling bar stays"
    );
    h.frame(vec![]);
    h.frame(vec![]);
    let bar = h.toolpaths_bar_rect();
    assert!(bar.is_none_or(|r| r.right() > 0.9 * h.window.x), "{bar:?}");
}

#[test]
fn the_save_group_has_view_gcode_and_machine_files() {
    let h = canvas();
    let save = h
        .canvas_toolpath_groups()
        .into_iter()
        .find(|g| g.name == "Save for the Machine")
        .expect("the group");
    assert_eq!(
        save.tools,
        ["save_toolpaths", "view_gcode", "machine_files"]
    );
    assert_eq!(h.tool_label("view_gcode"), "View G-code");
}

/// Canvas with the toolpaths bar floating `offset` from the window's top-left corner,
/// turned to run down or not, and the Pocket form open: the bar's box and the form's.
fn form_beside_bar(offset: [f32; 2], down: bool) -> (egui::Rect, egui::Rect, Harness) {
    let mut h = Harness::new();
    h.given_options(|o| {
        o.general.layout = WindowLayout::Canvas;
        o.canvas_toolpaths = crate::bars::Place::Floating(crate::bars::Floating {
            corner: crate::bars::Corner::TopLeft,
            offset: Some(offset),
            locked: false,
            down,
        });
    });
    h.frame(vec![]);
    h.frame(vec![]);
    h.invoke("pocket_toolpath");
    for _ in 0..3 {
        h.frame(vec![]);
    }
    let bar = h.toolpaths_bar_rect().expect("the toolpaths bar is drawn");
    let form = h.canvas_form_rect().expect("the form is open");
    (bar, form, h)
}

/// The form stays stuck to the toolpaths bar on the side facing the window's middle, tops
/// level, and flips as the bar is dragged across the middle (Matthew, 2026-11-30).
#[test]
fn a_form_opens_beside_the_toolpaths_bar_facing_the_middle() {
    let (bar, form, h) = form_beside_bar([1100.0, 267.0], true);
    assert!(bar.center().x > 0.5 * h.window.x, "{bar:?}");
    assert!(form.right() <= bar.left(), "on its left: {form:?} {bar:?}");
    assert!(
        bar.left() - form.right() < 12.0,
        "stuck to it: {form:?} {bar:?}"
    );
    assert!(
        (form.top() - bar.top()).abs() < 1.0,
        "tops level: {form:?} {bar:?}"
    );
    let (bar, form, h) = form_beside_bar([150.0, 267.0], true);
    assert!(bar.center().x < 0.5 * h.window.x, "{bar:?}");
    assert!(
        form.left() >= bar.right(),
        "flipped to its right: {form:?} {bar:?}"
    );
    assert!(
        form.left() - bar.right() < 12.0,
        "stuck to it: {form:?} {bar:?}"
    );
    assert!(
        (form.top() - bar.top()).abs() < 1.0,
        "tops level: {form:?} {bar:?}"
    );
}

/// A toolpaths bar turned across has the form under it in the window's top half and over
/// it in the bottom half, the left ends level.
#[test]
fn a_form_opens_under_or_over_a_toolpaths_bar_turned_across() {
    let (bar, form, h) = form_beside_bar([300.0, 120.0], false);
    assert!(bar.center().y < 0.5 * h.window.y, "{bar:?}");
    assert!(form.top() >= bar.bottom(), "under it: {form:?} {bar:?}");
    assert!(
        (form.left() - bar.left()).abs() < 1.0,
        "left ends level: {form:?} {bar:?}"
    );
    let low = h.window.y - 120.0;
    let (bar, form, h) = form_beside_bar([300.0, low], false);
    assert!(bar.center().y > 0.5 * h.window.y, "{bar:?}");
    assert!(form.bottom() <= bar.top(), "over it: {form:?} {bar:?}");
    assert!(
        (form.left() - bar.left()).abs() < 1.0,
        "left ends level: {form:?} {bar:?}"
    );
}

/// The open group list's place on screen, a few frames after `name` opened.
fn group_list(h: &mut Harness, name: &'static str) -> egui::Rect {
    h.open_canvas_group_list(name);
    for _ in 0..3 {
        h.frame(vec![]);
    }
    h.ctx
        .memory(|m| m.area_rect(egui::Id::unique("canvas_flyout")))
        .expect("the group's tools are listed")
}

#[test]
fn a_group_list_is_only_as_big_as_its_tools() {
    let mut h = canvas();
    let list = group_list(&mut h, "File Operations");
    let tool = h.text_at("Open").expect("Open is listed");
    assert!(list.contains(tool), "{list:?} holds {tool:?}");
    assert!(
        list.height() < 0.5 * h.window.y && list.width() < 0.25 * h.window.x,
        "no room left empty below or beside the tools: {list:?} in {:?}",
        h.window
    );
    assert!(
        h.text_at("Next:").is_none(),
        "no hint box with Hint box in pop-out lists off"
    );
}

#[test]
fn the_hint_box_setting_puts_the_hint_beside_the_list_and_it_still_fits() {
    let mut h = canvas();
    assert!(!h.options().general.canvas_hint_box, "off to begin with");
    let without = group_list(&mut h, "File Operations");
    h.close_canvas_group_list();
    h.frame(vec![]);
    h.given_options(|o| o.general.canvas_hint_box = true);
    let with = group_list(&mut h, "File Operations");
    assert!(with.width() > without.width(), "{without:?} then {with:?}");
    assert!(
        with.height() < 0.5 * h.window.y,
        "as tall as the tools or the hint: {with:?}"
    );
}

#[test]
fn a_group_list_grows_to_its_longest_name_after_a_narrower_one() {
    let mut h = canvas();
    let narrow = group_list(&mut h, "File Operations");
    h.close_canvas_group_list();
    h.frame(vec![]);
    let wide = group_list(&mut h, "Select and Edit");
    for name in ["Vector Validator", "Fit Curves to Vectors"] {
        let at = h
            .text_at(name)
            .unwrap_or_else(|| panic!("{name} shown whole, not cut short"));
        assert!(wide.contains(at), "{wide:?} holds {name} at {at:?}");
    }
    assert!(wide.width() > narrow.width(), "{narrow:?} then {wide:?}");
}

/// Where the Canvas tool list was last drawn.
fn flyout(h: &Harness) -> egui::Rect {
    h.ctx
        .memory(|m| m.area_rect(egui::Id::unique("canvas_flyout")))
        .expect("the tool list is drawn")
}

#[test]
fn a_low_palette_groups_list_opens_beside_it_and_stays_while_the_pointer_goes_over() {
    // #1035: a group low in the column listed its tools at the column's top, and the list
    // closed before the pointer could get there
    let mut h = canvas();
    h.frame(vec![]);
    h.frame(vec![]);
    let bar = palette(&h);
    let x = first_group(&h).x;
    // the lowest group in the column, found by pointing down it
    let mut low = None;
    let mut y = first_group(&h).y;
    while y < bar.bottom() - 4.0 {
        h.frame(vec![Event::PointerMoved(egui::pos2(x, y))]);
        h.frame(vec![]);
        if let Some(group) = h.open_canvas_group() {
            low = Some((y, group));
        }
        y += 6.0;
    }
    let (y, group) = low.expect("some group opens");
    assert_ne!(group, h.canvas_groups()[0].name, "a group below the first");
    h.frame(vec![Event::PointerMoved(egui::pos2(x, y))]);
    h.frame(vec![]);
    h.frame(vec![]);
    let list = flyout(&h);
    assert!(
        list.top() <= y && list.bottom() >= y,
        "the list sits beside its icon at {y}: {list:?}"
    );
    // straight across to the list, a step a frame: it stays open
    let mut at = egui::pos2(x, y);
    while at.x < list.left() + 10.0 {
        at.x += 5.0;
        h.frame(vec![Event::PointerMoved(at)]);
        assert_eq!(h.open_canvas_group(), Some(group), "still open at {at:?}");
    }
}

#[test]
fn the_2d_preview_buttons_start_clear_of_the_modeling_bar() {
    // #1036: they were drawn under the top of the left column, only a sliver showing
    let mut h = canvas();
    h.frame(vec![]);
    h.frame(vec![]);
    let bar = palette(&h);
    let buttons = h.buttons();
    for name in ["Draw 2D Toolpath Previews", "Make 2D Previews Solid"] {
        let Some((_, rect)) = buttons.iter().find(|(n, _)| n == name) else {
            panic!("the {name} button: {buttons:?}");
        };
        assert!(
            !rect.intersects(bar),
            "{name} at {rect:?} is under the modeling bar at {bar:?}"
        );
    }
}

/// Points at the palette's first group (opening its list, on hover) and gives back where
/// its icon was drawn.
fn point_at_first_group(h: &mut Harness) -> egui::Rect {
    h.frame(vec![Event::PointerMoved(first_group(h))]);
    h.frame(vec![]);
    h.frame(vec![]);
    assert_eq!(h.open_canvas_group(), Some(h.canvas_groups()[0].name));
    h.open_canvas_group_icon().expect("the open group's icon")
}

/// Somewhere on the drawing, clear of the palette and its list.
fn far(h: &Harness) -> egui::Pos2 {
    egui::pos2(0.6 * h.window.x, 0.5 * h.window.y)
}

#[test]
fn on_hover_a_click_on_a_group_keeps_its_list_open_till_its_icon_is_clicked_again() {
    // #1146: "by clicking the main icon it should allow the toolpaths options to remain in
    // view"
    let mut h = canvas();
    let icon = point_at_first_group(&mut h);
    let group = h.open_canvas_group();
    h.press(icon.center(), true, Modifiers::NONE);
    h.press(icon.center(), false, Modifiers::NONE);
    h.frame(vec![Event::PointerMoved(far(&h))]);
    h.frame(vec![]);
    assert_eq!(h.open_canvas_group(), group, "the clicked list stays");
    h.frame(vec![Event::PointerMoved(icon.center())]);
    h.press(icon.center(), true, Modifiers::NONE);
    h.press(icon.center(), false, Modifiers::NONE);
    h.frame(vec![]);
    assert!(h.open_canvas_group().is_none(), "a second click closes it");
}

#[test]
fn a_clicked_list_closes_on_a_click_elsewhere_and_on_esc() {
    let mut h = canvas();
    let icon = point_at_first_group(&mut h);
    h.press(icon.center(), true, Modifiers::NONE);
    h.press(icon.center(), false, Modifiers::NONE);
    let away = far(&h);
    h.frame(vec![Event::PointerMoved(away)]);
    h.press(away, true, Modifiers::NONE);
    h.press(away, false, Modifiers::NONE);
    h.frame(vec![]);
    assert!(
        h.open_canvas_group().is_none(),
        "a click elsewhere closes it"
    );

    let icon = point_at_first_group(&mut h);
    h.press(icon.center(), true, Modifiers::NONE);
    h.press(icon.center(), false, Modifiers::NONE);
    h.frame(vec![escape()]);
    h.frame(vec![]);
    assert!(h.open_canvas_group().is_none(), "Esc closes it");
}

#[test]
fn a_drag_begun_in_the_list_keeps_it_open_wherever_the_pointer_goes() {
    // #1145: dragging the list sideways (its scroll bar) closed it as soon as the pointer
    // strayed off it
    let mut h = canvas();
    point_at_first_group(&mut h);
    let group = h.open_canvas_group();
    let list = flyout(&h);
    let inside = list.center_bottom() - egui::vec2(0.0, 4.0);
    h.frame(vec![Event::PointerMoved(inside)]);
    h.press(inside, true, Modifiers::NONE);
    for t in [0.25, 0.5, 0.75, 1.0] {
        let at = inside.lerp(far(&h), t);
        h.frame(vec![Event::PointerMoved(at)]);
        assert_eq!(h.open_canvas_group(), group, "still open at {at:?}");
    }
    h.press(far(&h), false, Modifiers::NONE);
    h.frame(vec![Event::PointerMoved(far(&h) + egui::vec2(5.0, 0.0))]);
    h.frame(vec![]);
    assert!(
        h.open_canvas_group().is_none(),
        "let go away from it, it closes"
    );
}

#[test]
fn heading_for_the_list_across_the_next_group_keeps_the_list_till_the_pointer_rests() {
    // #1146: going for a tool low in the list, the pointer cut across the group below and
    // the list turned into that group's before it got there
    let mut h = canvas();
    let icon = point_at_first_group(&mut h);
    let group = h.open_canvas_group();
    let list = flyout(&h);
    assert!(
        list.left() > icon.right(),
        "the list is to the right: {list:?}"
    );
    // just into the next group's icon, on a line toward the list's lower rows
    let on_the_way = egui::pos2(icon.right() - 2.0, icon.bottom() + 4.0);
    let next = h.canvas_groups()[1].name;
    h.frame(vec![Event::PointerMoved(on_the_way)]);
    assert_eq!(
        h.open_canvas_group(),
        group,
        "passing over the next group keeps this list"
    );
    // resting there, it was meant: the next group's list opens
    for _ in 0..6 {
        h.frame(vec![]);
    }
    assert_eq!(
        h.open_canvas_group(),
        Some(next),
        "resting opens the next group"
    );
}

#[test]
fn going_straight_down_the_palette_opens_each_group_at_once() {
    let mut h = canvas();
    let icon = point_at_first_group(&mut h);
    let next = h.canvas_groups()[1].name;
    let below = icon.center() + egui::vec2(0.0, icon.height());
    h.frame(vec![Event::PointerMoved(below)]);
    h.frame(vec![]);
    assert_eq!(h.open_canvas_group(), Some(next));
}

#[test]
fn the_3d_view_buttons_and_cube_start_clear_of_the_tool_columns() {
    // the Modeling column covered Top, the first of the 3D view's buttons, and the Toolpaths
    // column covered the view cube's side and its turn buttons
    let mut h = canvas();
    h.invoke("view_3d");
    h.frame(vec![]);
    h.frame(vec![]);
    let modeling = palette(&h);
    let toolpaths = h
        .toolpaths_bar_rect()
        .expect("the toolpaths column is drawn");
    let buttons = h.buttons();
    for name in ["Top", "Front", "Right", "Iso", "Fit"] {
        let Some((_, rect)) = buttons.iter().find(|(n, _)| n == name) else {
            panic!("the {name} button: {buttons:?}");
        };
        for column in [modeling, toolpaths] {
            assert!(
                !rect.intersects(column),
                "{name} at {rect:?} is under a column at {column:?}"
            );
        }
    }
    let cube = h.view_cube().rect();
    for column in [modeling, toolpaths] {
        assert!(
            !cube.intersects(column),
            "the view cube at {cube:?} is under a column at {column:?}"
        );
    }
}
