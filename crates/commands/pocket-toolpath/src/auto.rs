//! Auto clearing: the pocket picks how it is cleared, so someone new to CNC gets a quick,
//! gentle pocket without knowing what a stepover or climb cutting is. It clears adaptively
//! (a thin, steady bite everywhere) at the bit's own pass depth from the Bit Library, and
//! feeds faster for the thinner chip that bite makes; the form says what it picked.

use super::{ClearingMode, Motion, Params, ProfilePass, Strategy};
use powerwhittle_core::entry::{ClearingSettings, Direction, Ways};
use powerwhittle_core::toolpath::Tool;

/// What Auto picked for a pocket.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AutoChoice {
    /// How wide a bite the bit takes, mm (the job's light step).
    pub bite: f64,
    /// How deep each pass goes, mm: the bit's own pass depth.
    pub pass_depth: f64,
    /// How many passes reach the pocket's depth.
    pub passes: usize,
}

/// What Auto picks for `p`'s own bit, with the job's `clearing` settings.
pub fn auto_choice(p: &Params, clearing: &ClearingSettings) -> AutoChoice {
    let levels = p.tool.pass_depths(p.depth);
    // the deepest step from one level to the next (the passes are evened out)
    let pass_depth = levels
        .iter()
        .scan(0.0, |above, &z| {
            let step = *above - z;
            *above = z;
            Some(step)
        })
        .fold(0.0, f64::max);
    AutoChoice {
        bite: clearing.light_bite(p.tool.diameter),
        pass_depth,
        passes: levels.len(),
    }
}

/// `p` with Auto's choices in place of the manual ones left on it (none when it is Manual):
/// adaptive clearing, straight, climb, every pass the same way, once round the edge at each
/// pass with nothing left for it.
pub(crate) fn choices(p: &Params) -> Params {
    if p.clearing != ClearingMode::Auto {
        return p.clone();
    }
    Params {
        strategy: Strategy::Adaptive,
        motion: Motion::Straight,
        direction: Direction::Climb,
        ways: Ways::One,
        profile_pass: ProfilePass::Last,
        edge_allowance: 0.0,
        edge_full_depth: false,
        ..p.clone()
    }
}

/// The stepover, a share of `tool`'s diameter, Auto's adaptive clearing cuts at: the bite,
/// so its feeds are worked out and judged for the thin chip it makes.
pub(crate) fn feeds_step(tool: &Tool, clearing: &ClearingSettings) -> f64 {
    (clearing.light_bite(tool.diameter) / tool.diameter).clamp(0.01, 1.0)
}

/// For an Auto pocket, the stepover (a share of the diameter) its bit's feeds go by, so the
/// form fills in feeds that match the cut; `None` for a Manual one.
pub fn auto_feeds_step(p: &Params, clearing: &ClearingSettings) -> Option<f64> {
    (p.clearing == ClearingMode::Auto).then(|| feeds_step(&p.tool, clearing))
}
