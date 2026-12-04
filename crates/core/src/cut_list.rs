//! The Cut List Optimizer's cut list, kept with the job: the pieces and the stock they come
//! from, in millimetres like the rest of the document. The settings that are the same for
//! every job (kerf, bit, margins, cut preference) are the add-on's settings, kept with the
//! options ([`CutSettings`]).
//!
//! Field names and values match what the Cut List Optimizer add-on reads, so a request is
//! these structures as they are.

pub mod areas;
pub mod plan;
pub mod slab;

pub use areas::{Area, AreaKind, AreaShape, SheetPhoto};
pub use slab::{Measure, Slab};

use serde::{Deserialize, Serialize};

/// The job's cut list (Gadgets ▸ Cut List Optimizer).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CutList {
    pub pieces: Vec<CutPiece>,
    pub stock: Vec<CutStock>,
    /// The names of the sheets Send to Job made, so sending again updates them in place.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sent: Vec<String>,
    /// The plan Send to Job last put into the job, for the Job Sheet's Cut List section.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan: Option<plan::Plan>,
}

impl CutList {
    pub fn is_empty(&self) -> bool {
        self.pieces.is_empty()
            && self.stock.is_empty()
            && self.sent.is_empty()
            && self.plan.is_none()
    }

    /// An id no piece or stock line has yet: `prefix` and a number.
    pub fn new_id(&self, prefix: &str) -> String {
        let taken = |id: &str| {
            self.pieces.iter().any(|p| p.id == id) || self.stock.iter().any(|s| s.id == id)
        };
        // one more number than there are lines always has a free one among them
        let lines = self.pieces.len() + self.stock.len();
        (1..=lines + 1)
            .map(|n| format!("{prefix}{n}"))
            .find(|id| !taken(id))
            .expect("one of lines + 1 numbers is free")
    }

    /// The stock line `i` as one sheet of its own, for a photo or areas of that one sheet: a
    /// line of several (or as many as needed) gives one of them up to a new line just after
    /// it, which keeps its photo and areas. Returns the line to change.
    pub fn own_sheet(&mut self, i: usize) -> usize {
        if self.stock[i].count == 1 {
            return i;
        }
        let id = self.new_id("s");
        let line = &mut self.stock[i];
        if line.count > 1 {
            line.count -= 1;
        }
        let own = CutStock {
            id,
            count: 1,
            ..line.clone()
        };
        line.areas.clear();
        line.photo = None;
        self.stock.insert(i + 1, own);
        i + 1
    }
}

/// A line of the cut list: `qty` copies of one piece.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CutPiece {
    pub id: String,
    pub name: String,
    pub qty: u32,
    /// The long way as typed, mm.
    pub length: f64,
    pub width: f64,
    pub material: String,
    pub thickness: f64,
    pub grain: PieceGrain,
    pub size_is: SizeIs,
    pub banding: Banding,
    pub cut_on: CutOn,
    /// Not a plain rectangle, or has toolpaths: only the router can finish it.
    pub shaped: bool,
    /// The shape this piece was taken from (Add Selected Shapes), by one of its vectors' ids:
    /// its size follows the shape's. `None` for a typed or imported piece.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shape: Option<u64>,
}

impl Default for CutPiece {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            qty: 1,
            length: 0.0,
            width: 0.0,
            material: String::new(),
            thickness: 0.0,
            grain: PieceGrain::Either,
            size_is: SizeIs::Finished,
            banding: Banding::default(),
            cut_on: CutOn::Preference,
            shaped: false,
            shape: None,
        }
    }
}

/// Which way the material's grain must run on a piece.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PieceGrain {
    Length,
    Width,
    #[default]
    Either,
}

/// Whether a piece's size is the size wanted at the end, or the size to cut.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SizeIs {
    #[default]
    Finished,
    Cut,
}

/// Edge banding on each edge, mm, 0 for none: the two long edges, then the two ends.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Banding {
    pub long: [f64; 2],
    pub end: [f64; 2],
}

impl Banding {
    pub fn is_none(&self) -> bool {
        self.long.iter().chain(&self.end).all(|t| *t <= 0.0)
    }
}

/// Where one piece is cut.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CutOn {
    Saw,
    Cnc,
    /// The add-on's Cut preference decides.
    #[default]
    Preference,
}

/// Sheets or boards the person has for this job.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CutStock {
    pub id: String,
    pub material: String,
    pub thickness: f64,
    pub length: f64,
    pub width: f64,
    /// How many; 0 means as many as needed.
    pub count: u32,
    pub grain: StockGrain,
    /// The preset it was picked from, by its name ("4 × 8 ft"); empty when typed.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub preset: String,
    /// Places on this one sheet to work around (a knot, a figure to save).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub areas: Vec<Area>,
    /// A photo of this sheet, to draw the areas on; kept with the cut list only, never sent to
    /// the add-on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo: Option<SheetPhoto>,
    /// A slab's edge, trimmed, sheet millimetres from its corner (Y up): nothing is placed
    /// outside it. Empty for a sheet.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub outline: Vec<[f64; 2]>,
    /// How a slab line was made from its photo; kept with the cut list only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slab: Option<Slab>,
}

impl CutStock {
    /// Sizes a slab line from its slab and photo: its length and width, its outline and its
    /// photo fitted to it. Until the edge is checked and in use, and the slab has a size, the
    /// line has no outline.
    pub fn apply_slab(&mut self) {
        let (Some(slab), Some(photo)) = (&self.slab, &mut self.photo) else {
            return;
        };
        if !slab.accepted {
            self.outline.clear();
            return;
        }
        let Some(shaped) = slab.shaped(photo.pixels) else {
            return;
        };
        self.length = shaped.length;
        self.width = shaped.width;
        self.outline = shaped.outline;
        self.count = 1;
        photo.corners = shaped.corners;
        photo.shift = [0.0, 0.0];
        photo.scale = 1.0;
        photo.angle = 0.0;
    }
}

impl Default for CutStock {
    fn default() -> Self {
        Self {
            id: String::new(),
            material: String::new(),
            thickness: 0.0,
            length: 0.0,
            width: 0.0,
            count: 0,
            grain: StockGrain::Length,
            preset: String::new(),
            areas: Vec::new(),
            photo: None,
            outline: Vec::new(),
            slab: None,
        }
    }
}

/// Which way the stock's grain runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StockGrain {
    /// Down the sheet's length (most plywood).
    #[default]
    Length,
    Width,
    /// MDF, hardboard and the like.
    None,
}

/// The Cut List Optimizer's settings, the same for every job.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CutSettings {
    pub preference: Preference,
    /// Goals ticked, in priority order.
    pub optimize_for: Vec<Goal>,
    pub saw_kerf: f64,
    /// The gap left between CNC parts. `None`: the diameter of the job's Profile bit, or
    /// 1/4 in when there is none.
    pub bit_diameter: Option<f64>,
    pub edge_trim: f64,
    pub clamp_margin: f64,
    pub extra_for_trimming: f64,
    pub min_offcut: f64,
    /// Kept clear round every area on a sheet, on top of the area.
    pub area_margin: f64,
    pub add_pieces: AddPieces,
    /// The units the window, the plan and its printout show lengths in.
    pub units: ShowUnits,
}

/// Which units the Cut List Optimizer shows lengths in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShowUnits {
    /// Whatever the job is in.
    Job,
    #[default]
    Inch,
    Mm,
}

impl ShowUnits {
    /// The units to show in a job that is in `job`.
    pub fn resolve(self, job: crate::document::Units) -> crate::document::Units {
        use crate::document::Units;
        match self {
            Self::Job => job,
            Self::Inch => Units::Inch,
            Self::Mm => Units::Mm,
        }
    }
}

impl Default for CutSettings {
    fn default() -> Self {
        Self {
            preference: Preference::Either,
            optimize_for: vec![Goal::LeastWaste],
            saw_kerf: 3.175,
            bit_diameter: None,
            edge_trim: 0.0,
            clamp_margin: 12.7,
            extra_for_trimming: 0.0,
            min_offcut: 304.8,
            area_margin: 6.35,
            add_pieces: AddPieces::WhenSent,
            units: ShowUnits::default(),
        }
    }
}

/// Cut preference.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Preference {
    #[default]
    Either,
    PreferSaw,
    CncOnly,
    SawOnly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Goal {
    LeastWaste,
    FewestCuts,
    FewestSheets,
}

/// When pieces go into the drawing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AddPieces {
    /// Only on Send to Job.
    #[default]
    WhenSent,
    /// As each piece is added.
    StraightAway,
}

/// A plywood sheet size most stores carry.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Preset {
    /// As stores name it ("4 × 8 ft").
    pub name: &'static str,
    /// Its real size, mm.
    pub length: f64,
    pub width: f64,
}

const FT: f64 = 304.8;

const fn sheet(name: &'static str, length: f64, width: f64) -> Preset {
    Preset {
        name,
        length,
        width,
    }
}

/// The plywood basics: a full sheet and the part sheets stores cut it into.
pub fn presets() -> &'static [Preset] {
    static PRESETS: std::sync::OnceLock<Vec<Preset>> = std::sync::OnceLock::new();
    PRESETS.get_or_init(make_presets)
}

fn make_presets() -> Vec<Preset> {
    vec![
        sheet("4 × 8 ft", 8.0 * FT, 4.0 * FT),
        sheet("4 × 4 ft", 4.0 * FT, 4.0 * FT),
        sheet("2 × 4 ft", 4.0 * FT, 2.0 * FT),
        sheet("2 × 2 ft", 2.0 * FT, 2.0 * FT),
    ]
}

/// A length as a shop tape reads it, without its unit: `11 3/4` in inches (nearest 1/16),
/// `298.5` in millimetres (to the tenth, no `.0`).
pub fn shop(mm: f64, units: crate::document::Units) -> String {
    match units {
        crate::document::Units::Mm => {
            let tenths = (mm * 10.0).round() / 10.0;
            if (tenths - tenths.round()).abs() < 1e-9 {
                format!("{}", tenths.round())
            } else {
                format!("{tenths:.1}")
            }
        }
        crate::document::Units::Inch => {
            let sixteenths = sixteenths_of(mm);
            let whole = sixteenths / 16;
            let mut num = sixteenths % 16;
            let mut den = 16;
            while num > 0 && num % 2 == 0 {
                num /= 2;
                den /= 2;
            }
            match (whole, num) {
                (_, 0) => whole.to_string(),
                (0, _) => format!("{num}/{den}"),
                _ => format!("{whole} {num}/{den}"),
            }
        }
    }
}

/// A length in whole sixteenths of an inch; a shop length is far inside `i64`.
#[allow(clippy::cast_possible_truncation)]
fn sixteenths_of(mm: f64) -> i64 {
    (mm / 25.4 * 16.0).round() as i64
}

impl CutStock {
    /// What the stock is called: its material, then its store size or its own size.
    pub fn title(&self, units: crate::document::Units) -> String {
        let size = if self.preset.is_empty() {
            shop_size(self.length, self.width, units)
        } else {
            self.preset.clone()
        };
        if self.material.is_empty() {
            size
        } else {
            format!("{} {size}", self.material)
        }
    }
}

/// `length × width` as [`shop`] reads them.
pub fn shop_size(length: f64, width: f64, units: crate::document::Units) -> String {
    format!("{} × {}", shop(length, units), shop(width, units))
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_slab_line_takes_its_size_and_edge_once_the_edge_is_in_use() {
        let mut s = CutStock {
            count: 3,
            photo: Some(SheetPhoto {
                pixels: [600, 400],
                ..SheetPhoto::default()
            }),
            slab: Some(Slab {
                edge: vec![
                    [100.0, 100.0],
                    [500.0, 100.0],
                    [500.0, 300.0],
                    [100.0, 300.0],
                ],
                overall: [1000.0, 500.0],
                bark: 10.0,
                ..Slab::default()
            }),
            ..CutStock::default()
        };
        s.apply_slab();
        assert!(
            s.outline.is_empty() && s.length == 0.0,
            "a guide only until it is in use"
        );
        s.slab.as_mut().unwrap().accepted = true;
        s.apply_slab();
        assert_eq!((s.length, s.width, s.count), (1000.0, 500.0, 1));
        assert_eq!(s.outline.len(), 4);
        assert!(
            s.outline
                .iter()
                .all(|[x, y]| (10.0..=990.0).contains(x) && (10.0..=490.0).contains(y))
        );
        assert_eq!(s.photo.unwrap().corners[2], [500.0 / 600.0, 100.0 / 400.0]);
    }

    #[test]
    fn a_line_of_several_sheets_gives_one_up_for_its_own_areas() {
        use super::{CutList, CutStock};
        let mut list = CutList {
            stock: vec![CutStock {
                id: "s1".into(),
                count: 3,
                length: 2440.0,
                ..CutStock::default()
            }],
            ..CutList::default()
        };
        let own = list.own_sheet(0);
        assert_eq!((own, list.stock[0].count, list.stock[1].count), (1, 2, 1));
        assert_eq!(list.stock[1].length, 2440.0);
        assert_ne!(list.stock[1].id, list.stock[0].id);
        // a line of one is its own already; as many as needed stays so
        assert_eq!(list.own_sheet(1), 1);
        list.stock[0].count = 0;
        assert_eq!(list.own_sheet(0), 1);
        assert_eq!((list.stock[0].count, list.stock.len()), (0, 3));
    }

    #[test]
    fn inches_read_to_the_nearest_sixteenth() {
        assert_eq!(shop(11.75 * 25.4, crate::document::Units::Inch), "11 3/4");
        assert_eq!(shop(0.5 * 25.4, crate::document::Units::Inch), "1/2");
        assert_eq!(shop(24.0 * 25.4, crate::document::Units::Inch), "24");
        assert_eq!(shop(5.5625 * 25.4, crate::document::Units::Inch), "5 9/16");
        // 1/32 over rounds to the nearest sixteenth
        assert_eq!(
            shop(
                (3.0 + 1.0 / 32.0 - 0.001) * 25.4,
                crate::document::Units::Inch
            ),
            "3"
        );
    }

    #[test]
    fn millimetres_read_to_the_tenth() {
        assert_eq!(shop(762.0, crate::document::Units::Mm), "762");
        assert_eq!(shop(298.45, crate::document::Units::Mm), "298.5");
        assert_eq!(
            shop_size(600.0, 300.0, crate::document::Units::Mm),
            "600 × 300"
        );
    }

    use super::*;

    #[test]
    fn a_four_by_eight_is_its_real_size() {
        let p = presets();
        let s = p.iter().find(|p| p.name == "4 × 8 ft").unwrap();
        assert!((s.length - 2438.4).abs() < 1e-9 && (s.width - 1219.2).abs() < 1e-9);
    }

    #[test]
    fn the_store_sizes_are_the_plywood_basics_only() {
        let names: Vec<_> = presets().iter().map(|p| p.name).collect();
        assert_eq!(names, ["4 × 8 ft", "4 × 4 ft", "2 × 4 ft", "2 × 2 ft"]);
    }

    #[test]
    fn the_units_shown_follow_the_choice_or_the_job() {
        use crate::document::Units;
        assert_eq!(CutSettings::default().units, ShowUnits::Inch);
        assert_eq!(ShowUnits::Job.resolve(Units::Mm), Units::Mm);
        assert_eq!(ShowUnits::Inch.resolve(Units::Mm), Units::Inch);
        assert_eq!(ShowUnits::Mm.resolve(Units::Inch), Units::Mm);
    }

    #[test]
    fn new_ids_never_repeat() {
        let mut list = CutList::default();
        let a = list.new_id("p");
        list.pieces.push(CutPiece {
            id: a.clone(),
            ..CutPiece::default()
        });
        assert_ne!(list.new_id("p"), a);
    }

    #[test]
    fn an_old_job_without_a_cut_list_reads() {
        let list: CutList = serde_json::from_str("{}").unwrap();
        assert!(list.is_empty());
    }
}
