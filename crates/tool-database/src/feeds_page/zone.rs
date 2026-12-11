//! The safe zone: the feeds and spindle speeds the tester's bit may cut a material at, inside
//! the machine's speeds and fastest feed and the bit's chip loads, with each of the listed
//! class's materials as a dot in it. Worked out by the same code as the tester, so the dot of
//! the material tried is what a toolpath gets.

use super::FeedsPage;
use powerwhittle_core::feeds_speeds::{BitCut, Pick, Source, SpindleLimits, band, fed_per_tooth};
use powerwhittle_core::toolpath::ToolDatabase;

#[cfg(test)]
use powerwhittle_core::{material_class::MaterialClass, material_library::MaterialLibrary};

/// Room left past the furthest thing drawn, and how far off (times the rest) the machine's
/// fastest feed may be and still be worth showing.
const ROOM: f64 = 1.1;
const MAX_FEED_IN_REACH: f64 = 1.5;

/// One material on the chart. Feeds in mm/min.
#[derive(Clone, Debug, PartialEq)]
pub struct Dot {
    pub name: String,
    pub feed: f64,
    /// The spindle speed before the safety margin comes off, and after.
    pub rpm: f64,
    pub rpm_after: f64,
    /// Its surface speed is its class's, by its hardness: it has none of its own.
    pub hollow: bool,
}

/// What the chart shows. Feeds in mm/min, speeds in rpm.
#[derive(Clone, Debug, PartialEq)]
pub struct Zone {
    /// The material the zone is for: the one tried, else the class's hardest.
    pub material: String,
    /// The one tried, when it is in the class listed.
    pub tried: Option<String>,
    /// The machine's limits, those it does not give assumed (a fastest feed of 0: not given).
    pub limits: SpindleLimits,
    /// How far the bit moves each turn at its thinnest, target and thickest chip load in the
    /// material: the rays' slopes.
    pub feed_per_rev: [f64; 3],
    /// The target chip load in the material, mm.
    pub chip_target: f64,
    /// The corners of the zone, as feed and speed.
    pub safe: Vec<[f64; 2]>,
    pub dots: Vec<Dot>,
    /// The ends of the feed and speed axes.
    pub feed_top: f64,
    pub rpm_top: f64,
    /// Watts each mm/min of feed takes at the bit's depth per pass.
    watts_per_feed: f64,
}

impl Zone {
    /// The feed at which the spindle's power at `rpm` is used up, at the bit's depth per pass.
    pub fn power_feed(&self, rpm: f64) -> Option<f64> {
        (self.watts_per_feed > 0.0).then(|| self.limits.power_at(rpm) / self.watts_per_feed)
    }

    /// Whether the machine's fastest feed is on the chart.
    pub fn shows_max_feed(&self) -> bool {
        self.limits.max_feed > 0.0 && self.limits.max_feed < self.feed_top
    }

    /// Whether any of the power line is on the chart, inside the machine's speeds.
    pub fn shows_power(&self) -> bool {
        self.power_feed(self.limits.min_rpm)
            .is_some_and(|feed| feed < self.feed_top)
    }
}

impl FeedsPage {
    /// The chart for the tester's bit and the class listed; `None` for a bit that feeds are not
    /// worked out for, or a class with no materials.
    pub fn zone(&self, tools: &ToolDatabase, limits: SpindleLimits) -> Option<Zone> {
        let tool = self.tool(tools)?;
        let bit = tool.bit_cut_at(self.step());
        if !(bit.mills && bit.diameter > 0.0 && bit.flutes > 0 && bit.chip_target > 0.0) {
            return None;
        }
        let machine = self.limits(limits);
        let (limits, _) = machine.resolved();
        let listed = self.library.in_class(self.class);
        let tried = match self.test(tools, machine)?.why.source {
            Source::Calculated(name) | Source::BitMaterialData(name) => listed
                .iter()
                .find(|m| m.name.eq_ignore_ascii_case(&name))
                .map(|m| m.name.clone()),
            Source::BitOwn | Source::NotForThisBit => None,
        };
        let material = tried.clone().or(listed.last().map(|m| m.name.clone()))?;
        let cut = self.library.cut(&material)?;

        let dots: Vec<Dot> = listed
            .iter()
            .map(|m| {
                let pick = Pick::Materials(vec![m.name.clone()]);
                let why = tool.recommend_at(&pick, &self.library, machine, None, self.step());
                let workings = why.workings.as_ref();
                Dot {
                    name: m.name.clone(),
                    feed: why.feed,
                    rpm: workings.map_or(why.rpm, |w| w.rpm_before_margin),
                    rpm_after: why.rpm,
                    hollow: workings.is_some_and(|w| w.material.sfm_from_hardness),
                }
            })
            .collect();

        let margin = self.library.rpm_margin.clamp(0.0, 0.5);
        let (least, most) = band(&bit, cut.chip_factor);
        let chip_target =
            (bit.chip_target * cut.chip_factor * tool.nudge(&material)).clamp(least, most);
        let feed_per_rev = [least, chip_target, most].map(|chip| {
            let (_, per_tooth) = fed_per_tooth(&bit, cut.chip_factor, chip, margin);
            per_tooth * f64::from(bit.flutes)
        });
        let safe = corners(&limits, feed_per_rev);
        let furthest = (safe.iter().map(|[feed, _]| *feed))
            .chain(dots.iter().map(|d| d.feed))
            .fold(0.0, f64::max);
        let feed_top = if limits.max_feed <= furthest * MAX_FEED_IN_REACH {
            furthest.max(limits.max_feed)
        } else {
            furthest
        } * ROOM;
        let fastest = dots.iter().map(|d| d.rpm).fold(limits.max_rpm, f64::max);
        Some(Zone {
            material,
            tried,
            limits,
            feed_per_rev,
            chip_target,
            safe,
            dots,
            feed_top,
            rpm_top: fastest * ROOM,
            watts_per_feed: watts_per_feed(&bit, cut.energy),
        })
    }
}

/// Watts each mm/min of feed takes `bit` at its own depth per pass.
fn watts_per_feed(bit: &BitCut, energy: f64) -> f64 {
    bit.pass_depth * bit.power_width() * energy / 60.0
}

/// The zone between the thinnest and thickest chip loads' rays and the machine's speeds, what
/// is past its fastest feed cut off.
fn corners(limits: &SpindleLimits, [least, _, most]: [f64; 3]) -> Vec<[f64; 2]> {
    let (slow, fast) = (limits.min_rpm, limits.max_rpm);
    let all = [
        [slow * least, slow],
        [slow * most, slow],
        [fast * most, fast],
        [fast * least, fast],
    ];
    let end = limits.max_feed;
    if end <= 0.0 {
        return all.to_vec();
    }
    let mut kept = vec![];
    for (i, a) in all.iter().enumerate() {
        let b = all[(i + 1) % all.len()];
        if a[0] <= end {
            kept.push(*a);
        }
        if (a[0] <= end) != (b[0] <= end) {
            let t = (end - a[0]) / (b[0] - a[0]);
            kept.push([end, a[1] + (b[1] - a[1]) * t]);
        }
    }
    kept
}

#[cfg(test)]
#[path = "zone_tests.rs"]
mod tests;
