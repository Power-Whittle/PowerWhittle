//! Reference shapes: the shape a tool works against (Trim Objects' boundary, Mirror's line,
//! the rails of a sweep) is the one picked last (first for rails), drawn magenta while the
//! tool's form is open; Choose in the form picks another with a click.

use super::*;

fn click_text(h: &mut Harness, text: &str) {
    let at = h
        .text_at(text)
        .unwrap_or_else(|| panic!("{text} not shown"));
    h.frame(vec![Event::PointerMoved(at)]);
    h.press(at, true, Modifiers::NONE);
    h.press(at, false, Modifiers::NONE);
    h.frame(vec![]);
}

/// Two squares, both selected (the right one picked last), and Trim Objects open.
fn trimming() -> (Harness, Vec<powerwhittle_core::document::EntityId>) {
    let mut h = Harness::new();
    h.rectangle(10.0, 10.0, 20.0, 20.0);
    h.rectangle(60.0, 10.0, 20.0, 20.0);
    h.invoke("select_all_vectors");
    let ids: Vec<_> = h.doc().selection.iter().copied().collect();
    h.invoke("trim_objects");
    h.frame(vec![]);
    (h, ids)
}

#[test]
fn the_boundary_is_the_shape_picked_last_until_another_is_chosen() {
    let (mut h, ids) = trimming();
    assert_eq!(h.form_references(), [ids[1]], "picked last");
    click_text(&mut h, &powerwhittle_i18n::tr!("form-choose-reference"));
    h.click(h.at(10.0, 20.0), Modifiers::NONE);
    assert_eq!(h.form_references(), [ids[0]], "the one clicked");
    assert_eq!(
        h.doc().selection.len(),
        2,
        "the old boundary stays selected, to be trimmed"
    );
}

#[test]
fn choosing_an_unselected_shape_selects_it_too() {
    let (mut h, ids) = trimming();
    h.click(h.at(10.0, 20.0), Modifiers::NONE);
    assert_eq!(h.doc().selection.len(), 1);
    click_text(&mut h, &powerwhittle_i18n::tr!("form-choose-reference"));
    h.click(h.at(60.0, 20.0), Modifiers::NONE);
    assert_eq!(h.doc().selection.len(), 2);
    assert_eq!(h.form_references(), [ids[1]]);
}

#[test]
fn closing_the_form_goes_back_to_picked_last() {
    let (mut h, ids) = trimming();
    click_text(&mut h, &powerwhittle_i18n::tr!("form-choose-reference"));
    h.click(h.at(10.0, 20.0), Modifiers::NONE);
    h.close_form();
    h.frame(vec![]);
    assert_eq!(h.doc().selection.marks(), &[] as &[EntityId]);
    h.invoke("trim_objects");
    h.frame(vec![]);
    assert_eq!(h.form_references(), [ids[1]]);
}

#[test]
fn ctrl_click_does_not_mark_anything() {
    let (mut h, _) = trimming();
    let ctrl = Modifiers {
        ctrl: true,
        command: true,
        ..Modifiers::NONE
    };
    h.click(h.at(10.0, 20.0), ctrl);
    assert_eq!(h.doc().selection.marks(), &[] as &[EntityId]);
}
