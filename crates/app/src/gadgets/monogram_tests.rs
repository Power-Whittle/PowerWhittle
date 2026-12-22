//! The Monogram gadget that comes with PowerWhittle, run as the Gadgets menu runs it.

use powerwhittle_core::component::model_at_resolution;
use powerwhittle_core::document::{Document, EntityId};
use powerwhittle_core::geometry::{Path, Point};
use powerwhittle_core::testing::square;
use powerwhittle_core::{Change, Registry};
use serde_json::{Value, json};

fn registry() -> Registry {
    super::with_built_in().0
}

/// A small job with a block letter 20 wide (x 40 to 60, y 20 to 50) written as text, a
/// scroll bar running into each side of it, a leaf well away from it, and a component of the
/// user's own over in the corner.
fn letter_and_scrolls() -> Document {
    let mut doc = Document::default();
    doc.job.width = 120.0;
    doc.job.height = 80.0;
    let rect = |x0: f64, y0: f64, x1: f64, y1: f64| {
        let p = Point::new;
        Path::polyline(&[p(x0, y0), p(x1, y0), p(x1, y1), p(x0, y1)], true)
    };
    let mut c = Change::builder(&doc);
    let letter = c.add(rect(40.0, 20.0, 60.0, 50.0));
    let group = doc.next_group();
    c.set_group(letter, Some(group));
    c.set_text(group, Some(json!({ "text": "I" })));
    let left = c.add(rect(20.0, 30.0, 45.0, 40.0));
    let right = c.add(rect(55.0, 30.0, 80.0, 40.0));
    let leaf = c.add(square(95.0, 30.0, 10.0));
    let mine = c.add(square(2.0, 2.0, 10.0));
    c.select([mine]);
    doc.apply(&c.finish()).unwrap();
    let theirs = registry()
        .get("create_shape")
        .unwrap()
        .run_json(
            &doc,
            &json!({ "name": "Mine", "profile": "flat", "angle": 45, "height": 1,
                                 "base": 0, "combine": "add" }),
        )
        .unwrap();
    doc.apply(&theirs).unwrap();
    let mut c = Change::builder(&doc);
    c.select([letter, left, right, leaf]);
    doc.apply(&c.finish()).unwrap();
    doc
}

fn monogram(doc: &Document, settings: &Value) -> Result<Change, String> {
    let registry = registry();
    let gadget = registry
        .get("gadget_monogram")
        .expect("Monogram comes built in");
    let mut params = gadget.default_params();
    for (k, v) in settings.as_object().unwrap() {
        params[k] = v.clone();
    }
    gadget.run_json(doc, &params).map_err(|e| e.to_string())
}

fn height(doc: &Document, x: f64, y: f64) -> f64 {
    model_at_resolution(doc).at(Point::new(x, y)).unwrap_or(0.0)
}

fn near(got: f64, want: f64) -> bool {
    (got - want).abs() < 0.25
}

#[test]
fn the_letter_and_scrolls_become_one_piece_with_a_gap_between() {
    let before = letter_and_scrolls();
    let change = monogram(&before, &json!({})).unwrap();
    let mut doc = before.clone();
    doc.apply(&change).unwrap();
    assert!(doc.texts.is_empty(), "the text is curves now");
    let names: Vec<&str> = doc.components.values().map(|k| k.name.as_str()).collect();
    assert_eq!(
        names,
        ["Mine", "Baked"],
        "the user's own component is left alone"
    );
    // the letter's ridge stands at the letter height, the scrolls' at the ornament height
    let letter = height(&doc, 50.0, 35.0);
    assert!(near(letter, 4.5), "letter ridge {letter}");
    let scroll = height(&doc, 29.0, 35.0);
    assert!(scroll > 2.0 && scroll <= 3.0 + 0.25, "scroll {scroll}");
    let leaf = height(&doc, 100.0, 35.0);
    assert!(
        leaf > 2.0 && leaf <= 3.0 + 0.25,
        "the leaf far away is raised whole: {leaf}"
    );
    // 1.5 mm round the letter is a flat floor: where the scroll ran into it, nothing stands
    for x in [39.0, 61.0] {
        assert!(height(&doc, x, 35.0) < 1e-6, "the gap at x {x}");
    }
    assert!(
        near(height(&doc, 7.0, 7.0), 1.0),
        "the user's own shape is still there"
    );
    // and the whole run is one Undo step
    doc.apply(&change.inverse()).unwrap();
    assert_eq!(doc.vectors, before.vectors);
    assert_eq!(doc.components.len(), before.components.len());
    assert_eq!(doc.texts, before.texts);
}

#[test]
fn the_letters_and_ornaments_can_be_left_as_two_components() {
    let doc = letter_and_scrolls();
    let mut after = doc.clone();
    after
        .apply(&monogram(&doc, &json!({ "bake": false })).unwrap())
        .unwrap();
    let names: Vec<&str> = after.components.values().map(|k| k.name.as_str()).collect();
    assert_eq!(names, ["Mine", "Monogram letters", "Monogram ornaments"]);
}

#[test]
fn flat_letters_stand_at_one_height() {
    let doc = letter_and_scrolls();
    let mut after = doc.clone();
    after
        .apply(
            &monogram(
                &doc,
                &json!({ "letter_shape": "Flat", "letter_height": 6.0 }),
            )
            .unwrap(),
        )
        .unwrap();
    for x in [41.0, 50.0, 59.0] {
        let h = height(&after, x, 45.0);
        assert!(near(h, 6.0), "flat at x {x}: {h}");
    }
}

#[test]
fn text_alone_is_raised_and_says_no_ornaments_were_selected() {
    let mut doc = letter_and_scrolls();
    let letter = EntityId(1);
    let mut c = Change::builder(&doc);
    c.select([letter]);
    doc.apply(&c.finish()).unwrap();
    let change = monogram(&doc, &json!({})).unwrap();
    assert!(
        change.notes.iter().any(|n| n.contains("No ornaments")),
        "{:?}",
        change.notes
    );
    doc.apply(&change).unwrap();
    assert_eq!(doc.components.len(), 2, "the user's and the letters'");
}

#[test]
fn nothing_but_ornaments_says_to_select_text() {
    let mut doc = letter_and_scrolls();
    let mut c = Change::builder(&doc);
    c.select([EntityId(2), EntityId(3)]);
    doc.apply(&c.finish()).unwrap();
    let why = monogram(&doc, &json!({})).unwrap_err();
    assert!(why.contains("Select some text to monogram"), "{why}");
}
