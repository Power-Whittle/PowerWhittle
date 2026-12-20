use super::*;
use powerwhittle_core::testing::{document_with, run_on, sample_document, square};

powerwhittle_core::contract_tests!(ShapeBuilder);

fn newest(doc: &Document) -> (EntityId, &Component) {
    let (id, c) = doc.components.iter().next_back().expect("a component");
    (*id, c)
}

fn top_at(c: &Component, x: f64, y: f64) -> Option<f64> {
    c.height_at(Point::new(x, y))
}

#[test]
fn create_with_no_changes_makes_two_melted_balls_in_the_middle_of_the_job() {
    let mut doc = sample_document();
    let p = ShapeBuilder::initial_params(&doc);
    run_on::<ShapeBuilder>(&mut doc, &p);
    assert_eq!(doc.components.len(), 1);
    let (_, c) = newest(&doc);
    let middle = doc.job.area().center();
    // each ball's middle is 15 high
    let ball = top_at(c, middle.x - 14.0, middle.y).unwrap();
    assert!((ball - 15.0).abs() < 0.3, "{ball}");
    // between them the blend fills higher than the balls alone would
    let hard = Params {
        shapes: p
            .shapes
            .iter()
            .map(|r| Row {
                blend: 0.0,
                ..r.clone()
            })
            .collect(),
        ..p.clone()
    };
    let mut sharp = sample_document();
    run_on::<ShapeBuilder>(&mut sharp, &hard);
    let (_, s) = newest(&sharp);
    let (soft_mid, sharp_mid) = (
        top_at(c, middle.x, middle.y).unwrap(),
        top_at(s, middle.x, middle.y).unwrap(),
    );
    assert!(soft_mid > sharp_mid + 0.5, "{soft_mid} vs {sharp_mid}");
}

#[test]
fn e_on_it_opens_its_settings_and_a_change_remakes_the_same_component() {
    let mut doc = sample_document();
    let first = ShapeBuilder::initial_params(&doc);
    run_on::<ShapeBuilder>(&mut doc, &first);
    let (id, before) = newest(&doc);
    let before = before.clone();
    doc.selected_components = [id].into();
    let mut again = ShapeBuilder::initial_params(&doc);
    assert_eq!(again.replaces, Some(id));
    assert_eq!(again.shapes.len(), 2);
    again.shapes[1].radius = 20.0;
    run_on::<ShapeBuilder>(&mut doc, &again);
    assert_eq!(doc.components.len(), 1, "remade, not added");
    let (same, after) = newest(&doc);
    assert_eq!(same, id);
    assert!(
        after.extent().max.x > before.extent().max.x,
        "the bigger ball"
    );
    assert!(made_here(after.shape.as_ref().unwrap()));
}

#[test]
fn selected_vectors_become_raised_shapes_kept_for_editing() {
    let mut doc = document_with(vec![square(100.0, 100.0, 20.0)]);
    let p = Params {
        shapes: vec![],
        use_selected_vectors: true,
        ..Params::starting_at(Point::new(110.0, 110.0))
    };
    run_on::<ShapeBuilder>(&mut doc, &p);
    let (id, c) = newest(&doc);
    let h = top_at(c, 110.0, 110.0).unwrap();
    assert!((h - p.vector_height).abs() < 0.1, "{h}");
    assert!(
        top_at(c, 121.0, 110.0).is_none(),
        "nothing outside the square"
    );
    let kept = kept_params(c).unwrap();
    assert!(!kept.use_selected_vectors, "not added twice on an edit");
    assert_eq!(kept.shapes.len(), 1);
    assert_eq!(kept.shapes[0].kind, RowKind::Extrude);
    // editing it again without the vectors selected still has the outline
    doc.selection.clear();
    doc.selected_components = [id].into();
    let again = ShapeBuilder::initial_params(&doc);
    assert!(ShapeBuilder::run(&doc, &again).is_ok());
}

#[test]
fn a_subtracted_ball_dents_a_block() {
    let block = Row {
        kind: RowKind::RoundedBox,
        x: 50.0,
        y: 50.0,
        z: 5.0,
        width: 40.0,
        depth: 40.0,
        height: 10.0,
        round: 1.0,
        ..Row::default()
    };
    let ball = Row {
        operation: Operation::Subtract,
        x: 50.0,
        y: 50.0,
        z: 12.0,
        radius: 5.0,
        blend: 0.0,
        ..Row::default()
    };
    let mut doc = sample_document();
    let p = Params {
        shapes: vec![block, ball],
        ..Params::default()
    };
    run_on::<ShapeBuilder>(&mut doc, &p);
    let (_, c) = newest(&doc);
    let dent = top_at(c, 50.0, 50.0).unwrap();
    assert!((dent - 7.0).abs() < 0.3, "{dent}");
    assert!((top_at(c, 62.0, 50.0).unwrap() - 10.0).abs() < 0.1);
}

#[test]
fn mistakes_say_how_to_put_them_right() {
    let doc = sample_document();
    let error = |p: &Params| {
        ShapeBuilder::run(&doc, p)
            .unwrap_err()
            .to_string()
            .to_lowercase()
    };
    let empty = Params {
        shapes: vec![],
        ..Params::default()
    };
    assert!(error(&empty).contains("add a shape"), "{}", error(&empty));
    let bare = Params {
        shapes: vec![Row {
            kind: RowKind::Extrude,
            ..Row::default()
        }],
        ..Params::default()
    };
    assert!(error(&bare).contains("use selected vectors"));
    let no_vectors = Params {
        use_selected_vectors: true,
        ..Params::default()
    };
    let mut none = doc.clone();
    none.selection.clear();
    assert!(
        ShapeBuilder::run(&none, &no_vectors)
            .unwrap_err()
            .to_string()
            .to_lowercase()
            .contains("select the closed vectors")
    );
    let tiny = Params {
        cell: 0.001,
        ..Params::default()
    };
    assert!(error(&tiny).contains("cell size"));
}

#[test]
fn mirror_left_to_right_copies_across_the_middle() {
    let mut doc = sample_document();
    let middle = doc.job.area().center();
    let p = Params {
        shapes: vec![Row {
            x: middle.x + 30.0,
            y: middle.y,
            radius: 8.0,
            ..Row::default()
        }],
        mirror_left_right: true,
        ..Params::default()
    };
    run_on::<ShapeBuilder>(&mut doc, &p);
    let (_, c) = newest(&doc);
    assert!(top_at(c, middle.x - 30.0, middle.y).unwrap() > 7.0);
}
