//! Reference shapes: Ctrl+click (Cmd+click on a Mac) marks a shape as the reference a tool
//! works against (a boundary, a mirror line, a rail), numbered in the order marked.

use super::*;

const CTRL: Modifiers = Modifiers {
    ctrl: true,
    command: true,
    ..Modifiers::NONE
};

#[test]
fn ctrl_click_marks_a_selected_shape_and_again_takes_the_mark_off() {
    let mut h = Harness::new();
    h.rectangle(10.0, 10.0, 20.0, 20.0);
    h.rectangle(60.0, 10.0, 20.0, 20.0);
    h.invoke("select_all_vectors");
    let ids: Vec<_> = h.doc().selection.iter().copied().collect();
    h.click(h.at(60.0, 20.0), CTRL);
    assert_eq!(h.doc().selection.len(), 2, "still both selected");
    assert_eq!(
        h.doc().selection.marks(),
        [ids[1]],
        "the right one marked 1"
    );
    h.click(h.at(10.0, 20.0), CTRL);
    assert_eq!(
        h.doc().selection.marks(),
        [ids[1], ids[0]],
        "the left one 2"
    );
    h.click(h.at(60.0, 20.0), CTRL);
    assert_eq!(
        h.doc().selection.marks(),
        [ids[0]],
        "unmarked, the other moves up"
    );
    assert_eq!(h.doc().selection.len(), 2);
}

#[test]
fn ctrl_click_on_an_unselected_shape_adds_and_marks_it() {
    let mut h = Harness::new();
    h.rectangle(10.0, 10.0, 20.0, 20.0);
    h.rectangle(60.0, 10.0, 20.0, 20.0);
    h.click(h.at(10.0, 20.0), Modifiers::NONE);
    h.click(h.at(60.0, 20.0), CTRL);
    assert_eq!(h.doc().selection.len(), 2);
    assert_eq!(h.doc().selection.marks().len(), 1);
    h.click(h.at(60.0, 20.0), Modifiers::SHIFT);
    assert_eq!(
        h.doc().selection.marks(),
        &[] as &[EntityId],
        "Shift+click still takes it out of the selection, mark and all"
    );
}
