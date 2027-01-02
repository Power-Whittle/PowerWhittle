//! Draw Text: the words as vectors in a TrueType or single-line font, grouped so they pick
//! and move as one. Ungroup is Convert Text to Curves.

use powerwhittle_core::document::Document;
use powerwhittle_core::font::{self, Align};
use powerwhittle_core::geometry::{Path, Point, Rect};
use powerwhittle_core::glam::DAffine2;
use powerwhittle_core::params::Xy;
use powerwhittle_core::{
    Change, Command, CommandError, Drag, Form, Interactive, Meta, ensure_positive,
};
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};

mod in_a_shape;
pub mod rich;

pub struct DrawText;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    /// Text of a set height at the anchor point
    #[default]
    Text,
    /// Text scaled to fit a box whose lower-left corner is the anchor point
    TextInABox,
    /// Text wrapped into the selected closed vector, each line as wide as the shape is there
    InAShape,
}

/// Text in a Box: how text that fits the box's width fills the room above and below it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum VerticalStretch {
    /// The text keeps its shape; the room above and below stays empty
    #[default]
    NoVerticalStretch,
    /// The lines move apart to fill the height
    StretchLineSpaceToFit,
    /// The letters grow taller to fill the height
    StretchCharactersToFit,
}

/// Text in a Box: how text that fits the box's height fills the room at its sides.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HorizontalStretch {
    /// The text keeps its shape; the room at the sides stays empty
    #[default]
    NoHorizontalStretch,
    /// The spaces between words grow
    StretchSpacesBetweenWords,
    /// The room between letters grows
    StretchKerning,
    /// The letters grow wider
    StretchCharacterSize,
}

/// The border Text in a Box leaves at the box's left and right.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Margin {
    /// Fill the box's width or height
    None,
    /// 10 % of the width each side
    #[default]
    Normal,
    /// 20 % each side
    Wide,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct Params {
    /// Plain text at a set height, or text that grows or shrinks to fill a box
    #[serde(default)]
    #[schemars(extend("x-widget" = "row"))]
    pub mode: Mode,
    /// Each line of text is a line of the block. Pick words in it and press the buttons above
    /// it (or Ctrl+B, Ctrl+I, Ctrl+U) to style just those words
    #[schemars(extend("x-widget" = "rich-text"))]
    pub text: String,
    /// Rich text: how parts of the text look, by character
    #[schemars(skip)]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub styles: Vec<rich::Run>,
    /// Rich text: each line's bullet and indent
    #[schemars(skip)]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lines: Vec<rich::LineLook>,
    /// Rich text: where the block sits up and down (`None`: as each mode always has)
    #[schemars(skip)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upright: Option<rich::Upright>,
    /// Underlines and strike-throughs as a single line (for a V bit or pen) or a thin closed
    /// bar (for a pocket or a laser fill)
    #[serde(default)]
    #[schemars(
        title = "Underline and strike-through",
        extend("x-widget" = "row", "x-hide-when" = {"mode": "in_a_shape"})
    )]
    pub lines_as: rich::LinesAs,
    /// Single-line fonts (`.vfont` files in PowerWhittle's fonts folder) come first,
    /// then the system's TrueType fonts
    #[schemars(schema_with = "font_choices")]
    pub font: String,
    /// TrueType fonts only
    pub bold: bool,
    /// TrueType fonts only
    pub italic: bool,
    #[schemars(title = "Text alignment", extend("x-widget" = "row"))]
    pub align: Align,
    /// Baseline to baseline, as a percentage of the font's own
    #[serde(default = "hundred")]
    #[schemars(title = "Line spacing", extend("x-unit" = "%"), range(min = 50, max = 300))]
    pub line_spacing: f64,
    /// Height of a capital letter
    #[schemars(title = "Text height", extend("x-unit" = "mm"), range(min = 0))]
    #[schemars(extend("x-dim" = "H", "x-diagram" = "diagrams/text_height.svg"))]
    #[schemars(extend("x-hide-when" = {"mode": "in_a_shape"}))]
    pub height: f64,
    /// Where the text sits: its lower-left corner. Click in the 2D view to place it
    #[schemars(title = "Anchor point", extend("x-hide-when" = {"mode": "in_a_shape"}))]
    pub anchor: Xy,
    /// In a Shape: left clear inside the shape on every side, as a percentage of its
    /// smaller side
    #[serde(default = "default_border")]
    #[schemars(
        title = "Border",
        extend("x-unit" = "%", "x-show-when" = {"mode": "in_a_shape"}),
        range(min = 0, max = 45)
    )]
    pub border: f64,
    /// In a Shape: the shape the text was fitted into, kept so the text can be edited later
    #[schemars(skip)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shape: Option<Path>,
    /// The box the text fills: its width (X) and height (Y)
    #[serde(default = "default_box")]
    #[schemars(
        title = "Bounding box dimensions",
        extend("x-show-when" = {"mode": "text_in_a_box"})
    )]
    pub box_size: Xy,
    /// Text in a Box: the border left and right
    #[serde(default)]
    #[schemars(
        title = "Margin size",
        extend("x-widget" = "row", "x-show-when" = {"mode": "text_in_a_box"})
    )]
    pub margin: Margin,
    #[serde(default)]
    #[schemars(extend("x-show-when" = {"mode": "text_in_a_box"}))]
    pub vertical_stretch: VerticalStretch,
    #[serde(default)]
    #[schemars(extend("x-show-when" = {"mode": "text_in_a_box"}))]
    pub horizontal_stretch: HorizontalStretch,
    /// Text: the line bent into an arc, the angle the arc turns through; above zero it bends
    /// up, below zero down. Drag the green handles above and below the text to set it
    #[serde(default)]
    #[schemars(
        title = "Arc angle",
        extend("x-unit" = "°", "x-show-when" = {"mode": "text"}),
        range(min = -350, max = 350)
    )]
    pub arc: f64,
    /// Text on an arc: the arc turned about its center, counterclockwise
    #[serde(default)]
    #[schemars(
        title = "Arc rotation",
        extend("x-unit" = "°", "x-show-when" = {"mode": "text"})
    )]
    pub arc_rotation: f64,
    /// Kerning and line spacing changed in the 2D view: a click between two letters or two
    /// lines while the form is open
    #[schemars(skip)]
    #[serde(default)]
    pub spacing: font::Spacing,
    /// The text group being edited: its vectors are replaced. Set when the form opens on
    /// selected text.
    #[schemars(skip)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replaces: Option<u64>,
    /// Where the text was turned, mirrored or stretched to after it was drawn (see
    /// [`powerwhittle_core::text_placement`]): applied to the letters laid out from the
    /// rest. None while it is where the settings put it
    #[schemars(skip)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placed: Option<[f64; 6]>,
}

fn hundred() -> f64 {
    100.0
}

fn default_border() -> f64 {
    10.0
}

fn default_box() -> Xy {
    Xy::new(100.0, 30.0)
}

fn font_choices(_: &mut SchemaGenerator) -> Schema {
    json_schema!({ "type": "string", "enum": font::installed(), "x-widget": "drop-down" })
}

impl Default for Params {
    fn default() -> Self {
        Self {
            text: "Text".into(),
            font: font::installed().into_iter().next().unwrap_or_default(),
            bold: false,
            italic: false,
            align: Align::Left,
            line_spacing: 100.0,
            styles: vec![],
            lines: vec![],
            upright: None,
            lines_as: rich::LinesAs::Line,
            border: default_border(),
            shape: None,
            // ponytail: 10 mm [inf]; could remember the last height used
            height: 10.0,
            anchor: Xy::new(10.0, 10.0),
            mode: Mode::Text,
            box_size: default_box(),
            margin: Margin::Normal,
            vertical_stretch: VerticalStretch::NoVerticalStretch,
            horizontal_stretch: HorizontalStretch::NoHorizontalStretch,
            arc: 0.0,
            arc_rotation: 0.0,
            spacing: font::Spacing::default(),
            replaces: None,
            placed: None,
        }
    }
}

impl Command for DrawText {
    const ID: &'static str = "draw_text";
    type Params = Params;

    fn meta() -> Meta {
        Meta {
            label: "Draw Text",
            group: "Create Vectors",
            icon: "drawing/create_vectors/draw_text.png",
            shortcut: "",
            form: Form::Apply,
        }
    }

    /// On selected text, its own settings, so the form edits it.
    fn initial_params(doc: &Document) -> Params {
        selected_text_group(doc)
            .and_then(|group| {
                let p: Params = serde_json::from_value(doc.texts[&group].clone()).ok()?;
                Some(Params {
                    replaces: Some(group),
                    ..p
                })
            })
            .unwrap_or_default()
    }

    fn run(doc: &Document, p: &Params) -> Result<Change, CommandError> {
        ensure_positive("text height", p.height)?;
        ensure_positive("line spacing", p.line_spacing)?;
        let mut font =
            font::load(&p.font, p.bold, p.italic, &p.text).map_err(CommandError::Failed)?;
        font.line_pitch *= p.line_spacing / 100.0;
        let mut shape = None;
        let paths = match p.mode {
            Mode::InAShape => {
                if !(0.0..50.0).contains(&p.border) {
                    return Err(CommandError::InvalidParams(
                        "set the border from 0 to under 50 %".into(),
                    ));
                }
                let outline = picked_shape(doc, p).ok_or_else(|| {
                    CommandError::Failed("select a closed vector to fit the text in".into())
                })?;
                let paths = in_a_shape::laid_out(&font, &p.text, p.align, &outline, p.border)
                    .unwrap_or_default();
                shape = Some(outline);
                paths
            }
            Mode::Text if p.arc != 0.0 => arched(&font, p),
            Mode::Text if p.is_rich() => rich::laid_out(
                &p.text,
                &p.styles,
                &p.lines,
                &p.rich_base(),
                p.upright.unwrap_or_default(),
                p.anchor.into(),
            )
            .map_err(CommandError::Failed)?,
            Mode::TextInABox if p.is_rich() => rich_boxed(p)?,
            Mode::Text => {
                font.layout_spaced(&p.text, p.height, p.align, p.anchor.into(), &p.spacing)
            }
            Mode::TextInABox => boxed(&font, p)?,
        };
        if paths.is_empty() {
            return Err(CommandError::InvalidParams(
                "enter some text the font can draw".into(),
            ));
        }
        // turned, mirrored or stretched since it was drawn: laid out, then put there
        let placed = p.placement();
        let paths: Vec<Path> = if placed == DAffine2::IDENTITY {
            paths
        } else {
            paths.iter().map(|q| q.transformed(&placed)).collect()
        };
        let group = p
            .replaces
            .filter(|g| doc.texts.contains_key(g))
            .unwrap_or_else(|| doc.next_group());
        let mut c = Change::builder(doc);
        for id in doc.group_members_of(group) {
            c.remove(id);
        }
        let ids: Vec<_> = paths.into_iter().map(|path| c.add(path)).collect();
        for &id in &ids {
            c.set_group(id, Some(group));
        }
        let spec = Params {
            replaces: None,
            shape,
            ..p.clone()
        };
        c.set_text(
            group,
            Some(serde_json::to_value(spec).expect("params serialize")),
        );
        c.select(ids);
        Ok(c.finish())
    }
}

impl Params {
    /// Whether any part of the text is styled on its own, a line has a bullet or indent, or
    /// the block is set up or down: then it is laid out as rich text.
    #[must_use]
    pub fn is_rich(&self) -> bool {
        !self.styles.is_empty()
            || self.lines.iter().any(|l| *l != rich::LineLook::default())
            || self.upright.is_some()
    }

    /// Where the text is turned, mirrored or stretched to: none, or the one it keeps.
    #[must_use]
    pub fn placement(&self) -> DAffine2 {
        self.placed.map_or(
            DAffine2::IDENTITY,
            powerwhittle_core::text_placement::from_array,
        )
    }

    /// `at` (on the sheet) where the text's settings lay it out: undoing its placement.
    #[must_use]
    pub fn unplaced(&self, at: Point) -> Point {
        self.placement().inverse().transform_point2(at)
    }

    fn rich_base(&self) -> rich::Base<'_> {
        rich::Base {
            font: &self.font,
            bold: self.bold,
            italic: self.italic,
            height: self.height,
            align: self.align,
            pitch: self.line_spacing / 100.0,
            lines_as: self.lines_as,
        }
    }
}

/// Rich text in its box: laid out at its sizes, then scaled to fit the box less its margin,
/// centered across it and set against its top, middle or bottom.
fn rich_boxed(p: &Params) -> Result<Vec<Path>, CommandError> {
    let (wide, tall) = (p.box_size.x, p.box_size.y);
    ensure_positive("box width", wide)?;
    ensure_positive("box height", tall)?;
    let share = match p.margin {
        Margin::None => 1.0,
        Margin::Normal => 0.8,
        Margin::Wide => 0.6,
    };
    let upright = p.upright.unwrap_or(rich::Upright::Middle);
    let natural = rich::laid_out(
        &p.text,
        &p.styles,
        &p.lines,
        &p.rich_base(),
        upright,
        Point::ZERO,
    )
    .map_err(CommandError::Failed)?;
    let Some(ink) = natural.iter().map(Path::bounds).reduce(Rect::union) else {
        return Ok(vec![]);
    };
    let scale = (wide * share / ink.size().x).min(tall / ink.size().y);
    let anchor: Point = p.anchor.into();
    let lift = match upright {
        rich::Upright::Top => anchor.y + tall - ink.max.y * scale,
        rich::Upright::Middle => anchor.y + tall / 2.0 - ink.center().y * scale,
        rich::Upright::Bottom => anchor.y - ink.min.y * scale,
    };
    let across = anchor.x + wide / 2.0 - ink.center().x * scale;
    let place = DAffine2::from_translation(Point::new(across, lift))
        * DAffine2::from_scale(powerwhittle_core::glam::DVec2::splat(scale));
    Ok(natural.iter().map(|q| q.transformed(&place)).collect())
}

/// In a Shape's shape: a selected closed vector that is not this text's own letters, else
/// the one the text was fitted into before.
fn picked_shape(doc: &Document, p: &Params) -> Option<Path> {
    let own = p.replaces.map_or_default(|g| doc.group_members_of(g));
    let (ids, paths) = doc.selected_paths(|path| path.closed);
    ids.iter()
        .zip(paths)
        .find(|(id, _)| !own.contains(id))
        // a shape picked on the sheet, where the text's settings lay it out
        .map(|(_, path)| path.transformed(&p.placement().inverse()))
        .or_else(|| p.shape.clone())
}

/// The text scaled to fit the box (less the margin's share of its width), centered in it,
/// then stretched into the room left over as the stretch settings ask.
fn boxed(
    font: &font::Font,
    p: &Params,
) -> Result<Vec<powerwhittle_core::geometry::Path>, CommandError> {
    let (w, h) = (p.box_size.x, p.box_size.y);
    ensure_positive("box width", w)?;
    ensure_positive("box height", h)?;
    let share = match p.margin {
        Margin::None => 1.0,
        Margin::Normal => 0.8,
        Margin::Wide => 0.6,
    };
    // laid out 1 unit tall, then scaled
    let lay =
        |spacing: &font::Spacing| font.layout_spaced(&p.text, 1.0, p.align, Point::ZERO, spacing);
    let bounds = |paths: &[Path]| paths.iter().map(Path::bounds).reduce(Rect::union);
    let mut spacing = font::Spacing::default();
    let Some(b) = bounds(&lay(&spacing)) else {
        return Ok(vec![]);
    };
    let room = Point::new(w * share, h);
    let scale = (room.x / b.size().x).min(room.y / b.size().y);
    // what the box has left over, in the 1-unit layout's units
    let target = room / scale;
    let mut stretch = Point::ONE;
    let wide = room.x / b.size().x <= room.y / b.size().y;
    if wide {
        let lines = p.text.lines().count();
        match p.vertical_stretch {
            VerticalStretch::StretchLineSpaceToFit if lines > 1 => {
                #[expect(clippy::cast_precision_loss, reason = "line counts are small")]
                let gaps = (lines - 1) as f64 * font.line_pitch / font.cap_height;
                spacing.line_pitch = 1.0 + (target.y - b.size().y) / gaps;
            }
            // one line has no line space to stretch
            VerticalStretch::NoVerticalStretch | VerticalStretch::StretchLineSpaceToFit => {}
            VerticalStretch::StretchCharactersToFit => stretch.y = target.y / b.size().y,
        }
    } else {
        match p.horizontal_stretch {
            HorizontalStretch::NoHorizontalStretch => {}
            HorizontalStretch::StretchCharacterSize => stretch.x = target.x / b.size().x,
            HorizontalStretch::StretchSpacesBetweenWords | HorizontalStretch::StretchKerning => {
                let words = p.horizontal_stretch == HorizontalStretch::StretchSpacesBetweenWords;
                spacing.kerning = widened(font, p, target.x, words);
            }
        }
    }
    let natural = lay(&spacing);
    let Some(b) = bounds(&natural) else {
        return Ok(vec![]);
    };
    let anchor: Point = p.anchor.into();
    let centre = anchor + Point::new(w, h) / 2.0;
    let place = DAffine2::from_translation(centre)
        * DAffine2::from_scale(stretch * scale)
        * DAffine2::from_translation(-b.center());
    Ok(natural.iter().map(|q| q.transformed(&place)).collect())
}

/// Extra room, 1-unit layout, that brings each line of `p`'s text to `width`: shared
/// between the spaces of the line (`words`) or between all its letters.
fn widened(font: &font::Font, p: &Params, width: f64, words: bool) -> Vec<(usize, usize, f64)> {
    let placed = font.placed(
        &p.text,
        1.0,
        Align::Left,
        Point::ZERO,
        &font::Spacing::default(),
    );
    let lines: Vec<&str> = p.text.lines().collect();
    let mut out = vec![];
    for (row, line) in lines.iter().enumerate() {
        let glyphs: Vec<_> = placed.iter().filter(|(g, _)| g.line == row).collect();
        let (Some(first), Some(last)) = (glyphs.first(), glyphs.last()) else {
            continue;
        };
        let chars: Vec<char> = line.chars().collect();
        // the gaps after these letters take the room (never after the last letter)
        let gaps: Vec<usize> = glyphs[..glyphs.len() - 1]
            .iter()
            .map(|(g, _)| g.index)
            .filter(|&i| !words || chars[i] == ' ')
            .collect();
        // the line's ink, not its advances, is what fills the width
        let ink = |(at, glyph): &(font::Placed, &font::Glyph)| {
            glyph
                .paths
                .iter()
                .map(Path::bounds)
                .reduce(Rect::union)
                .map(|b| {
                    (
                        at.left + b.min.x / font.cap_height,
                        at.left + b.max.x / font.cap_height,
                    )
                })
        };
        let (Some((left, _)), Some((_, right))) = (ink(first), ink(last)) else {
            continue;
        };
        let short = width - (right - left);
        if gaps.is_empty() || short <= 0.0 {
            continue;
        }
        #[expect(clippy::cast_precision_loss, reason = "letter counts are small")]
        let each = short / gaps.len() as f64;
        out.extend(gaps.into_iter().map(|i| (row, i, each)));
    }
    out
}

/// Which way an arc bends the text: up (the ends drop) or down (the ends rise).
fn bend_sign(arc: f64) -> f64 {
    if arc < 0.0 { -1.0 } else { 1.0 }
}

/// The middle of the unbent text: the point that stays put as it bends, and the box it fills.
fn unbent(font: &font::Font, p: &Params) -> Option<Rect> {
    font.layout_spaced(&p.text, p.height, p.align, p.anchor.into(), &p.spacing)
        .iter()
        .map(Path::bounds)
        .reduce(Rect::union)
}

/// The arc's center and radius for the text `p` (arc not zero): the text's middle stays
/// where it was, its width runs along the arc.
fn arc_of(b: Rect, arc: f64) -> (Point, f64) {
    let radius = b.size().x / arc.to_radians().abs();
    let middle = b.center();
    (middle - Point::new(0.0, bend_sign(arc) * radius), radius)
}

/// The text bent into an arc: each letter kept whole, its middle moved onto a circle round
/// the arc's center and turned to face out from it (bent down: in towards it), the text's
/// middle staying put; then the whole turned about the center by the arc's rotation.
fn arched(font: &font::Font, p: &Params) -> Vec<Path> {
    let Some(b) = unbent(font, p) else {
        return vec![];
    };
    let (centre, radius) = arc_of(b, p.arc);
    let sign = bend_sign(p.arc);
    let middle = b.center();
    let scale = p.height / font.cap_height;
    let turn = DAffine2::from_translation(centre)
        * DAffine2::from_angle(p.arc_rotation.to_radians())
        * DAffine2::from_translation(-centre);
    font.placed(&p.text, p.height, p.align, p.anchor.into(), &p.spacing)
        .into_iter()
        .flat_map(|(at, glyph)| {
            let here = Point::new(f64::midpoint(at.left, at.right), at.baseline);
            let angle = (here.x - middle.x) / radius;
            let r = radius + sign * (here.y - middle.y);
            let there = centre + Point::new(angle.sin(), sign * angle.cos()) * r;
            let place = turn
                * DAffine2::from_translation(there)
                * DAffine2::from_angle(-sign * angle)
                * DAffine2::from_translation(-here)
                * DAffine2::from_translation(Point::new(at.left, at.baseline))
                * DAffine2::from_scale(powerwhittle_core::glam::DVec2::splat(scale));
            glyph
                .paths
                .iter()
                .map(move |q| q.transformed(&place))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// The two green handles that bend the text `p` into an arc: above and below the middle of
/// the text as it is before it bends, a quarter of the text height clear of it. None for
/// Text in a Box or text the font cannot draw. On the sheet: where the text is turned,
/// mirrored or stretched to, they are too.
#[must_use]
pub fn arc_handles(p: &Params) -> Option<[Point; 2]> {
    if p.mode != Mode::Text {
        return None;
    }
    let face = font::load(&p.font, p.bold, p.italic, &p.text).ok()?;
    let b = unbent(&face, p)?;
    let clear = p.height / 4.0;
    let x = b.center().x;
    let place = p.placement();
    Some([
        place.transform_point2(Point::new(x, b.max.y + clear)),
        place.transform_point2(Point::new(x, b.min.y - clear)),
    ])
}

/// How far the middle of the text `p` rises above a line through its ends: what
/// [`arc_from_rise`] turns back into its arc.
#[must_use]
pub fn arc_rise(p: &Params) -> f64 {
    let Some(width) = font::load(&p.font, p.bold, p.italic, &p.text)
        .ok()
        .and_then(|face| unbent(&face, p))
        .map(|b| b.size().x)
    else {
        return 0.0;
    };
    let angle = p.arc.to_radians().abs();
    if angle == 0.0 {
        return 0.0;
    }
    width / angle * (1.0 - (angle / 2.0).cos()) * bend_sign(p.arc)
}

/// The arc angle a drag of a green handle by `rise` (up positive) gives the text `p`: the
/// middle of the text then sits `rise` above (or below) a line through its ends, so the
/// handle follows the pointer. At most a full circle less a little.
#[must_use]
pub fn arc_from_rise(p: &Params, rise: f64) -> f64 {
    const MOST: f64 = 350.0;
    let Some(width) = font::load(&p.font, p.bold, p.italic, &p.text)
        .ok()
        .and_then(|face| unbent(&face, p))
        .map(|b| b.size().x)
        .filter(|w| *w > 0.0)
    else {
        return 0.0;
    };
    // the rise of an arc of length `width` through `angle` (radians): r (1 - cos(a/2))
    let rise_of = |angle: f64| width / angle * (1.0 - (angle / 2.0).cos());
    let want = rise.abs();
    let (mut lo, mut hi) = (1e-9, MOST.to_radians());
    if want >= rise_of(hi) {
        return MOST * rise.signum();
    }
    for _ in 0..60 {
        let mid = f64::midpoint(lo, hi);
        if rise_of(mid) < want {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (lo.to_degrees() * rise.signum() * 100.0).round() / 100.0
}

/// The first selected group that is text (plain groups may come before it).
#[must_use]
pub fn selected_text_group(doc: &Document) -> Option<u64> {
    doc.selection
        .iter()
        .filter_map(|id| doc.vector_groups.get(id))
        .find(|group| {
            doc.texts
                .get(group)
                .is_some_and(|t| t.get("text").is_some())
        })
        .copied()
}

/// What a click in a laid-out block falls between.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gap {
    /// Two letters of a line: the line, and the index of the letter before the gap.
    Letters { line: usize, index: usize },
    /// Two lines.
    Lines,
}

/// Where the glyphs of the text `p` lays out sit.
fn glyph_places(p: &Params) -> Result<Vec<font::Placed>, String> {
    let face = font::load(&p.font, p.bold, p.italic, &p.text)?;
    let placed = face.placed(&p.text, p.height, p.align, p.anchor.into(), &p.spacing);
    Ok(placed.into_iter().map(|(at, _)| at).collect())
}

/// What a click at `at`, within `reach`, falls between in the text `p` lays out: two letters
/// (nearest the middle of the room between them, within the line's height), or two lines
/// (between the lower line's capitals and the upper line's baseline). `at` is on the
/// sheet, where the text is turned, mirrored or stretched to.
pub fn gap_at(p: &Params, at: Point, reach: f64) -> Result<Option<Gap>, String> {
    // `reach` is on the sheet: the furthest a click that near moves along each way of the
    // text as laid out (the rows of the placement's inverse), however it is turned,
    // stretched or sheared. Text squashed flat has no gaps to click.
    let m = p.placement().matrix2;
    let det = m.determinant();
    if det.abs() < 1e-12 {
        return Ok(None);
    }
    let (rx, ry) = (
        reach * m.y_axis.length() / det.abs(),
        reach * m.x_axis.length() / det.abs(),
    );
    let at = p.unplaced(at);
    // ponytail: no kerning clicks on arched text; flatten it, kern, bend it again
    if p.arc != 0.0 {
        return Ok(None);
    }
    let placed = glyph_places(p)?;
    for pair in placed.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if a.line != b.line {
            continue;
        }
        let middle = f64::midpoint(a.right, b.left);
        let half = ((b.left - a.right) / 2.0).abs() + rx;
        let band = a.baseline - ry..=a.baseline + p.height + ry;
        if (at.x - middle).abs() <= half && band.contains(&at.y) {
            return Ok(Some(Gap::Letters {
                line: a.line,
                index: a.index,
            }));
        }
    }
    let (mut left, mut right) = (f64::INFINITY, f64::NEG_INFINITY);
    let mut baselines: Vec<f64> = vec![];
    for g in &placed {
        left = left.min(g.left);
        right = right.max(g.right);
        if !baselines.iter().any(|b| (b - g.baseline).abs() < 1e-9) {
            baselines.push(g.baseline);
        }
    }
    baselines.sort_by(f64::total_cmp);
    for pair in baselines.windows(2) {
        let (lower, upper) = (pair[0] + p.height, pair[1]);
        let (lo, hi) = (lower.min(upper), lower.max(upper));
        if (lo - ry..=hi + ry).contains(&at.y) && (left - rx..=right + rx).contains(&at.x) {
            return Ok(Some(Gap::Lines));
        }
    }
    Ok(None)
}

/// Every gap between two letters of a line in the text `p` lays out: (line, index of the
/// letter before it).
pub fn letter_gaps(p: &Params) -> Result<Vec<(usize, usize)>, String> {
    let placed = glyph_places(p)?;
    Ok(placed
        .windows(2)
        .filter(|pair| pair[0].line == pair[1].line)
        .map(|pair| (pair[0].line, pair[0].index))
        .collect())
}

/// Text ▸ Break Block into Lines: a block of several lines becomes a text of its own per
/// line, each where its line was, editable on its own.
pub struct BreakTextIntoLines;

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct BreakParams {
    /// The text group
    pub group: u64,
}

impl Default for BreakParams {
    /// The first group a document gives out.
    fn default() -> Self {
        Self { group: 1 }
    }
}

impl Command for BreakTextIntoLines {
    const ID: &'static str = "break_text_into_lines";
    type Params = BreakParams;

    fn meta() -> Meta {
        Meta {
            label: "Break Block into Lines",
            group: "Create Vectors",
            icon: "",
            shortcut: "",
            form: Form::Apply,
        }
    }

    fn initial_params(doc: &Document) -> BreakParams {
        BreakParams {
            group: selected_text_group(doc).unwrap_or(0),
        }
    }

    #[expect(clippy::cast_precision_loss, reason = "line counts are small")]
    fn run(doc: &Document, p: &BreakParams) -> Result<Change, CommandError> {
        let spec = doc.texts.get(&p.group).ok_or_else(|| {
            CommandError::Failed("select a block of text to break into lines".into())
        })?;
        let text: Params = serde_json::from_value(spec.clone())
            .map_err(|e| CommandError::Failed(e.to_string()))?;
        if matches!(text.mode, Mode::TextInABox) {
            return Err(CommandError::Failed(
                "Text in a Box is one block: it has no lines of its own. Select text drawn as lines".into(),
            ));
        }
        let lines: Vec<&str> = text.text.lines().collect();
        if lines.len() < 2 {
            return Err(CommandError::Failed(
                "the text is one line already. Select text with more than one line".into(),
            ));
        }
        let face = font::load(&text.font, text.bold, text.italic, &text.text)
            .map_err(CommandError::Failed)?;
        let pitch = face.line_pitch * text.spacing.line_pitch * text.height / face.cap_height;
        let mut c = Change::builder(doc);
        // every letter, those in groups made inside the text too
        for id in doc.members_under(p.group) {
            c.remove(id);
        }
        c.set_text(p.group, None);
        // each line stays in the group the text was in
        let around = doc.group_parents.get(&p.group).copied();
        c.set_group_parent(p.group, None);
        let mut selected = vec![];
        for (group, (row, line)) in (doc.next_group()..).zip(lines.iter().enumerate()) {
            let anchor =
                Point::from(text.anchor) + Point::new(0.0, (lines.len() - 1 - row) as f64 * pitch);
            let kerning = text
                .spacing
                .kerning
                .iter()
                .filter(|k| k.0 == row)
                .map(|k| (0, k.1, k.2))
                .collect();
            let one = Params {
                text: (*line).to_owned(),
                anchor: Xy::new(anchor.x, anchor.y),
                spacing: font::Spacing {
                    kerning,
                    line_pitch: text.spacing.line_pitch,
                },
                replaces: None,
                ..text.clone()
            };
            let place = text.placement();
            let paths = face.layout_spaced(line, one.height, one.align, anchor, &one.spacing);
            // each line placed as the block was
            let paths = paths.iter().map(|q| q.transformed(&place));
            let ids: Vec<_> = paths.map(|path| c.add(path)).collect();
            for &id in &ids {
                c.set_group(id, Some(group));
            }
            c.set_group_parent(group, around);
            c.set_text(
                group,
                Some(serde_json::to_value(one).expect("params serialize")),
            );
            selected.extend(ids);
        }
        c.select(selected);
        Ok(c.finish())
    }
}

impl Interactive for DrawText {
    /// A click places the anchor (where the text's settings lay it out, when it is turned,
    /// mirrored or stretched).
    fn from_drag(drag: Drag, current: &Params) -> Params {
        Params {
            anchor: {
                let at = current.unplaced(drag.start);
                Xy::new(at.x, at.y)
            },
            ..current.clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use powerwhittle_core::document::EntityId;
    use powerwhittle_core::geometry::Point;
    use powerwhittle_core::testing::{after, rejection};

    powerwhittle_core::contract_tests!(DrawText);

    fn boxes(text: &str) -> Params {
        Params {
            text: text.into(),
            font: "Test Boxes".into(),
            ..Params::default()
        }
    }

    #[test]
    fn text_is_one_selected_group_of_the_asked_height_at_the_anchor() {
        let doc = after::<DrawText>(&boxes("HI"));
        let ids: Vec<EntityId> = doc.selection.iter().copied().collect();
        assert_eq!(ids.len(), 2, "one box per letter");
        assert_eq!(doc.group_members(ids[0]).len(), 2);
        let b = ids
            .iter()
            .map(|id| doc.vectors[id].bounds())
            .reduce(Rect::union)
            .unwrap();
        assert!((b.min.x - 10.0).abs() < 1e-9 && (b.min.y - 10.0).abs() < 1e-9);
        assert!((b.size().y - 10.0).abs() < 1e-9);
    }

    #[test]
    fn selected_text_opens_its_settings_and_is_replaced_when_edited() {
        let mut doc = after::<DrawText>(&boxes("HI"));
        let p = DrawText::initial_params(&doc);
        assert_eq!(p.text, "HI");
        let group = p.replaces.expect("editing that text");
        let edited = Params {
            text: "HIH".into(),
            ..p
        };
        powerwhittle_core::testing::run_on::<DrawText>(&mut doc, &edited);
        let members: Vec<_> = doc
            .vector_groups
            .values()
            .filter(|g| **g == group)
            .collect();
        assert_eq!(
            members.len(),
            3,
            "the old letters went, the new ones joined the group"
        );
        assert_eq!(
            doc.vectors.len(),
            powerwhittle_core::testing::sample_document().vectors.len() + 3
        );
        assert_eq!(doc.texts[&group]["text"], "HIH");
        // deleting the letters takes the text's settings with them, undoably
        let mut c = Change::builder(&doc);
        for id in doc.group_members_of(group) {
            c.remove(id);
        }
        let delete = c.finish();
        let kept = doc.clone();
        doc.apply(&delete).unwrap();
        assert!(
            !doc.texts.contains_key(&group),
            "no settings for vanished text"
        );
        doc.apply(&delete.inverse()).unwrap();
        assert_eq!(doc, kept);
    }

    #[test]
    fn text_in_a_box_fits_the_box_inside_its_margin() {
        let p = Params {
            mode: Mode::TextInABox,
            box_size: Xy::new(100.0, 50.0),
            anchor: Xy::new(0.0, 0.0),
            ..boxes("HI")
        };
        let doc = after::<DrawText>(&p);
        let b = doc
            .selection
            .iter()
            .map(|id| doc.vectors[id].bounds())
            .reduce(Rect::union)
            .unwrap();
        // "HI" is 18 wide by 10 tall: the width fills 80 % of 100, centered in the box
        assert!((b.size().x - 80.0).abs() < 1e-6, "{b:?}");
        assert!((b.center() - powerwhittle_core::geometry::Point::new(50.0, 25.0)).length() < 1e-6);
    }

    #[test]
    fn empty_text_unknown_fonts_and_no_height_are_refused() {
        assert!(rejection::<DrawText>(&boxes(" ")).contains("text"));
        let p = Params {
            font: "No Such Font Anywhere".into(),
            ..boxes("H")
        };
        assert!(rejection::<DrawText>(&p).contains("No Such Font"));
        let p = Params {
            height: 0.0,
            ..boxes("H")
        };
        assert!(rejection::<DrawText>(&p).contains("height"));
    }

    #[test]
    fn a_click_moves_only_the_anchor() {
        let at = Point::new(30.0, 40.0);
        let drag = Drag {
            start: at,
            end: at,
            from_center: false,
            constrain: false,
        };
        let p = DrawText::from_drag(drag, &boxes("H"));
        assert_eq!((p.anchor.x, p.anchor.y), (30.0, 40.0));
        assert_eq!(p.text, "H");
    }

    fn two_lines() -> Document {
        after::<DrawText>(&boxes("HI\nHI"))
    }

    mod break_block {
        use super::*;
        powerwhittle_core::contract_tests!(BreakTextIntoLines, two_lines);
    }

    /// #1170: text turned since it was drawn is laid out, then turned; a click on it, its
    /// green handles and a shape picked for it all go by where it now lies.
    #[test]
    fn turned_text_is_laid_out_turned_and_found_where_it_lies() {
        let turn = DAffine2::from_angle(std::f64::consts::FRAC_PI_2);
        let plain = boxes("HI\nHI");
        let turned = Params {
            placed: Some(powerwhittle_core::text_placement::to_array(&turn)),
            ..plain.clone()
        };
        let (a, b) = (after::<DrawText>(&plain), after::<DrawText>(&turned));
        // the letters alone, not what the document held before
        let letters = |doc: &Document| -> Vec<Path> {
            let group = *doc.texts.keys().next().unwrap();
            (doc.group_members_of(group).iter())
                .map(|id| doc.vectors[id].clone())
                .collect()
        };
        let (mut a, mut b) = (letters(&a), letters(&b));
        for q in &mut a {
            *q = q.transformed(&turn);
        }
        a.sort_by(|x, y| {
            x.start
                .x
                .total_cmp(&y.start.x)
                .then(x.start.y.total_cmp(&y.start.y))
        });
        b.sort_by(|x, y| {
            x.start
                .x
                .total_cmp(&y.start.x)
                .then(x.start.y.total_cmp(&y.start.y))
        });
        assert_eq!(a.len(), b.len());
        for (x, y) in a.iter().zip(&b) {
            assert!(x.start.distance(y.start) < 1e-9, "{x:?} {y:?}");
        }
        let on = |at: Point| turn.transform_point2(at);
        let letters = gap_at(&turned, on(Point::new(19.0, 15.0)), 1.0).unwrap();
        assert_eq!(letters, Some(Gap::Letters { line: 1, index: 0 }));
        let [up, down] = arc_handles(&plain).unwrap();
        assert_eq!(arc_handles(&turned).unwrap(), [on(up), on(down)]);
        assert!(
            turned
                .unplaced(on(Point::new(3.0, 4.0)))
                .distance(Point::new(3.0, 4.0))
                < 1e-12
        );
    }

    /// #1170: a click's reach is a distance on the sheet, however the text is stretched:
    /// on text stretched four times as wide a click 3 mm past the gap misses, and on text
    /// shrunk to a quarter a click 0.9 mm past it still lands.
    #[test]
    fn a_click_reaches_as_far_on_the_sheet_on_stretched_or_shrunk_text() {
        let stretched = |x: f64, y: f64| Params {
            placed: Some(powerwhittle_core::text_placement::to_array(
                &DAffine2::from_scale(Point::new(x, y)),
            )),
            ..boxes("HI\nHI")
        };
        // the test font butts H and I together at x = 20 as laid out; y = 15 is mid-letter
        let wide = stretched(4.0, 1.0);
        assert_eq!(
            gap_at(&wide, Point::new(4.0 * 20.0 + 3.0, 15.0), 1.0),
            Ok(None)
        );
        let hit = gap_at(&wide, Point::new(4.0 * 20.0 + 0.9, 15.0), 1.0);
        assert_eq!(hit, Ok(Some(Gap::Letters { line: 1, index: 0 })));
        let small = stretched(0.25, 0.25);
        let hit = gap_at(&small, Point::new(0.25 * 20.0 + 0.9, 0.25 * 15.0), 1.0);
        assert_eq!(hit, Ok(Some(Gap::Letters { line: 1, index: 0 })));
    }

    /// #1170: on sheared text (turned, then stretched unevenly) a click less than `reach`
    /// from a gap on the sheet still lands in it.
    #[test]
    fn a_click_reaches_as_far_on_the_sheet_on_sheared_text() {
        let shear = DAffine2::from_cols(Point::new(1.0, 0.0), Point::new(1.0, 1.0), Point::ZERO);
        let sheared = Params {
            placed: Some(powerwhittle_core::text_placement::to_array(&shear)),
            ..boxes("HI\nHI")
        };
        // the gap at (20, 15) as laid out is here on the sheet; 0.85 mm from it
        let gap = shear.transform_point2(Point::new(20.0, 15.0));
        let hit = gap_at(&sheared, gap + Point::new(0.6, -0.6), 1.0);
        assert_eq!(hit, Ok(Some(Gap::Letters { line: 1, index: 0 })));
        // and text squashed flat has no gaps to click, rather than a crash
        let flat = Params {
            placed: Some(powerwhittle_core::text_placement::to_array(
                &DAffine2::from_scale(Point::new(1.0, 0.0)),
            )),
            ..boxes("HI\nHI")
        };
        assert!(gap_at(&flat, gap, 1.0).is_ok());
    }

    /// An app that does not know a setting a later one saved still opens the text: it just
    /// leaves that setting out (so an older one makes turned text again unturned).
    #[test]
    fn text_settings_with_one_this_app_does_not_know_still_open() {
        let mut saved = serde_json::to_value(boxes("HI")).unwrap();
        saved["a_later_setting"] = serde_json::json!([1, 2]);
        let p: Params = serde_json::from_value(saved).unwrap();
        assert_eq!(p.text, "HI");
        assert_eq!(
            p.placement(),
            DAffine2::IDENTITY,
            "none saved, none made up"
        );
    }

    #[test]
    fn a_click_falls_between_two_letters_or_two_lines_and_kerning_moves_the_letter_after() {
        let p = boxes("HI\nHI");
        // the boxes font: each letter 8 wide, advanced 9, so the gap sits at x = 19 from
        // the anchor at 10
        let letters = gap_at(&p, Point::new(19.0, 15.0), 1.0).unwrap();
        assert_eq!(letters, Some(Gap::Letters { line: 1, index: 0 }));
        let lines = gap_at(&p, Point::new(15.0, 22.0), 1.0).unwrap();
        assert_eq!(lines, Some(Gap::Lines));
        assert_eq!(gap_at(&p, Point::new(60.0, 60.0), 1.0).unwrap(), None);
        assert_eq!(letter_gaps(&p).unwrap(), [(0, 0), (1, 0)]);
        let mut kerned = p.clone();
        kerned.spacing.kern(1, 0, 4.0);
        let plain = after::<DrawText>(&p);
        let wide = after::<DrawText>(&kerned);
        let width = |doc: &Document| {
            doc.selection
                .iter()
                .map(|id| doc.vectors[id].bounds())
                .reduce(Rect::union)
                .unwrap()
                .size()
                .x
        };
        assert!((width(&wide) - width(&plain) - 4.0).abs() < 1e-9);
    }

    #[test]
    fn breaking_a_block_into_lines_leaves_a_text_per_line_where_each_line_was() {
        let mut doc = two_lines();
        let group = selected_text_group(&doc).unwrap();
        let was: Vec<Rect> = doc
            .selection
            .iter()
            .map(|id| doc.vectors[id].bounds())
            .collect();
        let p = BreakTextIntoLines::initial_params(&doc);
        assert_eq!(p.group, group);
        powerwhittle_core::testing::run_on::<BreakTextIntoLines>(&mut doc, &p);
        assert!(!doc.texts.contains_key(&group), "the block is gone");
        assert_eq!(doc.texts.len(), 2, "a text per line");
        let mut now: Vec<Rect> = doc
            .selection
            .iter()
            .map(|id| doc.vectors[id].bounds())
            .collect();
        let mut was = was;
        let key = |r: &Rect| (r.min.y, r.min.x);
        was.sort_by(|a, b| key(a).partial_cmp(&key(b)).unwrap());
        now.sort_by(|a, b| key(a).partial_cmp(&key(b)).unwrap());
        assert_eq!(now.len(), was.len());
        for (a, b) in now.iter().zip(&was) {
            assert!((a.min - b.min).length() < 1e-9, "{a:?} vs {b:?}");
        }
        let texts: Vec<&str> = doc
            .texts
            .values()
            .filter_map(|t| t["text"].as_str())
            .collect();
        assert_eq!(texts, ["HI", "HI"]);
        let one_line = after::<DrawText>(&boxes("HI"));
        let p = BreakTextIntoLines::initial_params(&one_line);
        assert!(
            BreakTextIntoLines::run(&one_line, &p)
                .unwrap_err()
                .to_string()
                .contains("one line")
        );
    }

    fn bounds_of(doc: &Document) -> Rect {
        doc.selection
            .iter()
            .map(|id| doc.vectors[id].bounds())
            .reduce(Rect::union)
            .unwrap()
    }

    fn in_a_box(text: &str) -> Params {
        Params {
            mode: Mode::TextInABox,
            box_size: Xy::new(100.0, 50.0),
            margin: Margin::None,
            ..boxes(text)
        }
    }

    #[test]
    fn stretching_characters_fills_the_box_height() {
        // "HI" fits the width (18 by 10 into 100 by 80): 100 mm wide, 55.6 tall
        let tall = |v| Params {
            box_size: Xy::new(100.0, 80.0),
            vertical_stretch: v,
            ..in_a_box("HI")
        };
        let plain = bounds_of(&after::<DrawText>(&tall(
            VerticalStretch::NoVerticalStretch,
        )));
        assert!((plain.size().x - 100.0).abs() < 1e-6, "{plain:?}");
        assert!(plain.size().y < 79.0);
        let b = bounds_of(&after::<DrawText>(&tall(
            VerticalStretch::StretchCharactersToFit,
        )));
        assert!(
            (b.size().x - 100.0).abs() < 1e-6 && (b.size().y - 80.0).abs() < 1e-6,
            "{b:?}"
        );
        assert!((b.min.y - 10.0).abs() < 1e-6, "in the box: {b:?}");
    }

    #[test]
    fn stretching_line_space_moves_the_lines_apart_to_the_box_height() {
        let p = Params {
            vertical_stretch: VerticalStretch::StretchLineSpaceToFit,
            ..in_a_box("HI\nHI")
        };
        let doc = after::<DrawText>(&p);
        let b = bounds_of(&doc);
        assert!((b.size().y - 50.0).abs() < 1e-6, "{b:?}");
        // the letters keep their shape: each box as wide as it is tall less 2/10
        let one = doc.vectors[doc.selection.iter().next().unwrap()].bounds();
        assert!((one.size().x / one.size().y - 0.8).abs() < 1e-6, "{one:?}");
    }

    #[test]
    fn horizontal_stretch_fills_the_box_width_three_ways() {
        // "H H" in a flat box fits its height: room at the sides
        let flat = |h| Params {
            box_size: Xy::new(200.0, 10.0),
            horizontal_stretch: h,
            ..in_a_box("H H")
        };
        let plain = bounds_of(&after::<DrawText>(&flat(
            HorizontalStretch::NoHorizontalStretch,
        )));
        assert!(plain.size().x < 100.0, "{plain:?}");
        for h in [
            HorizontalStretch::StretchSpacesBetweenWords,
            HorizontalStretch::StretchKerning,
            HorizontalStretch::StretchCharacterSize,
        ] {
            let doc = after::<DrawText>(&flat(h));
            let b = bounds_of(&doc);
            assert!((b.size().x - 200.0).abs() < 1e-6, "{h:?}: {b:?}");
            assert!((b.size().y - 10.0).abs() < 1e-6, "{h:?}: {b:?}");
            let wide = doc
                .selection
                .iter()
                .map(|id| doc.vectors[id].bounds().size().x)
                .fold(0.0, f64::max);
            // only the character size stretch widens the letters (8 wide at 10 tall)
            assert_eq!(
                wide > 8.5,
                h == HorizontalStretch::StretchCharacterSize,
                "{h:?}"
            );
        }
    }

    #[test]
    fn arched_text_bends_about_its_middle_and_back() {
        let flat = boxes("HIHIH");
        let up = Params {
            arc: 90.0,
            ..flat.clone()
        };
        let b0 = bounds_of(&after::<DrawText>(&flat));
        let doc = after::<DrawText>(&up);
        let b = bounds_of(&doc);
        // the middle letter stays where it was; the ends drop
        assert!((b.max.y - b0.max.y).abs() < 0.5, "{b0:?} {b:?}");
        assert!(b.min.y < b0.min.y - 3.0, "{b:?}");
        let down = bounds_of(&after::<DrawText>(&Params { arc: -90.0, ..flat }));
        assert!(down.max.y > b0.max.y + 3.0 && (down.min.y - b0.min.y).abs() < 0.5);
        // the arc is kept with the text: the form opens on it
        assert!((DrawText::initial_params(&doc).arc - 90.0).abs() < 1e-9);
    }

    #[test]
    fn a_handle_dragged_up_bends_the_text_so_its_middle_rises_that_far() {
        let p = boxes("HIHIH");
        assert_eq!(arc_from_rise(&p, 0.0), 0.0);
        let arc = arc_from_rise(&p, 5.0);
        assert!(arc > 0.0 && (arc_from_rise(&p, -5.0) + arc).abs() < 1e-9);
        // the letters' middles: the middle one 5 above the ends'
        let bent = Params { arc, ..p.clone() };
        let face = font::load("Test Boxes", false, false, "HIHIH").unwrap();
        let mids: Vec<Point> = arched(&face, &bent)
            .iter()
            .map(|q| q.bounds().center())
            .collect();
        let rise = mids[2].y - f64::midpoint(mids[0].y, mids[4].y);
        // the ends' middles sit inside the arc's ends: a little less than the drag
        assert!(rise > 3.0 && rise < 5.0, "{rise}");
        assert!((arc_rise(&bent) - 5.0).abs() < 1e-3);
        let [top, bottom] = arc_handles(&p).unwrap();
        assert!(top.y > 20.0 && bottom.y < 10.0 && (top.x - bottom.x).abs() < 1e-9);
        assert!(arc_handles(&in_a_box("H")).is_none());
    }

    #[test]
    fn arc_rotation_turns_the_arched_text_about_the_arc_centre() {
        let p = Params {
            arc: 60.0,
            arc_rotation: 180.0,
            ..boxes("HIHIH")
        };
        let b = bounds_of(&after::<DrawText>(&p));
        assert!(b.max.y < 10.0, "turned over below the center: {b:?}");
    }
}
