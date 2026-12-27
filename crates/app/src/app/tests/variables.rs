//! Document Variables' spreadsheet: typed in, worked out as typed, kept with the job.

use super::*;

#[test]
fn the_variables_spreadsheet_takes_names_and_formulas_typed_in() {
    let mut h = Harness::new();
    h.invoke("document_variables");
    h.frame(vec![]);
    h.frame(vec![]);
    for heading in ["Name", "Formula", "Value (mm)"] {
        assert!(h.text_at(heading).is_some(), "{heading} heads a column");
    }
    let add = |h: &mut Harness, name: &str, formula: &str| {
        let at = h.text_at("+ Add variable").expect("Add variable");
        h.click(at, Modifiers::NONE);
        h.frame(vec![]);
        // the new row's name has the keys; Enter goes on to its formula
        h.frame(vec![Event::Text(name.into())]);
        h.frame(vec![key(Key::Enter)]);
        h.frame(vec![]);
        h.frame(vec![Event::Text(formula.into())]);
        h.frame(vec![key(Key::Enter)]);
        h.frame(vec![]);
    };
    add(&mut h, "depth", "thickness - 2");
    let t = h.doc().job.thickness;
    assert_eq!(
        h.doc().variables["depth"],
        t - 2.0,
        "kept once it works out"
    );
    add(&mut h, "pocket", "depth / 2");
    assert_eq!(h.doc().variables["pocket"], (t - 2.0) / 2.0);
    assert_eq!(h.doc().variable_sums["pocket"], "depth / 2");
    // the value column shows what each comes to
    assert!(h.text_at(&super::super::trimmed((t - 2.0) / 2.0)).is_some());
    // one row in trouble: the others keep theirs, and the job is not changed
    add(&mut h, "half", "dpeth / 2");
    assert!(h.text_at("⚠ see why").is_some());
    assert!(!h.doc().variables.contains_key("half"));
    // undo takes back the last one kept
    h.invoke("undo");
    h.frame(vec![]);
    assert!(!h.doc().variables.contains_key("pocket"));
}

#[test]
fn chained_variables_named_like_the_materials_letters_are_kept() {
    let mut h = Harness::new();
    let variables = serde_json::json!({ "variables": [
        { "name": "depth", "value": "thickness - 2" },
        { "name": "inside", "value": "width - 2 * margin" },
        { "name": "margin", "value": "6" },
        { "name": "X", "value": "3" },
        { "name": "y", "value": "2" },
        { "name": "Q", "value": "X + y" },
        { "name": "A", "value": "Q + y" },
    ]});
    h.run("document_variables", &variables).unwrap();
    assert_eq!(h.doc().variables["Q"], 5.0);
    assert_eq!(h.doc().variables["A"], 7.0);
    assert_eq!(h.doc().variables["inside"], h.doc().job.width - 12.0);
}

#[test]
fn a_toolpath_whose_depth_box_holds_a_sum_follows_its_variable() {
    let mut h = Harness::new();
    let vars =
        |depth: &str| serde_json::json!({ "variables": [{ "name": "depth", "value": depth }] });
    h.run("document_variables", &vars("6")).unwrap();
    h.rectangle(10.0, 10.0, 50.0, 50.0);
    let mut params = h.opening_settings("profile_toolpath");
    params["depth"] = serde_json::json!(3.0);
    powerwhittle_core::formulas::set(
        &mut params,
        "depth",
        Some("depth / 2"),
        1.0,
        powerwhittle_core::document::Units::Mm,
    );
    h.run("profile_toolpath", &params).unwrap();
    let (&id, made) = h.doc().toolpaths.iter().next().unwrap();
    assert_eq!(
        made.params[powerwhittle_core::formulas::KEY]["depth"]["sum"],
        "depth / 2",
        "the toolpath keeps the sum its box was given"
    );
    let moves = made.moves.clone();
    h.run("document_variables", &vars("10")).unwrap();
    let t = &h.doc().toolpaths[&id];
    assert_eq!(t.params["depth"], 5.0);
    assert!(t.stale, "marked to recalculate");
    assert_eq!(t.moves, moves, "its cuts wait for Recalculate");
    // recalculated, it keeps the sum and follows again
    h.recalculate(id);
    let t = &h.doc().toolpaths[&id];
    assert!(!t.stale);
    assert_eq!(
        t.params[powerwhittle_core::formulas::KEY]["depth"]["sum"],
        "depth / 2"
    );
    h.run("document_variables", &vars("12")).unwrap();
    assert_eq!(h.doc().toolpaths[&id].params["depth"], 6.0);
    assert!(h.doc().toolpaths[&id].stale);
    // made again with a plain number: nothing remembered
    let mut plain = h.opening_settings("profile_toolpath");
    plain["depth"] = serde_json::json!(4.0);
    h.run("profile_toolpath", &plain).unwrap();
    let last = h.doc().toolpaths.values().last().unwrap();
    assert!(last.params.get(powerwhittle_core::formulas::KEY).is_none());
}

#[test]
fn renaming_a_variable_in_the_grid_carries_into_the_toolpath_sums_using_it() {
    let mut h = Harness::new();
    h.run(
        "document_variables",
        &serde_json::json!({ "variables": [{ "name": "depth", "value": "6" }] }),
    )
    .unwrap();
    h.rectangle(10.0, 10.0, 50.0, 50.0);
    let mut params = h.opening_settings("profile_toolpath");
    params["depth"] = serde_json::json!(3.0);
    powerwhittle_core::formulas::set(
        &mut params,
        "depth",
        Some("depth / 2"),
        1.0,
        powerwhittle_core::document::Units::Mm,
    );
    h.run("profile_toolpath", &params).unwrap();
    let id = *h.doc().toolpaths.keys().next().unwrap();
    // depth renamed cut in the grid
    let mut draft = super::super::variables_window::Draft::of(h.doc());
    draft.rows[0].name = "cut".into();
    let renamed = draft.params(h.doc()).expect("it works out");
    h.run("document_variables", &renamed).unwrap();
    let t = &h.doc().toolpaths[&id];
    assert_eq!(
        t.params[powerwhittle_core::formulas::KEY]["depth"]["sum"],
        "cut / 2"
    );
    assert!(!t.stale, "the same number: nothing to recalculate");
    // and it still follows
    h.run(
        "document_variables",
        &serde_json::json!({ "variables": [{ "name": "cut", "value": "10" }] }),
    )
    .unwrap();
    assert_eq!(h.doc().toolpaths[&id].params["depth"], 5.0);
}

#[test]
fn a_sum_typed_in_a_real_forms_box_is_kept_on_the_toolpath_and_shown_again() {
    let mut h = Harness::new();
    crate::marks::switch_on(&h.ctx);
    h.run(
        "document_variables",
        &serde_json::json!({ "variables": [{ "name": "depth", "value": "6" }] }),
    )
    .unwrap();
    h.rectangle(10.0, 10.0, 50.0, 50.0);
    h.app.invoke(&h.ctx, "profile_toolpath");
    for _ in 0..3 {
        h.frame(vec![]);
    }
    let field = crate::marks::get(&h.ctx, "field:depth").expect("the depth field");
    // the box, left of its arrows on the right
    let the_box = egui::pos2(field.right() - 40.0, field.center().y);
    h.click(the_box, Modifiers::NONE);
    h.frame(vec![]);
    h.frame(vec![Event::Text("dep".into())]);
    h.frame(vec![]);
    let chip = h
        .text_at("depth · Document variable · 6")
        .expect("depth in the list, with its value");
    h.click(chip, Modifiers::NONE);
    h.frame(vec![]);
    h.frame(vec![Event::Text(" / 2".into())]);
    h.frame(vec![key(Key::Enter)]);
    h.frame(vec![]);
    assert_eq!(h.form_value("depth"), 3.0, "worked out in the form");
    let calculate = h.text_at("Calculate").expect("Calculate");
    h.click(calculate, Modifiers::NONE);
    for _ in 0..4 {
        h.frame(vec![]);
    }
    let (&id, t) = h.doc().toolpaths.iter().next().expect("made");
    assert_eq!(
        t.params[powerwhittle_core::formulas::KEY]["depth"]["sum"],
        "depth / 2"
    );
    // opened again for editing, the box starts from the sum
    h.app.form = None;
    h.select_toolpath(id);
    h.edit_toolpath();
    for _ in 0..3 {
        h.frame(vec![]);
    }
    assert_eq!(
        h.app.form.as_ref().unwrap().params[powerwhittle_core::formulas::KEY]["depth"]["sum"],
        "depth / 2",
        "reopened, the form has the sum"
    );
    assert!(
        h.text_at("ƒ").is_some(),
        "the box is marked as holding a sum"
    );
}

/// Matthew's steps: a variable DIA1, a circle drawn, its radius box given DIA1, the
/// variable changed: the circle follows, where it was moved to, until it is resized by hand.
#[test]
fn a_circle_whose_radius_box_holds_a_variable_is_redrawn_when_it_changes() {
    use powerwhittle_core::formulas::KEY;
    use powerwhittle_core::geometry::{Path, Point};
    let mut h = Harness::new();
    let vars = |dia: &str| serde_json::json!({ "variables": [{ "name": "DIA1", "value": dia }] });
    h.run("document_variables", &vars("12.5")).unwrap();
    h.app.start_command("draw_circle");
    let mut params = h.app.form.as_ref().unwrap().params.clone();
    params["center"] = serde_json::json!({ "x": 100.0, "y": 100.0 });
    params["radius"] = serde_json::json!(7.0);
    h.app.apply_form("draw_circle", &params).unwrap();
    // the box given DIA1 while the circle is still the form's
    params["radius"] = serde_json::json!(12.5);
    powerwhittle_core::formulas::set(
        &mut params,
        "radius",
        Some("DIA1"),
        1.0,
        powerwhittle_core::document::Units::Mm,
    );
    h.app.apply_form("draw_circle", &params).unwrap();
    let (&id, _) = h.doc().vectors.iter().next().unwrap();
    assert_eq!(h.doc().vectors.len(), 1);
    assert_eq!(
        h.doc().made_by(id).unwrap().settings[KEY]["radius"]["sum"],
        "DIA1",
        "the circle remembers the sum its radius box was given"
    );
    h.app.form = None;
    let radius = |h: &Harness| h.doc().vectors[&id].bounds().size().x / 2.0;
    h.run("document_variables", &vars("12.99")).unwrap();
    assert!((radius(&h) - 12.99).abs() < 1e-6, "radius {}", radius(&h));
    // moved, it follows where it is now
    let moved = Path::circle(Point::new(150.0, 80.0), 12.99);
    let mut c = powerwhittle_core::Change::builder(h.doc());
    c.replace(id, moved);
    let c = c.finish();
    h.app.history.apply(&mut h.app.doc, c).unwrap();
    h.run("document_variables", &vars("20")).unwrap();
    let b = h.doc().vectors[&id].bounds();
    assert!((radius(&h) - 20.0).abs() < 1e-6);
    assert!((b.center().x - 150.0).abs() < 1e-6 && (b.center().y - 80.0).abs() < 1e-6);
    // one undo takes the variable and the circle back together
    h.app.history.undo(&mut h.app.doc);
    assert!((radius(&h) - 12.99).abs() < 1e-6);
    // resized by hand, it keeps the size it was given
    let mut c = powerwhittle_core::Change::builder(h.doc());
    c.replace(id, Path::circle(Point::new(150.0, 80.0), 30.0));
    let c = c.finish();
    h.app.history.apply(&mut h.app.doc, c).unwrap();
    h.run("document_variables", &vars("5")).unwrap();
    assert!((radius(&h) - 30.0).abs() < 1e-6);
}

#[test]
fn a_circle_drawn_from_a_variable_opens_again_with_its_sum() {
    use powerwhittle_core::formulas::KEY;
    let mut h = Harness::new();
    h.run(
        "document_variables",
        &serde_json::json!({ "variables": [{ "name": "DIA1", "value": "12.5" }] }),
    )
    .unwrap();
    let mut params = serde_json::json!({ "center": { "x": 50.0, "y": 50.0 }, "radius": 12.5 });
    powerwhittle_core::formulas::set(
        &mut params,
        "radius",
        Some("DIA1"),
        1.0,
        powerwhittle_core::document::Units::Mm,
    );
    h.run("draw_circle", &params).unwrap();
    let (_, tool, opened) = h.app.object_to_edit().unwrap();
    assert_eq!(tool, "draw_circle");
    assert_eq!(opened[KEY]["radius"]["sum"], "DIA1");
    assert_eq!(opened["radius"], 12.5);
    // a toolpath cutting it waits to be recalculated once it is drawn again
    let profile = h.opening_settings("profile_toolpath");
    h.run("profile_toolpath", &profile).unwrap();
    let (&tp, t) = h.doc().toolpaths.iter().next().unwrap();
    assert!(!t.stale);
    h.run(
        "document_variables",
        &serde_json::json!({ "variables": [{ "name": "DIA1", "value": "15" }] }),
    )
    .unwrap();
    assert!(h.doc().toolpaths[&tp].stale);
}

/// Constraints on a circle drawn from a variable, when the variable changes: one held equal
/// to it and centered on it follows; one it is held equal to wins, and says so.
#[test]
fn a_circle_redrawn_from_a_variable_keeps_its_constraints() {
    use powerwhittle_core::constraint::Constraint;
    use powerwhittle_core::geometry::{Path, Point};
    let mut h = Harness::new();
    let vars = |dia: &str| serde_json::json!({ "variables": [{ "name": "DIA1", "value": dia }] });
    h.run("document_variables", &vars("10")).unwrap();
    let mut params = serde_json::json!({ "center": { "x": 50.0, "y": 50.0 }, "radius": 10.0 });
    powerwhittle_core::formulas::set(
        &mut params,
        "radius",
        Some("DIA1"),
        1.0,
        powerwhittle_core::document::Units::Mm,
    );
    h.run("draw_circle", &params).unwrap();
    let a = *h.doc().vectors.keys().next().unwrap();
    let mut c = powerwhittle_core::Change::builder(h.doc());
    let b = c.add(Path::circle(Point::new(120.0, 50.0), 4.0));
    let c = c.finish();
    h.app.history.apply(&mut h.app.doc, c).unwrap();
    let tie = |h: &mut Harness, rule: Constraint| {
        let before = h.doc().constraints.clone();
        let mut after = before.clone();
        after.push(rule);
        let change = powerwhittle_core::Change {
            edits: vec![powerwhittle_core::Edit::SetConstraints { before, after }],
            ..Default::default()
        };
        h.app.history.apply(&mut h.app.doc, change).unwrap();
    };
    tie(&mut h, Constraint::equal_radius(b, 0, a, 0));
    tie(&mut h, Constraint::concentric(b, 0, a, 0));
    let size = |h: &Harness, id| h.doc().vectors[&id].bounds().size().x / 2.0;
    let centre = |h: &Harness, id| h.doc().vectors[&id].bounds().center();
    assert!((size(&h, b) - 10.0).abs() < 1e-6);
    h.run("document_variables", &vars("15")).unwrap();
    assert!((size(&h, a) - 15.0).abs() < 1e-6, "a {}", size(&h, a));
    assert!(
        (size(&h, b) - 15.0).abs() < 1e-6,
        "b follows a: {}",
        size(&h, b)
    );
    assert!(centre(&h, b).distance(centre(&h, a)) < 1e-6);
    assert_eq!(h.doc().constraints.len(), 2, "both rules kept");
}

/// A circle drawn from a variable but held Equal to another: the rule wins, and says so.
#[test]
fn a_rule_holding_a_circle_drawn_from_a_variable_wins_and_says_so() {
    use powerwhittle_core::constraint::Constraint;
    use powerwhittle_core::geometry::{Path, Point};
    let mut h = Harness::new();
    let vars = |dia: &str| serde_json::json!({ "variables": [{ "name": "DIA1", "value": dia }] });
    h.run("document_variables", &vars("10")).unwrap();
    let mut params = serde_json::json!({ "center": { "x": 50.0, "y": 50.0 }, "radius": 10.0 });
    powerwhittle_core::formulas::set(
        &mut params,
        "radius",
        Some("DIA1"),
        1.0,
        powerwhittle_core::document::Units::Mm,
    );
    h.run("draw_circle", &params).unwrap();
    let a = *h.doc().vectors.keys().next().unwrap();
    let mut c = powerwhittle_core::Change::builder(h.doc());
    let b = c.add(Path::circle(Point::new(120.0, 50.0), 10.0));
    let c = c.finish();
    h.app.history.apply(&mut h.app.doc, c).unwrap();
    let before = h.doc().constraints.clone();
    let mut after = before.clone();
    after.push(Constraint::equal_radius(a, 0, b, 0));
    h.app
        .history
        .apply(
            &mut h.app.doc,
            powerwhittle_core::Change {
                edits: vec![powerwhittle_core::Edit::SetConstraints { before, after }],
                ..Default::default()
            },
        )
        .unwrap();
    h.run("document_variables", &vars("15")).unwrap();
    let size = |h: &Harness, id| h.doc().vectors[&id].bounds().size().x / 2.0;
    assert!(
        (size(&h, a) - 10.0).abs() < 1e-6,
        "the rule holds it: {}",
        size(&h, a)
    );
    assert!((size(&h, b) - 10.0).abs() < 1e-6);
    assert_eq!(h.doc().constraints.len(), 1, "the rule is kept");
    assert_eq!(h.doc().made_by(a).unwrap().settings["radius"], 10.0);
    assert!(
        h.app
            .history
            .last_notes()
            .iter()
            .any(|n| n.contains("held to another size")),
        "{:?}",
        h.app.history.last_notes()
    );
    assert_eq!(
        h.doc().variables["DIA1"],
        15.0,
        "the variable itself still changes"
    );
}

/// Matthew's ask: a line is not only two nodes, it has a length. Drawn by clicks, switched to
/// Length and angle, it keeps its place and takes the length typed; a length from a variable
/// follows it.
#[test]
fn a_line_drawn_by_clicks_takes_a_length_and_angle_and_a_variable() {
    use powerwhittle_core::geometry::Point;
    let mut h = Harness::new();
    h.app.start_command("draw_polyline");
    h.app.polyline.click(Point::new(10.0, 10.0));
    h.app.polyline.click(Point::new(40.0, 50.0));
    h.app.finish_polyline(false);
    assert_eq!(h.doc().vectors.len(), 1);
    let form = h.app.form.as_ref().unwrap();
    assert!((form.params["length"].as_f64().unwrap() - 50.0).abs() < 1e-9);
    assert!(
        form.drawn.is_some(),
        "the form goes on changing the line it drew"
    );
    // switched to length and angle, 80 long: the same start and direction
    let form = h.app.form.as_mut().unwrap();
    form.params["way"] = serde_json::json!("length_angle");
    form.params["length"] = serde_json::json!(80.0);
    h.app.apply_live();
    assert_eq!(
        h.doc().vectors.len(),
        1,
        "the line changed, not another drawn"
    );
    let line = h.doc().vectors.values().next().unwrap();
    let end = line.segments[0].end();
    assert!(line.start.distance(Point::new(10.0, 10.0)) < 1e-9);
    assert!(end.distance(Point::new(58.0, 74.0)) < 1e-9, "{end:?}");
    // its length from a variable
    h.run(
        "document_variables",
        &serde_json::json!({ "variables": [{ "name": "L", "value": "30" }] }),
    )
    .unwrap();
    let form = h.app.form.as_mut().unwrap();
    form.params["length"] = serde_json::json!(30.0);
    powerwhittle_core::formulas::set(
        &mut form.params,
        "length",
        Some("L"),
        1.0,
        powerwhittle_core::document::Units::Mm,
    );
    h.app.apply_live();
    h.app.form = None;
    h.run(
        "document_variables",
        &serde_json::json!({ "variables": [{ "name": "L", "value": "45" }] }),
    )
    .unwrap();
    let line = h.doc().vectors.values().next().unwrap();
    let length = line.start.distance(line.segments[0].end());
    assert!((length - 45.0).abs() < 1e-9, "{length}");
}

/// How many times the last frame drew `text`.
fn drawn(h: &Harness, text: &str) -> usize {
    h.texts_at(text).len()
}

#[test]
fn the_material_and_pi_head_the_list_greyed_with_their_letters() {
    let mut h = Harness::new();
    h.frame(vec![]);
    let job = h.doc().job;
    let rows = [
        ("thickness", "also T or Z", job.thickness),
        ("width", "also W or X", job.width),
        ("height", "also H or Y", job.height),
        ("pi", "also P", std::f64::consts::PI),
    ];
    let texts = |h: &Harness| -> Vec<usize> {
        let mut seen = vec![drawn(h, "Material")];
        for (name, letters, value) in rows {
            seen.extend([
                drawn(h, name),
                drawn(h, letters),
                drawn(h, &super::super::trimmed(value)),
            ]);
        }
        seen
    };
    let before = texts(&h);
    h.invoke("document_variables");
    h.frame(vec![]);
    h.frame(vec![]);
    let after = texts(&h);
    for (i, (b, a)) in before.iter().zip(&after).enumerate() {
        assert!(
            a > b,
            "text {i} of the Material rows is shown: {before:?} {after:?}"
        );
    }
    // read only: they are not the job's variables, and have no delete button
    assert!(h.doc().variables.is_empty());
    assert_eq!(drawn(&h, "×"), 0, "nothing to delete");
    let take = super::super::variables_window::Draft::of(h.doc());
    assert!(
        take.rows.is_empty(),
        "the Material rows are not rows to edit"
    );
}

#[test]
fn the_material_rows_follow_job_setup_in_the_jobs_units() {
    let mut h = Harness::new();
    h.invoke("document_variables");
    h.frame(vec![]);
    h.given_document(|doc| doc.job.thickness = 23.5);
    h.frame(vec![]);
    h.frame(vec![]);
    assert!(h.text_at("23.5").is_some(), "the new thickness, at once");
    h.given_document(|doc| {
        doc.job.units = powerwhittle_core::document::Units::Inch;
        doc.job.thickness = 25.4 * 0.75;
    });
    h.frame(vec![]);
    h.frame(vec![]);
    assert!(h.text_at("Value (in)").is_some());
    assert!(h.text_at("0.75").is_some(), "in inches");
}

#[test]
fn a_variable_named_like_a_materials_letter_takes_that_letter() {
    let mut h = Harness::new();
    let variables = serde_json::json!({ "variables": [
        { "name": "x", "value": "3" },
        { "name": "Y", "value": "2" },
    ]});
    h.run("document_variables", &variables).unwrap();
    h.invoke("document_variables");
    h.frame(vec![]);
    h.frame(vec![]);
    assert!(
        h.text_at("also W; X is your variable").is_some(),
        "{:?}",
        h.texts()
    );
    assert!(h.text_at("also H; Y is your variable").is_some());
    assert!(
        h.text_at("also T or Z").is_some(),
        "the others are as they were"
    );
    // the letters kept for the material, π and the units are no one's
    for kept in ["z", "P", "in", "m"] {
        let taken = serde_json::json!({ "variables": [{ "name": kept, "value": "1" }] });
        assert!(h.run("document_variables", &taken).is_err(), "{kept}");
    }
}
