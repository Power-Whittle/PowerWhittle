//! Edit ▸ Options ▸ Feeds and Speeds: every number feeds and speeds by material are worked
//! out from, in one place, with a tester to see what they give. The numbers stay where they
//! belong (the Materials Library, each bit's chip load, the machine's spindle): this page keeps
//! its changes apart until Apply, then puts only what it changed onto each as it is by then,
//! so an edit made in another window meanwhile is not undone.

mod view;
mod words;
mod zone;
mod zone_view;
pub use view::{Look, show};
pub use words::source_line;

use powerwhittle_core::feeds_source::FeedsSource;
use powerwhittle_core::feeds_speeds::{Limit, Pick, Recommendation, SpindleLimits};
use powerwhittle_core::material_class::MaterialClass;
use powerwhittle_core::material_library::MaterialLibrary;
use powerwhittle_core::toolpath::{Tool, ToolDatabase};
use std::collections::BTreeMap;

/// A bit's chip loads: target, thinnest and thickest, mm (0 for not set).
pub type Chips = [f64; 3];

/// The machine's spindle, as the page edits it (0 for not given).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spindle {
    pub min_rpm: f64,
    pub max_rpm: f64,
    pub power_kw: f64,
    pub rated_rpm: f64,
}

impl Spindle {
    fn of(limits: SpindleLimits) -> Self {
        Self {
            min_rpm: limits.min_rpm,
            max_rpm: limits.max_rpm,
            power_kw: limits.power_kw,
            rated_rpm: limits.rated_rpm,
        }
    }

    fn onto(self, limits: SpindleLimits) -> SpindleLimits {
        SpindleLimits {
            min_rpm: self.min_rpm,
            max_rpm: self.max_rpm,
            power_kw: self.power_kw,
            rated_rpm: self.rated_rpm,
            ..limits
        }
    }
}

/// The page while Options is open: its changes not applied yet, and what the tester is on.
pub struct FeedsPage {
    /// The Materials Library as edited here.
    pub library: MaterialLibrary,
    /// The library those edits were made on.
    opened_on: MaterialLibrary,
    /// The chip loads changed here, by bit.
    chips: BTreeMap<String, Chips>,
    /// The spindles changed here, by machine.
    spindles: BTreeMap<String, Spindle>,
    /// The machine in use, by name: the one the spindle shown is of.
    pub machine: String,
    /// The class whose materials are listed.
    pub class: MaterialClass,
    /// The tester's bit, by name.
    pub bit: String,
    /// The tester's material.
    pub pick: Pick,
    /// The tester's cut depth, mm.
    pub cut_depth: f64,
    /// How far apart the tester's passes are, as a fraction of the bit's width: 1 for a cut of
    /// its whole width.
    pub stepover: f64,
    /// The table of each material's numbers starts open.
    pub numbers: bool,
    /// The name being typed for a new material.
    new_material: String,
}

/// What the tester shows: the bit as a toolpath gets it, and why.
pub struct Tested {
    /// The bit with the feed, speed, plunge and depth per pass a toolpath gets.
    pub tool: Tool,
    pub why: Recommendation,
    pub source: FeedsSource,
}

impl FeedsPage {
    /// The page on `library`, its tester on the first of My Bits and `material` (the job's;
    /// empty for none).
    pub fn new(library: &MaterialLibrary, tools: &ToolDatabase, material: &str) -> Self {
        let pick = if material.is_empty() {
            Pick::None
        } else {
            Pick::Materials(vec![material.to_owned()])
        };
        Self {
            library: library.clone(),
            opened_on: library.clone(),
            chips: BTreeMap::new(),
            spindles: BTreeMap::new(),
            machine: String::new(),
            class: library.class_of(material).unwrap_or(MaterialClass::Wood),
            bit: tools
                .my_tools()
                .find(|t| t.bit_cut().mills)
                .map_or_else(String::new, |t| t.name.clone()),
            pick,
            cut_depth: 0.0,
            stepover: 1.0,
            numbers: false,
            new_material: String::new(),
        }
    }

    /// There are changes Apply hasn't kept yet.
    pub fn dirty(&self) -> bool {
        self.library != self.opened_on || !self.chips.is_empty() || !self.spindles.is_empty()
    }

    /// Goes on from `library` as it is now, when nothing here is waiting: another window
    /// may have changed it.
    pub fn refresh(&mut self, library: &MaterialLibrary) {
        if !self.dirty() && self.opened_on != *library {
            self.library = library.clone();
            self.opened_on = library.clone();
        }
    }

    /// `now`, the library as it is, with this page's changes made to it: each material it
    /// changed or added, each class's defaults, and the safety margin. One deleted meanwhile
    /// stays deleted.
    #[must_use]
    pub fn library_onto(&self, now: &MaterialLibrary) -> MaterialLibrary {
        let mut out = now.clone();
        for m in &self.library.materials {
            let before = self.opened_on.get(&m.name);
            if before == Some(m) {
                continue;
            }
            match out
                .materials
                .iter_mut()
                .find(|o| o.name.eq_ignore_ascii_case(&m.name))
            {
                Some(theirs) => *theirs = m.clone(),
                None if before.is_none() => out.materials.push(m.clone()),
                None => {}
            }
        }
        for class in MaterialClass::ALL {
            let mine = self.library.defaults(class);
            if mine != self.opened_on.defaults(class) {
                *out.defaults_mut(class) = mine;
            }
        }
        if self.library.rpm_margin.to_bits() != self.opened_on.rpm_margin.to_bits() {
            out.rpm_margin = self.library.rpm_margin;
        }
        out
    }

    /// `now`, the Bit Library as it is, with the chip loads changed here.
    #[must_use]
    pub fn tools_onto(&self, now: &ToolDatabase) -> ToolDatabase {
        let mut out = now.clone();
        for (name, chips) in &self.chips {
            if let Some(i) = out.index_of(name) {
                set_chips(&mut out.tools[i], *chips);
            }
        }
        out
    }

    /// Whether any bit's chip load was changed here.
    pub fn bits_changed(&self) -> bool {
        !self.chips.is_empty()
    }

    /// The spindles changed here, by machine.
    pub fn spindles_changed(&self) -> &BTreeMap<String, Spindle> {
        &self.spindles
    }

    /// After Apply: nothing waits, and the page goes on from `library` as saved.
    pub fn applied(&mut self, library: &MaterialLibrary) {
        self.library = library.clone();
        self.opened_on = library.clone();
        self.chips.clear();
        self.spindles.clear();
    }

    /// Reset to defaults: every starter material, the classes' defaults and the safety
    /// margin back to the numbers PowerWhittle came with. The user's own materials stay, and so
    /// do the bits and the machine, which have no defaults of PowerWhittle's.
    pub fn reset(&mut self) {
        let starter = MaterialLibrary::starter();
        for m in &mut self.library.materials {
            if let Some(s) = starter.get(&m.name).filter(|_| !m.custom) {
                let notes = std::mem::take(&mut m.notes);
                *m = s.clone();
                m.notes = notes;
            }
        }
        self.library.classes = starter.classes;
        self.library.rpm_margin = starter.rpm_margin;
        self.chips.clear();
        self.spindles.clear();
    }

    /// The machine's limits with this page's changes.
    pub fn limits(&self, now: SpindleLimits) -> SpindleLimits {
        self.spindles
            .get(&self.machine)
            .map_or(now, |s| s.onto(now))
    }

    /// The machine's spindle is now `edited`; unchanged from `now` it is no change.
    pub fn set_spindle(&mut self, now: SpindleLimits, edited: Spindle) {
        if edited == Spindle::of(now) {
            self.spindles.remove(&self.machine);
        } else {
            self.spindles.insert(self.machine.clone(), edited);
        }
    }

    /// The tester's bit, with this page's chip loads; `None` when there is none.
    pub fn tool(&self, tools: &ToolDatabase) -> Option<Tool> {
        let mut tool = tools.get(&self.bit)?.clone();
        if let Some(chips) = self.chips.get(&self.bit) {
            set_chips(&mut tool, *chips);
        }
        Some(tool)
    }

    /// The tester's bit has the chip loads `edited`; its own from `tools` are no change.
    pub fn set_bit_chips(&mut self, tools: &ToolDatabase, edited: Chips) {
        let own = tools
            .get(&self.bit)
            .map(|t| [t.chip_target, t.chip_min, t.chip_max]);
        if own == Some(edited) {
            self.chips.remove(&self.bit);
        } else {
            self.chips.insert(self.bit.clone(), edited);
        }
    }

    /// The stepover the feeds are worked out at; `None` for a cut of the bit's whole width.
    fn step(&self) -> Option<f64> {
        (self.stepover < 1.0).then_some(self.stepover)
    }

    /// What the tester's bit cuts its material with, by this page's numbers: the same as
    /// picking the bit for a toolpath on that material gives once they are applied.
    pub fn test(&self, tools: &ToolDatabase, limits: SpindleLimits) -> Option<Tested> {
        let bit = self.tool(tools)?;
        let spindle = self.limits(limits);
        let depth = (self.cut_depth > 0.0).then_some(self.cut_depth);
        // no material: the one picked in the Bit Library, as a toolpath in such a job takes
        let standing_in = tools.active_pick();
        let active = self.pick == Pick::None && standing_in != Pick::None;
        let pick = if active { &standing_in } else { &self.pick };
        Some(Tested {
            tool: bit.for_pick_at(pick, &self.library, spindle, self.step()),
            why: bit.recommend_at(pick, &self.library, spindle, depth, self.step()),
            source: FeedsSource {
                from: bit.feeds_from(pick, &self.library, spindle),
                active,
            },
        })
    }

    /// Whether the spindle's fastest or slowest speed holds the tester's bit in two or more of the
    /// listed class's materials, so that their bars in the chart match.
    pub fn held_by_spindle(&self, tools: &ToolDatabase, limits: SpindleLimits) -> bool {
        let Some(bit) = self.tool(tools) else {
            return false;
        };
        let spindle = self.limits(limits);
        let held = |name: &str| {
            let pick = Pick::Materials(vec![name.to_owned()]);
            let why = bit.recommend_at(&pick, &self.library, spindle, None, self.step());
            (why.limits.iter()).any(|l| matches!(l, Limit::RpmAtMax | Limit::RpmAtMin))
        };
        let materials = self.library.in_class(self.class);
        materials.iter().filter(|m| held(&m.name)).count() > 1
    }

    /// The feed (mm/min) the tester's bit cuts each of the listed class's materials with,
    /// softest first: the chart.
    pub fn chart(&self, tools: &ToolDatabase, limits: SpindleLimits) -> Vec<(String, f64)> {
        let Some(bit) = self.tool(tools) else {
            return vec![];
        };
        let spindle = self.limits(limits);
        self.library
            .in_class(self.class)
            .into_iter()
            .map(|m| {
                let pick = Pick::Materials(vec![m.name.clone()]);
                let feed = (bit.for_pick_at(&pick, &self.library, spindle, self.step())).feed_rate;
                (m.name.clone(), feed)
            })
            .collect()
    }
}

fn set_chips(tool: &mut Tool, [target, least, most]: Chips) {
    (tool.chip_target, tool.chip_min, tool.chip_max) = (target, least, most);
}

#[cfg(test)]
mod tests;
