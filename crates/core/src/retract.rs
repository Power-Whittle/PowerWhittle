//! The one rule every toolpath keeps, whichever tool made it: a rapid that travels sideways
//! does it at or above safe Z. Before it the bit lifts straight up to safe Z, and if the
//! rapid was aimed lower it crosses at safe Z and then comes straight down. Applied as each
//! toolpath enters the document, so the preview and the G-code both show the lift and no
//! tool can leave it out.

use glam::DVec3;

use crate::document::{Along, Job};
use crate::rotary_axis;
use crate::toolpath::{Move, MoveKind, Toolpath};

/// Sideways or vertical gaps smaller than this are rounding, not travel, mm.
const NEAR: f64 = 1e-6;

/// The height a sideways rapid must keep to, above the material surface: the clearance gap,
/// on a rotary job raised so the material's corners can turn under the bit.
#[must_use]
pub fn safe_z(job: &Job) -> f64 {
    if job.rotary.is_some() {
        job.turning_gap()
    } else {
        job.clearance
    }
}

/// Where the bit really is at each of a toolpath's moves. A bit held off the turning axis has
/// its moves kept where its tip cuts on the unrolled material. There a straight lift looks
/// like a move round the material, and a lift straight up would turn A with the bit still in
/// the cut, so the rule works with how far A is turned and how high the bit is, as the post
/// writes them.
struct Places {
    /// The material's radius and which of X and Y goes round it; none when the moves are
    /// already where the bit is.
    held: Option<(f64, usize)>,
}

impl Places {
    fn of(toolpath: &Toolpath, job: &Job) -> Self {
        let held = job
            .rotary
            .filter(|_| !toolpath.across.is_empty())
            .map(|r| (r.diameter / 2.0, usize::from(r.along == Along::X)));
        Self { held }
    }

    /// Where the bit is for a move to `to`, held `across` off the axis.
    fn bit(&self, mut to: DVec3, across: f64) -> DVec3 {
        if let Some((radius, round)) = self.held {
            (to[round], to.z) = rotary_axis::held_at(radius, to[round], to.z, across);
        }
        to
    }

    /// The move that puts the bit at `bit`, held `across`: what [`Self::bit`] undoes.
    fn kept(&self, mut bit: DVec3, across: f64) -> DVec3 {
        if let Some((radius, round)) = self.held {
            (bit[round], bit.z) = rotary_axis::tip_of(radius, bit[round], bit.z, across);
        }
        bit
    }
}

/// Whether the bit travels sideways from `a` to `b`: each where it is, and how far across the
/// turning axis it is held.
fn sideways(a: (DVec3, f64), b: (DVec3, f64)) -> bool {
    a.0.truncate().distance(b.0.truncate()) > NEAR || (a.1 - b.1).abs() > NEAR
}

/// `toolpath` with a lift to safe Z before every sideways rapid that starts below it, and
/// every sideways rapid aimed below it crossing at safe Z and then going straight down. The
/// moves' powers, feeds and across offsets, and a drill bank's plunges, stay with their moves;
/// the added moves are rapids, with the laser off and at the tool's own rate.
#[must_use]
pub fn retracted(mut toolpath: Toolpath, job: &Job) -> Toolpath {
    let safe = safe_z(job);
    let count = toolpath.moves.len();
    // a list that does not match its moves is left as it is, for the post to refuse: moves
    // added here could make the two the same length again, each at another move's place
    // a knife turned by its axis lifts out to turn, so its lifts are its own to choose
    if !toolpath.knife.is_empty()
        || [&toolpath.power, &toolpath.feeds, &toolpath.across]
            .iter()
            .any(|list| !list.is_empty() && list.len() != count)
    {
        return toolpath;
    }
    let places = Places::of(&toolpath, job);
    let across = |i: usize| toolpath.across.get(i).copied().unwrap_or(0.0);
    let mut out: Vec<Move> = Vec::with_capacity(count);
    // for each new move, the old one it goes with, and how far across it is held when it is
    // an added one
    let mut origin: Vec<(usize, Option<f64>)> = Vec::with_capacity(count);
    let mut before: Option<(DVec3, f64)> = None;
    for (i, m) in toolpath.moves.iter().enumerate() {
        let to = (places.bit(m.to, across(i)), across(i));
        // the bit starts each toolpath at safe Z, above wherever the first move goes
        let from = before.unwrap_or((to.0.with_z(safe), to.1));
        if m.kind == MoveKind::Rapid && sideways(from, to) {
            let mut add = |(bit, held): (DVec3, f64), with: usize| {
                out.push(Move {
                    kind: MoveKind::Rapid,
                    to: places.kept(bit.with_z(safe), held),
                });
                origin.push((with, Some(held)));
            };
            if from.0.z < safe - NEAR {
                // goes with the move before it: a drill bank lifts out of one hit before it
                // changes drills for the next
                add(from, i.saturating_sub(1));
            }
            if to.0.z < safe - NEAR {
                add(to, i);
            }
        }
        out.push(*m);
        origin.push((i, None));
        before = Some(to);
    }
    if out.len() == count {
        return toolpath;
    }
    let spread = |values: &[f64]| -> Vec<f64> {
        if values.is_empty() {
            return vec![];
        }
        origin
            .iter()
            .map(|&(i, added)| if added.is_some() { 0.0 } else { values[i] })
            .collect()
    };
    let (power, feeds) = (spread(&toolpath.power), spread(&toolpath.feeds));
    if !toolpath.across.is_empty() {
        toolpath.across = origin
            .iter()
            .map(|&(i, added)| added.unwrap_or_else(|| toolpath.across[i]))
            .collect();
    }
    (toolpath.power, toolpath.feeds) = (power, feeds);
    if let Some(bank) = &mut toolpath.drill_bank {
        let at = |old: usize| origin.partition_point(|&(i, _)| i < old);
        for hit in &mut bank.hits {
            (hit.start, hit.end) = (at(hit.start), at(hit.end));
        }
    }
    toolpath.moves = out;
    toolpath
}

/// The first sideways rapid in `toolpath` that starts or ends below safe Z: its index, if any.
#[must_use]
pub fn low_rapid(toolpath: &Toolpath, job: &Job) -> Option<usize> {
    let safe = safe_z(job);
    let places = Places::of(toolpath, job);
    let mut before: Option<(DVec3, f64)> = None;
    for (i, m) in toolpath.moves.iter().enumerate() {
        let across = toolpath.across.get(i).copied().unwrap_or(0.0);
        let to = (places.bit(m.to, across), across);
        let from = before.unwrap_or((to.0.with_z(safe), across));
        if m.kind == MoveKind::Rapid && sideways(from, to) && from.0.z.min(to.0.z) < safe - NEAR {
            return Some(i);
        }
        before = Some(to);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mv(kind: MoveKind, x: f64, y: f64, z: f64) -> Move {
        Move {
            kind,
            to: DVec3::new(x, y, z),
        }
    }

    fn path(moves: Vec<Move>) -> Toolpath {
        Toolpath {
            name: "t".into(),
            strategy: String::new(),
            params: serde_json::Value::Null,
            tool: crate::toolpath::Tool::default(),
            vectors: vec![],
            moves,
            visible: true,
            power: vec![],
            stale: false,
            group: None,
            drill_bank: None,
            fallbacks: vec![],
            across: vec![],
            feeds: vec![],
            knife: vec![],
        }
    }

    /// A flat job whose safe Z is 5 mm.
    fn flat() -> Job {
        Job {
            clearance: 5.0,
            ..Job::default()
        }
    }

    use MoveKind::{Cut, Plunge, Rapid};

    #[test]
    fn a_low_rapid_between_cuts_lifts_crosses_at_safe_z_and_comes_down() {
        let p = path(vec![
            mv(Rapid, 0.0, 0.0, 5.0),
            mv(Plunge, 0.0, 0.0, -3.0),
            mv(Cut, 10.0, 0.0, -3.0),
            // a tool that hopped across just above the material
            mv(Rapid, 20.0, 0.0, 1.0),
            mv(Plunge, 20.0, 0.0, -3.0),
        ]);
        let r = retracted(p, &flat());
        let z: Vec<_> = r.moves.iter().map(|m| (m.to.x, m.to.z)).collect();
        assert_eq!(
            z,
            [
                (0.0, 5.0),
                (0.0, -3.0),
                (10.0, -3.0),
                (10.0, 5.0),
                (20.0, 5.0),
                (20.0, 1.0),
                (20.0, -3.0)
            ]
        );
        assert_eq!(low_rapid(&r, &flat()), None);
    }

    #[test]
    fn rapids_already_at_safe_z_and_straight_lifts_are_left_alone() {
        let p = path(vec![
            mv(Rapid, 0.0, 0.0, 5.0),
            mv(Plunge, 0.0, 0.0, -3.0),
            mv(Cut, 10.0, 0.0, -3.0),
            mv(Rapid, 10.0, 0.0, 5.0),
            mv(Rapid, 20.0, 0.0, 8.0),
            mv(Rapid, 20.0, 0.0, 2.0),
        ]);
        assert_eq!(retracted(p.clone(), &flat()), p);
    }

    #[test]
    fn a_first_rapid_aimed_low_comes_down_from_safe_z() {
        let p = path(vec![mv(Rapid, 4.0, 4.0, 1.0), mv(Cut, 8.0, 4.0, -1.0)]);
        // nothing before it: the bit is at safe Z over its start, so it only comes down
        assert_eq!(retracted(p.clone(), &flat()), p);
    }

    #[test]
    fn powers_feeds_and_across_stay_with_their_moves() {
        let mut p = path(vec![
            mv(Rapid, 0.0, 0.0, 5.0),
            mv(Cut, 0.0, 0.0, -1.0),
            mv(Rapid, 9.0, 0.0, -1.0),
            mv(Cut, 9.0, 5.0, -1.0),
        ]);
        p.power = vec![0.0, 80.0, 0.0, 60.0];
        p.feeds = vec![0.0, 500.0, 0.0, 700.0];
        p.across = vec![1.0, 2.0, 3.0, 4.0];
        let r = retracted(p, &flat());
        assert_eq!(r.moves.len(), 6);
        assert_eq!(r.power, [0.0, 80.0, 0.0, 0.0, 0.0, 60.0]);
        assert_eq!(r.feeds, [0.0, 500.0, 0.0, 0.0, 0.0, 700.0]);
        // the lift holds where the bit was; the crossing where it goes
        assert_eq!(r.across, [1.0, 2.0, 2.0, 3.0, 3.0, 4.0]);
    }

    #[test]
    fn a_list_that_lost_step_with_its_moves_is_left_for_the_post_to_refuse() {
        let mut p = path(vec![
            mv(Rapid, 0.0, 0.0, 5.0),
            mv(Cut, 0.0, 0.0, -1.0),
            mv(Rapid, 9.0, 0.0, -1.0),
        ]);
        // two more than the moves: the lift and the crossing would have hidden it
        p.across = vec![0.0; 5];
        assert_eq!(retracted(p.clone(), &flat()), p);
    }

    #[test]
    fn a_drill_bank_lifts_out_of_a_hit_before_the_next_one() {
        let mut p = path(vec![
            mv(Rapid, 0.0, 0.0, 5.0),
            mv(Plunge, 0.0, 0.0, -3.0),
            mv(Rapid, 0.0, 0.0, 1.0),
            mv(Rapid, 30.0, 0.0, 1.0),
            mv(Plunge, 30.0, 0.0, -3.0),
            mv(Rapid, 30.0, 0.0, 5.0),
        ]);
        p.drill_bank = Some(crate::drill_bank::BankToolpath {
            bank: crate::drill_bank::DrillBank::default(),
            hits: vec![
                crate::drill_bank::BankHit {
                    start: 0,
                    end: 3,
                    ..Default::default()
                },
                crate::drill_bank::BankHit {
                    start: 3,
                    end: 6,
                    ..Default::default()
                },
            ],
        });
        let r = retracted(p, &flat());
        let hits = &r.drill_bank.as_ref().unwrap().hits;
        // the drills change between hits, so the first one ends clear of the material
        assert_eq!((hits[0].start, hits[0].end), (0, 4));
        assert_eq!((hits[1].start, hits[1].end), (4, 8));
        assert_eq!(r.moves[3].to, DVec3::new(0.0, 0.0, 5.0));
        assert_eq!(r.moves[4].to, DVec3::new(30.0, 0.0, 5.0));
    }

    /// A bit held 5 mm off the axis of a 40 mm cylinder along X, safe Z 5 mm. Each place is
    /// how far A is turned (as mm round the material) and how high the bit is, kept as the
    /// rotary toolpaths keep it.
    fn held(places: &[(MoveKind, f64, f64)]) -> (Toolpath, Job) {
        let moves = places
            .iter()
            .map(|&(kind, round, z)| {
                let (w, z) = rotary_axis::tip_of(20.0, round, z, 5.0);
                mv(kind, 10.0, w, z)
            })
            .collect();
        let mut p = path(moves);
        p.across = vec![5.0; places.len()];
        let mut job = Job::rotary(60.0, 40.0, Along::X);
        job.clearance = 5.0;
        (p, job)
    }

    #[test]
    fn a_bit_held_off_the_axis_that_already_lifts_straight_up_is_left_alone() {
        let (p, job) = held(&[
            (Rapid, 0.0, 5.0),
            (Plunge, 0.0, -6.0),
            (Cut, 3.0, -6.0),
            (Rapid, 3.0, 5.0),
            (Rapid, 9.0, 5.0),
            (Rapid, 9.0, 0.5),
            (Plunge, 9.0, -6.0),
        ]);
        assert_eq!(low_rapid(&p, &job), None);
        assert_eq!(retracted(p.clone(), &job), p);
    }

    #[test]
    fn a_bit_held_off_the_axis_lifts_without_turning_a() {
        let (p, job) = held(&[
            (Rapid, 0.0, 5.0),
            (Plunge, 0.0, -6.0),
            (Rapid, 9.0, -2.0),
            (Plunge, 9.0, -6.0),
        ]);
        assert_eq!(low_rapid(&p, &job), Some(2));
        let r = retracted(p, &job);
        assert_eq!(low_rapid(&r, &job), None);
        assert_eq!(r.across, [5.0; 6]);
        let bit: Vec<(f64, f64)> = r
            .moves
            .iter()
            .map(|m| rotary_axis::held_at(20.0, m.to.y, m.to.z, 5.0))
            .collect();
        let wanted = [
            (0.0, 5.0),
            (0.0, -6.0),
            (0.0, 5.0),
            (9.0, 5.0),
            (9.0, -2.0),
            (9.0, -6.0),
        ];
        assert_eq!(bit.len(), wanted.len());
        for (b, w) in bit.iter().zip(wanted) {
            assert!(
                (b.0 - w.0).abs() < 1e-9 && (b.1 - w.1).abs() < 1e-9,
                "{bit:?}"
            );
        }
    }

    #[test]
    fn moving_only_across_the_axis_is_sideways_too() {
        let (mut p, job) = held(&[(Rapid, 0.0, 5.0), (Plunge, 0.0, -6.0)]);
        let (w, z) = rotary_axis::tip_of(20.0, 0.0, -6.0, -5.0);
        p.moves.push(mv(Rapid, 10.0, w, z));
        p.across.push(-5.0);
        assert_eq!(low_rapid(&p, &job), Some(2));
        let r = retracted(p, &job);
        assert_eq!(r.across, [5.0, 5.0, 5.0, -5.0, -5.0]);
        assert_eq!(low_rapid(&r, &job), None);
    }

    #[test]
    fn safe_z_is_the_clearance_or_on_a_rotary_job_the_turning_gap() {
        let flat = Job::default();
        assert!((safe_z(&flat) - flat.clearance).abs() < 1e-12);
        let round = Job::rotary(300.0, 40.0, Along::X);
        assert!(safe_z(&round) >= round.clearance);
    }
}
