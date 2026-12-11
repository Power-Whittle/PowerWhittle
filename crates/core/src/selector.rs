//! The Vector Selector's filters: which vectors pass (open, closed, circles, circles of a
//! diameter) on which layers. Edit ▸ Vector Selector selects them; a toolpath associated with
//! one (`selector` in its settings) takes its vectors from it each time it is calculated, so
//! a template's toolpaths find new vectors on the same layers.

use crate::document::{Document, EntityId};
use crate::geometry::Path;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ClosedKind {
    /// Any shape whose ends meet
    #[default]
    AllClosedVectors,
    /// Circles only, no other shapes
    OnlyCircles,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Circles {
    /// Every circle, whatever its size
    #[default]
    SelectAllCircles,
    /// Circles within the tolerance of the diameter
    SelectCirclesMatching,
    /// Circles within the tolerance of the toolpath's bit: holes its bit drills. Only a
    /// toolpath's selector offers it (Edit ▸ Vector Selector has no bit), so it is not in the
    /// schema; it follows the bit when the bit changes
    #[schemars(skip)]
    MatchingBit,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Layers {
    /// Every layer that is shown
    #[default]
    AllVisibleLayers,
    /// Only the layer you are working on
    CurrentLayerOnly,
    /// The layers named below, shown or not. Vector Selector itself leaves out the vectors
    /// on hidden or locked layers, so they cannot be deleted by mistake
    SelectedLayers,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[expect(clippy::struct_excessive_bools, reason = "the tick boxes of the form")]
pub struct Selector {
    /// Pick vectors whose ends do not meet
    pub open_vectors: bool,
    /// Pick shapes whose ends meet
    pub closed_vectors: bool,
    /// Every closed shape, or circles only
    pub closed_kind: ClosedKind,
    /// Every circle, or only circles of one size
    pub circles: Circles,
    /// The size of circle to pick, for holes of one size
    #[schemars(title = "Circle diameter", extend("x-unit" = "mm"), range(min = 0))]
    pub diameter: f64,
    /// How far a circle may be from that size and still be picked
    #[schemars(title = "Circle tolerance", extend("x-unit" = "mm"), range(min = 0))]
    pub tolerance: f64,
    /// Which layers to pick vectors from
    #[schemars(title = "Select vectors on")]
    pub layers: Layers,
    /// Selected layers: their names
    #[serde(default)]
    #[schemars(extend("x-show-when" = {"layers": "selected_layers"}))]
    pub layer_names: Vec<String>,
    /// Pick only vectors whose Z (the height a drawing file gave them; none counts as 0) is
    /// from one height to the other, both included. Works with the filters above: a vector
    /// must pass them all
    #[serde(default)]
    #[schemars(title = "Only vectors at a Z")]
    pub by_z: bool,
    /// One end of the Z range, in mm (below the surface is negative)
    #[serde(default)]
    #[schemars(title = "Z from", extend("x-unit" = "mm", "x-show-when" = {"by_z": true}))]
    pub z_from: f64,
    /// The other end of the Z range, in mm; the same as Z from picks one height
    #[serde(default)]
    #[schemars(title = "Z to", extend("x-unit" = "mm", "x-show-when" = {"by_z": true}))]
    pub z_to: f64,
    /// The toolpath's bit's diameter, for [`Circles::MatchingBit`]: read from the toolpath's
    /// settings by [`Selector::of`], never kept
    #[serde(skip)]
    #[schemars(skip)]
    pub bit_diameter: Option<f64>,
    /// The toolpath cuts as deep as the picked vectors' Z (the height a drawing file gave
    /// them), [`Selector::z_offset`] added. Only a toolpath's selector has it: Edit ▸ Vector
    /// Selector cuts nothing
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[schemars(skip)]
    pub depth_from_z: bool,
    /// Added to the depth the vectors' Z give, in mm: more to cut deeper, less to leave some
    #[serde(default, skip_serializing_if = "is_zero")]
    #[schemars(skip)]
    pub z_offset: f64,
}

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde's skip_serializing_if"
)]
fn is_zero(x: &f64) -> bool {
    *x == 0.0
}

/// A toolpath's settings that hold its cut depth, in the order they are looked for.
const DEPTH_KEYS: [&str; 2] = ["depth", "cut_depth"];

impl Default for Selector {
    fn default() -> Self {
        Self {
            open_vectors: true,
            closed_vectors: true,
            closed_kind: ClosedKind::AllClosedVectors,
            circles: Circles::SelectAllCircles,
            diameter: 6.0,
            tolerance: 0.1,
            layers: Layers::AllVisibleLayers,
            layer_names: vec![],
            by_z: false,
            z_from: 0.0,
            z_to: 0.0,
            bit_diameter: None,
            depth_from_z: false,
            z_offset: 0.0,
        }
    }
}

impl Selector {
    /// The selector a toolpath's settings associate with it (`selector` in them), if any.
    pub fn of(params: &serde_json::Value) -> Option<Self> {
        let mut selector: Self = serde_json::from_value(params.get("selector")?.clone()).ok()?;
        selector.bit_diameter = params["tool"]["diameter"].as_f64();
        Some(selector)
    }

    /// The circle size picked: the one typed, or the bit's ([`Circles::MatchingBit`]).
    #[must_use]
    pub fn circle_size(&self) -> Option<f64> {
        match self.circles {
            Circles::SelectAllCircles => None,
            Circles::SelectCirclesMatching => Some(self.diameter),
            Circles::MatchingBit => self.bit_diameter,
        }
    }

    /// The vectors of `doc` that pass, in the order they were drawn.
    pub fn picked(&self, doc: &Document) -> Vec<EntityId> {
        let keep = |path: &Path| {
            if !path.closed {
                return self.open_vectors;
            }
            if !self.closed_vectors {
                return false;
            }
            match (self.closed_kind, diameter(path)) {
                (ClosedKind::AllClosedVectors, _) => true,
                (ClosedKind::OnlyCircles, None) => false,
                (ClosedKind::OnlyCircles, Some(d)) => match self.circles {
                    Circles::SelectAllCircles => true,
                    // no bit to match: nothing, rather than a guess
                    _ => self
                        .circle_size()
                        .is_some_and(|size| (d - size).abs() <= self.tolerance),
                },
            }
        };
        let on_layer = |id: EntityId| match self.layers {
            Layers::AllVisibleLayers => doc.shown(id),
            Layers::CurrentLayerOnly => doc.shown(id) && doc.layer_of(id) == doc.current_layer,
            Layers::SelectedLayers => doc
                .layer(doc.layer_of(id))
                .is_some_and(|l| self.layer_names.contains(&l.name)),
        };
        // both ends included, so a vector exactly at a height passes; either order
        let (low, high) = (self.z_from.min(self.z_to), self.z_from.max(self.z_to));
        let at_z = |id: EntityId| {
            !self.by_z || {
                let z = doc.vector_z(id).unwrap_or(0.0);
                low <= z && z <= high
            }
        };
        doc.vectors
            .iter()
            // construction lines are never cut
            .filter(|(id, path)| {
                !doc.is_construction(**id) && on_layer(**id) && at_z(**id) && keep(path)
            })
            .map(|(&id, _)| id)
            .collect()
    }
}

impl Selector {
    /// The lowest and highest Z of the picked vectors that have one, in mm.
    pub fn z_range(&self, doc: &Document) -> Option<(f64, f64)> {
        self.picked(doc)
            .into_iter()
            .filter_map(|id| doc.vector_z(id))
            .fold(None, |range, z| match range {
                None => Some((z, z)),
                Some((low, high)) => Some((f64::min(low, z), f64::max(high, z))),
            })
    }

    /// How deep the toolpath cuts with [`Selector::depth_from_z`] on: the picked vector
    /// furthest from Z 0 (a drawing may give depths as Z down or up), [`Selector::z_offset`]
    /// added, never above the surface. `None` when it is off or no picked vector has a Z.
    pub fn depth_from_vectors(&self, doc: &Document) -> Option<f64> {
        if !self.depth_from_z {
            return None;
        }
        let (low, high) = self.z_range(doc)?;
        Some((low.abs().max(high.abs()) + self.z_offset).max(0.0))
    }

    /// Puts [`Selector::depth_from_vectors`] into the toolpath's settings `params` as its
    /// cut depth (`depth`, or `cut_depth` where it has that); whether it changed them.
    pub fn set_depth(&self, doc: &Document, params: &mut serde_json::Value) -> bool {
        let Some(depth) = self.depth_from_vectors(doc) else {
            return false;
        };
        let Some(key) = DEPTH_KEYS.iter().find(|k| params[**k].is_number()) else {
            return false;
        };
        if params[*key].as_f64() == Some(depth) {
            return false;
        }
        params[*key] = serde_json::json!(depth);
        true
    }
}

/// `change` with the selector in `params` (if any) kept on each toolpath it makes, so they
/// take their vectors from it again when recalculated.
pub fn kept(params: &serde_json::Value, mut change: crate::Change) -> crate::Change {
    let Some(selector) = params.get("selector") else {
        return change;
    };
    for edit in &mut change.edits {
        if let crate::Edit::AddToolpath { toolpath, .. }
        | crate::Edit::ReplaceToolpath {
            after: toolpath, ..
        } = edit
        {
            toolpath.params["selector"] = selector.clone();
        }
    }
    change
}

/// A closed path's diameter when it is a circle: every point the same distance from the
/// middle of its square box.
fn diameter(path: &Path) -> Option<f64> {
    let b = path.bounds();
    let size = b.size();
    if (size.x - size.y).abs() > 1e-6 * size.x.max(1.0) {
        return None;
    }
    let r = size.x / 2.0;
    path.flatten(r * 1e-4)
        .iter()
        .all(|q| (q.distance(b.center()) - r).abs() <= r * 1e-3)
        .then_some(size.x)
}
