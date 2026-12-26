use super::*;
use crate::clo::plan::{Blank, Sheet as PlanSheet, Size};
use powerwhittle_core::cut_list::{CutPiece, CutStock};

fn list() -> CutList {
    CutList {
        pieces: vec![
            CutPiece {
                id: "side".into(),
                name: "Side".into(),
                qty: 2,
                length: 600.0,
                width: 300.0,
                ..CutPiece::default()
            },
            CutPiece {
                id: "foot".into(),
                name: "Foot".into(),
                qty: 1,
                length: 200.0,
                width: 100.0,
                ..CutPiece::default()
            },
        ],
        stock: vec![CutStock {
            id: "s1".into(),
            material: "Birch ply".into(),
            thickness: 18.0,
            length: 2440.0,
            width: 1220.0,
            ..CutStock::default()
        }],
        ..CutList::default()
    }
}

fn placed(piece: &str, copy: u32, at: Rect, turned: bool) -> Placement {
    Placement {
        piece: piece.into(),
        copy,
        at,
        turned,
        ..Placement::default()
    }
}

fn rect(x: f64, y: f64, length: f64, width: f64) -> Rect {
    Rect {
        x,
        y,
        length,
        width,
    }
}

/// One 2440 × 1220 sheet: two sides on the saw, one blank with the foot on the CNC.
fn plan() -> Plan {
    Plan {
        sheets: vec![PlanSheet {
            stock: "s1".into(),
            number: 1,
            size: Size {
                length: 2440.0,
                width: 1220.0,
            },
            pieces: vec![
                placed("side", 1, rect(0.0, 0.0, 600.0, 300.0), false),
                placed("side", 2, rect(0.0, 303.0, 600.0, 300.0), false),
            ],
            blanks: vec![Blank {
                label: "A".into(),
                at: rect(700.0, 0.0, 800.0, 400.0),
                parts: vec![placed("foot", 1, rect(20.0, 20.0, 100.0, 200.0), true)],
            }],
            ..PlanSheet::default()
        }],
        ..Plan::default()
    }
}

fn sent(doc: &mut Document, list: &CutList, plan: &Plan) {
    let change = send(doc, list, plan).expect("sends");
    doc.apply(&change).expect("applies");
}

fn sheet<'a>(doc: &'a Document, name: &str) -> &'a Sheet {
    doc.sheets
        .iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("no sheet {name}: {:?}", names_of(doc)))
}

fn names_of(doc: &Document) -> Vec<&str> {
    doc.sheets.iter().map(|s| s.name.as_str()).collect()
}

fn on(doc: &Document, sheet: &Sheet, kind: Kind) -> Vec<StoredVector> {
    let layer = doc.layers.iter().find(|l| kind.is(l)).expect("layer").id;
    sheet
        .objects
        .vectors
        .values()
        .filter(|v| v.layer == Some(layer))
        .cloned()
        .collect()
}

#[test]
fn each_stock_sheet_and_blank_becomes_a_sheet_of_named_parts() {
    let mut doc = Document::default();
    let list = list();
    sent(&mut doc, &list, &plan());
    assert_eq!(doc.sheets.len(), 3, "{:?}", names_of(&doc));
    assert_eq!(doc.active_sheet, 0);
    let stock = sheet(&doc, "Sheet 1: Birch ply 2440 × 1220");
    assert_eq!((stock.job.width, stock.job.height), (2440.0, 1220.0));
    assert_eq!(stock.material, "Birch ply");
    assert_eq!(stock.job.thickness, 18.0);
    // two saw pieces and the blank's outline, for reference on the locked Saw layer
    let saw = on(&doc, stock, Kind::Saw);
    assert_eq!(saw.len(), 3);
    let parts: Vec<_> = saw
        .iter()
        .map(|v| doc.part_names[&v.group.unwrap()].as_str())
        .collect();
    assert!(parts.contains(&"Side 1") && parts.contains(&"Side 2") && parts.contains(&"Blank A"));
    assert!(doc.layers.iter().find(|l| Kind::Saw.is(l)).unwrap().locked);
    assert!(!doc.layers.iter().find(|l| Kind::Cnc.is(l)).unwrap().locked);
    let blank = sheet(&doc, "Blank A");
    assert_eq!((blank.job.width, blank.job.height), (800.0, 400.0));
    let cnc = on(&doc, blank, Kind::Cnc);
    assert_eq!(cnc.len(), 1);
    assert_eq!(doc.part_names[&cnc[0].group.unwrap()], "Foot");
    assert_eq!(
        doc.cut_list.sent,
        ["Sheet 1: Birch ply 2440 × 1220", "Blank A"]
    );
}

#[test]
fn a_piece_from_a_shape_is_that_shape_turned_into_its_place() {
    let mut doc = Document::default();
    let mut c = Change::builder(&doc);
    // a 200 × 100 shape, length along X, centered on (500, 500)
    let shape = c.add(
        Path::circle(Point::new(500.0, 500.0), 50.0)
            .transformed(&DAffine2::from_scale(DVec2::new(2.0, 1.0))),
    );
    doc.apply(&c.finish()).unwrap();
    let mut list = list();
    list.pieces[1].shape = Some(shape.0);
    sent(&mut doc, &list, &plan());
    let blank = sheet(&doc, "Blank A");
    let cnc = on(&doc, blank, Kind::Cnc);
    let size = cnc[0].path.bounds().size();
    // the plan turned it: its length now runs along Y, centered in its place
    assert!(
        (size.x - 100.0).abs() < 1.0 && (size.y - 200.0).abs() < 1.0,
        "{size:?}"
    );
    let centre = cnc[0].path.bounds().center();
    let origin = blank.job.area().min;
    assert!((centre.x - origin.x - 70.0).abs() < 1e-6, "{centre:?}");
    assert!((centre.y - origin.y - 120.0).abs() < 1e-6, "{centre:?}");
}

#[test]
fn sending_again_updates_the_sheets_in_place_and_keeps_the_rest() {
    let mut doc = Document::default();
    let list = list();
    sent(&mut doc, &list, &plan());
    // something of the person's own on the blank's sheet stays
    let at = doc.sheets.iter().position(|s| s.name == "Blank A").unwrap();
    doc.sheets[at].objects.vectors.insert(
        EntityId(9999),
        StoredVector {
            path: Path::circle(Point::new(10.0, 10.0), 5.0),
            layer: Some(LayerId(1)),
            group: None,
        },
    );
    let kept = doc.cut_list.clone();
    let mut smaller = plan();
    smaller.sheets[0].pieces.pop();
    sent(&mut doc, &kept, &smaller);
    assert_eq!(doc.sheets.len(), 3, "{:?}", names_of(&doc));
    let stock = sheet(&doc, "Sheet 1: Birch ply 2440 × 1220");
    assert_eq!(on(&doc, stock, Kind::Saw).len(), 2);
    let blank = sheet(&doc, "Blank A");
    assert!(blank.objects.vectors.contains_key(&EntityId(9999)));
    assert_eq!(on(&doc, blank, Kind::Cnc).len(), 1);
    assert_eq!(doc.layers.iter().filter(|l| Kind::Saw.is(l)).count(), 1);
    // the names of the parts taken away went with them
    assert_eq!(
        doc.part_names
            .values()
            .filter(|n| n.starts_with("Side"))
            .count(),
        1
    );
}

#[test]
fn a_sheet_no_longer_planned_goes_when_nothing_else_is_on_it() {
    let mut doc = Document::default();
    sent(&mut doc, &list(), &plan());
    let kept = doc.cut_list.clone();
    let mut no_blank = plan();
    no_blank.sheets[0].blanks.clear();
    sent(&mut doc, &kept, &no_blank);
    assert_eq!(names_of(&doc).len(), 2, "{:?}", names_of(&doc));
    assert_eq!(doc.cut_list.sent, ["Sheet 1: Birch ply 2440 × 1220"]);
}

#[test]
fn the_open_sheet_is_never_rewritten() {
    let mut doc = Document::default();
    sent(&mut doc, &list(), &plan());
    let at = doc.sheets.iter().position(|s| s.name == "Blank A").unwrap();
    let mut c = Change::builder(&doc);
    c.activate_sheet(at);
    doc.apply(&c.finish()).unwrap();
    let kept = doc.cut_list.clone();
    assert!(send(&doc, &kept, &plan()).is_err());
}

#[test]
fn a_slab_s_edge_goes_on_the_saw_layer() {
    let mut doc = Document::default();
    let mut list = list();
    list.stock[0].outline = vec![[0.0, 100.0], [2440.0, 0.0], [2440.0, 1220.0], [0.0, 1120.0]];
    sent(&mut doc, &list, &plan());
    let stock = sheet(&doc, "Sheet 1: Birch ply 2440 × 1220");
    let saw = on(&doc, stock, Kind::Saw);
    assert_eq!(saw.len(), 4);
    assert!(
        saw.iter()
            .any(|v| doc.part_names[&v.group.unwrap()] == "Slab edge")
    );
}
