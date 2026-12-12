//! Clicking a selected vector again to edit its nodes, the curve handle shown while a
//! polyline's curve is dragged out, and the status bar's tool name once a view tool is put
//! away.

use super::*;

/// An open line from (10, 10) to (60, 10), selected by a click on it.
fn a_selected_line(h: &mut Harness) -> EntityId {
    let mut c = Change::builder(h.doc());
    let line = c.add(Path::polyline(
        &[Point::new(10.0, 10.0), Point::new(60.0, 10.0)],
        false,
    ));
    h.given(&c.finish());
    h.frame(vec![]);
    h.click(h.at(35.0, 10.0), Modifiers::NONE);
    assert_eq!(h.view_tool(), None, "the first click only selects");
    line
}

#[test]
fn clicking_a_selected_line_again_edits_its_nodes() {
    let mut h = Harness::new();
    let line = a_selected_line(&mut h);
    assert!(h.doc().selection.contains(&line));
    h.click(h.at(35.0, 10.0), Modifiers::NONE);
    assert_eq!(h.view_tool(), Some(ViewTool::NodeEdit));
    assert_eq!(h.shown_tool(), "Node Edit");
    assert!(h.doc().selection.contains(&line), "still the one selected");
}

#[test]
fn clicking_a_selected_rectangle_again_edits_its_nodes_too() {
    let mut h = Harness::new();
    h.rectangle(10.0, 10.0, 50.0, 50.0);
    h.click(h.at(300.0, 200.0), Modifiers::NONE);
    h.click(h.at(60.0, 35.0), Modifiers::NONE);
    assert_eq!(h.view_tool(), None, "the first click only selects");
    h.click(h.at(60.0, 35.0), Modifiers::NONE);
    assert_eq!(h.view_tool(), Some(ViewTool::NodeEdit));
}

#[test]
fn clicking_a_selected_group_again_keeps_selecting() {
    let mut h = Harness::new();
    two_grouped(&mut h);
    h.click(h.at(10.0, 30.0), Modifiers::NONE);
    h.click(h.at(10.0, 30.0), Modifiers::NONE);
    assert_eq!(h.view_tool(), None, "a group is moved and sized whole");
}

#[test]
fn shift_clicking_a_selected_line_takes_it_away_without_node_editing() {
    let mut h = Harness::new();
    a_selected_line(&mut h);
    h.click(h.at(35.0, 10.0), Modifiers::SHIFT);
    assert_eq!(h.view_tool(), None);
    assert!(h.doc().selection.is_empty());
}

#[test]
fn a_click_on_empty_canvas_leaves_node_edit() {
    let mut h = Harness::new();
    a_selected_line(&mut h);
    h.click(h.at(35.0, 10.0), Modifiers::NONE);
    assert_eq!(h.view_tool(), Some(ViewTool::NodeEdit));
    h.click(h.at(300.0, 200.0), Modifiers::NONE);
    assert_eq!(h.view_tool(), None);
    assert_eq!(h.shown_tool(), "Select");
}

#[test]
fn escape_out_of_node_edit_shows_select_in_the_status_bar() {
    let mut h = Harness::new();
    a_selected_line(&mut h);
    h.invoke("node_edit");
    assert_eq!(h.shown_tool(), "Node Edit");
    h.frame(vec![key(Key::Escape)]);
    h.frame(vec![]);
    assert_eq!(h.view_tool(), None);
    assert_eq!(h.shown_tool(), "Select", "not left saying Node Edit");
}

#[test]
fn a_view_tool_over_a_drawing_tool_gives_the_name_back_when_put_away() {
    let mut h = Harness::new();
    h.invoke("draw_circle");
    let drawing = h.shown_tool();
    h.invoke("pan");
    assert_eq!(h.shown_tool(), "Pan");
    h.put_down_view_tool();
    assert_eq!(h.shown_tool(), drawing);
}

#[test]
fn dragging_out_a_polyline_curve_shows_its_handle() {
    let mut h = Harness::new();
    h.invoke("draw_polyline");
    h.polyline_click(Point::new(10.0, 10.0));
    let (at, handle) = (Point::new(40.0, 10.0), Point::new(50.0, 20.0));
    let drag = Drag {
        start: at,
        end: handle,
        from_center: false,
        constrain: false,
    };
    let shown = h.polyline_overlay(Some(Gesture::Dragging(drag)));
    let mirrored = at - (handle - at);
    assert!(
        shown.iter().any(|p| {
            let ends = (
                p.start,
                p.segments
                    .last()
                    .map(powerwhittle_core::geometry::Segment::end),
            );
            ends == (mirrored, Some(handle))
        }),
        "a handle line through the point, mirrored each side: {shown:?}"
    );
}

#[test]
fn dragging_out_the_first_point_shows_its_handle() {
    let mut h = Harness::new();
    h.invoke("draw_polyline");
    let (at, handle) = (Point::new(10.0, 10.0), Point::new(20.0, 15.0));
    let drag = Drag {
        start: at,
        end: handle,
        from_center: false,
        constrain: false,
    };
    let shown = h.polyline_overlay(Some(Gesture::Dragging(drag)));
    assert!(
        !shown.is_empty(),
        "something shows from the very first drag"
    );
}

#[test]
fn a_closed_tools_panel_leaves_the_status_bar_saying_select() {
    let mut h = Harness::new();
    h.invoke("setup_material");
    assert_eq!(h.shown_tool(), "Set Up Material");
    h.close_form();
    assert_eq!(h.shown_tool(), "Select", "no panel is open (#1042)");
    h.invoke("draw_circle");
    h.close_form();
    assert_eq!(h.shown_tool(), "Select", "not left naming the drawing tool");
}
