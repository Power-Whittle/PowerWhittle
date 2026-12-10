//! Where a bit's feeds and speeds came from: which material they are for, or that none is
//! named. One answer for the toolpath form's line, the Feeds and speeds page's tester and
//! the checks before cutting, so they never disagree; the words are the screen's.

use crate::feeds_speeds::{Pick, Source, SpindleLimits};
use crate::material_class::MaterialClass;
use crate::material_library::MaterialLibrary;
use crate::toolpath::{Tool, ToolDatabase};

/// What a bit's feeds and speeds are for.
#[derive(Clone, Debug, PartialEq)]
pub enum FeedsFrom {
    /// No material is named: the bit's own.
    NoMaterial,
    /// The material named is not in the Materials Library (or is one it no longer has a
    /// class for, such as steel): the bit's own.
    Unknown(String),
    /// Only a class is named: the material in it this bit cuts slowest.
    Category {
        class: MaterialClass,
        material: String,
    },
    /// Worked out for this material (the slowest, of several).
    Material(String),
    /// The bit's own data, typed for this material in the Bit Library.
    BitData(String),
    /// A laser, a drill, or a bit feeds cannot be worked out for (no diameter, flutes or
    /// chip load): its own whatever the material.
    NotByMaterial,
}

/// What a bit's feeds and speeds are for, and who named the material.
#[derive(Clone, Debug, PartialEq)]
pub struct FeedsSource {
    pub from: FeedsFrom,
    /// The job names no material: it is the one picked in the Bit Library.
    pub active: bool,
}

impl FeedsSource {
    /// The bit cuts with its own feeds only because its material is not named or not known:
    /// worth a warning before cutting.
    pub fn unsure(&self) -> bool {
        matches!(self.from, FeedsFrom::NoMaterial | FeedsFrom::Unknown(_))
    }
}

impl Tool {
    /// What this bit's feeds and speeds cutting `pick` are for, as [`Tool::recommend`]
    /// works them out.
    pub fn feeds_from(
        &self,
        pick: &Pick,
        library: &MaterialLibrary,
        spindle: SpindleLimits,
    ) -> FeedsFrom {
        let cut = self.bit_cut();
        let by_material =
            cut.mills && cut.diameter > 0.0 && cut.flutes > 0 && cut.chip_target > 0.0;
        let names: &[String] = match pick {
            Pick::Materials(names) => names,
            Pick::None | Pick::Class(_) => &[],
        };
        match self.recommend(pick, library, spindle, None).source {
            Source::BitMaterialData(name) => FeedsFrom::BitData(name),
            _ if !by_material => FeedsFrom::NotByMaterial,
            Source::NotForThisBit => FeedsFrom::NotByMaterial,
            Source::BitOwn => names
                .iter()
                .find(|n| !self.has_feeds_for(n, library))
                .map_or(FeedsFrom::NoMaterial, |n| FeedsFrom::Unknown(n.clone())),
            Source::Calculated(material) => {
                let by_name = names
                    .iter()
                    .any(|n| n.trim().eq_ignore_ascii_case(&material));
                match library.get(&material) {
                    Some(m) if !by_name => FeedsFrom::Category {
                        class: m.class,
                        material,
                    },
                    _ => FeedsFrom::Material(material),
                }
            }
        }
    }

    /// Whether feeds can be found for a material named `name`: the bit's own data, the
    /// library's material, or a class with materials in it.
    fn has_feeds_for(&self, name: &str, library: &MaterialLibrary) -> bool {
        self.materials
            .iter()
            .any(|d| d.material.eq_ignore_ascii_case(name.trim()))
            || library.get(name).is_some()
            || MaterialClass::named(name).is_some_and(|c| !library.in_class(c).is_empty())
    }
}

impl ToolDatabase {
    /// What the feeds of the bit `name` are for, picked for `pick` as [`Self::pick_in`]
    /// picks it (the active material when `None`). `None` when it is not in the Bit Library.
    pub fn feeds_source(
        &self,
        name: &str,
        pick: Option<&Pick>,
        library: &MaterialLibrary,
        spindle: SpindleLimits,
    ) -> Option<FeedsSource> {
        let bit = self.get(name)?;
        // an old copy of a bit, one per material, keeps its own material's data
        if let Some(copy) = self.joined_copy(name) {
            return Some(FeedsSource {
                from: FeedsFrom::BitData(copy.material.clone()),
                active: false,
            });
        }
        let active = self.active_pick();
        Some(FeedsSource {
            from: bit.feeds_from(pick.unwrap_or(&active), library, spindle),
            active: pick.is_none() && active != Pick::None,
        })
    }
}

#[cfg(test)]
#[path = "feeds_source_tests.rs"]
mod tests;
