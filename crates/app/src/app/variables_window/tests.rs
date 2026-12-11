use super::*;
use powerwhittle_core::document::Document;

fn row(name: &str, formula: &str, was: Option<&str>) -> Row {
    Row {
        name: name.into(),
        formula: formula.into(),
        was: was.map(Into::into),
    }
}

fn draft(rows: Vec<Row>) -> Draft {
    Draft {
        rows,
        ..Draft::default()
    }
}

#[test]
fn a_rename_reaches_every_formula_using_it_and_nothing_else() {
    let renames = [("depth", "cut")];
    assert_eq!(
        rename_in("depth2 + Depth*2 + {depth} + 1.5", &renames),
        "depth2 + cut*2 + {cut} + 1.5"
    );
    let d = draft(vec![
        row("cut", "thickness - 2", Some("depth")),
        row("pocket", "depth / 2", Some("pocket")),
    ]);
    assert_eq!(d.renamed()[1], ("pocket".into(), "cut / 2".into()));
}

#[test]
fn each_row_says_its_own_value_or_its_own_trouble() {
    let doc = Document::default();
    let t = doc.sum_material().thickness;
    let d = draft(vec![
        row("X", "3", None),
        row("y", "2", None),
        row("Z", "X + y", None),
        row("A", "Z + y", None),
        row("depth", "thickness - 2", None),
        row("2nd", "1", None),
        row("bad", "nope * 2", None),
    ]);
    let worked = d.worked(&doc);
    assert_eq!(worked[2], Ok(5.0));
    assert_eq!(worked[3], Ok(7.0));
    assert_eq!(worked[4], Ok(t - 2.0));
    assert!(worked[5].is_err(), "a bad name");
    assert!(worked[6].as_ref().unwrap_err().contains("nope"));
    assert!(
        d.params(&doc).is_none(),
        "nothing kept while a row is in trouble"
    );
}

#[test]
fn the_rows_make_the_document_variables_settings() {
    let doc = Document::default();
    let d = draft(vec![
        row("cut", "thickness - 2", Some("depth")),
        row("pocket", "depth / 2", Some("pocket")),
    ]);
    let params = d.params(&doc).unwrap();
    assert_eq!(params["variables"][1]["value"], "cut / 2");
    assert_eq!(params["variables"][0]["name"], "cut");
}
