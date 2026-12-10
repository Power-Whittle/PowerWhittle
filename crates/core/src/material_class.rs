//! Material classes: the four kinds of material a hobby router cuts (Wood, Metals,
//! Plastics, Composites). Each class lists its materials by hardness on its own scale, and
//! keeps the default surface speed and cutting energy its materials fall back on
//! ([`crate::material_library::ClassDefaults`]).
//!
//! Before feeds and speeds by material there were six classes, softest first (Composites,
//! Acrylics, Softwoods, Hardwoods, Soft Metals, Hard Metals). Their saved names still load:
//! Acrylics are Plastics, Softwoods and Hardwoods are Wood, Soft Metals are Metals. Hard
//! Metals (steel, titanium) are not cut on a hobby router and have no class now: a name in
//! it is a material nothing is known about, cut with the bit's own feeds.

use crate::document::Units;
use serde::{Deserialize, Serialize};

/// Newtons in a pound of force, for Janka hardness.
const NEWTONS_PER_LBF: f64 = 4.448_222;

/// The kind of material, as the Materials Library groups them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MaterialClass {
    /// Solid wood and plywood, on the Janka scale
    #[serde(alias = "softwoods", alias = "hardwoods")]
    Wood,
    /// The soft metals a router can cut: aluminium, brass, copper (Brinell)
    #[serde(alias = "soft_metals")]
    Metals,
    /// Nylon, PLA, PETG, HDPE, ABS, acrylic, polycarbonate (Shore D)
    #[serde(alias = "acrylics")]
    Plastics,
    /// MDF, foam, fibreglass (G10), phenolic, carbon fibre
    Composites,
}

/// The six classes saved before feeds and speeds by material, by their saved names: what
/// each is now (`None` for Hard Metals, which has no class).
pub const OLD_CLASSES: [(&str, Option<MaterialClass>); 6] = [
    (
        "Composites, MDF, Foam, Plastic",
        Some(MaterialClass::Composites),
    ),
    ("Acrylics", Some(MaterialClass::Plastics)),
    ("Softwoods", Some(MaterialClass::Wood)),
    ("Hardwoods", Some(MaterialClass::Wood)),
    ("Soft Metals", Some(MaterialClass::Metals)),
    ("Hard Metals", None),
];

impl MaterialClass {
    /// In the order the Materials Library shows them: Wood first, as most jobs are wood.
    pub const ALL: [Self; 4] = [Self::Wood, Self::Metals, Self::Plastics, Self::Composites];

    /// Its name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Wood => "Wood",
            Self::Metals => "Metals",
            Self::Plastics => "Plastics",
            Self::Composites => "Composites",
        }
    }

    /// Its number in the list, 1 for Wood.
    pub fn number(self) -> usize {
        Self::ALL
            .iter()
            .position(|c| *c == self)
            .map_or(0, |i| i + 1)
    }

    /// The hardness scale its materials are listed on, as shown in `units`: Janka is a force,
    /// so it reads in newtons in a metric job. The other scales are the same everywhere.
    pub fn scale(self, units: Units) -> &'static str {
        match (self, units) {
            (Self::Wood, Units::Mm) => "Janka (N)",
            (Self::Wood, Units::Inch) => "Janka (lbf)",
            (Self::Metals, _) => "Brinell (HB)",
            (Self::Plastics, _) => "Shore D",
            (Self::Composites, _) => "Rockwell M",
        }
    }

    /// The hardness kept (Janka in lbf) in one of what [`Self::scale`] shows.
    pub fn hardness_per(self, units: Units) -> f64 {
        match (self, units) {
            (Self::Wood, Units::Mm) => 1.0 / NEWTONS_PER_LBF,
            _ => 1.0,
        }
    }

    /// `hardness` as [`Self::scale`] shows it, to a whole number where it is converted.
    pub fn hardness_shown(self, hardness: f64, units: Units) -> String {
        let per = self.hardness_per(units);
        if (per - 1.0).abs() < f64::EPSILON {
            hardness.to_string()
        } else {
            format!("{:.0}", hardness / per)
        }
    }

    /// The class whose name is exactly `name`, whatever the case: one of the four, or one
    /// of the six old ones it became. `None` for any other name, Hard Metals included.
    pub fn named(name: &str) -> Option<Self> {
        let name = name.trim();
        Self::ALL
            .into_iter()
            .find(|c| c.name().eq_ignore_ascii_case(name))
            .or_else(|| {
                OLD_CLASSES
                    .iter()
                    .find(|(n, _)| n.eq_ignore_ascii_case(name))
                    .and_then(|(_, class)| *class)
            })
    }

    /// The class named `name`: a class's own name (one of the six old ones too), or a
    /// material known to be in one (`Maple`, `HDU Foam`, `6061 Aluminium`), whatever the
    /// case. `None` for a material it does not know, and for steel and titanium, which a
    /// hobby router does not cut.
    pub fn of(name: &str) -> Option<Self> {
        let lower = name.trim().to_lowercase();
        if lower.is_empty() {
            return None;
        }
        if let Some(class) = Self::ALL.iter().find(|c| c.name().to_lowercase() == lower) {
            return Some(*class);
        }
        if let Some((_, class)) = OLD_CLASSES.iter().find(|(n, _)| n.to_lowercase() == lower) {
            return *class;
        }
        let has = |words: &[&str]| words.iter().any(|w| lower.contains(w));
        // short names only as whole words: "abs" is not in "absorbent"
        let word = |words: &[&str]| {
            lower
                .split(|c: char| !c.is_alphanumeric())
                .any(|w| words.contains(&w))
        };
        // a sheet of wood plies: wood, whatever faces it
        if has(&["plywood", "ply wood"]) {
            return Some(Self::Wood);
        }
        // metals a router must not be set to cut as aluminium
        if has(&["steel", "titanium", "inconel", "iron "]) || word(&["iron"]) {
            return None;
        }
        if has(&["alumin", "brass", "copper", "bronze", "metal"]) {
            return Some(Self::Metals);
        }
        // composites before plastics: "carbon fibre" is not a plastic, "fibreglass" holds
        // "glass"
        if has(&[
            "mdf",
            "foam",
            "hdu",
            "fibreglass",
            "fiberglass",
            "g10",
            "g-10",
            "fr4",
            "phenolic",
            "carbon fib",
            "composite",
            "laminate",
            "particle",
            "corian",
            "wax",
        ]) {
            return Some(Self::Composites);
        }
        if has(&[
            "acrylic",
            "perspex",
            "plexiglas",
            "pmma",
            "polycarbonate",
            "nylon",
            "hdpe",
            "uhmw",
            "petg",
            "pvc",
            "delrin",
            "acetal",
            "plastic",
            "polyprop",
        ]) || word(&["pla", "abs", "pom", "pc", "pe", "pp"])
        {
            return Some(Self::Plastics);
        }
        if has(&[
            "wood", "maple", "oak", "walnut", "cherry", "mahogany", "ash", "beech", "birch",
            "hickory", "teak", "jatoba", "padauk", "wenge", "poplar", "pine", "bass", "cedar",
            "spruce", "fir", "balsa", "redwood", "alder",
        ]) {
            return Some(Self::Wood);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn materials_fall_in_the_four_classes() {
        use MaterialClass::{Composites, Metals, Plastics, Wood};
        let of = MaterialClass::of;
        for m in [
            "Pine",
            "Basswood",
            "Birch Plywood",
            "Hard Maple",
            "Ironwood",
            "WOOD",
        ] {
            assert_eq!(of(m), Some(Wood), "{m}");
        }
        for m in ["Aluminium 6061", "6061 aluminum", "Brass", "Copper"] {
            assert_eq!(of(m), Some(Metals), "{m}");
        }
        for m in [
            "Cast Acrylic",
            "Nylon 6",
            "PLA",
            "PETG",
            "HDPE",
            "ABS",
            "Polycarbonate",
        ] {
            assert_eq!(of(m), Some(Plastics), "{m}");
        }
        for m in [
            "MDF",
            "HDU Foam",
            "Fibreglass (G10)",
            "Phenolic",
            "Carbon Fibre",
        ] {
            assert_eq!(of(m), Some(Composites), "{m}");
        }
        assert_eq!(of("Absorbent board"), None, "abs only as a word");
        assert_eq!(of("Unobtainium"), None);
        assert_eq!(of(""), None);
    }

    #[test]
    fn the_six_old_class_names_still_load_and_hard_metals_has_no_class() {
        use MaterialClass::{Composites, Metals, Plastics, Wood};
        let of = MaterialClass::of;
        assert_eq!(of("Hardwoods"), Some(Wood));
        assert_eq!(of("softwoods"), Some(Wood));
        assert_eq!(of("Acrylics"), Some(Plastics));
        assert_eq!(of("Soft Metals"), Some(Metals));
        assert_eq!(of("Composites, MDF, Foam, Plastic"), Some(Composites));
        assert_eq!(of("Hard Metals"), None);
        assert_eq!(of("Mild Steel"), None);
        assert_eq!(of("Titanium Grade 5"), None);
        // as saved in a file
        let load = |s: &str| serde_json::from_str::<MaterialClass>(s).unwrap();
        assert_eq!(load("\"hardwoods\""), Wood);
        assert_eq!(load("\"softwoods\""), Wood);
        assert_eq!(load("\"acrylics\""), Plastics);
        assert_eq!(load("\"soft_metals\""), Metals);
        assert_eq!(load("\"composites\""), Composites);
        assert!(serde_json::from_str::<MaterialClass>("\"hard_metals\"").is_err());
    }

    #[test]
    fn wood_reads_in_newtons_in_a_metric_job_and_the_rest_stay() {
        use MaterialClass::{Metals, Wood};
        assert_eq!(Wood.scale(Units::Mm), "Janka (N)");
        assert_eq!(Wood.hardness_shown(1450.0, Units::Mm), "6450");
        assert_eq!(Wood.scale(Units::Inch), "Janka (lbf)");
        assert_eq!(Wood.hardness_shown(1450.0, Units::Inch), "1450");
        for units in [Units::Mm, Units::Inch] {
            assert_eq!(Metals.hardness_shown(95.0, units), "95");
            for class in MaterialClass::ALL {
                let per = class.hardness_per(units);
                assert!((1450.0 / per * per - 1450.0).abs() < 1e-9);
            }
        }
    }
}
