use std::collections::BTreeMap;

use serde_json::json;

use super::*;
use crate::History;
use crate::toolpath::{Tool, Toolpath};

fn pocket(params: Value) -> Toolpath {
    Toolpath {
        name: "Pocket".into(),
        strategy: "pocket".into(),
        params,
        tool: Tool::default(),
        vectors: vec![],
        moves: vec![],
        visible: true,
        power: vec![],
        stale: false,
        group: None,
        drill_bank: None,
        fallbacks: vec![],
        feeds: vec![],
        across: vec![],
        knife: vec![],
    }
}

fn with_depth(doc: &mut Document, history: &mut History, depth: &str) {
    let mut b = Change::builder(doc);
    b.set_variables(BTreeMap::from([("depth".into(), 0.0)]));
    let mut change = b.finish();
    // a sum, as Document Variables makes it
    let sums = BTreeMap::from([("depth".to_owned(), depth.to_owned())]);
    change.edits.push(Edit::SetVariableSums {
        before: doc.variable_sums.clone(),
        after: sums,
    });
    history.apply(doc, change).unwrap();
}

#[test]
fn a_sum_is_remembered_and_forgotten() {
    let mut p = json!({"cut_depth": 3.0});
    set(&mut p, "cut_depth", Some("depth / 2"), 1.0, Units::Mm);
    assert_eq!(p[KEY]["cut_depth"]["sum"], "depth / 2");
    set(&mut p, "cut_depth", None, 1.0, Units::Mm);
    assert!(p.get(KEY).is_none(), "{p}");
}

#[test]
fn a_toolpath_follows_its_variable_and_is_marked_to_recalculate() {
    let mut doc = Document::default();
    doc.job.thickness = 18.0;
    let mut history = History::default();
    with_depth(&mut doc, &mut history, "thickness - 2");
    let mut params = json!({"cut_depth": 8.0, "passes": 2});
    set(&mut params, "cut_depth", Some("depth / 2"), 1.0, Units::Mm);
    set(&mut params, "passes", Some("depth / 4"), 1.0, Units::Mm);
    let mut b = Change::builder(&doc);
    let id = b.add_toolpath(pocket(params));
    let change = b.finish();
    history.apply(&mut doc, change).unwrap();
    let moves_before = doc.toolpaths[&id].moves.clone();

    // the material gets thicker: depth is 22, the pocket's depth 11, its passes 6 (whole)
    let mut job = doc.job;
    job.thickness = 24.0;
    let mut b = Change::builder(&doc);
    b.set_job(job);
    let change = b.finish();
    history.apply(&mut doc, change).unwrap();
    let t = &doc.toolpaths[&id];
    assert_eq!(t.params["cut_depth"], 11.0);
    assert_eq!(t.params["passes"], 6);
    assert!(t.stale, "it says it must be recalculated");
    assert_eq!(
        t.moves, moves_before,
        "its cuts are not changed by themselves"
    );

    // undo puts the number back too
    history.undo(&mut doc);
    assert_eq!(doc.toolpaths[&id].params["cut_depth"], 8.0);
}

#[test]
fn a_sum_that_stops_working_out_keeps_its_last_number() {
    let mut doc = Document::default();
    let mut history = History::default();
    with_depth(&mut doc, &mut history, "6");
    let mut params = json!({"cut_depth": 3.0});
    set(&mut params, "cut_depth", Some("depth / 2"), 1.0, Units::Mm);
    let mut b = Change::builder(&doc);
    let id = b.add_toolpath(pocket(params));
    let change = b.finish();
    history.apply(&mut doc, change).unwrap();
    // depth goes away
    let mut b = Change::builder(&doc);
    b.set_variables(BTreeMap::new());
    let mut change = b.finish();
    change.edits.push(Edit::SetVariableSums {
        before: doc.variable_sums.clone(),
        after: BTreeMap::new(),
    });
    history.apply(&mut doc, change).unwrap();
    assert_eq!(doc.toolpaths[&id].params["cut_depth"], 3.0);
    assert!(!doc.toolpaths[&id].stale);
}

#[test]
fn a_sum_typed_in_inches_is_left_alone_in_a_millimetre_job() {
    let mut doc = Document::default();
    let mut history = History::default();
    with_depth(&mut doc, &mut history, "6");
    let mut params = json!({"cut_depth": 3.0});
    set(
        &mut params,
        "cut_depth",
        Some("depth / 2"),
        25.4,
        Units::Inch,
    );
    let toolpath = pocket(params.clone());
    doc.toolpaths
        .insert(crate::document::EntityId(99), toolpath);
    with_depth(&mut doc, &mut history, "8");
    assert_eq!(worked_again(&params, &doc), None);
}

#[test]
fn a_command_keeps_the_sums_its_boxes_were_given() {
    let doc = Document::default();
    let mut b = Change::builder(&doc);
    b.add_toolpath(pocket(json!({"cut_depth": 3.0})));
    let mut given = json!({"cut_depth": 3.0});
    set(&mut given, "cut_depth", Some("depth / 2"), 1.0, Units::Mm);
    let change = onto_toolpaths("pocket", &given, b.finish());
    let Edit::AddToolpath { toolpath, .. } = &change.edits[0] else {
        panic!("{:?}", change.edits[0]);
    };
    assert_eq!(toolpath.params[KEY]["cut_depth"]["sum"], "depth / 2");
}

#[test]
fn another_commands_change_to_a_toolpath_leaves_its_sums_alone() {
    let mut doc = Document::default();
    let mut params = json!({"cut_depth": 3.0});
    set(&mut params, "cut_depth", Some("depth / 2"), 1.0, Units::Mm);
    let id = crate::document::EntityId(7);
    doc.toolpaths.insert(id, pocket(params));
    let mut hidden = doc.toolpaths[&id].clone();
    hidden.visible = false;
    hidden.params.as_object_mut().unwrap().remove(KEY);
    let change = Change {
        edits: vec![Edit::ReplaceToolpath {
            id,
            before: Box::new(doc.toolpaths[&id].clone()),
            after: Box::new(hidden),
        }],
        ..Change::default()
    };
    // a show/hide's own settings hold no sums: the pocket is not its toolpath
    let change = onto_toolpaths("show_toolpath_group", &json!({}), change);
    let Edit::ReplaceToolpath { after, .. } = &change.edits[0] else {
        panic!();
    };
    assert!(after.params.get(KEY).is_none(), "nothing stamped on it");
    let mut given = json!({});
    set(&mut given, "cut_depth", Some("9"), 1.0, Units::Mm);
    let change = onto_toolpaths("show_toolpath_group", &given, change);
    let Edit::ReplaceToolpath { after, .. } = &change.edits[0] else {
        panic!();
    };
    assert!(after.params.get(KEY).is_none(), "nor another's sums");
}
