//! The one rule every toolpath keeps, whichever tool made it: a rapid that travels sideways
//! does it at or above safe Z. Before it the bit lifts straight up to safe Z, and if the
//! rapid was aimed lower it crosses at safe Z and then comes straight down. Applied as each
//! toolpath enters the document, so the preview and the G-code both show the lift and no
//! tool can leave it out.

use glam::DVec3;

use crate::document::Job;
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

/// `toolpath` with a lift to `safe` before every sideways rapid that starts below it, and
/// every sideways rapid aimed below it crossing at `safe` and then going straight down. The
/// moves' powers, feeds and across offsets, and a drill bank's plunges, stay with their moves;
/// the added moves are rapids, with the laser off and at the tool's own rate.
#[must_use]
pub fn retracted(mut toolpath: Toolpath, safe: f64) -> Toolpath {
    let moves = &toolpath.moves;
    // the bit starts each toolpath at safe Z, above wherever the first move goes
    let mut at = moves
        .first()
        .map_or(DVec3::ZERO, |m| m.to.truncate().extend(safe));
    let mut out: Vec<Move> = Vec::with_capacity(moves.len());
    // which of the old moves each new one came from (an added one: the move it leads to)
    let mut origin: Vec<usize> = Vec::with_capacity(moves.len());
    // the across offset each added move holds: where the bit already was, or where it goes
    let mut held: Vec<Option<usize>> = Vec::with_capacity(moves.len());
    for (i, m) in moves.iter().enumerate() {
        let sideways = (m.to.truncate() - at.truncate()).length() > NEAR;
        if m.kind == MoveKind::Rapid && sideways {
            if at.z < safe - NEAR {
                out.push(Move {
                    kind: MoveKind::Rapid,
                    to: at.truncate().extend(safe),
                });
                origin.push(i);
                held.push(Some(i.saturating_sub(1)));
            }
            if m.to.z < safe - NEAR {
                out.push(Move {
                    kind: MoveKind::Rapid,
                    to: m.to.truncate().extend(safe),
                });
                origin.push(i);
                held.push(Some(i));
            }
        }
        out.push(*m);
        origin.push(i);
        held.push(None);
        at = m.to;
    }
    if out.len() == moves.len() {
        return toolpath;
    }
    let count = toolpath.moves.len();
    // a list that does not match its moves is left as it is, for the post to refuse
    let spread = |values: &[f64], added: f64| -> Vec<f64> {
        if values.len() != count {
            return values.to_vec();
        }
        origin
            .iter()
            .zip(&held)
            .map(|(&o, h)| match h {
                None => values.get(o).copied().unwrap_or(added),
                Some(_) => added,
            })
            .collect()
    };
    toolpath.power = spread(&toolpath.power, 0.0);
    toolpath.feeds = spread(&toolpath.feeds, 0.0);
    if toolpath.across.len() == count {
        let across = &toolpath.across;
        toolpath.across = origin
            .iter()
            .zip(&held)
            .map(|(&o, h)| across.get(h.unwrap_or(o)).copied().unwrap_or(0.0))
            .collect();
    }
    // a drill bank's plunges keep their moves, and the lifts that lead to them
    if let Some(bank) = &mut toolpath.drill_bank {
        let at = |old: usize| origin.partition_point(|&o| o < old);
        for hit in &mut bank.hits {
            (hit.start, hit.end) = (at(hit.start), at(hit.end));
        }
    }
    toolpath.moves = out;
    toolpath
}

/// The first sideways rapid in `moves` that starts or ends below `safe`: its index, if any.
#[must_use]
pub fn low_rapid(moves: &[Move], safe: f64) -> Option<usize> {
    let mut at = moves.first()?.to.truncate().extend(safe);
    for (i, m) in moves.iter().enumerate() {
        let sideways = (m.to.truncate() - at.truncate()).length() > NEAR;
        if m.kind == MoveKind::Rapid && sideways && (at.z < safe - NEAR || m.to.z < safe - NEAR) {
            return Some(i);
        }
        at = m.to;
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
        let r = retracted(p, 5.0);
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
        assert_eq!(low_rapid(&r.moves, 5.0), None);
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
        assert_eq!(retracted(p.clone(), 5.0), p);
    }

    #[test]
    fn a_first_rapid_aimed_low_comes_down_from_safe_z() {
        let p = path(vec![mv(Rapid, 4.0, 4.0, 1.0), mv(Cut, 8.0, 4.0, -1.0)]);
        // nothing before it: the bit is at safe Z over its start, so it only comes down
        assert_eq!(retracted(p.clone(), 5.0), p);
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
        let r = retracted(p, 5.0);
        assert_eq!(r.moves.len(), 6);
        assert_eq!(r.power, [0.0, 80.0, 0.0, 0.0, 0.0, 60.0]);
        assert_eq!(r.feeds, [0.0, 500.0, 0.0, 0.0, 0.0, 700.0]);
        // the lift holds where the bit was; the crossing where it goes
        assert_eq!(r.across, [1.0, 2.0, 2.0, 3.0, 3.0, 4.0]);
    }

    #[test]
    fn a_drill_banks_plunges_keep_their_moves() {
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
        let r = retracted(p, 5.0);
        let hits = &r.drill_bank.as_ref().unwrap().hits;
        // the second hit now starts with the lift that leads to it
        assert_eq!((hits[0].start, hits[0].end), (0, 3));
        assert_eq!((hits[1].start, hits[1].end), (3, 8));
        assert_eq!(r.moves[3].to, DVec3::new(0.0, 0.0, 5.0));
    }

    #[test]
    fn safe_z_is_the_clearance_or_on_a_rotary_job_the_turning_gap() {
        let flat = Job::default();
        assert!((safe_z(&flat) - flat.clearance).abs() < 1e-12);
        let round = Job::rotary(300.0, 40.0, crate::document::Along::X);
        assert!(safe_z(&round) >= round.clearance);
    }
}
