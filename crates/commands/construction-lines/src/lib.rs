//! Make Construction Line: turns the selected vectors into construction lines, drawn dashed,
//! that place things (Embellish along them, bend a drawing along them, snap to them) but are
//! never cut and never exported. Make Real Line turns them back. X does either: it makes
//! the selection construction lines, or real again when they all are already.
//!
//! Made construction lines go on a layer of their own, Construction, made the first time
//! it is needed; made real again, each goes back to the layer it came from. The Construction
//! layer remembers where each came from (its `made` record), so this needs nothing new in
//! the job.

use powerwhittle_core::document::{Document, EntityId, LayerId};
use powerwhittle_core::{Change, ChangeBuilder, Command, CommandError, Form, Meta, NoParams};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The Construction layer's name.
pub const LAYER: &str = "Construction";

/// Turns the selected vectors into construction lines, or back when they all are.
pub struct MakeConstructionLine;

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct Params {
    /// Put them on the Construction layer (Options: Construction lines go on)
    #[serde(default = "yes")]
    #[schemars(skip)]
    pub own_layer: bool,
}

fn yes() -> bool {
    true
}

impl Default for Params {
    fn default() -> Self {
        Self { own_layer: true }
    }
}

/// Turns the selected construction lines back into real vectors, that toolpaths can cut.
pub struct MakeRealLine;

impl Command for MakeConstructionLine {
    const ID: &'static str = "make_construction_line";
    type Params = Params;

    fn meta() -> Meta {
        Meta {
            label: "Make Construction Line",
            group: "Edit Objects",
            icon: "",
            shortcut: "X",
            form: Form::Apply,
        }
    }

    fn run(doc: &Document, p: &Params) -> Result<Change, CommandError> {
        // all construction lines already: X makes them real again
        set(doc, !all_construction(doc), p.own_layer)
    }
}

impl Command for MakeRealLine {
    const ID: &'static str = "make_real_line";
    type Params = NoParams;

    fn meta() -> Meta {
        Meta {
            label: "Make Real Line",
            group: "Edit Objects",
            icon: "",
            shortcut: "",
            form: Form::Apply,
        }
    }

    fn run(doc: &Document, _: &NoParams) -> Result<Change, CommandError> {
        set(doc, false, true)
    }
}

/// Every selected vector made a construction line (`construction`) or a real one; with
/// `own_layer`, moved onto the Construction layer or back to the layer it came from.
fn set(doc: &Document, construction: bool, own_layer: bool) -> Result<Change, CommandError> {
    let picked: Vec<_> = doc
        .selection
        .iter()
        .copied()
        .filter(|id| doc.vectors.contains_key(id))
        .collect();
    if picked.is_empty() {
        return Err(CommandError::NothingSelected);
    }
    if picked
        .iter()
        .all(|&id| doc.is_construction(id) == construction)
    {
        return Err(CommandError::Failed(
            if construction {
                "the selected vectors are construction lines already. Select a solid line to \
                 make it one"
            } else {
                "the selected vectors are real lines already. Select a dashed construction \
                 line to make it real"
            }
            .into(),
        ));
    }
    let mut c = Change::builder(doc);
    let changing: Vec<EntityId> = picked
        .iter()
        .copied()
        .filter(|&id| doc.is_construction(id) != construction)
        .collect();
    for &id in &changing {
        c.set_construction(id, construction);
    }
    if construction && own_layer {
        to_own_layer(doc, &mut c, &changing);
    } else if !construction {
        back_from_own_layer(doc, &mut c, &changing);
    }
    Ok(c.finish())
}

/// Where each vector on the Construction layer came from, by vector number.
fn came_from(doc: &Document, layer: LayerId) -> serde_json::Map<String, serde_json::Value> {
    doc.layer(layer)
        .and_then(|l| l.made.as_ref())
        .and_then(|m| m.get("came_from"))
        .and_then(|f| f.as_object())
        .cloned()
        .unwrap_or_default()
}

/// The Construction layer, if the job has one.
fn own_layer(layers: &[powerwhittle_core::document::Layer]) -> Option<LayerId> {
    layers.iter().find(|l| l.name == LAYER).map(|l| l.id)
}

/// `ids` moved onto the Construction layer (made if needed), it noting where each was.
fn to_own_layer(doc: &Document, c: &mut ChangeBuilder, ids: &[EntityId]) {
    let current = doc.current_layer;
    let layer = own_layer(c.layers()).unwrap_or_else(|| {
        let made = c.add_layer(LAYER);
        // making a layer leaves the one drawn on as it was
        c.set_current_layer(current);
        made
    });
    let mut from = came_from(doc, layer);
    for &id in ids {
        let was = doc.layer_of(id);
        if was != layer {
            from.insert(id.0.to_string(), serde_json::json!(was));
            c.move_to_layer(id, layer);
        }
    }
    remember(c, layer, from);
}

/// `ids` on the Construction layer moved back to where each came from (its layer still
/// there), else to the layer being drawn on.
fn back_from_own_layer(doc: &Document, c: &mut ChangeBuilder, ids: &[EntityId]) {
    let Some(layer) = own_layer(&doc.layers) else {
        return;
    };
    let mut from = came_from(doc, layer);
    for &id in ids.iter().filter(|&&id| doc.layer_of(id) == layer) {
        let back = from
            .remove(&id.0.to_string())
            .and_then(|v| serde_json::from_value::<LayerId>(v).ok())
            .filter(|l| doc.layer(*l).is_some())
            .unwrap_or(if doc.current_layer == layer {
                doc.layers[0].id
            } else {
                doc.current_layer
            });
        c.move_to_layer(id, back);
    }
    remember(c, layer, from);
}

fn remember(
    c: &mut ChangeBuilder,
    layer: LayerId,
    from: serde_json::Map<String, serde_json::Value>,
) {
    let Some(mut after) = c.layers().iter().find(|l| l.id == layer).cloned() else {
        return;
    };
    let made = (!from.is_empty())
        .then(move || serde_json::json!({ "came_from": serde_json::Value::Object(from) }));
    if after.made != made {
        after.made = made;
        c.replace_layer(after);
    }
}

/// Whether the right-click menu should offer Make Real Line rather than Make Construction
/// Line: every selected vector is a construction line already.
pub fn all_construction(doc: &Document) -> bool {
    !doc.selection.is_empty() && doc.selection.iter().all(|id| doc.is_construction(*id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use powerwhittle_core::document::EntityId;
    use powerwhittle_core::geometry::{Path, Point};
    use powerwhittle_core::testing::{document_with, run_on, sample_document, square};
    use powerwhittle_core::{Change, History};

    fn constructed() -> Document {
        let mut doc = sample_document();
        run_on::<MakeConstructionLine>(&mut doc, &Params::default());
        doc
    }

    powerwhittle_core::contract_tests!(MakeConstructionLine, sample_document);

    mod real {
        use super::*;
        powerwhittle_core::contract_tests!(MakeRealLine, constructed);
    }

    fn line() -> Path {
        Path::polyline(&[Point::new(0.0, 0.0), Point::new(100.0, 0.0)], false)
    }

    #[test]
    fn makes_the_selected_vectors_construction_lines_and_back() {
        let mut doc = document_with(vec![line(), square(0.0, 10.0, 10.0)]);
        let ids: Vec<EntityId> = doc.vectors.keys().copied().collect();
        run_on::<MakeConstructionLine>(&mut doc, &Params::default());
        assert!(ids.iter().all(|&id| doc.is_construction(id)));
        assert!(all_construction(&doc));
        run_on::<MakeRealLine>(&mut doc, &NoParams {});
        assert!(doc.construction.is_empty());
        assert!(!all_construction(&doc));
    }

    #[test]
    fn x_puts_them_on_their_own_layer_and_back_where_they_came_from() {
        let mut doc = document_with(vec![line(), square(0.0, 10.0, 10.0)]);
        let ids: Vec<EntityId> = doc.vectors.keys().copied().collect();
        let first = doc.layer_of(ids[0]);
        run_on::<MakeConstructionLine>(&mut doc, &Params::default());
        let own = own_layer(&doc.layers).expect("a Construction layer");
        assert!(ids.iter().all(|&id| doc.layer_of(id) == own));
        assert_ne!(
            doc.current_layer, own,
            "still drawing on the layer as before"
        );
        // X again, all being construction lines: real again, back on their layer
        run_on::<MakeConstructionLine>(&mut doc, &Params::default());
        assert!(doc.construction.is_empty());
        assert!(ids.iter().all(|&id| doc.layer_of(id) == first));
        // the setting to leave them where they are
        run_on::<MakeConstructionLine>(&mut doc, &Params { own_layer: false });
        assert!(
            ids.iter()
                .all(|&id| doc.is_construction(id) && doc.layer_of(id) == first)
        );
    }

    #[test]
    fn undo_turns_it_back() {
        let mut doc = document_with(vec![line()]);
        let before = doc.clone();
        let mut history = History::default();
        let change = MakeConstructionLine::run(&doc, &Params::default()).unwrap();
        history.apply(&mut doc, change).unwrap();
        assert_eq!(doc.construction.len(), 1);
        assert!(history.undo(&mut doc));
        assert_eq!(doc, before);
    }

    #[test]
    fn says_so_when_there_is_nothing_to_change() {
        let doc = document_with(vec![line()]);
        let err = MakeRealLine::run(&doc, &NoParams {}).unwrap_err();
        assert!(err.to_string().contains("real lines already"), "{err}");
        let empty = Document::default();
        assert_eq!(
            MakeConstructionLine::run(&empty, &Params::default()).unwrap_err(),
            CommandError::NothingSelected
        );
    }

    #[test]
    fn a_deleted_construction_line_leaves_no_mark_for_the_next_vector() {
        let mut doc = document_with(vec![line()]);
        run_on::<MakeConstructionLine>(&mut doc, &Params::default());
        let id = *doc.vectors.keys().next().unwrap();
        let mut c = Change::builder(&doc);
        c.remove(id);
        doc.apply(&c.finish()).unwrap();
        assert!(doc.construction.is_empty());
        // the next vector drawn may take the same number: it is a real one
        let mut c = Change::builder(&doc);
        let fresh = c.add(line());
        doc.apply(&c.finish()).unwrap();
        assert!(!doc.is_construction(fresh));
    }

    #[test]
    fn copies_of_a_construction_line_are_construction_lines() {
        let mut doc = document_with(vec![line()]);
        run_on::<MakeConstructionLine>(&mut doc, &Params::default());
        let id = *doc.vectors.keys().next().unwrap();
        let mut c = Change::builder(&doc);
        let copies = c.copies(
            &doc,
            &[id],
            &[glam::DAffine2::from_translation(glam::DVec2::new(
                0.0, 20.0,
            ))],
        );
        doc.apply(&c.finish()).unwrap();
        assert!(copies.iter().all(|&id| doc.is_construction(id)));
    }

    #[test]
    fn an_edited_construction_line_stays_one() {
        let mut doc = document_with(vec![line()]);
        run_on::<MakeConstructionLine>(&mut doc, &Params::default());
        let id = *doc.vectors.keys().next().unwrap();
        let mut c = Change::builder(&doc);
        c.replace(
            id,
            Path::polyline(&[Point::new(0.0, 0.0), Point::new(50.0, 50.0)], false),
        );
        doc.apply(&c.finish()).unwrap();
        assert!(doc.is_construction(id));
    }

    #[test]
    fn hidden_construction_lines_are_neither_drawn_nor_picked() {
        let mut doc = document_with(vec![line(), square(0.0, 10.0, 10.0)]);
        let ids: Vec<EntityId> = doc.vectors.keys().copied().collect();
        let mut c = Change::builder(&doc);
        c.set_construction(ids[0], true);
        doc.apply(&c.finish()).unwrap();
        assert!(doc.shown(ids[0]) && doc.editable(ids[0]));
        doc.hide_construction = true;
        assert!(!doc.shown(ids[0]) && !doc.editable(ids[0]));
        assert!(doc.shown(ids[1]) && doc.editable(ids[1]), "real ones stay");
    }

    #[test]
    fn construction_lines_are_saved_with_the_job_but_hiding_them_is_not() {
        let mut doc = constructed();
        doc.hide_construction = true;
        let text = serde_json::to_string(&doc).unwrap();
        let back: Document = serde_json::from_str(&text).unwrap();
        assert_eq!(back.construction, doc.construction);
        assert!(!back.hide_construction);
        // a job with none says nothing about them
        let plain = serde_json::to_string(&sample_document()).unwrap();
        assert!(!plain.contains("construction"));
    }

    #[test]
    fn exported_files_leave_construction_lines_out() {
        let mut doc = document_with(vec![line(), square(0.0, 10.0, 10.0)]);
        let ids: Vec<EntityId> = doc.vectors.keys().copied().collect();
        let mut c = Change::builder(&doc);
        c.set_construction(ids[0], true);
        doc.apply(&c.finish()).unwrap();
        let out = doc.without_construction();
        assert_eq!(out.vectors.keys().copied().collect::<Vec<_>>(), [ids[1]]);
        assert!(out.construction.is_empty());
        assert!(!out.selection.contains(&ids[0]));
    }
}
