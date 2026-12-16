use super::*;
use crate::preflight::{Check, Limits, check};
use crate::toolpath::Tool;

fn job() -> Job {
    Job {
        width: 200.0,
        height: 200.0,
        thickness: 18.0,
        clearance: 5.0,
        ..Job::default()
    }
}

fn tool() -> Tool {
    Tool {
        name: "6 mm End Mill".into(),
        diameter: 6.0,
        feed_rate: 1500.0,
        plunge_rate: 500.0,
        spindle_speed: 18000.0,
        flute_length: 25.0,
        ..Tool::default()
    }
}

fn mv(kind: MoveKind, x: f64, y: f64, z: f64) -> Move {
    Move {
        kind,
        to: DVec3::new(x, y, z),
    }
}

fn toolpath(name: &str, moves: Vec<Move>) -> Toolpath {
    Toolpath {
        name: name.into(),
        strategy: "pocket_toolpath".into(),
        params: serde_json::Value::Null,
        tool: tool(),
        vectors: vec![],
        moves,
        visible: true,
        power: vec![],
        stale: false,
        group: None,
        drill_bank: None,
        fallbacks: vec![],
        feeds: vec![],
        across: vec![],
        knife: vec![],
    }
}

/// A band 26 mm wide (y 37 to 63) and x 17 to 183 cleared to `depth`: slots 3 mm apart.
fn cleared(depth: f64) -> Toolpath {
    let mut moves = vec![mv(MoveKind::Rapid, 20.0, 40.0, 5.0)];
    for (n, y) in (0..=6).map(|n| (n, 40.0 + 3.0 * f64::from(n))) {
        let (x0, x1) = if n % 2 == 0 {
            (20.0, 180.0)
        } else {
            (180.0, 20.0)
        };
        moves.push(mv(MoveKind::Rapid, x0, y, 5.0));
        moves.push(mv(MoveKind::Plunge, x0, y, -depth));
        moves.push(mv(MoveKind::Cut, x1, y, -depth));
        moves.push(mv(MoveKind::Rapid, x1, y, 5.0));
    }
    toolpath("First pocket", moves)
}

/// Along y = 50 from x 60 to 140 and back, down 2 mm a pass to `depth`.
fn passes(name: &str, depth: f64) -> Toolpath {
    let mut moves = vec![mv(MoveKind::Rapid, 60.0, 50.0, 5.0)];
    let mut x = 60.0;
    let mut z = 0.0;
    while z > -depth + 1e-9 {
        z -= 2.0;
        moves.push(mv(MoveKind::Plunge, x, 50.0, z));
        x = if x == 60.0 { 140.0 } else { 60.0 };
        moves.push(mv(MoveKind::Cut, x, 50.0, z));
    }
    moves.push(mv(MoveKind::Rapid, x, 50.0, 5.0));
    toolpath(name, moves)
}

fn lifting() -> AirRemoval {
    AirRemoval {
        across: Across::Lift,
        max_rate: [5000.0, 5000.0, 1500.0],
    }
}

fn staying() -> AirRemoval {
    AirRemoval {
        across: Across::StayDown,
        max_rate: [5000.0, 5000.0, 1500.0],
    }
}

/// The depths `toolpath` cuts along X at.
fn cut_depths(toolpath: &Toolpath) -> Vec<f64> {
    toolpath
        .moves
        .windows(2)
        .filter(|w| w[1].kind == MoveKind::Cut && (w[0].to.x - w[1].to.x).abs() > 1.0)
        .map(|w| w[1].to.z)
        .collect()
}

#[test]
fn a_pocket_inside_an_earlier_one_lifts_over_the_passes_through_air() {
    let mut paths = [cleared(6.0), passes("Second pocket", 10.0)];
    let removed = remove_air(&job(), &mut paths, &lifting());
    // the floor is at 6 mm: the passes at 2 and 4 mm are air, the one at 6 grazes the floor
    assert_eq!(cut_depths(&paths[1]), vec![-6.0, -8.0, -10.0]);
    assert!(
        (removed.length - (7.0 + 80.0 + 2.0 + 80.0)).abs() < 1e-6,
        "{removed:?}"
    );
    assert!(removed.minutes > 0.05, "{removed:?}");
    // the first pocket, cut into uncut material, is as it was
    assert_eq!(paths[0], cleared(6.0));
}

#[test]
fn after_lifting_the_cut_goes_on_from_where_it_left_the_air() {
    let mut paths = [cleared(6.0), passes("Second pocket", 10.0)];
    remove_air(&job(), &mut paths, &lifting());
    let moves = &paths[1].moves;
    // down at the rapid rate to just above where the air ended, then the plunge rate
    let i = moves
        .iter()
        .position(|m| m.kind == MoveKind::Plunge && (m.to.z + 4.0).abs() < 1e-9)
        .expect("comes back down to where the air ended");
    assert_eq!(moves[i - 1].kind, MoveKind::Rapid);
    assert!((moves[i - 1].to.z + 3.0).abs() < 1e-9, "{:?}", moves[i - 1]);
    assert_eq!(moves[i + 1].to.z, -6.0);
}

#[test]
fn a_toolpath_saved_alone_keeps_every_pass() {
    let mut alone = [passes("Second pocket", 10.0)];
    let removed = remove_air(&job(), &mut alone, &lifting());
    assert_eq!(alone[0], passes("Second pocket", 10.0));
    assert_eq!(removed, Removed::default());
}

#[test]
fn a_pass_that_touches_material_is_kept() {
    // a spring pass: the same slot again cuts nothing but rubs the walls and the floor
    let slot = || {
        toolpath(
            "Slot",
            vec![
                mv(MoveKind::Rapid, 20.0, 100.0, 5.0),
                mv(MoveKind::Plunge, 20.0, 100.0, -3.0),
                mv(MoveKind::Cut, 180.0, 100.0, -3.0),
                mv(MoveKind::Rapid, 180.0, 100.0, 5.0),
            ],
        )
    };
    for how in [lifting(), staying()] {
        let mut paths = [slot(), slot()];
        remove_air(&job(), &mut paths, &how);
        assert_eq!(paths[1], slot(), "{how:?}");
    }
}

#[test]
fn a_cut_near_a_wall_still_standing_is_kept() {
    // along y = 61.5: the bit's edge 1.5 mm short of the band's wall at y 63 (as close as
    // the simulation's cells and the side margin allow is not air)
    let along = |y: f64| {
        toolpath(
            "Near",
            vec![
                mv(MoveKind::Rapid, 60.0, y, 5.0),
                mv(MoveKind::Plunge, 60.0, y, -2.0),
                mv(MoveKind::Cut, 140.0, y, -2.0),
                mv(MoveKind::Rapid, 140.0, y, 5.0),
            ],
        )
    };
    let mut paths = [cleared(6.0), along(58.5)];
    remove_air(&job(), &mut paths, &staying());
    assert_eq!(paths[1], along(58.5));
}

#[test]
fn staying_down_crosses_air_at_a_fast_feed_and_slows_before_material() {
    let mut paths = [cleared(6.0), passes("Second pocket", 10.0)];
    let removed = remove_air(&job(), &mut paths, &staying());
    let path = &paths[1];
    assert_eq!(path.feeds.len(), path.moves.len());
    // the same path: every original point is still on it, in order
    let original = passes("Second pocket", 10.0);
    let mut from = 0;
    for m in &original.moves {
        from += path.moves[from..]
            .iter()
            .position(|n| n == m)
            .expect("every move kept");
    }
    // no rapids added, and plunges keep their rate
    let rapids = |t: &Toolpath| t.moves.iter().filter(|m| m.kind == MoveKind::Rapid).count();
    assert_eq!(rapids(path), rapids(&original));
    for (m, &f) in path.moves.iter().zip(&path.feeds) {
        if m.kind != MoveKind::Cut {
            assert_eq!(f, 0.0);
        }
        assert!(f <= 5000.0);
    }
    // the pass at 4 mm ends at x 60 then plunges into the floor: its last 3.5 mm (the bit's
    // radius and the side margin) at the cutting feed
    let i = path
        .moves
        .iter()
        .position(|m| m.to == DVec3::new(60.0, 50.0, -4.0))
        .unwrap();
    assert_eq!(path.feeds[i], 0.0);
    assert!(
        (path.moves[i - 1].to.x - 63.5).abs() < 1e-9,
        "{:?}",
        path.moves[i - 1]
    );
    assert_eq!(path.feeds[i - 1], 5000.0);
    // the passes that meet material are at the cutting feed
    let j = path
        .moves
        .iter()
        .position(|m| m.to == DVec3::new(140.0, 50.0, -6.0))
        .unwrap();
    assert_eq!(path.feeds[j], 0.0);
    assert!(removed.minutes > 0.0, "{removed:?}");
}

#[test]
fn a_short_hop_is_not_worth_lifting_over() {
    // two pockets 4 mm deep side by side, the second's 2 mm pass over the first's floor for
    // only a few millimetres
    let first = toolpath(
        "First",
        vec![
            mv(MoveKind::Rapid, 100.0, 100.0, 5.0),
            mv(MoveKind::Plunge, 100.0, 100.0, -4.0),
            mv(MoveKind::Cut, 100.0, 100.0, -4.0),
            mv(MoveKind::Rapid, 100.0, 100.0, 5.0),
        ],
    );
    let second = toolpath(
        "Second",
        vec![
            mv(MoveKind::Rapid, 100.0, 100.0, 5.0),
            mv(MoveKind::Plunge, 100.0, 100.0, -1.0),
            mv(MoveKind::Rapid, 100.0, 100.0, 5.0),
        ],
    );
    let mut paths = [first, second.clone()];
    remove_air(&job(), &mut paths, &lifting());
    assert_eq!(paths[1], second);
}

#[test]
fn rotary_and_double_sided_jobs_and_lasers_are_left_alone() {
    let mut rotary = job();
    rotary.rotary = Some(crate::document::Rotary::round(
        50.0,
        crate::document::Along::default(),
    ));
    let mut paths = [cleared(6.0), passes("Second pocket", 10.0)];
    remove_air(&rotary, &mut paths, &lifting());
    assert_eq!(paths[1], passes("Second pocket", 10.0));

    let mut laser = passes("Laser", 10.0);
    laser.power = vec![50.0; laser.moves.len()];
    let mut paths = [cleared(6.0), laser.clone()];
    remove_air(&job(), &mut paths, &lifting());
    assert_eq!(paths[1], laser);
}

#[test]
fn what_is_left_passes_the_checks_before_cutting() {
    for how in [lifting(), staying()] {
        let mut paths = [cleared(6.0), passes("Second pocket", 10.0)];
        remove_air(&job(), &mut paths, &how);
        let doc = crate::document::Document {
            job: job(),
            material_checked: true,
            ..crate::document::Document::default()
        };
        let found = check(&doc, &[&paths[0], &paths[1]], &Limits::default());
        let checks: Vec<Check> = found.iter().map(|f| f.check).collect();
        assert!(!checks.contains(&Check::Rapids), "{how:?}: {found:?}");
        assert!(!checks.contains(&Check::AirCutting), "{how:?}: {found:?}");
    }
}
