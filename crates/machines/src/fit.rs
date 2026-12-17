//! Which posts fit a machine: those for its controller (its firmware's family) and its Fourth
//! axis, so a post list shows only what the machine can run. **Show all posts** sets this
//! aside for an unusual setup ([`crate::Filter::show_all`]).

use crate::capabilities::{Capabilities, CapabilityDb, Family, Moves};
use crate::library::Library;
use crate::machine::{Firmware, FourthAxis, Machine};

/// What a machine's posts must be for: its controller and its Fourth axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fit {
    /// Its controller's posts only; `None` (firmware Other) for any controller's.
    pub family: Option<Family>,
    /// The 4th axis its firmware can drive: None on standard GRBL whatever was picked.
    pub fourth: FourthAxis,
}

impl Fit {
    /// What fits `machine`.
    pub fn of(machine: &Machine) -> Self {
        let family = match machine.firmware() {
            Firmware::Grbl | Firmware::GrblHal => Some(Family::Grbl),
            Firmware::FluidNc => Some(Family::FluidNc),
            Firmware::Mach => Some(Family::Mach),
            Firmware::Other => None,
        };
        let fourth = if machine.has_rotary() {
            FourthAxis::Rotary
        } else if machine.has_knife_axis() {
            FourthAxis::Knife
        } else {
            FourthAxis::None
        };
        Self { family, fourth }
    }

    /// Whether a post that can do `caps` fits. A post of no known controller (someone's
    /// own, most likely) fits any controller, and any Fourth axis while it needs none.
    /// - None: flat posts (no rotary, no knife).
    /// - Rotary (A): flat posts and rotary posts, so flat jobs can still be saved.
    /// - Knife (C): Knife C posts only; they cut flat work too, with C left where it is.
    pub fn fits(&self, caps: &Capabilities) -> bool {
        let rotary = caps.moves == Moves::Rotary;
        let theirs = caps.family == Family::Other;
        let family = theirs || self.family.is_none_or(|f| f == caps.family);
        let axis = match self.fourth {
            FourthAxis::None => !rotary && !caps.knife,
            FourthAxis::Rotary => !caps.knife,
            FourthAxis::Knife => caps.knife || (theirs && !rotary),
        };
        family && axis
    }

    /// What the list holds, for the line above it: "GRBL / grblHAL posts, Knife (C)".
    pub fn describe(&self) -> String {
        use powerwhittle_i18n::tr;
        let axis = self.fourth.label();
        match (self.family, self.fourth) {
            (Some(f), FourthAxis::None) => tr!("machines-fit", controller = f.label()),
            (Some(f), _) => tr!("machines-fit-axis", controller = f.label(), axis = axis),
            (None, FourthAxis::None) => tr!("machines-fit-any"),
            (None, _) => tr!("machines-fit-any-axis", axis = axis),
        }
    }
}

/// Of `names` (the machine's posts, as [`crate::post_choices`] gives them), those that fit
/// `machine`, for Save Toolpaths to offer; the machine's default and
/// `keep` (the post already picked) are never taken away, nor a post no longer in the
/// library (its own message says so when it is used). Every name with no machine.
pub fn fitting(
    machine: Option<&Machine>,
    names: Vec<String>,
    keep: Option<&str>,
    library: &Library,
    db: &CapabilityDb,
) -> Vec<String> {
    let Some(machine) = machine else {
        return names;
    };
    let fit = Fit::of(machine);
    let entries = library.entries();
    names
        .into_iter()
        .filter(|name| {
            machine.post() == Some(name.as_str())
                || keep == Some(name.as_str())
                || entries
                    .iter()
                    .find(|e| &e.name == name)
                    .is_none_or(|e| fit.fits(&db.of(e)))
        })
        .collect()
}

#[cfg(test)]
mod tests;
