//! Ornament: a design from your Generated library carved as a band round the selected closed
//! shapes, or repeated across their inside, as a 3D component. The design keeps its shape:
//! it is only ever scaled evenly, and a band takes whole repeats round each shape.

pub mod lay;

use lay::{Layout, Mirror, Placement, Tile};
use powerwhittle_core::component::{Combine, Component};
use powerwhittle_core::document::Document;
use powerwhittle_core::geometry::{Path, Rect};
use powerwhittle_core::{Change, Command, CommandError, Form, Meta, ensure_positive};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub struct OrnamentCommand;

/// Where the design goes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    /// A band round the inside of each shape's edge, the design repeating along it
    #[default]
    #[schemars(title = "Go around")]
    Around,
    /// The design repeated across the whole inside of the shapes
    #[schemars(title = "Fill")]
    Fill,
}

/// Which way the layout is mirrored about the middle of the shapes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Symmetry {
    /// The design runs on as it is
    #[default]
    #[schemars(title = "None")]
    None,
    /// The left half is mirrored onto the right
    #[schemars(title = "Left to right")]
    LeftRight,
    /// The top half is mirrored onto the bottom
    #[schemars(title = "Top to bottom")]
    TopBottom,
    /// One quarter is mirrored into the other three
    #[schemars(title = "Both ways")]
    Both,
}

/// Carves a design you have generated (it is in your Library under Generated) round the
/// edges of the selected closed shapes, or across their inside. Pick the design, then
/// whether it goes around or fills, how wide and how high, and whether it is mirrored. The
/// preview shows it before you apply it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct Params {
    /// The design, from your Library's Generated folder
    #[schemars(extend("x-kind" = "generated"))]
    pub design: String,
    /// Whether it runs round the shapes' edges or fills them
    #[schemars(title = "Place it", extend("x-widget" = "row"))]
    pub place: Place,
    /// How wide the band is. When filling, how tall one row of the design is
    #[schemars(extend("x-unit" = "mm"), range(min = 0))]
    pub width: f64,
    /// How high the carving stands at its highest point
    #[schemars(extend("x-unit" = "mm"), range(min = 0))]
    pub height: f64,
    /// Mirrors the layout about the middle of the shapes, so both sides match
    #[schemars(extend("x-widget" = "drop-down"))]
    pub symmetry: Symmetry,
    /// The name the carving goes by in the list of 3D components
    pub name: String,
    pub combine: Combine,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            design: String::new(),
            place: Place::Around,
            width: 40.0,
            height: 6.0,
            symmetry: Symmetry::None,
            name: "Ornament".into(),
            combine: Combine::Add,
        }
    }
}

/// The most cells a carving may have; a bigger area gets coarser cells.
const MOST_CELLS: f64 = 1_500_000.0;
/// Cells across the band (or one row of a fill) at the finest.
const CELLS_ACROSS: f64 = 160.0;

impl Command for OrnamentCommand {
    const ID: &'static str = "ornament";
    type Params = Params;

    fn meta() -> Meta {
        Meta {
            label: "Ornament",
            group: "Modeling",
            icon: "modeling/ornament.png",
            shortcut: "",
            form: Form::Remake { keeps_apply: false },
        }
    }

    fn run(doc: &Document, p: &Params) -> Result<Change, CommandError> {
        ensure_positive("width", p.width)?;
        ensure_positive("height", p.height)?;
        if p.design.trim().is_empty() {
            return Err(CommandError::Failed(
                "pick a design. Designs you generate are kept in your Library under Generated"
                    .into(),
            ));
        }
        let (_, shapes) = doc.selected_paths(|path| path.closed);
        if shapes.is_empty() {
            return Err(CommandError::Failed(
                "select one or more closed shapes to carve the design around or inside".into(),
            ));
        }
        let tile = read_design(&p.design)?;
        let part = carve(p, &tile, &shapes, doc.job.model_cell());
        let mut c = Change::builder(doc);
        c.add_new_component(part);
        Ok(c.finish())
    }
}

/// The design's depth map, read from `file`.
///
/// # Errors
/// When the file is missing or is not a picture.
pub fn read_design(file: &str) -> Result<Tile, CommandError> {
    let bytes = std::fs::read(file).map_err(|e| {
        CommandError::Failed(format!(
            "the design {file} can't be read ({e}). Pick it again from your Library"
        ))
    })?;
    let (greys, w, h) = powerwhittle_border_tile::greys(&bytes).map_err(|e| {
        CommandError::Failed(format!("the design {file} is {e}. Pick another design"))
    })?;
    if w == 0 || h == 0 {
        return Err(CommandError::Failed(format!(
            "the design {file} is empty. Pick another design"
        )));
    }
    Ok(Tile { w, h, greys })
}

/// The carving of `tile` on `shapes`, its cells no coarser than `model_cell`.
pub fn carve(p: &Params, tile: &Tile, shapes: &[Path], model_cell: f64) -> Component {
    let rings: Vec<_> = shapes
        .iter()
        .map(|s| s.flatten(powerwhittle_core::polygon::TOLERANCE))
        .filter(|r| r.len() > 2)
        .collect();
    let area = shapes
        .iter()
        .map(Path::bounds)
        .reduce(Rect::union)
        .unwrap_or_else(|| Rect::point(powerwhittle_core::geometry::Point::ZERO));
    let size = area.size();
    let cell = (p.width / CELLS_ACROSS)
        .min(model_cell)
        .max((size.x * size.y / MOST_CELLS).sqrt());
    let place = match p.place {
        Place::Around => Placement::Around,
        Place::Fill => Placement::Fill,
    };
    let mirror = Mirror {
        left_right: matches!(p.symmetry, Symmetry::LeftRight | Symmetry::Both),
        top_bottom: matches!(p.symmetry, Symmetry::TopBottom | Symmetry::Both),
    };
    let layout = Layout::new(tile, &rings, p.width, place, mirror);
    let mut part = Component::from_fn(&p.name, p.combine, area, cell, |_| None);
    let columns = part.columns;
    let threads = std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get);
    let rows_each = part.rows.div_ceil(threads).max(1);
    std::thread::scope(|s| {
        for (block, heights) in part.heights.chunks_mut(rows_each * columns).enumerate() {
            let layout = &layout;
            s.spawn(move || {
                for (i, h) in heights.iter_mut().enumerate() {
                    let (row, column) = (block * rows_each + i / columns, i % columns);
                    #[expect(clippy::cast_precision_loss, reason = "a cell's place")]
                    let at = area.min
                        + powerwhittle_core::geometry::Point::new(
                            column as f64 + 0.5,
                            row as f64 + 0.5,
                        ) * cell;
                    *h = layout.grey(at).map_or(f64::NAN, |g| g * p.height);
                }
            });
        }
    });
    part
}

#[cfg(test)]
mod tests {
    use super::*;
    use powerwhittle_core::testing::{document_with, square};

    #[test]
    fn keeps_the_command_contract() {
        powerwhittle_core::testing::id_is_a_slug_and_meta_is_labelled::<OrnamentCommand>();
        powerwhittle_core::testing::default_params_round_trip_through_json::<OrnamentCommand>();
        powerwhittle_core::testing::schema_describes_an_object::<OrnamentCommand>();
        let original = framed();
        let change = OrnamentCommand::run(&original, &with_design()).unwrap();
        let mut doc = original.clone();
        doc.apply(&change).unwrap();
        doc.apply(&change.inverse()).unwrap();
        assert_eq!(doc, original, "undo puts the job back");
    }

    /// A saved 4:1 design whose greys climb left to right, in a file of its own for each
    /// test (tests run side by side, and one must never read another's half-written file).
    fn design() -> String {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("ornament-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join(format!("ramp-{n}.png"));
        let img = image::ImageBuffer::from_fn(64, 16, |x, _| {
            image::Luma([u16::try_from(x * 1000).unwrap()])
        });
        img.save(&file).unwrap();
        file.to_string_lossy().into_owned()
    }

    fn framed() -> Document {
        document_with(vec![square(0.0, 0.0, 300.0)])
    }

    fn with_design() -> Params {
        Params {
            design: design(),
            ..Params::default()
        }
    }

    #[test]
    fn it_carves_a_band_round_the_selected_shape() {
        let mut doc = framed();
        let change = OrnamentCommand::run(&doc, &with_design()).unwrap();
        doc.apply(&change).unwrap();
        let part = doc.components.values().next().expect("a component");
        assert_eq!(part.name, "Ornament");
        let carved = part.heights.iter().filter(|h| !h.is_nan()).count();
        let left_alone = part.heights.iter().filter(|h| h.is_nan()).count();
        assert!(carved > 0 && left_alone > carved, "{carved} {left_alone}");
        let top = part
            .heights
            .iter()
            .copied()
            .filter(|h| !h.is_nan())
            .fold(0.0, f64::max);
        assert!(top <= 6.0 + 1e-9 && top > 5.0, "{top}");
    }

    #[test]
    fn it_says_what_to_do_when_something_is_missing() {
        let doc = framed();
        let none = OrnamentCommand::run(&doc, &Params::default()).unwrap_err();
        assert!(none.to_string().contains("Pick a design"), "{none}");
        let gone = Params {
            design: "/no/such/design.png".into(),
            ..Params::default()
        };
        let gone = OrnamentCommand::run(&doc, &gone).unwrap_err();
        assert!(gone.to_string().contains("Pick it again"), "{gone}");
        let empty = document_with(vec![]);
        let unselected = OrnamentCommand::run(&empty, &with_design()).unwrap_err();
        assert!(
            unselected
                .to_string()
                .contains("elect one or more closed shapes")
        );
    }
}
