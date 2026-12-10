//! Hand-worked cases for [`super::recommend`]: each number is worked the long way (in inches
//! where the formula is in inches) and compared with the calculation.

use super::*;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6 * b.abs().max(1.0)
}

macro_rules! assert_close {
    ($a:expr, $b:expr) => {
        assert!(close($a, $b), "{} = {}, not {}", stringify!($a), $a, $b)
    };
}

const SPINDLE: SpindleLimits = SpindleLimits {
    min_rpm: 8000.0,
    max_rpm: 24000.0,
    max_feed: 5000.0,
    power_kw: 1.5,
    rated_rpm: 24000.0,
};

/// A quarter-inch two-flute end mill, made for a 0.1 mm chip.
fn bit() -> BitCut {
    BitCut {
        diameter: 6.35,
        flutes: 2,
        chip_target: 0.1,
        chip_min: 0.05,
        chip_max: 0.2,
        feed: 1800.0,
        rpm: 18000.0,
        pass_depth: 3.0,
        stepover: 0.5,
        meets_full_width: false,
        mills: true,
    }
}

/// The bit clearing a pocket `stepover` apart: its first pass is as wide as the bit.
fn clearing(stepover: f64) -> BitCut {
    BitCut {
        stepover,
        meets_full_width: true,
        ..bit()
    }
}

/// A machine no limit of which is met.
const FAST: SpindleLimits = SpindleLimits {
    max_feed: 50000.0,
    ..SPINDLE
};

fn walnut_at(bit: &BitCut, nudge: f64) -> Recommendation {
    let walnut = wood("Walnut", 1000.0);
    let lookup = |_: &str| Some(walnut.clone());
    let setting = Setting {
        spindle: FAST,
        margin: 0.03,
        materials: &lookup,
        in_class: &|_| vec![],
        nudge: &|_| nudge,
        cut_depth: None,
    };
    recommend(bit, &one("Walnut"), &setting)
}

#[test]
fn clearing_with_a_thin_stepover_feeds_faster_within_the_bit_s_thickest_chip() {
    let full = walnut_at(&clearing(1.0), 1.0);
    let thin = walnut_at(&clearing(0.2), 1.0);
    assert!(thin.feed > 1.2 * full.feed, "{} {}", thin.feed, full.feed);
    // 5% would move each tooth 0.23 mm: more than the 0.2 mm chip its first pass may take
    let thinnest = walnut_at(&clearing(0.05), 1.0);
    let uncapped = BitCut {
        meets_full_width: false,
        ..clearing(0.05)
    };
    let per_tooth = |r: &Recommendation| r.feed / (r.rpm * 2.0);
    assert!(per_tooth(&thinnest) <= 0.2 + 1e-9);
    assert!(per_tooth(&walnut_at(&uncapped, 1.0)) > 0.2);
    // half the bit or more is no thin stepover
    assert_close!(walnut_at(&clearing(0.5), 1.0).feed, full.feed);
}

#[test]
fn clearing_takes_the_power_of_the_bit_s_whole_width() {
    let of = |b: &BitCut| {
        let r = walnut_at(b, 1.0);
        r.power.unwrap().needed / r.feed
    };
    assert_close!(of(&clearing(0.2)), of(&clearing(1.0)));
}

#[test]
fn a_cut_result_still_slows_a_feed_held_by_the_thickest_chip() {
    let held = walnut_at(&clearing(0.05), 1.0).feed;
    assert!(walnut_at(&clearing(0.05), 0.9).feed < held);
    assert_close!(walnut_at(&clearing(0.05), 1.1).feed, held);
}

fn wood(name: &str, sfm: f64) -> MaterialCut {
    MaterialCut {
        name: name.into(),
        sfm,
        sfm_from_hardness: false,
        chip_factor: 1.0,
        energy: 0.02,
        energy_from_class: false,
    }
}

/// Works out `pick` with `materials` and no nudges.
fn run(
    bit: &BitCut,
    pick: &Pick,
    spindle: SpindleLimits,
    materials: &[MaterialCut],
) -> Recommendation {
    let lookup = |n: &str| materials.iter().find(|m| m.name == n).cloned();
    let names: Vec<String> = materials.iter().map(|m| m.name.clone()).collect();
    let in_class = move |_c: MaterialClass| names.clone();
    let setting = Setting {
        spindle,
        margin: 0.03,
        materials: &lookup,
        in_class: &in_class,
        nudge: &|_| 1.0,
        cut_depth: Some(12.0),
    };
    recommend(bit, pick, &setting)
}

fn one(name: &str) -> Pick {
    Pick::Materials(vec![name.into()])
}

#[test]
fn a_material_s_surface_speed_gives_the_speed_then_the_chip_load_the_feed() {
    let r = run(&bit(), &one("Walnut"), SPINDLE, &[wood("Walnut", 1000.0)]);
    // 12 × SFM / (π × D in inches)
    let rpm = 12.0 * 1000.0 / (std::f64::consts::PI * 0.25);
    assert_close!(r.workings.as_ref().unwrap().rpm_from_sfm, rpm);
    // feed = rpm × flutes × chip, then 3% off the speed, the feed kept
    assert_close!(r.feed, rpm * 2.0 * 0.1);
    assert_close!(r.rpm, rpm * 0.97);
    assert_close!(r.chip_load, rpm * 2.0 * 0.1 / (rpm * 0.97 * 2.0));
    assert_eq!(r.source, Source::Calculated("Walnut".into()));
    assert_eq!(r.limits, vec![], "nothing limited, nothing assumed");
    assert_close!(r.pass_depth, 3.0);
    assert_eq!(r.passes, Some(4), "12 mm in 3 mm passes");
    // power: width 3.175 mm × depth 3 mm × feed mm/s × 0.02 J/mm³, against 1.5 kW slowed
    let power = r.power.unwrap();
    assert_close!(power.needed, 3.0 * 3.175 * (rpm * 0.2) / 60.0 * 0.02);
    assert_close!(power.available, 1500.0 * rpm * 0.97 / 24000.0);
}

#[test]
fn a_thin_stepover_moves_each_tooth_further_for_the_same_chip() {
    assert_close!(thinning(0.5), 1.0);
    assert_close!(thinning(0.8), 1.0);
    // 10%: 1 / √(1 − 0.8²) = 1 / 0.6
    assert_close!(thinning(0.1), 1.0 / 0.6);
    // never without bound: a 0 stepover is taken as the least
    assert_close!(thinning(0.0), thinning(THINNING_LEAST_STEPOVER));
    let thin = BitCut {
        stepover: 0.1,
        ..bit()
    };
    // a machine fast enough for the thinned feed (5,093 mm/min)
    let fast = SpindleLimits {
        max_feed: 10000.0,
        ..SPINDLE
    };
    let r = run(&thin, &one("Walnut"), fast, &[wood("Walnut", 1000.0)]);
    let rpm = r.workings.as_ref().unwrap().rpm_from_sfm;
    assert_close!(r.feed, rpm * 2.0 * 0.1 / 0.6);
    // the chip it really cuts is the chip load asked, the margin aside
    assert_close!(r.chip_load, 0.1 / 0.97);
}

#[test]
fn the_speed_stays_inside_the_machine_s_range() {
    // 3000 ft/min on an eighth-inch bit is 91,673 rpm
    let small = BitCut {
        diameter: 3.175,
        ..bit()
    };
    let r = run(&small, &one("Pine"), SPINDLE, &[wood("Pine", 3000.0)]);
    assert!(r.limits.contains(&Limit::RpmAtMax));
    assert_close!(r.rpm, 24000.0 * 0.97);
    assert_close!(r.feed, 24000.0 * 2.0 * 0.1);
    // a slow surface speed on a big bit: held at the slowest, and the margin cannot go below
    let big = BitCut {
        diameter: 25.4,
        ..bit()
    };
    let r = run(&big, &one("Pine"), SPINDLE, &[wood("Pine", 300.0)]);
    assert!(r.limits.contains(&Limit::RpmAtMin));
    assert_close!(r.rpm, 8000.0);
}

#[test]
fn past_the_machine_s_fastest_feed_the_speed_comes_down_to_keep_the_chip() {
    let slow_machine = SpindleLimits {
        max_feed: 2000.0,
        ..SPINDLE
    };
    let r = run(
        &bit(),
        &one("Walnut"),
        slow_machine,
        &[wood("Walnut", 1000.0)],
    );
    assert!(r.limits.contains(&Limit::FeedAtMachineMax));
    assert_close!(r.feed, 2000.0);
    // 2000 / (2 × 0.1) = 10,000 rpm, then the margin
    assert_close!(r.rpm, 10000.0 * 0.97);
    // below the slowest speed: the feed held, the chip thins (it would rub)
    let slower = SpindleLimits {
        max_feed: 1000.0,
        ..SPINDLE
    };
    let r = run(&bit(), &one("Walnut"), slower, &[wood("Walnut", 1000.0)]);
    assert_close!(r.feed, 1000.0);
    assert_close!(r.rpm, 8000.0);
    assert!(
        r.limits
            .contains(&Limit::ChipThinnedByMaxFeed(1000.0 / 16000.0))
    );
    assert_close!(r.chip_load, 1000.0 / 16000.0);
}

#[test]
fn the_chip_load_is_kept_in_the_bit_s_band_with_room_for_the_margin() {
    // a band scaled by the chip factor holds any factor: nudges are what can leave it
    let nudged = |nudge: f64| {
        let materials = [wood("Foam", 1000.0)];
        let lookup = |n: &str| materials.iter().find(|m| m.name == n).cloned();
        let in_class = |_c: MaterialClass| vec![];
        let nudge = move |_: &str| nudge;
        let setting = Setting {
            spindle: SPINDLE,
            margin: 0.03,
            materials: &lookup,
            in_class: &in_class,
            nudge: &nudge,
            cut_depth: Some(12.0),
        };
        recommend(&bit(), &one("Foam"), &setting)
    };
    let r = nudged(5.0);
    assert!(r.limits.contains(&Limit::ChipLoweredToMax));
    // its most, 0.2, less the margin: after the margin it cuts exactly its most
    assert_close!(r.workings.as_ref().unwrap().chip, 0.2 * 0.97);
    assert_close!(r.chip_load, 0.2);
    let r = nudged(0.1);
    assert!(r.limits.contains(&Limit::ChipRaisedToMin));
    assert_close!(r.workings.as_ref().unwrap().chip, 0.05);
    // with no band of its own: half to one and a half times its target
    let open = BitCut {
        chip_min: 0.0,
        chip_max: 0.0,
        ..bit()
    };
    let (least, most) = band(&open, 1.0);
    assert_close!(least, 0.05);
    assert_close!(most, 0.15);
}

#[test]
fn not_enough_power_lowers_the_depth_per_pass_and_keeps_the_feed() {
    let weak = SpindleLimits {
        power_kw: 0.2,
        rated_rpm: 30000.0,
        ..SPINDLE
    };
    let mut metal = wood("Aluminium", 600.0);
    metal.energy = 0.7;
    metal.chip_factor = 0.5;
    let r = run(&bit(), &one("Aluminium"), weak, &[metal]);
    let rpm = 12.0 * 600.0 / (std::f64::consts::PI * 0.25);
    let feed = rpm * 2.0 * 0.05;
    assert_close!(r.feed, feed);
    // constant torque below the rated speed: 200 W × rpm / 30,000
    let available = 200.0 * rpm * 0.97 / 30000.0;
    let per_mm = 3.175 * feed / 60.0 * 0.7;
    assert_close!(r.power.unwrap().available, available);
    assert_close!(r.pass_depth, available / per_mm);
    // compared to within rounding: the depth is worked in another order there
    assert!(r.limits.iter().any(|l| matches!(l,
        Limit::DepthForPower { from, to } if close(*from, 3.0) && close(*to, available / per_mm)
    )));
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let passes = (12.0 / (available / per_mm)).ceil() as u32;
    assert_eq!(r.passes, Some(passes));
}

#[test]
fn a_class_cuts_as_its_slowest_material() {
    let materials = [
        wood("Pine", 1200.0),
        wood("Ironwood", 600.0),
        wood("Oak", 900.0),
    ];
    let r = run(
        &bit(),
        &Pick::Class(MaterialClass::Wood),
        SPINDLE,
        &materials,
    );
    assert_eq!(r.source, Source::Calculated("Ironwood".into()));
    // and several materials (a toolpath over two layers) as the slowest of them
    let two = Pick::Materials(vec!["Pine".into(), "Oak".into()]);
    let r = run(&bit(), &two, SPINDLE, &materials);
    assert_eq!(r.source, Source::Calculated("Oak".into()));
    // a layer naming a class: the class
    let r = run(&bit(), &one("wood"), SPINDLE, &materials);
    assert_eq!(r.source, Source::Calculated("Ironwood".into()));
}

#[test]
fn no_material_or_one_nothing_is_known_about_cuts_with_the_bit_s_own() {
    let materials = [wood("Pine", 1200.0)];
    let r = run(&bit(), &Pick::None, SPINDLE, &materials);
    assert_eq!(r.source, Source::BitOwn);
    assert_eq!((r.feed, r.rpm, r.pass_depth), (1800.0, 18000.0, 3.0));
    assert_close!(r.chip_load, 0.05);
    let r = run(&bit(), &one("Unobtainium"), SPINDLE, &materials);
    assert_eq!(r.source, Source::BitOwn);
    let r = run(
        &bit(),
        &Pick::Materials(vec!["Pine".into(), "Unobtainium".into()]),
        SPINDLE,
        &materials,
    );
    assert_eq!(
        r.source,
        Source::BitOwn,
        "one unknown of several: the bit's own"
    );
}

#[test]
fn bits_the_calculation_does_not_suit_keep_their_own() {
    let materials = [wood("Pine", 1200.0)];
    for odd in [
        BitCut {
            mills: false,
            ..bit()
        },
        BitCut { flutes: 0, ..bit() },
        BitCut {
            diameter: 0.0,
            ..bit()
        },
        BitCut {
            chip_target: 0.0,
            ..bit()
        },
    ] {
        let r = run(&odd, &one("Pine"), SPINDLE, &materials);
        assert_eq!(r.source, Source::NotForThisBit, "{odd:?}");
        assert_eq!(r.feed, 1800.0);
    }
}

#[test]
fn values_the_machine_does_not_give_are_assumed_and_said() {
    let r = run(
        &bit(),
        &one("Pine"),
        SpindleLimits::default(),
        &[wood("Pine", 1000.0)],
    );
    for a in [
        Assumption::SpindleRange,
        Assumption::Power,
        Assumption::RatedRpm,
    ] {
        assert!(r.limits.contains(&Limit::Assumed(a)), "{a:?}");
    }
    assert!(r.rpm <= ASSUMED_MAX_RPM && r.rpm >= ASSUMED_MIN_RPM);
    // no fastest feed: none held to
    assert!(!r.limits.contains(&Limit::FeedAtMachineMax));
    let (s, _) = SpindleLimits::default().resolved();
    assert_close!(s.power_kw, ASSUMED_POWER_KW);
    assert_close!(s.rated_rpm, ASSUMED_MAX_RPM);
}

#[test]
fn a_nudge_moves_the_chip_load_and_undoes() {
    let mut n = ChipNudge::new("Walnut");
    n.report(CutResult::BurnOrDust, 100);
    assert_close!(n.factor, 1.1);
    n.report(CutResult::ChatterOrBogging, 200);
    assert_close!(n.factor, 1.1 * 0.9);
    n.report(CutResult::Clean, 300);
    assert!(n.proven);
    assert_eq!(n.history.len(), 3);
    assert!(n.undo());
    assert!(!n.proven);
    assert!(n.undo() && n.undo());
    assert_close!(n.factor, 1.0);
    assert!(!n.undo(), "nothing left");
    // the nudge goes into the chip load
    let materials = [wood("Walnut", 1000.0)];
    let lookup = |name: &str| materials.iter().find(|m| m.name == name).cloned();
    let setting = Setting {
        spindle: SPINDLE,
        margin: 0.03,
        materials: &lookup,
        in_class: &|_| vec![],
        nudge: &|m| if m == "Walnut" { 1.1 } else { 1.0 },
        cut_depth: None,
    };
    let r = recommend(&bit(), &one("Walnut"), &setting);
    assert_close!(r.workings.as_ref().unwrap().chip, 0.11);
    assert_eq!(r.passes, None);
}

#[test]
fn a_bit_s_band_is_for_wood_and_moves_with_each_material_s_chip_factor() {
    // no band of its own, cutting a metal that wants a third of the wood chip
    let open = BitCut {
        chip_min: 0.0,
        chip_max: 0.0,
        ..bit()
    };
    let aluminium = MaterialCut {
        chip_factor: 0.35,
        ..wood("Aluminium", 400.0)
    };
    let r = run(
        &open,
        &one("Aluminium"),
        SPINDLE,
        std::slice::from_ref(&aluminium),
    );
    assert!(
        !r.limits.contains(&Limit::ChipRaisedToMin),
        "{:?}",
        r.limits
    );
    assert_close!(r.workings.as_ref().unwrap().chip, 0.1 * 0.35);
    // a band of its own is for wood too: 0.05 to 0.2 becomes 0.0175 to 0.07
    let r = run(&bit(), &one("Aluminium"), SPINDLE, &[aluminium]);
    assert!(
        !r.limits.contains(&Limit::ChipRaisedToMin),
        "{:?}",
        r.limits
    );
}

#[test]
fn a_layer_naming_an_old_class_cuts_as_the_class_it_became() {
    let materials = [wood("Pine", 1200.0), wood("Oak", 800.0)];
    let r = run(&bit(), &one("Hardwoods"), SPINDLE, &materials);
    assert_eq!(r.source, Source::Calculated("Oak".into()));
    // Hard Metals became no class: nothing is known, so the bit's own
    let r = run(&bit(), &one("Hard Metals"), SPINDLE, &materials);
    assert_eq!(r.source, Source::BitOwn);
}
