use std::collections::BTreeMap;

use serde_json::json;

use crate::document::{Document, EntityId, MadeBy, Units};
use crate::file::{load_job, load_job_noting, save_job};
use crate::toolpath::{Tool, Toolpath};

fn pocket(params: serde_json::Value) -> Toolpath {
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

/// A millimeter job as saved before formulas took units: I and M converting, a variable
/// named T, and a mixed-looking `3-1/2` that meant three take away a half.
fn old_job() -> Vec<u8> {
    let mut doc = Document::default();
    doc.job.units = Units::Mm;
    doc.job.thickness = 18.0;
    doc.job.width = 600.0;
    doc.variables = BTreeMap::from([
        ("T".to_owned(), 6.0),
        ("depth".to_owned(), 12.0),
        ("inch_ish".to_owned(), 50.8),
        ("gap".to_owned(), 2.5),
    ]);
    doc.variable_sums = BTreeMap::from([
        ("depth".to_owned(), "T*2".to_owned()),
        ("inch_ish".to_owned(), "2*M".to_owned()),
        ("gap".to_owned(), "3-1/2".to_owned()),
    ]);
    let params = json!({
        "cut_depth": 25.4,
        "$formulas": {
            "cut_depth": {"sum": "1*M", "per": 1.0, "units": "Mm"},
            "allowance": {"sum": "t/2", "per": 1.0, "units": "Mm"},
        },
    });
    doc.toolpaths.insert(EntityId(7), pocket(params));
    doc.made_by.insert(
        EntityId(3),
        MadeBy {
            tool: "draw_circle".into(),
            settings: json!({
                "radius": 3.0,
                "$formulas": {"radius": {"sum": "T/2", "per": 1.0, "units": "Mm"}},
            }),
        },
    );
    save_job(&doc)
}

#[test]
fn an_old_jobs_formulas_open_in_units_and_come_to_the_same_numbers() {
    let doc = load_job(&old_job()).unwrap();
    assert_eq!(doc.variable_sums["inch_ish"], "2\"");
    assert_eq!(doc.variable_sums["gap"], "3 - 1/2");
    assert_eq!(
        doc.toolpaths[&EntityId(7)].params["$formulas"]["cut_depth"]["sum"],
        "1\""
    );
    // each still comes to what it did
    let values = doc.variable_values();
    assert!((values["inch_ish"] - 50.8).abs() < 1e-9);
    assert!((values["gap"] - 2.5).abs() < 1e-9);
}

#[test]
fn a_variable_with_a_name_now_kept_is_renamed_everywhere() {
    let (doc, _, renamed) = load_job_noting(&old_job()).unwrap();
    assert_eq!(renamed, [("T".to_owned(), "T_1".to_owned())]);
    assert!(!doc.variables.contains_key("T"));
    assert_eq!(doc.variables["T_1"], 6.0);
    assert_eq!(doc.variable_sums["depth"], "T_1*2");
    assert_eq!(doc.variable_values()["depth"], 12.0);
    // the toolpath's t meant the variable then (any case), so it still does
    assert_eq!(
        doc.toolpaths[&EntityId(7)].params["$formulas"]["allowance"]["sum"],
        "T_1/2"
    );
    assert_eq!(
        doc.made_by[&EntityId(3)].settings["$formulas"]["radius"]["sum"],
        "T_1/2"
    );
}

#[test]
fn a_job_with_nothing_old_in_it_is_left_as_it_is() {
    let doc = Document {
        variables: BTreeMap::from([("depth".to_owned(), 6.0)]),
        variable_sums: BTreeMap::from([("depth".to_owned(), "thickness / 3".to_owned())]),
        ..Default::default()
    };
    let (opened, _, renamed) = load_job_noting(&save_job(&doc)).unwrap();
    assert_eq!(renamed, []);
    assert_eq!(opened.variable_sums, doc.variable_sums);
}

#[test]
fn a_renamed_variable_takes_the_next_free_name() {
    let mut doc = Document {
        variables: BTreeMap::from([
            ("w".to_owned(), 1.0),
            ("w_1".to_owned(), 2.0),
            ("in".to_owned(), 3.0),
        ]),
        ..Default::default()
    };
    let renamed = super::upgrade(&mut doc);
    assert_eq!(
        renamed,
        [
            ("in".to_owned(), "in_1".to_owned()),
            ("w".to_owned(), "w_2".to_owned())
        ]
    );
}
