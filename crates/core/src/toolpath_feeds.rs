//! The feeds and speeds a toolpath gets for the material it cuts, and whether the ones it
//! has suit it: one place for the toolpath form's bit, the line under it saying where its
//! feeds came from, and the checks before cutting, so they never disagree.

use crate::document::{Document, EntityId};
use crate::feeds_source::{FeedsFrom, FeedsSource};
use crate::feeds_speeds::{Pick, Recommendation, SpindleLimits, band, fed_per_tooth};
use crate::material_library::MaterialLibrary;
use crate::toolpath::{MoveKind, Tool, ToolDatabase, ToolShape, Toolpath};

/// The toolpaths that clear a flat area with passes the bit's stepover apart. Others cut the
/// bit's whole width (a profile), or step by a finishing or V-carving stepover, which says
/// nothing about how thick a chip their first cut takes.
const CLEARING: [&str; 4] = [
    "pocket_toolpath",
    "inlay_toolpath",
    "3d_roughing_toolpath",
    "surfacing_toolpath",
];

/// The stepover (a fraction of the diameter) a toolpath of `strategy` cuts thinner chips
/// with `tool` at, so it may feed faster: only clearing a flat area with a straight,
/// flat-bottomed bit, stepping over less than half of it. `None` for any other cut.
pub fn thinned_step(strategy: &str, tool: &Tool) -> Option<f64> {
    let flat = matches!(
        tool.shape,
        ToolShape::EndMill | ToolShape::RadiusedEndMill | ToolShape::SurfacingBit
    );
    (CLEARING.contains(&strategy)
        && flat
        && tool.taper <= 0.0
        && tool.stepover > 0.0
        && tool.stepover < 0.5)
        .then_some(tool.stepover)
}

/// What feeds are worked out from: the bits, the materials and the machine's spindle.
#[derive(Clone, Copy)]
pub struct Feeds<'a> {
    pub tools: &'a ToolDatabase,
    pub library: &'a MaterialLibrary,
    pub spindle: SpindleLimits,
}

/// A toolpath cutting with its bit's own feeds only because its material is not known.
#[derive(Clone, Debug, PartialEq)]
pub struct Unsure {
    /// The material named that the Materials Library does not have; `None` when none is.
    pub material: Option<String>,
    /// The layers that name it (or none, beside others that name one); empty when it is Job
    /// Setup that does, or nothing in the job names a material.
    pub layers: Vec<String>,
}

/// What a toolpath's material allows its bit.
#[derive(Clone, Debug, PartialEq)]
pub struct Allowed {
    pub material: String,
    /// The thinnest and thickest chip load, mm.
    pub least: f64,
    pub most: f64,
    /// How much further than its chip each tooth moves, for a thin stepover (1 for none).
    pub thinning: f64,
    /// The widest the cut gets, mm; `None` for a cut whose power is not worked out (a
    /// finishing pass, a V-bit).
    pub width: Option<f64>,
    /// Its cutting energy, J/mm³.
    pub energy: f64,
    pub spindle: SpindleLimits,
}

/// What the checks before cutting go by for one toolpath's feeds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Judged {
    /// The bit as picking it for this toolpath gives it; `None` when it is not in the Bit
    /// Library.
    pub compared: Option<Tool>,
    pub unsure: Option<Unsure>,
    /// `None` when nothing is known for its material, or its bit's feeds do not go by it.
    pub allowed: Option<Allowed>,
}

impl Feeds<'_> {
    /// The bit `name` for a toolpath of `strategy` cutting `pick`, clearing `stepover` apart
    /// (the bit's own when `None`).
    pub fn pick(
        &self,
        name: &str,
        strategy: &str,
        pick: Option<&Pick>,
        stepover: Option<f64>,
    ) -> Option<Tool> {
        let step = self.step(name, strategy, stepover);
        self.tools
            .pick_in(name, pick, self.library, self.spindle, step)
    }

    /// How [`Self::pick`]'s feeds were worked out.
    pub fn why(
        &self,
        name: &str,
        strategy: &str,
        pick: Option<&Pick>,
        stepover: Option<f64>,
    ) -> Option<Recommendation> {
        let active = self.tools.active_pick();
        Some(self.tools.get(name)?.recommend_at(
            pick.unwrap_or(&active),
            self.library,
            self.spindle,
            None,
            self.step(name, strategy, stepover),
        ))
    }

    /// Where the bit `name`'s feeds come from, cutting `pick`.
    pub fn source(&self, name: &str, pick: Option<&Pick>) -> Option<FeedsSource> {
        self.tools
            .feeds_source(name, pick, self.library, self.spindle)
    }

    fn step(&self, name: &str, strategy: &str, stepover: Option<f64>) -> Option<f64> {
        let mut bit = self.tools.get(name)?.clone();
        if let Some(stepover) = stepover {
            bit.stepover = stepover;
        }
        thinned_step(strategy, &bit)
    }

    /// What `toolpath`'s feeds are judged by.
    pub fn judge(&self, doc: &Document, toolpath: &Toolpath) -> Judged {
        let tool = &toolpath.tool;
        let pick = doc.cutting_pick(toolpath.vectors.iter().copied());
        let step = thinned_step(&toolpath.strategy, tool);
        let compared =
            self.tools
                .compared_with(&tool.name, pick.as_ref(), self.library, self.spindle, step);
        // a laser, a drag knife and G-code from elsewhere do not cut by material here, and
        // flattening the spoilboard cuts none of the job's
        let by_material = toolpath.power.is_empty()
            && toolpath.strategy != crate::drag_knife::STRATEGY
            && toolpath.strategy != "import_toolpaths"
            && !crate::preflight::flattens_spoilboard(toolpath);
        if !by_material {
            return Judged {
                compared,
                ..Judged::default()
            };
        }
        let source = self.source(&tool.name, pick.as_ref()).unwrap_or_else(|| {
            // not in the Bit Library: by the toolpath's own copy of the bit
            let active = self.tools.active_pick();
            FeedsSource {
                from: tool.feeds_from(pick.as_ref().unwrap_or(&active), self.library, self.spindle),
                active: pick.is_none() && active != Pick::None,
            }
        });
        Judged {
            unsure: unsure(doc, &toolpath.vectors, &source),
            allowed: self.allowed(toolpath, step, &source, doc.job.units),
            compared,
        }
    }

    fn allowed(
        &self,
        toolpath: &Toolpath,
        step: Option<f64>,
        source: &FeedsSource,
        units: crate::document::Units,
    ) -> Option<Allowed> {
        let (FeedsFrom::Material(material) | FeedsFrom::Category { material, .. }) = &source.from
        else {
            return None;
        };
        // the chip loads the bit is made for are the Bit Library's; a copy of it without any
        // would be judged by its own feed
        let tool = &toolpath.tool;
        let bit = self
            .tools
            .get(&tool.name)
            .filter(|listed| tool.shape_differences(listed, units).is_empty())
            .or_else(|| (tool.chip_target > 0.0).then_some(tool))?;
        let cut = bit.bit_cut_at(step);
        let found = self.library.cut(material)?;
        let (least, most) = band(&cut, found.chip_factor);
        let chip = (cut.chip_target * found.chip_factor).clamp(least, most);
        let (thinning, _) = fed_per_tooth(&cut, found.chip_factor, chip, self.library.rpm_margin);
        let slab = tool.taper <= 0.0
            && matches!(tool.shape, ToolShape::EndMill | ToolShape::SurfacingBit)
            && (CLEARING.contains(&toolpath.strategy.as_str())
                || toolpath.strategy == "profile_toolpath");
        toolpath
            .moves
            .iter()
            .any(|m| m.kind == MoveKind::Cut)
            .then(|| Allowed {
                material: found.name.clone(),
                least,
                most,
                thinning,
                width: slab.then(|| cut.power_width()),
                energy: found.energy,
                spindle: self.spindle,
            })
    }
}

/// Why a toolpath over the vectors `ids` cuts with its bit's own feeds, when `source` says
/// its material is not named or not known; `None` when it is.
pub fn unsure(doc: &Document, ids: &[EntityId], source: &FeedsSource) -> Option<Unsure> {
    let material = match &source.from {
        FeedsFrom::NoMaterial => None,
        FeedsFrom::Unknown(name) => Some(name.clone()),
        _ => return None,
    };
    let named_somewhere = doc.cutting_pick(ids.iter().copied()).is_some();
    let layers = if named_somewhere {
        (doc.layers_cut_from(ids.iter().copied(), material.as_deref().unwrap_or("")))
            .into_iter()
            .map(|l| l.name.clone())
            .collect()
    } else {
        vec![]
    };
    Some(Unsure { material, layers })
}

#[cfg(test)]
#[path = "toolpath_feeds_tests.rs"]
mod tests;
