use super::*;
use powerwhittle_core::feeds_speeds::Limit;

const LIMITS: SpindleLimits = SpindleLimits {
    min_rpm: 10000.0,
    max_rpm: 24000.0,
    max_feed: 5000.0,
    power_kw: 1.5,
    rated_rpm: 24000.0,
};

/// The page on `material`, its tester on the 1/4 in end mill.
fn page(material: &str) -> (FeedsPage, ToolDatabase) {
    let tools = ToolDatabase::starter();
    let mut page = FeedsPage::new(&MaterialLibrary::starter(), &tools, material);
    page.bit = "1/4 in End Mill".into();
    (page, tools)
}

/// Whether (`feed`, `rpm`) is inside the zone or on its edge.
fn inside(zone: &Zone, feed: f64, rpm: f64) -> bool {
    let near = 1e-6;
    let [least, _, most] = zone.feed_per_rev;
    rpm >= zone.limits.min_rpm - near
        && rpm <= zone.limits.max_rpm + near
        && feed >= rpm * least - near
        && feed <= rpm * most + near
        && (zone.limits.max_feed <= 0.0 || feed <= zone.limits.max_feed + near)
}

#[test]
fn the_tried_material_lands_in_its_zone_and_its_square_is_what_the_toolpath_gets() {
    for name in ["Hard Maple", "Brass", "Nylon", "MDF"] {
        let (page, tools) = page(name);
        let zone = page.zone(&tools, LIMITS).unwrap();
        let dot = zone.dots.iter().find(|d| d.name == name).unwrap();
        assert_eq!(zone.material, name);
        assert_eq!(zone.tried.as_deref(), Some(name));
        assert!(inside(&zone, dot.feed, dot.rpm), "{name}");
        assert!(inside(&zone, dot.feed, dot.rpm_after), "{name} after");
        let why = page.test(&tools, LIMITS).unwrap().why;
        assert!((dot.feed - why.feed).abs() < 1e-9);
        assert!((dot.rpm_after - why.rpm).abs() < 1e-9);
        assert!(dot.rpm_after <= dot.rpm);
    }
}

#[test]
fn a_thin_stepover_feeds_faster_and_the_tried_material_stays_in_its_zone() {
    for name in ["Hard Maple", "Brass", "Nylon", "MDF"] {
        let (mut page, tools) = page(name);
        let whole = page.test(&tools, LIMITS).unwrap().why;
        // half the width or more: the chips are as thick as in a full-width cut
        page.stepover = 0.5;
        let half = page.test(&tools, LIMITS).unwrap().why;
        assert!((half.feed - whole.feed).abs() < 1e-6, "{name}");
        page.stepover = 0.1;
        let thin = page.test(&tools, LIMITS).unwrap().why;
        assert!(thin.feed > whole.feed, "{name}");
        let zone = page.zone(&tools, LIMITS).unwrap();
        let dot = zone.dots.iter().find(|d| d.name == name).unwrap();
        assert!((dot.feed - thin.feed).abs() < 1e-9, "{name}");
        assert!(inside(&zone, dot.feed, dot.rpm), "{name}");
        assert!(inside(&zone, dot.feed, dot.rpm_after), "{name} after");
    }
}

#[test]
fn the_zone_is_cut_off_by_the_machines_speeds_and_its_fastest_feed() {
    let (page, tools) = page("Hard Maple");
    let open = page.zone(&tools, LIMITS).unwrap();
    assert_eq!(open.safe.len(), 4, "the feed is out of reach");
    let [_, _, most] = open.feed_per_rev;
    // a machine whose fastest feed falls inside the zone takes its fast corner off
    let limits = SpindleLimits {
        max_feed: 20000.0 * most,
        ..LIMITS
    };
    let cut = page.zone(&tools, limits).unwrap();
    assert_eq!(cut.safe.len(), 5);
    for zone in [&open, &cut] {
        for [feed, rpm] in &zone.safe {
            assert!(inside(zone, *feed, *rpm), "{feed} {rpm}");
        }
        assert!(zone.rpm_top > zone.limits.max_rpm);
        assert!(zone.dots.iter().all(|d| d.feed < zone.feed_top));
    }
    assert!(cut.shows_max_feed() && !open.shows_max_feed());
}

#[test]
fn the_rays_are_the_bits_chip_loads_for_the_material() {
    let (mut page, tools) = page("Hard Maple");
    page.set_bit_chips(&tools, [0.05, 0.03, 0.08]);
    let flutes = f64::from(page.tool(&tools).unwrap().flutes);
    let wood = page.zone(&tools, LIMITS).unwrap();
    for (ray, chip) in wood.feed_per_rev.iter().zip([0.03, 0.05, 0.08]) {
        assert!((ray - chip * flutes).abs() < 1e-9);
    }
    // brass takes a thinner chip, and so do its rays
    page.pick = Pick::Materials(vec!["Brass".into()]);
    page.class = MaterialClass::Metals;
    let brass = page.zone(&tools, LIMITS).unwrap();
    let factor = page.library.cut("Brass").unwrap().chip_factor;
    assert!((brass.feed_per_rev[1] - 0.05 * flutes * factor).abs() < 1e-9);
}

#[test]
fn a_dot_is_hollow_when_its_surface_speed_comes_from_its_hardness() {
    let (mut page, tools) = page("Hard Maple");
    let mut all = page.library.materials.iter_mut();
    all.find(|m| m.name == "Walnut").unwrap().sfm = None;
    let mut all = page.library.materials.iter_mut();
    all.find(|m| m.name == "Cherry").unwrap().sfm = Some(500.0);
    let zone = page.zone(&tools, LIMITS).unwrap();
    let hollow = |name: &str| zone.dots.iter().find(|d| d.name == name).unwrap().hollow;
    assert!(hollow("Walnut") && !hollow("Cherry"));
}

#[test]
fn past_the_power_line_the_depth_per_pass_is_lowered() {
    let (page, tools) = page("Brass");
    // the line's feed at the speed cut with, for a spindle just strong enough and not quite
    let zone = page.zone(&tools, LIMITS).unwrap();
    let dot = zone.dots.iter().find(|d| d.name == "Brass").unwrap();
    let at = zone.power_feed(dot.rpm_after).unwrap();
    for (share, lowered) in [(1.01, false), (0.99, true)] {
        let limits = SpindleLimits {
            power_kw: LIMITS.power_kw * dot.feed / at * share,
            ..LIMITS
        };
        let why = page.test(&tools, limits).unwrap().why;
        let hit = |l: &Limit| matches!(l, Limit::DepthForPower { .. });
        assert_eq!(why.limits.iter().any(hit), lowered, "{share}");
    }
    // slower than its rated speed a spindle has less power
    assert!(zone.power_feed(12000.0).unwrap() < zone.power_feed(24000.0).unwrap());
}

#[test]
fn another_classes_list_shows_its_hardest_materials_zone_and_marks_none() {
    let (mut page, tools) = page("Hard Maple");
    page.class = MaterialClass::Plastics;
    let zone = page.zone(&tools, LIMITS).unwrap();
    let hardest = page.library.in_class(MaterialClass::Plastics);
    assert_eq!(zone.material, hardest.last().unwrap().name);
    assert_eq!(zone.tried, None);
}

#[test]
fn a_whole_class_marks_its_slowest_material() {
    let (mut page, tools) = page("");
    page.pick = Pick::Class(MaterialClass::Wood);
    let zone = page.zone(&tools, LIMITS).unwrap();
    let slowest = (zone.dots.iter()).min_by(|a, b| a.feed.total_cmp(&b.feed));
    assert_eq!(zone.tried, slowest.map(|d| d.name.clone()));
}

#[test]
fn machine_values_not_given_are_the_ones_assumed() {
    let (page, tools) = page("Hard Maple");
    let zone = page.zone(&tools, SpindleLimits::default()).unwrap();
    assert!(zone.limits.max_rpm > zone.limits.min_rpm);
    assert!(zone.feed_top.is_finite() && zone.feed_top > 0.0);
    assert!(!zone.shows_max_feed());
}

#[test]
fn a_bit_that_does_not_mill_has_no_chart() {
    let (mut page, mut tools) = page("Hard Maple");
    let i = tools.index_of(&page.bit).unwrap();
    tools.tools[i].drill_only = true;
    assert_eq!(page.zone(&tools, LIMITS), None);
    page.bit = "no such bit".into();
    assert_eq!(page.zone(&tools, LIMITS), None);
}
