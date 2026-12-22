//! Subtract Vectors: cuts the other selected closed shapes out of the largest one, like a
//! cookie cutter.

use powerwhittle_core::document::Document;
use powerwhittle_core::polygon;
use powerwhittle_core::selection::End;
use powerwhittle_core::{Change, Command, CommandError, Form, Meta};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub struct SubtractVectors;

/// Which selected shape the others are cut out of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CutFrom {
    /// The largest shape, whatever order they were picked in
    #[default]
    Largest,
    /// The shape marked or picked first, even when another is larger
    FirstPicked,
}

/// Cuts the other selected closed shapes out of the largest one, like a cookie cutter.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct Params {
    /// Which shape the others are cut out of. Not on the form: the form always cuts the
    /// largest; gadgets ask for the first picked when the cutter may be the bigger shape
    #[schemars(skip)]
    pub cut_from: CutFrom,
}

impl Command for SubtractVectors {
    const ID: &'static str = "subtract_vectors";
    type Params = Params;

    fn meta() -> Meta {
        Meta {
            label: "Subtract Vectors",
            group: "Edit Objects",
            icon: "drawing/weld_and_offset/subtract_vectors.png",
            shortcut: "",
            form: Form::Apply,
        }
    }

    fn run(doc: &Document, p: &Params) -> Result<Change, CommandError> {
        let (ids, mut paths) = doc.selected_paths(|p| p.closed);
        if ids.len() < 2 {
            return Err(CommandError::Failed(
                "select at least two closed vectors to subtract".into(),
            ));
        }
        let cut = match p.cut_from {
            // the largest shape is cut by the others, whatever order they were selected in
            CutFrom::Largest => (0..paths.len())
                .max_by(|&a, &b| polygon::area(&paths[a]).total_cmp(&polygon::area(&paths[b])))
                .unwrap_or(0),
            CutFrom::FirstPicked => {
                let closed: Vec<_> = doc
                    .selection
                    .references(doc.selection.len(), End::First)
                    .into_iter()
                    .filter(|id| ids.contains(id))
                    .collect();
                closed
                    .first()
                    .and_then(|first| ids.iter().position(|id| id == first))
                    .unwrap_or(0)
            }
        };
        let subject = paths.swap_remove(cut);
        Ok(Change::swap(
            doc,
            ids,
            polygon::difference(&[subject], &paths),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use powerwhittle_core::geometry::Path;
    use powerwhittle_core::testing::{document_with, square};

    fn subtract(paths: Vec<Path>) -> Document {
        let mut doc = document_with(paths);
        doc.apply(&SubtractVectors::run(&doc, &Params::default()).unwrap())
            .unwrap();
        doc
    }

    #[test]
    fn the_first_picked_shape_can_be_the_one_cut_even_when_smaller() {
        // a small square picked first, overlapped by a big one: the small one keeps what the
        // big one does not cover
        let mut doc = document_with(vec![square(15.0, 15.0, 10.0), square(0.0, 0.0, 20.0)]);
        let p = Params {
            cut_from: CutFrom::FirstPicked,
        };
        doc.apply(&SubtractVectors::run(&doc, &p).unwrap()).unwrap();
        let area: f64 = doc
            .vectors
            .values()
            .map(powerwhittle_core::polygon::area)
            .sum();
        assert!(
            (area - 75.0).abs() < 1e-6,
            "100 - the 25 overlap, got {area}"
        );
    }

    #[test]
    fn the_form_has_no_new_setting_and_still_runs_at_once() {
        let mut r = powerwhittle_core::Registry::default();
        r.add::<SubtractVectors>();
        let schema = r.get(SubtractVectors::ID).unwrap().schema();
        assert!(
            schema["properties"]
                .as_object()
                .is_none_or(serde_json::Map::is_empty),
            "{schema}"
        );
    }

    #[test]
    fn the_largest_shape_is_cut_by_the_others() {
        // small square listed first: the big one is still the one kept
        let doc = subtract(vec![square(15.0, 15.0, 10.0), square(0.0, 0.0, 20.0)]);
        let area: f64 = doc
            .vectors
            .values()
            .map(powerwhittle_core::polygon::area)
            .sum();
        assert!(
            (area - 375.0).abs() < 1e-6,
            "400 - the 25 overlap, got {area}"
        );
    }

    #[test]
    fn a_shape_inside_leaves_a_hole() {
        assert_eq!(
            subtract(vec![square(0.0, 0.0, 20.0), square(5.0, 5.0, 5.0)])
                .vectors
                .len(),
            2
        );
    }

    powerwhittle_core::contract_tests!(SubtractVectors);
}
