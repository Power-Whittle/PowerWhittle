//! The form's list of shapes, and the shape tree it makes.

use glam::DVec3;
use powerwhittle_core::geometry::Point;
use powerwhittle_core::sdf::{Kind, Node, Op, Primitive};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Which simple shape a row is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RowKind {
    /// A ball. Its middle is at X, Y, Z: at Z 0 half of it is above the board, a dome
    #[default]
    Sphere,
    /// A block Width by Depth by Height, its edges rounded by Round
    #[serde(rename = "box")]
    #[schemars(title = "Box")]
    RoundedBox,
    /// An upright rod Height tall
    Cylinder,
    /// A rod lying along X with round ends, Width long overall
    Capsule,
    /// A ring lying flat: Radius to the middle of its tube, the tube Round thick
    #[schemars(title = "Ring")]
    Torus,
    /// A point rising Height above a round base at Z
    Cone,
    /// A vector raised Height from Z, its top edge rounded by Round. Made by Use selected
    /// vectors; X and Y move it
    #[schemars(title = "Raised vector")]
    Extrude,
}

/// How a row joins everything above it in the list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Operation {
    /// Added to the shapes above
    #[default]
    Add,
    /// Cut out of the shapes above
    Subtract,
    /// Only where it overlaps the shapes above
    Intersect,
}

/// One simple shape in the list.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct Row {
    /// Which shape it is
    #[schemars(extend("x-widget" = "drop-down"))]
    pub kind: RowKind,
    /// How it joins the shapes above it
    #[schemars(extend("x-widget" = "row"))]
    pub operation: Operation,
    /// Where its middle is, left to right
    #[schemars(title = "X", extend("x-unit" = "mm"))]
    pub x: f64,
    /// Where its middle is, front to back
    #[schemars(title = "Y", extend("x-unit" = "mm"))]
    pub y: f64,
    /// How high its middle is (a cone's or raised vector's: its base) above the board's top.
    /// Below 0 sinks it into the board
    #[schemars(title = "Z", extend("x-unit" = "mm"))]
    pub z: f64,
    /// How big round it is: a ball's, rod's, cone base's, or a ring's to the middle of its
    /// tube
    #[schemars(
        extend("x-unit" = "mm", "x-show-when" = {"kind": ["sphere", "cylinder", "capsule", "torus", "cone"]}),
        range(min = 0)
    )]
    pub radius: f64,
    /// How wide it is left to right (a capsule's length)
    #[schemars(
        extend("x-unit" = "mm", "x-show-when" = {"kind": ["box", "capsule"]}),
        range(min = 0)
    )]
    pub width: f64,
    /// How deep a box is front to back
    #[schemars(
        extend("x-unit" = "mm", "x-show-when" = {"kind": "box"}),
        range(min = 0)
    )]
    pub depth: f64,
    /// How tall it is
    #[schemars(
        extend("x-unit" = "mm", "x-show-when" = {"kind": ["box", "cylinder", "cone", "extrude"]}),
        range(min = 0)
    )]
    pub height: f64,
    /// How much its edges are rounded over (a ring's: how thick its tube is each way)
    #[schemars(
        extend("x-unit" = "mm", "x-show-when" = {"kind": ["box", "torus", "extrude"]}),
        range(min = 0)
    )]
    pub round: f64,
    /// Turned about its middle, counterclockwise
    #[schemars(
        title = "Angle",
        extend("x-unit" = "°", "x-show-when" = {"kind": ["box", "capsule", "extrude"]})
    )]
    pub turn: f64,
    /// Rounds the seam where it meets the shapes above it, like a fillet this many mm across
    /// (0: a sharp seam). Bigger melts them together more
    #[schemars(extend("x-unit" = "mm"), range(min = 0))]
    pub blend: f64,
    /// A raised vector's outline about its middle (made by Use selected vectors)
    #[schemars(skip)]
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub outline: Vec<Point>,
}

impl Default for Row {
    fn default() -> Self {
        Self {
            kind: RowKind::Sphere,
            operation: Operation::Add,
            x: 0.0,
            y: 0.0,
            z: 0.0,
            radius: 10.0,
            width: 30.0,
            depth: 20.0,
            height: 10.0,
            round: 2.0,
            turn: 0.0,
            blend: 4.0,
            outline: vec![],
        }
    }
}

impl Row {
    fn primitive(&self, number: usize) -> Result<Primitive, String> {
        let kind = match self.kind {
            RowKind::Sphere => Kind::Sphere,
            RowKind::RoundedBox => Kind::RoundedBox,
            RowKind::Cylinder => Kind::Cylinder,
            RowKind::Capsule => Kind::Capsule,
            RowKind::Torus => Kind::Torus,
            RowKind::Cone => Kind::Cone,
            RowKind::Extrude => Kind::Extrude,
        };
        if kind == Kind::Extrude && self.outline.len() < 3 {
            return Err(format!(
                "shape {number} is a raised vector with no vector: select closed vectors and \
                 tick Use selected vectors to add them, or pick another kind"
            ));
        }
        let sizes = [self.radius, self.width, self.depth, self.height, self.round];
        if sizes.iter().any(|s| *s < 0.0) || self.blend < 0.0 {
            return Err(format!(
                "shape {number} has a size below 0: set it to 0 or more"
            ));
        }
        Ok(Primitive {
            kind,
            centre: DVec3::new(self.x, self.y, self.z),
            turn: self.turn,
            radius: self.radius,
            width: self.width,
            depth: self.depth,
            height: self.height,
            round: self.round,
            outline: self.outline.clone(),
        })
    }
}

/// The shape tree `rows` make, each joined onto those above it, mirrored across `middle` as
/// asked.
pub fn tree(
    rows: &[Row],
    left_right: bool,
    top_bottom: bool,
    middle: Point,
) -> Result<Node, String> {
    let mut rows = rows.iter().enumerate();
    let Some((_, first)) = rows.next() else {
        return Err("add a shape to the list: press + under Shapes".into());
    };
    let mut node = Node::shape(first.primitive(1)?);
    for (i, row) in rows {
        let op = match row.operation {
            Operation::Add => Op::Union,
            Operation::Subtract => Op::Subtract,
            Operation::Intersect => Op::Intersect,
        };
        node = Node::join(op, row.blend, node, Node::shape(row.primitive(i + 1)?));
    }
    if left_right {
        node = Node::mirror_x(middle.x, node);
    }
    if top_bottom {
        node = Node::mirror_y(middle.y, node);
    }
    Ok(node)
}
