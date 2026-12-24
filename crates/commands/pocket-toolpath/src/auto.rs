//! Auto clearing: the pocket picks how it is cleared, so someone new to CNC gets a quick,
//! gentle pocket without knowing what a stepover or climb cutting is. It clears adaptively
//! (a thin, steady bite everywhere), as deep a pass as the bit is wide, and feeds faster for
//! the thinner chip that bite makes; the form says what it picked.

use super::{ClearingMode, Motion, Params, ProfilePass, Strategy};
use powerwhittle_core::entry::{ClearingSettings, Direction, Ways};
use powerwhittle_core::toolpath::Tool;

/// Auto's pass depth to start with, a share of the bit's diameter, %: a pass as deep as the
/// bit is wide is gentle enough for a hobby router at a thin bite.
pub const PASS_DEPTH: f64 = 100.0;

/// What Auto picked for a pocket.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AutoChoice {
    /// How wide a bite the bit takes, mm (the job's light step).
    pub bite: f64,
    /// How deep each pass goes, mm.
    pub pass_depth: f64,
    /// How many passes reach the pocket's depth.
    pub passes: usize,
}

/// What Auto picks for `p`'s own bit, with the job's `clearing` settings.
pub fn auto_choice(p: &Params, clearing: &ClearingSettings) -> AutoChoice {
    let pass_depth = pass_depth(&p.tool, p.auto_pass_depth);
    AutoChoice {
        bite: clearing.light_bite(p.tool.diameter),
        pass_depth,
        passes: powerwhittle_core::toolpath::pass_depths(p.depth, pass_depth).len(),
    }
}

/// How deep a pass Auto takes with `tool`: `share` % of its diameter, never past its flutes.
fn pass_depth(tool: &Tool, share: f64) -> f64 {
    let wanted = tool.diameter * share.clamp(10.0, 400.0) / 100.0;
    tool.known_flute_length()
        .map_or(wanted, |flutes| wanted.min(flutes))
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

/// `p`'s own bit as Auto cuts with it: its pass depth Auto's. Unchanged when Manual.
pub(crate) fn bit(p: &Params) -> Params {
    if p.clearing != ClearingMode::Auto {
        return p.clone();
    }
    let mut p = p.clone();
    p.tool.pass_depth = pass_depth(&p.tool, p.auto_pass_depth);
    p
}

/// The stepover, a share of `tool`'s diameter, Auto's adaptive clearing cuts at: the bite,
/// so its feeds are worked out and judged for the thin chip it makes.
pub(crate) fn feeds_step(tool: &Tool, clearing: &ClearingSettings) -> f64 {
    (clearing.light_bite(tool.diameter) / tool.diameter).clamp(0.01, 1.0)
}

/// For an Auto pocket, the stepover (a share of the diameter) its bit's feeds go by and the
/// pass depth it cuts at, mm, so the form fills in feeds that match the cut; `None` for a
/// Manual one.
pub fn auto_cut(p: &Params, clearing: &ClearingSettings) -> Option<(f64, f64)> {
    (p.clearing == ClearingMode::Auto).then(|| {
        (
            feeds_step(&p.tool, clearing),
            pass_depth(&p.tool, p.auto_pass_depth),
        )
    })
}
