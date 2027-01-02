//! #1170: text moved, turned, mirrored or stretched stays text where it now is. Edit Text
//! makes it again just as it lies, not where it was first drawn.

use super::Harness;
use powerwhittle_core::geometry::Point;

/// Draws "HI" in the test font with `settings` over Draw Text's own: its letters are
/// selected. A shape to fit it in is drawn first for In a Shape.
fn text_with(h: &mut Harness, settings: &serde_json::Value) {
    if settings["mode"] == "in_a_shape" {
        h.rectangle(0.0, 0.0, 60.0, 30.0);
    }
    let mut text = h.default_settings("draw_text");
    text["text"] = "HI".into();
    text["font"] = "Test Boxes".into();
    for (key, value) in settings.as_object().unwrap() {
        text[key] = value.clone();
    }
    h.run("draw_text", &text).unwrap();
    h.close_form();
}

fn hi_text(h: &mut Harness) {
    text_with(h, &serde_json::json!({}));
}

/// The one text's letters, in the order they were laid out, each as points along it.
fn letters(h: &Harness) -> Vec<Vec<Point>> {
    let doc = h.doc();
    assert_eq!(doc.texts.len(), 1, "one text");
    let group = *doc.texts.keys().next().unwrap();
    doc.group_members_of(group)
        .iter()
        .map(|id| doc.vectors[id].flatten(0.05))
        .collect()
}

/// Whether two sets of letters lie on each other, to `within` mm.
fn same(a: &[Vec<Point>], b: &[Vec<Point>], within: f64) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(p, q)| {
            p.len() == q.len() && p.iter().zip(q).all(|(x, y)| x.distance(*y) < within)
        })
}

/// Runs tool `id` with `settings` over the ones it opens with, then closes its form.
fn run_tool(h: &mut Harness, id: &str, settings: &serde_json::Value) {
    let mut p = h.opening_settings(id);
    for (key, value) in settings.as_object().unwrap() {
        p[key] = value.clone();
    }
    h.run(id, &p).unwrap();
    h.close_form();
}

/// Edit Text on the selected text, OK'd as it opens: the text made again from its settings.
fn edit_text_again(h: &mut Harness) {
    h.invoke("edit_text");
    assert_eq!(h.form_id(), Some("draw_text"));
    let again = h.form_settings().clone();
    h.run("draw_text", &again).unwrap();
    h.close_form();
}

/// Selects the one text's letters.
fn select_text(h: &mut Harness) {
    let group = *h.doc().texts.keys().next().unwrap();
    let letters = h.doc().group_members_of(group);
    h.select(letters);
}

fn rotate_90(h: &mut Harness) {
    run_tool(h, "rotate", &serde_json::json!({"angle": 90.0}));
}

#[test]
fn move_rotate_mirror_and_uneven_set_size_keep_text_editable_where_it_is() {
    let tools: [(&str, &str, serde_json::Value); 5] = [
        (
            "move",
            "move",
            serde_json::json!({"relative": true, "x": 15.0, "y": 7.0}),
        ),
        ("rotate", "rotate", serde_json::json!({"angle": 30.0})),
        ("mirror", "mirror", serde_json::json!({})),
        (
            "set size, stretched",
            "set_size",
            serde_json::json!({"keep_proportions": false, "width": 60.0, "height": 12.0}),
        ),
        (
            "set size, evenly",
            "set_size",
            serde_json::json!({"width": 54.0}),
        ),
    ];
    for (name, id, settings) in tools {
        let mut h = Harness::new();
        hi_text(&mut h);
        let drawn = letters(&h);
        run_tool(&mut h, id, &settings);
        let done = letters(&h);
        assert!(!same(&drawn, &done, 1e-3), "{name}: the letters changed");
        edit_text_again(&mut h);
        assert!(
            same(&letters(&h), &done, 1e-6),
            "{name}: made again where it is"
        );
    }
}

#[test]
fn a_corner_handle_dragged_keeps_text_editable_as_it_is_now() {
    let mut h = Harness::new();
    hi_text(&mut h);
    let drawn = letters(&h);
    let bounds = h.doc().selection_bounds().unwrap();
    let origin = h.doc().job.area().min;
    // the corner handle sits a little out from the corner; try near it until one takes
    for out in [0.0, 0.5, 1.0, 2.0] {
        let (x, y) = (bounds.max.x + out - origin.x, bounds.max.y + out - origin.y);
        h.drag(h.at(x, y), h.at(x + 20.0, y + 10.0));
        if !same(&letters(&h), &drawn, 1e-3) {
            break;
        }
    }
    let dragged = letters(&h);
    assert!(!same(&drawn, &dragged, 1e-3), "the drag stretched the text");
    edit_text_again(&mut h);
    assert!(same(&letters(&h), &dragged, 1e-6));
}

#[test]
fn every_kind_of_text_turned_is_made_again_turned() {
    let kinds: [(&str, serde_json::Value); 5] = [
        (
            "in a box",
            serde_json::json!({"mode": "text_in_a_box", "box_size": {"x": 40.0, "y": 15.0}}),
        ),
        ("arched", serde_json::json!({"arc": 90.0})),
        (
            "sized letters",
            serde_json::json!({"styles": [{"start": 0, "end": 1, "size": 18.0}]}),
        ),
        (
            "kerned",
            serde_json::json!({"spacing": {"kerning": [[0, 0, 3.0]], "line_pitch": 1.0}}),
        ),
        (
            "in a shape",
            serde_json::json!({"mode": "in_a_shape", "border": 10.0}),
        ),
    ];
    for (kind, settings) in kinds {
        let mut h = Harness::new();
        text_with(&mut h, &settings);
        rotate_90(&mut h);
        let turned = letters(&h);
        edit_text_again(&mut h);
        assert!(same(&letters(&h), &turned, 1e-6), "{kind}");
    }
}

#[test]
fn text_on_a_curve_turned_is_laid_again_on_its_curve_turned() {
    let mut h = Harness::new();
    hi_text(&mut h);
    let words: Vec<_> = h.doc().selection.iter().copied().collect();
    h.rectangle(0.0, -40.0, 80.0, 20.0);
    let curve: Vec<_> = h.doc().selection.iter().copied().collect();
    h.select(words.iter().chain(&curve).copied());
    run_tool(&mut h, "text_on_a_curve", &serde_json::json!({}));
    select_text(&mut h);
    rotate_90(&mut h);
    let turned = letters(&h);
    run_tool(&mut h, "text_on_a_curve", &serde_json::json!({}));
    assert!(same(&letters(&h), &turned, 1e-6));
}

#[test]
fn turned_text_saved_and_opened_again_is_still_made_again_turned() {
    let mut h = Harness::new();
    hi_text(&mut h);
    rotate_90(&mut h);
    let turned = letters(&h);
    let dir = super::fresh_dir("turned-text");
    let job = dir.join("turned.ccjob");
    h.save_to(&job);
    let mut h = Harness::new();
    assert!(h.open(&job));
    assert!(same(&letters(&h), &turned, 1e-9), "opened as saved");
    select_text(&mut h);
    edit_text_again(&mut h);
    assert!(same(&letters(&h), &turned, 1e-6));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn one_undo_puts_turned_text_back_as_it_was_drawn() {
    let mut h = Harness::new();
    hi_text(&mut h);
    let (drawn, settings) = (letters(&h), h.doc().texts.clone());
    rotate_90(&mut h);
    h.undo();
    assert!(same(&letters(&h), &drawn, 1e-9));
    assert_eq!(h.doc().texts, settings, "its settings as they were");
}

/// Changing only some letters of a text can't be kept in its settings: it becomes curves
/// and says so, and one undo brings the text back.
#[test]
fn moving_some_letters_makes_curves_and_undo_brings_the_text_back() {
    let mut h = Harness::new();
    hi_text(&mut h);
    let (drawn, settings) = (letters(&h), h.doc().texts.clone());
    let first = *h.doc().selection.iter().next().unwrap();
    h.select([first]);
    run_tool(
        &mut h,
        "move",
        &serde_json::json!({"relative": true, "x": 5.0, "y": 0.0}),
    );
    assert!(h.doc().texts.is_empty(), "curves now");
    assert!(
        h.status_message().contains("curves"),
        "{}",
        h.status_message()
    );
    h.undo();
    assert_eq!(h.doc().texts, settings, "text again");
    assert!(same(&letters(&h), &drawn, 1e-9));
    select_text(&mut h);
    assert!(h.available("edit_text"));
}
