//! The Cut List Optimizer's answer, as PowerWhittle reads it: what is cut from each sheet, on
//! the table saw and on the CNC, in what order. Lengths are mm; a sheet's length runs along X.

use serde::Deserialize;

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Plan {
    pub sheets: Vec<Sheet>,
    pub unplaced: Vec<Unplaced>,
    pub notes: Vec<Note>,
    pub total_cuts: u32,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Size {
    pub length: f64,
    pub width: f64,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub length: f64,
    pub width: f64,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Route {
    #[default]
    Saw,
    Cnc,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Placement {
    pub piece: String,
    pub copy: u32,
    pub at: Rect,
    pub turned: bool,
    pub cut: Size,
    pub route: Route,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Cut {
    pub order: u32,
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Blank {
    pub label: String,
    pub at: Rect,
    pub parts: Vec<Placement>,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Grain {
    Length,
    Width,
    #[default]
    None,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Sheet {
    pub stock: String,
    pub number: u32,
    pub size: Size,
    pub grain: Grain,
    pub pieces: Vec<Placement>,
    pub blanks: Vec<Blank>,
    pub cuts: Vec<Cut>,
    pub offcuts: Vec<Rect>,
    pub waste: f64,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    NoStock,
    TooBigForStock,
    OutOfStock,
    TooBigForBed,
    NoSize,
    /// A reason a newer add-on gives that this PowerWhittle does not know.
    #[serde(other)]
    Other,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Unplaced {
    pub piece: String,
    pub copy: u32,
    pub reason: Reason,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Note {
    ShapedOnSaw {
        piece: String,
    },
    NoBed,
    /// A note a newer add-on gives that this PowerWhittle does not know.
    #[serde(other)]
    Other,
}

impl Plan {
    /// Every blank in sheet order, with the sheet it is cut from.
    pub fn blanks(&self) -> impl Iterator<Item = (&Sheet, &Blank)> {
        self.sheets
            .iter()
            .flat_map(|s| s.blanks.iter().map(move |b| (s, b)))
    }

    /// How many copies were placed, on the saw and on blanks.
    pub fn placed(&self) -> usize {
        self.sheets
            .iter()
            .map(|s| s.pieces.len() + s.blanks.iter().map(|b| b.parts.len()).sum::<usize>())
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the add-on (format 1) writes for a small job.
    const ANSWER: &str = r#"{"sheets":[{"stock":"s1","number":1,
        "size":{"length":2440.0,"width":1220.0},"grain":"length",
        "pieces":[{"piece":"p1","copy":1,"at":{"x":0.0,"y":0.0,"length":600.0,"width":300.0},
                   "turned":false,"cut":{"length":600.0,"width":300.0},"route":"saw"}],
        "blanks":[{"label":"A","at":{"x":0.0,"y":303.0,"length":724.0,"width":200.0},
                   "parts":[{"piece":"p2","copy":1,"at":{"x":12.0,"y":12.0,"length":700.0,"width":150.0},
                   "turned":false,"cut":{"length":700.0,"width":150.0},"route":"cnc"}]}],
        "cuts":[{"order":1,"x1":0.0,"y1":300.0,"x2":2440.0,"y2":300.0}],
        "offcuts":[],"waste":0.1}],
        "unplaced":[{"piece":"p3","copy":2,"reason":"too_big_for_bed"},
                    {"piece":"p4","copy":1,"reason":"something_new"}],
        "notes":[{"kind":"shaped_on_saw","piece":"p5"},{"kind":"no_bed"},{"kind":"new_kind"}],
        "total_cuts":1}"#;

    #[test]
    fn reads_the_add_ons_answer() {
        let plan: Plan = serde_json::from_str(ANSWER).unwrap();
        assert_eq!(plan.sheets.len(), 1);
        assert_eq!(plan.placed(), 2);
        assert_eq!(plan.blanks().next().unwrap().1.label, "A");
        assert_eq!(plan.unplaced[0].reason, Reason::TooBigForBed);
        assert_eq!(plan.unplaced[1].reason, Reason::Other);
        assert_eq!(
            plan.notes,
            vec![
                Note::ShapedOnSaw { piece: "p5".into() },
                Note::NoBed,
                Note::Other
            ]
        );
    }
}
