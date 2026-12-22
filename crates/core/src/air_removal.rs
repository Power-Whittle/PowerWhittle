//! Air removal: before toolpaths are saved, their cutting moves through air are taken out.
//! The toolpaths being saved are cut in their order into uncut material (the same height-grid
//! simulation the checks before cutting use), and a run of cutting moves that stays clear of
//! everything the toolpaths before it left, by a margin below and to the side, is cut air:
//! the bit lifts over it and comes back down where it meets material again, or stays down
//! and crosses it at a fast feed, slowing to the cutting feed before it gets there.
//!
//! Only what earlier toolpaths in the same save cut away counts: a toolpath saved alone
//! starts on uncut material, so nothing of it is taken out and it is safe on a fresh board.
//! A toolpath's own passes are planned from the top as before, so the first pass that meets
//! material takes one pass depth. A move that touches material, however little (a finishing
//! or spring pass), is kept.

use crate::document::Job;
use crate::simulation::Material;
use crate::toolpath::{Move, MoveKind, Toolpath};
use crate::work::each;
use glam::DVec3;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// How far to the side of the bit material may be, beyond the simulation's cells, for a
/// move to be air when it lifts over the air, mm.
const SIDE_LIFTING: f64 = 0.2;

/// The same when it stays down at a fast feed, mm: a bit rubbing a wall at that feed drags
/// sideways and marks it.
const SIDE_STAYING: f64 = 0.5;

/// How far above where it meets material again the bit comes down at the rapid rate after
/// lifting over air, mm; the rest at the plunge rate.
const DROP_GAP: f64 = 1.0;

/// Shorter than this, a stretch of air is not worth changing, mm.
const SHORTEST: f64 = 1.0;

/// How a stretch of air is crossed once it is found.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Across {
    /// Up to the clearance height, across at the rapid rate, and back down where the cut
    /// meets material again: only where that is quicker than cutting the air
    #[default]
    #[schemars(title = "Lift and rapid")]
    Lift,
    /// The same path at a fast feed (no extra plunges), slowing to the cutting feed before
    /// the bit meets material again
    #[schemars(title = "Stay down at a fast feed")]
    StayDown,
}

/// How air is taken out, and how fast the machine moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AirRemoval {
    pub across: Across,
    /// The fastest each axis moves, X, Y, Z, mm/min: a fast feed never passes it, and
    /// rapids are timed by it.
    pub max_rate: [f64; 3],
}

/// What air removal took out of the toolpaths.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Removed {
    /// How far the bit no longer cuts through air at its cutting feed, mm.
    pub length: f64,
    /// About how much quicker the toolpaths run for it, minutes.
    pub minutes: f64,
}

/// Takes the air out of `toolpaths`, cut in this order on `job`. Rotary and double-sided
/// jobs, lasers, drill banks and toolpaths that hold the bit off the turning axis are left
/// as they are.
pub fn remove_air(job: &Job, toolpaths: &mut [Toolpath], how: &AirRemoval) -> Removed {
    let mut removed = Removed::default();
    if job.rotary.is_some() || job.double_sided.is_some() {
        return removed;
    }
    let all: Vec<&Toolpath> = toolpaths.iter().collect();
    let Some(cells) = crate::preflight::cells_across(job, &all) else {
        return removed;
    };
    let mut material = Material::new(job, cells);
    for toolpath in toolpaths.iter_mut() {
        if crate::progress::cancelled() {
            break;
        }
        // the spoilboard is flattened with nothing on it, and a laser burns rather than cuts
        if crate::preflight::flattens_spoilboard(toolpath) || !toolpath.power.is_empty() {
            continue;
        }
        let changes = toolpath.drill_bank.is_none()
            && toolpath.across.is_empty()
            && toolpath.feeds.is_empty()
            && toolpath.knife.is_empty();
        let air = if changes {
            in_air(&material, toolpath, how.across)
        } else {
            vec![]
        };
        material.cut(toolpath);
        if air.iter().any(|&a| a) {
            let (moves, feeds, taken) = crossed(job, toolpath, &air, how);
            toolpath.moves = moves;
            toolpath.feeds = feeds;
            removed.length += taken.length;
            removed.minutes += taken.minutes;
        }
    }
    removed
}

/// Whether each of `toolpath`'s moves cuts only air in `material` (what the toolpaths before
/// it left): a cut or plunge clear of it by [`crate::preflight::clear_of`] below, and with a
/// bit wider by the side margin and the cells' half diagonal, still clear.
fn in_air(material: &Material, toolpath: &Toolpath, across: Across) -> Vec<bool> {
    let tool = &toolpath.tool;
    if tool.diameter <= 0.0 {
        return vec![false; toolpath.moves.len()];
    }
    let below = crate::preflight::clear_of(tool, material.cell);
    let side = match across {
        Across::Lift => SIDE_LIFTING,
        Across::StayDown => SIDE_STAYING,
    } + material.cell * std::f64::consts::FRAC_1_SQRT_2;
    let mut wide = tool.clone();
    wide.diameter += 2.0 * side;
    let peaks = material.peaks();
    let pairs: Vec<(usize, DVec3, DVec3)> = (1..toolpath.moves.len())
        .map(|i| (i, toolpath.moves[i - 1].to, toolpath.moves[i].to))
        .collect();
    let mut air = vec![false; toolpath.moves.len()];
    let found = each(&pairs, |&(i, a, b)| {
        let kind = toolpath.moves[i].kind;
        kind != MoveKind::Rapid
            && a.distance(b) > 0.0
            && material.overcut_near(&wide, a, b, &peaks, 2.0 * below) < -below
    });
    for (&(i, ..), found) in pairs.iter().zip(found) {
        air[i] = found;
    }
    air
}

/// `toolpath`'s moves with each run of moves in `air` crossed as `how` says, the feed of
/// each move (empty when all are the tool's), and what that took out.
fn crossed(
    job: &Job,
    toolpath: &Toolpath,
    air: &[bool],
    how: &AirRemoval,
) -> (Vec<Move>, Vec<f64>, Removed) {
    let moves = &toolpath.moves;
    let mut out: Vec<Move> = Vec::with_capacity(moves.len());
    let mut feeds: Vec<f64> = Vec::with_capacity(moves.len());
    let mut taken = Removed::default();
    let mut i = 0;
    while i < moves.len() {
        if !air[i] {
            out.push(moves[i]);
            feeds.push(0.0);
            i += 1;
            continue;
        }
        let end = (i..moves.len()).find(|&j| !air[j]).unwrap_or(moves.len());
        let run = &moves[i - 1..end];
        let length: f64 = run.windows(2).map(|w| w[0].to.distance(w[1].to)).sum();
        let crossing = if length < SHORTEST {
            None
        } else {
            match how.across {
                Across::Lift => lifted(job, toolpath, run, how),
                Across::StayDown => stayed_down(toolpath, run, how),
            }
        };
        if let Some((replaced, fed, saved)) = crossing {
            out.extend(replaced);
            feeds.extend(fed);
            taken.length += length;
            taken.minutes += saved;
        } else {
            out.extend_from_slice(&moves[i..end]);
            feeds.extend(std::iter::repeat_n(0.0, end - i));
        }
        i = end;
    }
    if feeds.iter().all(|&f| f == 0.0) {
        feeds.clear();
    }
    (out, feeds, taken)
}

/// Minutes for a move of `d` (mm) at `rate` (mm/min); none at no rate.
fn minutes(d: f64, rate: f64) -> f64 {
    if rate > 0.0 { d / rate } else { 0.0 }
}

/// The minutes `run` (its first move's end where it starts) takes as the toolpath has it.
fn as_cut(toolpath: &Toolpath, run: &[Move]) -> f64 {
    run.windows(2)
        .map(|w| {
            let rate = match w[1].kind {
                MoveKind::Plunge => toolpath.tool.plunge_rate,
                _ => toolpath.tool.feed_rate,
            };
            minutes(w[0].to.distance(w[1].to), rate)
        })
        .sum()
}

/// The rapid rate across (the slower of X and Y) and down.
fn rapid_rates(how: &AirRemoval) -> (f64, f64) {
    let [x, y, z] = how.max_rate;
    (x.min(y), z)
}

/// Lifting over `run` (from where its first move ends to where its last does): straight up
/// to the clearance height, across at the rapid rate, down at the rapid rate to just above
/// where the cut goes on, and the last of the way at the plunge rate. `None` when that is no
/// quicker, or the machine's rapid rates are not known.
fn lifted(
    job: &Job,
    toolpath: &Toolpath,
    run: &[Move],
    how: &AirRemoval,
) -> Option<(Vec<Move>, Vec<f64>, f64)> {
    let (across, down) = rapid_rates(how);
    if across <= 0.0 || down <= 0.0 {
        return None;
    }
    let (from, to) = (run[0].to, run[run.len() - 1].to);
    let top = job.clearance.max(from.z).max(to.z);
    let drop_to = (to.z + DROP_GAP).min(top);
    let mut moves = vec![];
    let mut at = from;
    let mut time = 0.0;
    let mut go = |kind: MoveKind, p: DVec3, rate: f64, moves: &mut Vec<Move>| {
        let d = at.distance(p);
        if d > 1e-9 {
            time += minutes(d, rate);
            moves.push(Move { kind, to: p });
            at = p;
        }
    };
    go(MoveKind::Rapid, from.with_z(top), down, &mut moves);
    go(MoveKind::Rapid, to.with_z(top), across, &mut moves);
    go(MoveKind::Rapid, to.with_z(drop_to), down, &mut moves);
    go(MoveKind::Plunge, to, toolpath.tool.plunge_rate, &mut moves);
    let before = as_cut(toolpath, run);
    // ponytail: rapids timed at top speed, no acceleration; worth it only when clearly
    // quicker, so a short hop stays a cut
    if time >= 0.8 * before || moves.is_empty() {
        return None;
    }
    let feeds = vec![0.0; moves.len()];
    Some((moves, feeds, before - time))
}

/// Staying down over `run`: the same moves, each cut through the air at a fast feed (the
/// machine's top speed, no faster than Z can follow), except the last stretch before the
/// cut goes on, as long as the bit's radius and the side margin, kept at the cutting feed so
/// it meets material at that. Plunges keep the plunge rate. `None` when the machine's top
/// speed is no faster than the cutting feed, or the run is too short to slow down in.
fn stayed_down(
    toolpath: &Toolpath,
    run: &[Move],
    how: &AirRemoval,
) -> Option<(Vec<Move>, Vec<f64>, f64)> {
    let (fast, z_rate) = rapid_rates(how);
    let feed = toolpath.tool.feed_rate;
    if fast <= feed || feed <= 0.0 {
        return None;
    }
    let slow = toolpath.tool.diameter / 2.0 + SIDE_STAYING;
    // how far each move's end is from the run's end, along the run
    let lengths: Vec<f64> = run.windows(2).map(|w| w[0].to.distance(w[1].to)).collect();
    let total: f64 = lengths.iter().sum();
    if total <= slow {
        return None;
    }
    let mut moves = vec![];
    let mut feeds = vec![];
    let mut gone = 0.0;
    let mut saved = 0.0;
    for (w, &d) in run.windows(2).zip(&lengths) {
        let (a, b) = (w[0].to, w[1].to);
        let m = w[1];
        let speed = |a: DVec3, b: DVec3| {
            let dz = (b.z - a.z).abs();
            let d = a.distance(b);
            if dz > 1e-9 && z_rate > 0.0 {
                fast.min(z_rate * d / dz)
            } else {
                fast
            }
        };
        let slow_from = total - slow;
        if m.kind != MoveKind::Cut || gone >= slow_from {
            moves.push(m);
            feeds.push(0.0);
        } else if gone + d <= slow_from {
            let f = speed(a, b);
            moves.push(m);
            feeds.push(f);
            saved += minutes(d, feed) - minutes(d, f);
        } else {
            // split where the slowing starts
            let split = a.lerp(b, (slow_from - gone) / d);
            let f = speed(a, split);
            moves.push(Move {
                kind: MoveKind::Cut,
                to: split,
            });
            feeds.push(f);
            saved += minutes(a.distance(split), feed) - minutes(a.distance(split), f);
            moves.push(m);
            feeds.push(0.0);
        }
        gone += d;
    }
    (saved > 0.0).then_some((moves, feeds, saved))
}

#[cfg(test)]
mod tests;
