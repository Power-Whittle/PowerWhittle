//! A vector's height: the Z a drawing file gave it (a DXF line's elevation), kept so a
//! toolpath can set its cut depth from it.

use powerwhittle_core::testing::{document_with, square};
use powerwhittle_core::{Change, History};

#[test]
fn a_vectors_z_is_kept_undone_and_goes_with_it() {
    let mut doc = document_with(vec![square(0.0, 0.0, 10.0)]);
    let ids: Vec<_> = doc.vectors.keys().copied().collect();
    let id = ids[0];
    assert_eq!(doc.vector_z(id), None, "a drawn vector has no Z of its own");

    let mut history = History::default();
    let mut c = Change::builder(&doc);
    c.set_vector_z(id, Some(-3.5));
    assert_eq!(c.vector_z(id), Some(-3.5), "the change sees what it set");
    let change = c.finish();
    history.apply(&mut doc, change).unwrap();
    assert_eq!(doc.vector_z(id), Some(-3.5));

    history.undo(&mut doc);
    assert_eq!(doc.vector_z(id), None, "undo takes it back");
    history.redo(&mut doc);
    assert_eq!(doc.vector_z(id), Some(-3.5));

    let mut c = Change::builder(&doc);
    c.remove(id);
    let change = c.finish();
    history.apply(&mut doc, change).unwrap();
    assert_eq!(
        doc.vector_z(id),
        None,
        "a removed vector takes its Z with it"
    );
    history.undo(&mut doc);
    assert_eq!(doc.vector_z(id), Some(-3.5), "and brings it back on undo");
}

#[test]
fn a_vectors_z_is_saved_with_the_job() {
    let mut doc = document_with(vec![square(0.0, 0.0, 10.0)]);
    let ids: Vec<_> = doc.vectors.keys().copied().collect();
    let mut c = Change::builder(&doc);
    c.set_vector_z(ids[0], Some(-2.0));
    let change = c.finish();
    History::default().apply(&mut doc, change).unwrap();
    let json = serde_json::to_string(&doc).unwrap();
    let back: powerwhittle_core::document::Document = serde_json::from_str(&json).unwrap();
    assert_eq!(back.vector_z(ids[0]), Some(-2.0));
}

/// Test strategy, a toolpath: one plunge `depth` deep at the centre of each selected vector.
struct Plunge;

#[derive(Clone, Default, serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
struct Depth {
    depth: f64,
}

impl powerwhittle_core::Command for Plunge {
    const ID: &'static str = "plunge";
    type Params = Depth;

    fn meta() -> powerwhittle_core::Meta {
        powerwhittle_core::Meta {
            label: "Plunge",
            group: "Toolpath Operations",
            icon: "",
            shortcut: "",
            form: powerwhittle_core::Form::TOOLPATH,
        }
    }

    fn run(
        doc: &powerwhittle_core::document::Document,
        p: &Depth,
    ) -> Result<Change, powerwhittle_core::CommandError> {
        use powerwhittle_core::glam::DVec3;
        use powerwhittle_core::toolpath::{Move, MoveKind, Tool, made_by};
        let (ids, paths) = doc.selected_paths(|_| true);
        let moves = paths.iter().map(|path| {
            let c = path.bounds().center();
            Move {
                kind: MoveKind::Plunge,
                to: DVec3::new(c.x, c.y, -p.depth),
            }
        });
        let mut c = Change::builder(doc);
        c.add_toolpath(made_by::<Self>(
            p,
            "Plunge".into(),
            Tool::default(),
            ids,
            moves.collect(),
        ));
        Ok(c.finish())
    }
}

#[test]
fn a_toolpaths_selector_can_set_its_cut_depth_from_the_vectors_z() {
    use powerwhittle_core::selector::{Selector, kept};
    let mut doc = document_with(vec![square(0.0, 0.0, 10.0), square(50.0, 0.0, 10.0)]);
    let ids: Vec<_> = doc.vectors.keys().copied().collect();
    let mut history = History::default();
    let mut c = Change::builder(&doc);
    c.set_vector_z(ids[0], Some(-4.0));
    let change = c.finish();
    history.apply(&mut doc, change).unwrap();

    let selector = Selector {
        depth_from_z: true,
        z_offset: 0.5,
        ..Selector::default()
    };
    assert_eq!(
        selector.z_range(&doc),
        Some((-4.0, -4.0)),
        "only one has a Z"
    );
    let mut params = serde_json::json!({
        "depth": 1.0,
        "selector": serde_json::to_value(&selector).unwrap(),
    });
    assert!(selector.set_depth(&doc, &mut params));
    assert_eq!(params["depth"], 4.5, "the deepest Z, the offset added");
    assert!(!selector.set_depth(&doc, &mut params), "already so");
    let off = Selector::default();
    assert_eq!(
        off.depth_from_vectors(&doc),
        None,
        "off, the depth typed stands"
    );

    let mut registry = powerwhittle_core::Registry::default();
    registry.add::<Plunge>();
    let change = registry
        .get("plunge")
        .unwrap()
        .run_json(&doc, &params)
        .unwrap();
    history.apply(&mut doc, kept(&params, change)).unwrap();
    let tp = *doc.toolpaths.keys().next().unwrap();

    // the drawing's Z changes (a new import): calculated again, it cuts to the new depth
    let mut c = Change::builder(&doc);
    c.set_vector_z(ids[0], Some(-6.0));
    let change = c.finish();
    history.apply(&mut doc, change).unwrap();
    assert!(doc.toolpaths[&tp].stale, "a vector's Z changed under it");
    let change = registry.recalculate(&doc, tp).unwrap();
    history.apply(&mut doc, change).unwrap();
    let toolpath = &doc.toolpaths[&tp];
    assert_eq!(toolpath.params["depth"], 6.5);
    assert!(toolpath.moves.iter().all(|m| m.to.z == -6.5));
}
