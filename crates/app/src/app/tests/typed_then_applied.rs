//! A number typed into a form's box and Apply clicked straight away, without Enter: Apply
//! uses the number typed, not the one the box held before (#1120, Move doing nothing).

use super::*;

/// Text drawn, all of it selected, and Move open with its numbers in inches.
fn moving_text() -> Harness {
    let mut h = Harness::new();
    crate::marks::switch_on(&h.ctx);
    h.given_document(|d| d.job.units = powerwhittle_core::document::Units::Inch);
    let mut text = h.default_settings("draw_text");
    text["text"] = Value::from("Scarlett");
    h.run("draw_text", &text).unwrap();
    h.close_form();
    h.invoke("select_all_vectors");
    h.frame(vec![]);
    h.invoke("move");
    for _ in 0..3 {
        h.frame(vec![]);
    }
    h
}

/// `typed` into the box of setting `setting`, over what it held; Enter pressed only if `enter`.
fn type_into(h: &mut Harness, setting: &str, typed: &str, enter: bool) {
    let field = crate::marks::get(&h.ctx, &format!("field:{setting}")).expect("the box");
    // the box, left of its arrows on the right
    h.click(
        egui::pos2(field.right() - 40.0, field.center().y),
        Modifiers::NONE,
    );
    h.frame(vec![]);
    h.frame(vec![Event::Key {
        key: Key::A,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::COMMAND,
    }]);
    h.frame(vec![Event::Text(typed.into())]);
    if enter {
        h.frame(vec![key(Key::Enter)]);
    }
    h.frame(vec![]);
}

/// How far right Apply moved the selection, mm.
fn apply_moves(h: &mut Harness) -> f64 {
    let before = h.doc().selection_bounds().unwrap().min.x;
    let apply = h.text_at("Apply").expect("Apply");
    h.click(apply, Modifiers::NONE);
    h.frame(vec![]);
    h.doc().selection_bounds().unwrap().min.x - before
}

#[test]
fn apply_clicked_while_typing_uses_the_number_typed() {
    let mut h = moving_text();
    type_into(&mut h, "x", "2", false);
    let moved = apply_moves(&mut h);
    assert!(
        (moved - 50.8).abs() < 1e-6,
        "2 in is 50.8 mm: moved {moved}"
    );
}

#[test]
fn a_move_typed_after_a_move_of_nothing_still_moves() {
    let mut h = moving_text();
    type_into(&mut h, "x", "0", true);
    assert!(apply_moves(&mut h).abs() < 1e-9, "a move of 0 stays put");
    type_into(&mut h, "x", "3", false);
    let moved = apply_moves(&mut h);
    assert!(
        (moved - 76.2).abs() < 1e-6,
        "3 in is 76.2 mm: moved {moved}"
    );
}
