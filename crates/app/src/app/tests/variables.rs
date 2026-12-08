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
        { "name": "Z", "value": "X + y" },
        { "name": "A", "value": "Z + y" },
    ]});
    h.run("document_variables", &variables).unwrap();
    assert_eq!(h.doc().variables["Z"], 5.0);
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
    // made again with a plain number: nothing remembered
    let mut plain = h.opening_settings("profile_toolpath");
    plain["depth"] = serde_json::json!(4.0);
    h.run("profile_toolpath", &plain).unwrap();
    let last = h.doc().toolpaths.values().last().unwrap();
    assert!(last.params.get(powerwhittle_core::formulas::KEY).is_none());
}
