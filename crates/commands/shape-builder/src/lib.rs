//! Shape Builder: a 3D component built from simple shapes (balls, boxes, rods, rings, cones
//! and raised vectors) that melt into each other where they meet, with a Blend that rounds
//! each seam. Edit it again with E: change a shape and the component is made again.

mod rows;

pub use rows::{Operation, Row, RowKind};

use powerwhittle_core::component::{Combine, Component};
use powerwhittle_core::document::{Document, EntityId};
use powerwhittle_core::geometry::{Path, Point, Rect};
use powerwhittle_core::{Change, Command, CommandError, Form, Meta, ensure_named};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub struct ShapeBuilder;

/// The most cells one shape may take: past this a small cell size over a big shape would
/// take minutes, so the user is asked for a bigger one.
const MOST_CELLS: usize = 4_000_000;

/// Builds a 3D component from simple shapes joined one after another. Each shape is added
/// to, cut from or overlapped with everything above it in the list, and its Blend rounds the
/// seam where it meets them like a fillet, so the shapes flow into one smooth part. The
/// heights are the shape as seen from above, so it carves like any other component.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct Params {
    /// What the new component is called in the Components list
    pub name: String,
    /// The shapes, joined in order from the top: each one onto everything above it. The first
    /// shape's Operation is not used
    pub shapes: Vec<Row>,
    /// Add a raised shape for each selected closed vector, as tall as Vector height with its
    /// top edge rounded by Vector edge round. The new rows stay in the list when you edit
    /// the shape again
    #[serde(default)]
    pub use_selected_vectors: bool,
    /// How tall the raised vectors stand
    #[serde(default = "vector_height")]
    #[schemars(
        extend("x-unit" = "mm", "x-show-when" = {"use_selected_vectors": "true"}),
        range(min = 0)
    )]
    pub vector_height: f64,
    /// How much the raised vectors' top edges are rounded over
    #[serde(default = "vector_round")]
    #[schemars(
        title = "Vector edge round",
        extend("x-unit" = "mm", "x-show-when" = {"use_selected_vectors": "true"}),
        range(min = 0)
    )]
    pub vector_round: f64,
    /// Copies the shapes across the job's middle, left to right
    #[serde(default)]
    pub mirror_left_right: bool,
    /// Copies the shapes across the job's middle, top to bottom
    #[serde(default)]
    pub mirror_top_bottom: bool,
    /// The size of each square the heights are worked out on (0: the job's modeling
    /// resolution). Smaller is smoother but slower
    #[serde(default)]
    #[schemars(title = "Cell size", extend("x-unit" = "mm"), range(min = 0))]
    pub cell: f64,
    pub combine: Combine,
    /// The component being edited (E on it): made again from these settings
    #[schemars(skip)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replaces: Option<EntityId>,
}

fn vector_height() -> f64 {
    10.0
}

fn vector_round() -> f64 {
    2.0
}

impl Params {
    /// Two balls side by side, melted together, in the middle of `job` on a board `thickness`
    /// thick: what pressing Create with no changes makes, so the first try shows what the
    /// tool does. They are sized to the job (a tenth of its shorter side) and sunk into the
    /// board till their tops stand half their radius high, or half the board's thickness if
    /// that is less, so on any job they show as two wide low domes whose seam Blend has
    /// filled, with board left around them.
    pub fn starting_on(job: Rect, thickness: f64) -> Self {
        let middle = job.center();
        let radius = job.size().min_element() / 10.0;
        let top = (0.5 * radius).min(0.5 * thickness);
        let ball = |side: f64, blend: f64| Row {
            x: middle.x + side * 0.6 * radius,
            y: middle.y,
            z: top - radius,
            radius,
            blend,
            ..Row::default()
        };
        Self {
            name: "Blended Shape".into(),
            shapes: vec![ball(-1.0, 0.0), ball(1.0, 0.5 * radius)],
            use_selected_vectors: false,
            vector_height: vector_height(),
            vector_round: vector_round(),
            mirror_left_right: false,
            mirror_top_bottom: false,
            cell: 0.0,
            combine: Combine::Add,
            replaces: None,
        }
    }
}

impl Default for Params {
    fn default() -> Self {
        Self::starting_on(
            Rect::new(Point::new(0.0, 0.0), Point::new(100.0, 100.0)),
            20.0,
        )
    }
}

/// Whether a component's kept settings are Shape Builder's.
pub fn made_here(kept: &serde_json::Value) -> bool {
    kept.get("command").and_then(serde_json::Value::as_str) == Some(ShapeBuilder::ID)
}

/// The settings a component Shape Builder made keeps, to edit it again.
pub fn kept_params(component: &Component) -> Option<Params> {
    let kept = component.shape.as_ref().filter(|k| made_here(k))?;
    Params::deserialize(&kept["params"]).ok()
}

/// A raised-vector row for each closed path in `paths`, its outline about its middle.
fn vector_rows(paths: &[Path], p: &Params, cell: f64) -> Vec<Row> {
    paths
        .iter()
        .filter(|q| q.closed)
        .map(|q| {
            let middle = q.bounds().center();
            Row {
                kind: RowKind::Extrude,
                x: middle.x,
                y: middle.y,
                z: 0.0,
                height: p.vector_height,
                round: p.vector_round,
                outline: q.flatten(cell / 4.0).iter().map(|&v| v - middle).collect(),
                ..Row::default()
            }
        })
        .collect()
}

impl Command for ShapeBuilder {
    const ID: &'static str = "shape_builder";
    type Params = Params;

    fn meta() -> Meta {
        Meta {
            label: "Shape Builder",
            group: "Modeling",
            icon: "",
            shortcut: "",
            form: Form::Create,
        }
    }

    /// On a selected component Shape Builder made, its own settings, so the form edits it;
    /// otherwise two blended balls in the middle of the job.
    fn initial_params(doc: &Document) -> Params {
        doc.selected_components
            .iter()
            .rev()
            .find_map(|&id| {
                Some(Params {
                    replaces: Some(id),
                    ..kept_params(doc.components.get(&id)?)?
                })
            })
            .unwrap_or_else(|| Params::starting_on(doc.job.area(), doc.job.thickness))
    }

    fn run(doc: &Document, p: &Params) -> Result<Change, CommandError> {
        let name = ensure_named(&p.name)?;
        if p.cell < 0.0 {
            return Err(CommandError::InvalidParams(
                "set the cell size to 0 (the job's) or more".into(),
            ));
        }
        let cell = if p.cell > 0.0 {
            p.cell
        } else {
            doc.job.model_cell()
        };
        let mut shapes = p.shapes.clone();
        if p.use_selected_vectors {
            let (_, closed) = doc.selected_paths(|q| q.closed);
            if closed.is_empty() {
                return Err(CommandError::Failed(
                    "select the closed vectors to raise, or untick Use selected vectors".into(),
                ));
            }
            shapes.extend(vector_rows(&closed, p, cell));
        }
        let middle = doc.job.area().center();
        let tree = rows::tree(&shapes, p.mirror_left_right, p.mirror_top_bottom, middle)
            .map_err(CommandError::InvalidParams)?;
        let (area, heights, columns) = tree
            .heights(cell, MOST_CELLS)
            .map_err(CommandError::Failed)?;
        if heights.iter().all(|h| h.is_nan()) {
            return Err(CommandError::Failed(
                "the shapes leave nothing to see from above: check the sizes are more than 0 \
                 and a subtracted shape does not cover everything"
                    .into(),
            ));
        }
        let mut component = Component::from_fn(&name, p.combine, area, cell, |_| None);
        // the same cells the heights were worked out on
        debug_assert_eq!(component.columns, columns);
        component.heights = heights;
        // the rows as made, vectors and all, so editing it again does not add them twice
        let kept = Params {
            shapes,
            use_selected_vectors: false,
            replaces: None,
            ..p.clone()
        };
        component.shape = Some(serde_json::json!({ "command": Self::ID, "params": kept }));
        let mut c = Change::builder(doc);
        match p.replaces.filter(|id| doc.components.contains_key(id)) {
            Some(id) => {
                let old = &doc.components[&id];
                component.level = old.level;
                component.group.clone_from(&old.group);
                component.visible = old.visible;
                component.colour = old.colour;
                component.blend = old.blend;
                component.shaping = old.shaping.clone();
                c.replace_component(id, component);
            }
            None => {
                c.add_new_component(component);
            }
        }
        Ok(c.finish())
    }
}

#[cfg(test)]
mod tests;
