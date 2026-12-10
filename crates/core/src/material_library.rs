//! The Materials Library: the materials jobs are cut from, each in a class
//! ([`MaterialClass`]) with how hard it is, its surface speed, chip factor and cutting energy,
//! and each class's defaults for the materials that give none. One set for every machine.
//! Kept like the Bit Library: a starter list, and the user's own materials added to it.
//!
//! The starter numbers are samples that lean safe (slow), not measured data: every one is
//! editable, and the cut-result nudges ([`crate::feeds_speeds::ChipNudge`]) tune a bit to a
//! material from real cuts.

use crate::feeds_speeds::{MaterialCut, Pick, Recommendation, Setting, SpindleLimits};
use crate::material_class::MaterialClass;
use crate::toolpath::{CuttingData, Tool, ToolShape};
use serde::{Deserialize, Serialize};

/// The library file's layout: 2 since feeds and speeds by material (four classes). A file
/// without it is from before, and is read by [`MaterialLibrary::from_json`]'s migration.
pub const LIBRARY_VERSION: u32 = 2;

/// One material.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Material {
    pub name: String,
    pub class: MaterialClass,
    /// How hard it is, on its class's scale ([`MaterialClass::scale`]); 0 if not known
    #[serde(default)]
    pub hardness: f64,
    /// Surface speed, feet per minute at the bit's edge; `None` for its class's default
    /// placed by its hardness
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sfm: Option<f64>,
    /// What a bit's target chip load is multiplied by for it (1 for wood)
    #[serde(default = "one")]
    pub chip_factor: f64,
    /// Energy to cut a cubic millimetre, J/mm³; `None` for its class's default
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub energy: Option<f64>,
    /// Added by the user, not one of the starter materials
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub custom: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub notes: String,
}

fn one() -> f64 {
    1.0
}

fn default_margin() -> f64 {
    0.03
}

impl Material {
    /// A custom material in `class` with only its name: everything else from the class.
    pub fn custom(name: &str, class: MaterialClass) -> Self {
        Self {
            name: name.to_owned(),
            class,
            hardness: 0.0,
            sfm: None,
            chip_factor: 1.0,
            energy: None,
            custom: true,
            notes: String::new(),
        }
    }
}

/// A class's defaults, for its materials that give no surface speed or cutting energy of
/// their own: each at the class's softest and hardest, a material between them placed by its
/// hardness.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClassDefaults {
    pub class: MaterialClass,
    /// ft/min at the softest, then the hardest
    pub sfm: [f64; 2],
    /// J/mm³ at the softest, then the hardest
    pub energy: [f64; 2],
}

impl ClassDefaults {
    /// The starter defaults. Samples leaning slow; the wood cutting energies especially
    /// are guesses.
    pub fn starter(class: MaterialClass) -> Self {
        let (sfm, energy) = match class {
            MaterialClass::Wood => ([1200.0, 700.0], [0.005, 0.03]),
            MaterialClass::Metals => ([350.0, 500.0], [1.4, 0.8]),
            MaterialClass::Plastics => ([800.0, 500.0], [0.04, 0.1]),
            MaterialClass::Composites => ([1000.0, 400.0], [0.01, 0.15]),
        };
        Self { class, sfm, energy }
    }

    fn starter_all() -> Vec<Self> {
        MaterialClass::ALL.into_iter().map(Self::starter).collect()
    }
}

/// The library: every material, each class's defaults, and the safety margin.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MaterialLibrary {
    #[serde(default)]
    pub version: u32,
    pub materials: Vec<Material>,
    #[serde(default = "ClassDefaults::starter_all")]
    pub classes: Vec<ClassDefaults>,
    /// The share the spindle speed is lowered by at the end (0.03 for 3%), the feed kept
    #[serde(default = "default_margin")]
    pub rpm_margin: f64,
    /// Materials from before the four classes that fit none of them (steel, titanium), kept
    /// as they were saved so nothing is lost; not shown and not cut with
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub retired: Vec<serde_json::Value>,
}

impl Default for MaterialLibrary {
    fn default() -> Self {
        Self {
            version: LIBRARY_VERSION,
            materials: vec![],
            classes: ClassDefaults::starter_all(),
            rpm_margin: default_margin(),
            retired: vec![],
        }
    }
}

/// A starter material: class, name, hardness (0 not known), surface speed (0 for the
/// class's), chip factor, cutting energy (0 for the class's). Hardnesses are typical
/// published figures, approximate: stock varies.
type Starter = (MaterialClass, &'static str, f64, f64, f64, f64);

const STARTER: &[Starter] = {
    use MaterialClass::{Composites, Metals, Plastics, Wood};
    &[
        (Wood, "Balsa", 100.0, 0.0, 1.0, 0.0),
        (Wood, "Western Red Cedar", 350.0, 0.0, 1.0, 0.0),
        (Wood, "Eastern White Pine", 380.0, 0.0, 1.0, 0.0),
        (Wood, "Basswood", 410.0, 0.0, 1.0, 0.0),
        (Wood, "Spruce", 510.0, 0.0, 1.0, 0.0),
        (Wood, "Poplar", 540.0, 0.0, 1.0, 0.0),
        (Wood, "Birch Plywood", 600.0, 0.0, 1.0, 0.0),
        (Wood, "Douglas Fir", 660.0, 0.0, 1.0, 0.0),
        (Wood, "Southern Yellow Pine", 690.0, 0.0, 1.0, 0.0),
        (Wood, "Mahogany", 800.0, 0.0, 1.0, 0.0),
        (Wood, "Cherry", 950.0, 0.0, 1.0, 0.0),
        (Wood, "Walnut", 1010.0, 0.0, 1.0, 0.0),
        (Wood, "Red Oak", 1290.0, 0.0, 1.0, 0.0),
        (Wood, "Ash", 1320.0, 0.0, 1.0, 0.0),
        (Wood, "White Oak", 1360.0, 0.0, 1.0, 0.0),
        (Wood, "Hard Maple", 1450.0, 0.0, 1.0, 0.0),
        (Wood, "Hickory", 1820.0, 0.0, 1.0, 0.0),
        (Wood, "Jatoba", 2690.0, 0.0, 1.0, 0.0),
        (Wood, "Ironwood", 3260.0, 0.0, 1.0, 0.0),
        (Metals, "Copper", 50.0, 350.0, 0.3, 1.4),
        (Metals, "Brass", 80.0, 500.0, 0.4, 1.0),
        (Metals, "Aluminium 6061", 95.0, 500.0, 0.4, 0.7),
        (Metals, "Aluminium 7075", 150.0, 500.0, 0.35, 0.8),
        (Plastics, "HDPE", 62.0, 0.0, 1.2, 0.0),
        (Plastics, "PETG", 74.0, 0.0, 1.0, 0.0),
        (Plastics, "ABS", 76.0, 0.0, 1.0, 0.0),
        (Plastics, "Nylon", 80.0, 0.0, 0.9, 0.0),
        (Plastics, "PLA", 83.0, 0.0, 0.9, 0.0),
        (Plastics, "Polycarbonate", 85.0, 0.0, 0.8, 0.0),
        (Plastics, "Cast Acrylic", 90.0, 0.0, 0.8, 0.0),
        (Composites, "HDU Foam", 0.0, 1000.0, 1.2, 0.002),
        (Composites, "MDF", 0.0, 900.0, 1.0, 0.02),
        (Composites, "Phenolic", 0.0, 600.0, 0.7, 0.1),
        (Composites, "Fibreglass (G10)", 0.0, 400.0, 0.6, 0.15),
        (Composites, "Carbon Fibre", 0.0, 400.0, 0.6, 0.15),
    ]
};

/// The starter materials of the six-class library (before [`LIBRARY_VERSION`] 2), by name
/// and hardness: a saved row still so is the starter's, replaced by the new starter list.
const OLD_STARTER: &[(&str, f64)] = &[
    ("EPS Foam", 20.0),
    ("HDU Foam", 150.0),
    ("HDPE", 400.0),
    ("PVC", 600.0),
    ("MDF", 1100.0),
    ("Extruded Acrylic", 80.0),
    ("Cast Acrylic", 95.0),
    ("Lead", 5.0),
    ("Pewter", 10.0),
    ("Copper", 40.0),
    ("Brass", 80.0),
    ("Aluminium 6061", 95.0),
    ("Aluminium 7075", 150.0),
    ("Mild Steel", 120.0),
    ("Stainless Steel 304", 200.0),
    ("Titanium Grade 5", 334.0),
];

impl MaterialLibrary {
    /// The starter list.
    pub fn starter() -> Self {
        let known = |v: f64| (v > 0.0).then_some(v);
        Self {
            materials: STARTER
                .iter()
                .map(
                    |&(class, name, hardness, sfm, chip_factor, energy)| Material {
                        name: name.to_owned(),
                        class,
                        hardness,
                        sfm: known(sfm),
                        chip_factor,
                        energy: known(energy),
                        custom: false,
                        notes: String::new(),
                    },
                )
                .collect(),
            ..Self::default()
        }
    }

    /// The material `name`, whatever the case.
    pub fn get(&self, name: &str) -> Option<&Material> {
        let name = name.trim();
        self.materials
            .iter()
            .find(|m| m.name.eq_ignore_ascii_case(name))
    }

    /// The class `name` is in: the library's material, else a class or material it can
    /// tell from the name ([`MaterialClass::of`]).
    pub fn class_of(&self, name: &str) -> Option<MaterialClass> {
        self.get(name)
            .map(|m| m.class)
            .or_else(|| MaterialClass::of(name))
    }

    /// `class`'s materials, softest first (those with no hardness first, in the order
    /// listed).
    pub fn in_class(&self, class: MaterialClass) -> Vec<&Material> {
        let mut found: Vec<&Material> =
            self.materials.iter().filter(|m| m.class == class).collect();
        found.sort_by(|a, b| a.hardness.total_cmp(&b.hardness));
        found
    }

    /// `class`'s defaults (the starter's when the file has none for it).
    pub fn defaults(&self, class: MaterialClass) -> ClassDefaults {
        self.classes
            .iter()
            .find(|d| d.class == class)
            .copied()
            .unwrap_or_else(|| ClassDefaults::starter(class))
    }

    /// `class`'s defaults, editable (added from the starter's when missing).
    pub fn defaults_mut(&mut self, class: MaterialClass) -> &mut ClassDefaults {
        if !self.classes.iter().any(|d| d.class == class) {
            self.classes.push(ClassDefaults::starter(class));
        }
        let at = self.classes.iter().position(|d| d.class == class);
        &mut self.classes[at.expect("just added")]
    }

    /// Where `name` sits in its class, from 0 (as soft as the softest listed with a
    /// hardness) to 1 (as hard as the hardest). `None` when it has no hardness, or its class
    /// has no spread of hardnesses.
    pub fn place(&self, name: &str) -> Option<f64> {
        let m = self.get(name).filter(|m| m.hardness > 0.0)?;
        let known: Vec<f64> = self
            .in_class(m.class)
            .iter()
            .map(|m| m.hardness)
            .filter(|h| *h > 0.0)
            .collect();
        let (soft, hard) = (known.first()?, known.last()?);
        (hard > soft).then(|| ((m.hardness - soft) / (hard - soft)).clamp(0.0, 1.0))
    }

    /// `name` as the calculation needs it: its own surface speed and energy, else its
    /// class's placed by its hardness (mid-class without one). `None` for a name not listed.
    pub fn cut(&self, name: &str) -> Option<MaterialCut> {
        let m = self.get(name)?;
        let d = self.defaults(m.class);
        let t = self.place(name).unwrap_or(0.5);
        let between = |[soft, hard]: [f64; 2]| soft + (hard - soft) * t;
        Some(MaterialCut {
            name: m.name.clone(),
            sfm: m.sfm.unwrap_or_else(|| between(d.sfm)),
            sfm_from_hardness: m.sfm.is_none(),
            chip_factor: if m.chip_factor > 0.0 {
                m.chip_factor
            } else {
                1.0
            },
            energy: m.energy.unwrap_or_else(|| between(d.energy)),
            energy_from_class: m.energy.is_none(),
        })
    }

    /// A custom material `name` in `class`, with only its name: an error when the name is
    /// empty or taken.
    pub fn add_custom(&mut self, name: &str, class: MaterialClass) -> Result<(), AddError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(AddError::NoName);
        }
        if self.get(name).is_some() {
            return Err(AddError::Taken);
        }
        self.materials.push(Material::custom(name, class));
        Ok(())
    }

    pub fn to_json(&self) -> Vec<u8> {
        serde_json::to_vec_pretty(self).expect("materials serialize")
    }

    /// Reads a library, one saved before the four classes too (see [`Self::upgraded`]).
    pub fn from_json(bytes: &[u8]) -> Result<Self, serde_json::Error> {
        let value: serde_json::Value = serde_json::from_slice(bytes)?;
        let version = value
            .get("version")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(0);
        if version >= u64::from(LIBRARY_VERSION) {
            return serde_json::from_value(value);
        }
        Ok(Self::upgraded(&value))
    }

    /// A library saved before the four classes, made over: the starter list as it is now
    /// (with the notes kept from a starter material of the same name), then each of the
    /// user's own materials in its new class, marked custom. A hardness on a scale its new
    /// class does not use (Acrylics' Rockwell M, the old Composites' Janka) is cleared.
    /// Steel, titanium and other hard metals fit no class: kept in [`Self::retired`]. The
    /// old starter materials not in the new list are dropped unless changed.
    fn upgraded(old: &serde_json::Value) -> Self {
        let mut out = Self::starter();
        let rows = old
            .get("materials")
            .and_then(serde_json::Value::as_array)
            .cloned()
            .unwrap_or_default();
        for row in rows {
            let text = |k: &str| row.get(k).and_then(serde_json::Value::as_str).unwrap_or("");
            let name = text("name").trim().to_owned();
            let notes = text("notes").to_owned();
            let hardness = row
                .get("hardness")
                .and_then(serde_json::Value::as_f64)
                .unwrap_or(0.0);
            if name.is_empty() {
                continue;
            }
            if let Some(m) = out
                .materials
                .iter_mut()
                .find(|m| m.name.eq_ignore_ascii_case(&name))
            {
                if m.notes.is_empty() {
                    m.notes = notes;
                }
                continue;
            }
            let old_starter = OLD_STARTER.iter().any(|(n, h)| {
                n.eq_ignore_ascii_case(&name) && (*h - hardness).abs() < 1e-9 && notes.is_empty()
            });
            if old_starter {
                continue;
            }
            let (class, keep_hardness) = match text("class") {
                "softwoods" | "hardwoods" | "wood" => (Some(MaterialClass::Wood), true),
                "soft_metals" | "metals" => (Some(MaterialClass::Metals), true),
                "acrylics" | "plastics" => (Some(MaterialClass::Plastics), false),
                "composites" => (Some(MaterialClass::Composites), false),
                _ => (None, false),
            };
            match class {
                Some(class) => out.materials.push(Material {
                    hardness: if keep_hardness { hardness } else { 0.0 },
                    notes,
                    ..Material::custom(&name, class)
                }),
                None => out.retired.push(row),
            }
        }
        out
    }
}

/// Why a custom material was not added.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddError {
    NoName,
    Taken,
}

impl Tool {
    /// The bit as the feeds and speeds calculation reads it: its target chip load its own,
    /// else what its own feed and speed give.
    pub fn bit_cut(&self) -> crate::feeds_speeds::BitCut {
        crate::feeds_speeds::BitCut {
            diameter: self.diameter,
            flutes: self.flutes,
            chip_target: if self.chip_target > 0.0 {
                self.chip_target
            } else {
                self.chip_load().unwrap_or(0.0)
            },
            chip_min: self.chip_min,
            chip_max: self.chip_max,
            feed: self.feed_rate,
            rpm: self.spindle_speed,
            pass_depth: self.pass_depth,
            // a full-width cut: the library's stepover is the most a pocket may take, and a
            // profile, V-carve or engraving cuts the whole width, so thinning from it would
            // feed those too fast
            stepover: 1.0,
            meets_full_width: false,
            mills: self.shape != ToolShape::Laser && !self.drill_only,
        }
    }

    /// As [`Self::bit_cut`], clearing an area with passes `step` apart (a fraction of the
    /// diameter); `None` for a cut of the bit's whole width.
    pub fn bit_cut_at(&self, step: Option<f64>) -> crate::feeds_speeds::BitCut {
        let whole = self.bit_cut();
        match step {
            Some(stepover) => crate::feeds_speeds::BitCut {
                stepover,
                meets_full_width: true,
                ..whole
            },
            None => whole,
        }
    }

    /// This bit's cut-result nudge for `material` (1 for none).
    pub fn nudge(&self, material: &str) -> f64 {
        self.nudges
            .iter()
            .find(|n| n.material.eq_ignore_ascii_case(material.trim()))
            .map_or(1.0, |n| n.factor)
    }

    /// This bit's nudge for `material`, editable (added at 1 when it has none).
    pub fn nudge_mut(&mut self, material: &str) -> &mut crate::feeds_speeds::ChipNudge {
        let name = material.trim();
        let at = |n: &[crate::feeds_speeds::ChipNudge]| {
            n.iter().position(|n| n.material.eq_ignore_ascii_case(name))
        };
        if at(&self.nudges).is_none() {
            self.nudges.push(crate::feeds_speeds::ChipNudge::new(name));
        }
        let i = at(&self.nudges).expect("just added");
        &mut self.nudges[i]
    }

    /// The feed, speed and depth this bit cuts `pick` with. A material the bit keeps its
    /// own data for in the Bit Library cuts with that data (as typed, it wins over the
    /// calculation); several materials cut as the slowest of them.
    pub fn recommend(
        &self,
        pick: &Pick,
        library: &MaterialLibrary,
        spindle: SpindleLimits,
        cut_depth: Option<f64>,
    ) -> Recommendation {
        self.recommend_at(pick, library, spindle, cut_depth, None)
    }

    /// As [`Self::recommend`], for a cut that clears with passes `step` apart
    /// ([`Self::bit_cut_at`]).
    pub fn recommend_at(
        &self,
        pick: &Pick,
        library: &MaterialLibrary,
        spindle: SpindleLimits,
        cut_depth: Option<f64>,
        step: Option<f64>,
    ) -> Recommendation {
        use crate::feeds_speeds::{Source, recommend};
        let lookup = |n: &str| library.cut(n);
        let in_class =
            |c: MaterialClass| library.in_class(c).iter().map(|m| m.name.clone()).collect();
        let nudge = |m: &str| self.nudge(m);
        let setting = Setting {
            spindle,
            margin: library.rpm_margin,
            materials: &lookup,
            in_class: &in_class,
            nudge: &nudge,
            cut_depth,
        };
        let bit = self.bit_cut_at(step);
        let Pick::Materials(names) = pick else {
            return recommend(&bit, pick, &setting);
        };
        let each: Vec<Recommendation> = names
            .iter()
            .map(|name| match self.own_data(name) {
                Some(data) => {
                    let mut own = recommend(&bit, &Pick::None, &setting);
                    own.source = Source::BitMaterialData(data.material.clone());
                    own.feed = data.feed_rate;
                    own.rpm = data.spindle_speed;
                    own.pass_depth = data.pass_depth;
                    let teeth = data.spindle_speed * f64::from(self.flutes);
                    own.chip_load = if teeth > 0.0 {
                        data.feed_rate / teeth
                    } else {
                        0.0
                    };
                    own
                }
                None => recommend(&bit, &Pick::Materials(vec![name.clone()]), &setting),
            })
            .collect();
        // a material nothing is known about makes the whole cut the bit's own
        if let Some(unknown) = each.iter().find(|r| r.source == Source::BitOwn) {
            return unknown.clone();
        }
        each.into_iter()
            .min_by(|a, b| a.feed.total_cmp(&b.feed))
            .unwrap_or_else(|| recommend(&bit, &Pick::None, &setting))
    }

    /// The bit's data saved for exactly `material` (never another material's).
    fn own_data(&self, material: &str) -> Option<&CuttingData> {
        (!material.trim().is_empty())
            .then(|| {
                self.materials
                    .iter()
                    .find(|m| m.material.eq_ignore_ascii_case(material.trim()))
            })
            .flatten()
    }

    /// A copy cutting `pick` as [`Self::recommend`] gives it: its feed and speed set, each
    /// rounded down to a whole number, its depth per pass set, and its plunge in step with
    /// the feed (never faster than its own), named for the material.
    #[must_use]
    pub fn for_pick(&self, pick: &Pick, library: &MaterialLibrary, spindle: SpindleLimits) -> Tool {
        self.for_pick_at(pick, library, spindle, None)
    }

    /// As [`Self::for_pick`], for a cut that clears with passes `step` apart
    /// ([`Self::bit_cut_at`]).
    #[must_use]
    pub fn for_pick_at(
        &self,
        pick: &Pick,
        library: &MaterialLibrary,
        spindle: SpindleLimits,
        step: Option<f64>,
    ) -> Tool {
        let r = self.recommend_at(pick, library, spindle, None, step);
        let mut tool = self.clone();
        tool.pass_depth = r.pass_depth;
        if matches!(r.source, crate::feeds_speeds::Source::Calculated(_)) {
            tool.feed_rate = r.feed.floor();
            tool.spindle_speed = r.rpm.floor();
            tool.plunge_rate = if self.feed_rate > 0.0 {
                (self.plunge_rate * (tool.feed_rate / self.feed_rate).min(1.0)).floor()
            } else {
                self.plunge_rate.min(tool.feed_rate)
            };
        } else {
            // the bit's own figures, as typed
            tool.feed_rate = r.feed;
            tool.spindle_speed = r.rpm;
        }
        if let crate::feeds_speeds::Source::BitMaterialData(name) = &r.source
            && let Some(data) = self.own_data(name)
        {
            tool.stepover = data.stepover;
            tool.finish_stepover = data.finish_stepover;
            tool.plunge_rate = data.plunge_rate;
        }
        match pick {
            Pick::Materials(names) if names.len() == 1 => tool.renamed(&names[0]),
            _ => tool.renamed(""),
        }
        tool
    }
}

impl crate::document::Document {
    /// The active sheet's material, as Job Setup names it; empty when not named.
    pub fn job_material(&self) -> &str {
        self.sheets
            .get(self.active_sheet)
            .map_or("", |s| s.material.as_str())
    }

    /// What a toolpath over the vectors `ids` cuts: the materials of their layers, the
    /// slowest of them taken. A layer naming no material cuts Job Setup's, so naming the
    /// board once there is enough; with no vectors (a toolpath over the model) it is Job
    /// Setup's too. [`Pick::None`] (the bit's own feeds) when a layer under it and Job Setup
    /// both name none. `None` when no sheet or layer names a material at all, so jobs made
    /// before materials keep cutting with the Bit Library's active material.
    pub fn cutting_pick(
        &self,
        ids: impl IntoIterator<Item = crate::document::EntityId>,
    ) -> Option<Pick> {
        let named_anywhere = self.sheets.iter().any(|s| !s.material.is_empty())
            || self.layers.iter().any(|l| !l.material.is_empty());
        if !named_anywhere {
            return None;
        }
        let job = self.job_material();
        let mut on: Vec<&str> = ids
            .into_iter()
            .map(|id| {
                self.layer(self.layer_of(id))
                    .map(|l| l.material.as_str())
                    .filter(|m| !m.is_empty())
                    .unwrap_or(job)
            })
            .collect();
        if on.is_empty() {
            on.push(job);
        }
        if on.contains(&"") {
            return Some(Pick::None);
        }
        let mut names: Vec<String> = vec![];
        for name in on {
            if !names.iter().any(|n| n.eq_ignore_ascii_case(name)) {
                names.push(name.to_owned());
            }
        }
        Some(Pick::Materials(names))
    }

    /// The layers under the vectors `ids` whose own material is `material` (empty for those
    /// naming none), each once.
    pub fn layers_cut_from(
        &self,
        ids: impl IntoIterator<Item = crate::document::EntityId>,
        material: &str,
    ) -> Vec<&crate::document::Layer> {
        let mut found: Vec<&crate::document::Layer> = vec![];
        for id in ids {
            let on = self.layer_of(id);
            if let Some(layer) = self.layer(on)
                && layer.material.eq_ignore_ascii_case(material)
                && !found.iter().any(|f| f.id == on)
            {
                found.push(layer);
            }
        }
        found
    }
}

#[cfg(test)]
#[path = "material_library_tests.rs"]
mod tests;
