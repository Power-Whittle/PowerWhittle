//! Feeds and speeds by material: the feed, spindle speed and depth per pass a bit cuts a
//! material with, worked out from the material's surface speed, the bit's chip load and the
//! machine's limits. A pure function of what it is given ([`recommend`]); the explanation
//! comes back with the numbers ([`Recommendation::limits`], [`Workings`]), for the screen to
//! put in words.
//!
//! The steps, for a material:
//!
//! 1. Surface speed (SFM, feet per minute at the bit's edge): the material's own, else its
//!    class's default placed by the material's hardness between the class's softest and
//!    hardest (mid-class when its hardness is not known).
//! 2. Spindle speed = 12 × SFM / (π × diameter in inches), kept between the machine's
//!    slowest and fastest.
//! 3. Chip load = the bit's target × the material's chip factor × this bit's nudge for the
//!    material, kept inside the bit's allowed band (for wood, scaled by the chip factor too).
//! 4. Chip thinning: with a stepover under half the diameter, each tooth must move further
//!    to take the same chip: feed per tooth = chip / √(1 − (1 − 2·stepover/diameter)²). A
//!    cut that also meets uncut material across its whole width (a pocket's first pass, its
//!    corners: [`BitCut::meets_full_width`]) never feeds past the bit's thickest chip there.
//! 5. Feed = speed × flutes × feed per tooth. Past the machine's fastest feed, the speed is
//!    lowered (not below its slowest) to keep the chip load.
//! 6. Safety margin: the speed is lowered by the margin (3% unless set), the feed kept, never
//!    below the slowest speed.
//! 7. Power: the spindle gives its full power at and above its rated speed, less below it
//!    (constant torque). When the cut needs more than it gives, the depth per pass is
//!    lowered until it fits; feed and chip load are kept.
//!
//! A feed is never taken from another material's feed.

use crate::material_class::MaterialClass;
use serde::{Deserialize, Serialize};

/// Millimetres in a foot, for surface speeds in feet per minute.
const MM_PER_FOOT: f64 = 304.8;

/// The smallest stepover share chip thinning is worked out for: below it the feed would
/// grow without bound, so a thinner stepover is taken as this.
pub const THINNING_LEAST_STEPOVER: f64 = 0.05;

/// What the job's machine allows, as Machine Configuration gives it; 0 for anything not
/// given there (a safe value is assumed, and said: [`Limit::Assumed`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpindleLimits {
    /// Slowest spindle speed, rpm.
    pub min_rpm: f64,
    /// Fastest spindle speed, rpm.
    pub max_rpm: f64,
    /// Fastest cutting feed, mm/min.
    pub max_feed: f64,
    /// Spindle power, kW.
    pub power_kw: f64,
    /// The speed the spindle gives its full power at, rpm.
    pub rated_rpm: f64,
}

/// What is assumed when the machine does not say.
pub const ASSUMED_MIN_RPM: f64 = 10_000.0;
pub const ASSUMED_MAX_RPM: f64 = 24_000.0;
/// A small spindle (or a trim router's real output): power is seldom the limit in wood.
pub const ASSUMED_POWER_KW: f64 = 0.5;
/// Horsepower in a kilowatt, shown beside the kilowatts.
pub const HP_PER_KW: f64 = 1.341_02;

/// A value assumed because the machine does not give it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Assumption {
    SpindleRange,
    Power,
    RatedRpm,
}

/// Whether a machine value is given: above 0 (and not NaN).
fn given(value: f64) -> bool {
    value > 0.0
}

impl SpindleLimits {
    /// The limits with every value not given filled in, and what was filled in.
    pub fn resolved(&self) -> (Self, Vec<Assumption>) {
        let mut out = *self;
        let mut assumed = vec![];
        if !given(out.max_rpm) {
            out.max_rpm = ASSUMED_MAX_RPM.max(out.min_rpm);
            out.min_rpm = if out.min_rpm > 0.0 {
                out.min_rpm
            } else {
                ASSUMED_MIN_RPM
            };
            assumed.push(Assumption::SpindleRange);
        } else if !given(out.min_rpm) || out.min_rpm > out.max_rpm {
            out.min_rpm = ASSUMED_MIN_RPM.min(out.max_rpm);
            assumed.push(Assumption::SpindleRange);
        }
        if !given(out.power_kw) {
            out.power_kw = ASSUMED_POWER_KW;
            assumed.push(Assumption::Power);
        }
        if !given(out.rated_rpm) {
            out.rated_rpm = out.max_rpm;
            assumed.push(Assumption::RatedRpm);
        }
        (out, assumed)
    }

    /// The power the spindle gives at `rpm`, watts: its full power from its rated speed up,
    /// in proportion below it (its torque stays the same).
    pub fn power_at(&self, rpm: f64) -> f64 {
        let (s, _) = self.resolved();
        s.power_kw * 1000.0 * (rpm / s.rated_rpm).clamp(0.0, 1.0)
    }
}

/// The bit, as the calculation needs it. Lengths in mm, feeds in mm/min.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BitCut {
    pub diameter: f64,
    pub flutes: u32,
    /// The chip load the bit is made for, mm per tooth.
    pub chip_target: f64,
    /// The chip loads it may cut with, mm per tooth.
    pub chip_min: f64,
    pub chip_max: f64,
    /// Its own feed and speed, for no material.
    pub feed: f64,
    pub rpm: f64,
    /// Its depth per pass, mm, and its stepover, a share of its diameter.
    pub pass_depth: f64,
    pub stepover: f64,
    /// The cut steps over by `stepover` but also meets material across the bit's whole width
    /// (a pocket's first pass): the feed and the power are kept safe for that too.
    pub meets_full_width: bool,
    /// Whether the calculation suits it at all: not a laser or a drill.
    pub mills: bool,
}

/// A material, as the calculation needs it: its own values and its class's defaults.
#[derive(Clone, Debug, PartialEq)]
pub struct MaterialCut {
    pub name: String,
    /// Its surface speed, ft/min, and whether that came from its class's default by its
    /// hardness rather than its own.
    pub sfm: f64,
    pub sfm_from_hardness: bool,
    pub chip_factor: f64,
    /// Its cutting energy, J/mm³, and whether that came from its class's default.
    pub energy: f64,
    pub energy_from_class: bool,
}

/// What a material is cut as.
#[derive(Clone, Debug, PartialEq)]
pub enum Pick {
    /// No material: the bit's own feed and speed.
    None,
    /// A whole class: its slowest material.
    Class(MaterialClass),
    /// The slowest of these (one for a single material: several when a toolpath crosses
    /// layers of different materials).
    Materials(Vec<String>),
}

/// Where the numbers came from.
#[derive(Clone, Debug, PartialEq)]
pub enum Source {
    /// The bit's own feed and speed: no material was picked.
    BitOwn,
    /// The bit's own data saved for this material in the Bit Library.
    BitMaterialData(String),
    /// Worked out for this material.
    Calculated(String),
    /// The bit is not one feeds and speeds are worked out for (a laser, a drill, or one with
    /// no diameter or flutes): its own values.
    NotForThisBit,
}

/// A limit that changed the numbers, or a value assumed.
#[derive(Clone, Debug, PartialEq)]
pub enum Limit {
    /// The spindle speed for the surface speed was faster than the machine allows.
    RpmAtMax,
    /// ... or slower.
    RpmAtMin,
    /// The chip load was raised to the bit's least.
    ChipRaisedToMin,
    /// ... or lowered to its most.
    ChipLoweredToMax,
    /// The feed was held to the machine's fastest, the speed lowered to keep the chip load.
    FeedAtMachineMax,
    /// Even at the slowest speed the feed was too fast for the machine: the feed is held to
    /// its fastest and the chip load drops to this (mm/tooth). Too thin a chip rubs.
    ChipThinnedByMaxFeed(f64),
    /// The cut needed more power than the spindle gives: the depth per pass is lowered from
    /// `from` to `to` (mm).
    DepthForPower { from: f64, to: f64 },
    /// A machine value assumed because Machine Configuration does not give it.
    Assumed(Assumption),
}

/// How the numbers were reached, for the workings shown under them.
#[derive(Clone, Debug, PartialEq)]
pub struct Workings {
    pub material: MaterialCut,
    /// The spindle speed the surface speed gives, before the machine's limits.
    pub rpm_from_sfm: f64,
    pub chip_target: f64,
    pub nudge: f64,
    /// The chip load after the factor, nudge and band.
    pub chip: f64,
    /// How much further each tooth moves for a thin stepover (1 for none).
    pub thinning: f64,
    /// The speed before the safety margin came off.
    pub rpm_before_margin: f64,
    pub margin: f64,
}

/// The spindle's power against what the cut needs, watts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PowerUse {
    pub available: f64,
    pub needed: f64,
}

/// The feed, speed and depth to cut with, and why.
#[derive(Clone, Debug, PartialEq)]
pub struct Recommendation {
    pub source: Source,
    /// mm/min
    pub feed: f64,
    pub rpm: f64,
    /// What each tooth takes (mm), thinning taken into account: the chip it really cuts.
    pub chip_load: f64,
    /// mm
    pub pass_depth: f64,
    /// Passes to reach the cut depth given, when one was.
    pub passes: Option<u32>,
    pub limits: Vec<Limit>,
    pub workings: Option<Workings>,
    pub power: Option<PowerUse>,
}

/// Everything the calculation reads besides the bit and the pick.
pub struct Setting<'a> {
    pub spindle: SpindleLimits,
    /// The share the speed is lowered by at the end (0.03 for 3%).
    pub margin: f64,
    /// The materials a name or class is looked up in.
    pub materials: &'a dyn Fn(&str) -> Option<MaterialCut>,
    /// A class's materials' names.
    pub in_class: &'a dyn Fn(MaterialClass) -> Vec<String>,
    /// This bit's nudge for a material (1 for none).
    pub nudge: &'a dyn Fn(&str) -> f64,
    /// The cut depth, for the number of passes; `None` when not known.
    pub cut_depth: Option<f64>,
}

/// The bit's own numbers, from `source`.
fn own(bit: &BitCut, source: Source, cut_depth: Option<f64>) -> Recommendation {
    let teeth = bit.rpm * f64::from(bit.flutes);
    Recommendation {
        source,
        feed: bit.feed,
        rpm: bit.rpm,
        chip_load: if teeth > 0.0 { bit.feed / teeth } else { 0.0 },
        pass_depth: bit.pass_depth,
        passes: passes(cut_depth, bit.pass_depth),
        limits: vec![],
        workings: None,
        power: None,
    }
}

fn passes(cut_depth: Option<f64>, pass_depth: f64) -> Option<u32> {
    let depth = cut_depth.filter(|d| *d > 0.0)?;
    if !given(pass_depth) {
        return None;
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a small positive count"
    )]
    Some((depth / pass_depth - 1e-9).ceil().max(1.0) as u32)
}

/// How much further each tooth must move to take `chip` at a `stepover` share of the
/// diameter: 1 at half the diameter or more.
pub fn thinning(stepover: f64) -> f64 {
    if stepover.is_nan() || stepover >= 0.5 {
        return 1.0;
    }
    let ae = stepover.max(THINNING_LEAST_STEPOVER);
    1.0 / (1.0 - (1.0 - 2.0 * ae).powi(2)).sqrt()
}

/// The spindle speed a surface speed (ft/min) gives a bit `diameter` mm across.
pub fn rpm_for_sfm(sfm: f64, diameter: f64) -> f64 {
    MM_PER_FOOT * sfm / (std::f64::consts::PI * diameter)
}

/// The feed, speed and depth per pass for `bit` cutting `pick`.
pub fn recommend(bit: &BitCut, pick: &Pick, setting: &Setting) -> Recommendation {
    let fits = bit.mills
        && bit.diameter > 0.0
        && bit.flutes > 0
        && bit.chip_target > 0.0
        && bit.diameter.is_finite();
    let names: Vec<String> = match pick {
        Pick::None => return own(bit, Source::BitOwn, setting.cut_depth),
        Pick::Class(class) => (setting.in_class)(*class),
        Pick::Materials(names) => names.clone(),
    };
    if !fits {
        return own(bit, Source::NotForThisBit, setting.cut_depth);
    }
    // a name that is a class's (a layer naming "Wood") stands for the class's materials
    let each = |n: &String| -> Vec<MaterialCut> {
        if let Some(m) = (setting.materials)(n) {
            return vec![m];
        }
        MaterialClass::named(n).map_or_else(Vec::new, |c| {
            (setting.in_class)(c)
                .iter()
                .filter_map(|n| (setting.materials)(n))
                .collect()
        })
    };
    let found: Vec<Vec<MaterialCut>> = names.iter().map(each).collect();
    // a material nothing is known about: the bit's own, as for no material
    if found.is_empty() || found.iter().any(Vec::is_empty) {
        return own(bit, Source::BitOwn, setting.cut_depth);
    }
    let materials: Vec<MaterialCut> = found.into_iter().flatten().collect();
    materials
        .iter()
        .map(|m| for_material(bit, m, setting))
        .min_by(|a, b| a.feed.total_cmp(&b.feed))
        .unwrap_or_else(|| own(bit, Source::BitOwn, setting.cut_depth))
}

/// The steps for one material.
fn for_material(bit: &BitCut, m: &MaterialCut, setting: &Setting) -> Recommendation {
    let (spindle, assumed) = setting.spindle.resolved();
    let mut limits: Vec<Limit> = assumed.into_iter().map(Limit::Assumed).collect();
    let flutes = f64::from(bit.flutes);
    // 1, 2: the speed for the surface speed, inside the machine's range
    let rpm_from_sfm = rpm_for_sfm(m.sfm, bit.diameter);
    let mut rpm = rpm_from_sfm;
    if rpm > spindle.max_rpm {
        rpm = spindle.max_rpm;
        limits.push(Limit::RpmAtMax);
    } else if rpm < spindle.min_rpm {
        rpm = spindle.min_rpm;
        limits.push(Limit::RpmAtMin);
    }
    // 3: the chip load, inside the band: its top lowered by the margin, so the margin's
    // slower speed (feed kept) cannot carry it past the bit's most
    let nudge = (setting.nudge)(&m.name);
    let margin = setting.margin.clamp(0.0, 0.5);
    let (least, most) = band(bit, m.chip_factor);
    let mut chip = bit.chip_target * m.chip_factor * nudge;
    if chip < least {
        chip = least;
        limits.push(Limit::ChipRaisedToMin);
    } else if chip > most * (1.0 - margin) {
        chip = (most * (1.0 - margin)).max(least);
        limits.push(Limit::ChipLoweredToMax);
    }
    // 4, 5: thinning, then the feed, kept to the machine's fastest
    let (thin, per_tooth) = fed_per_tooth(bit, m.chip_factor, chip, margin);
    let mut feed = rpm * flutes * per_tooth;
    if spindle.max_feed > 0.0 && feed > spindle.max_feed {
        let slower = spindle.max_feed / (flutes * per_tooth);
        feed = spindle.max_feed;
        if slower >= spindle.min_rpm {
            rpm = slower;
            limits.push(Limit::FeedAtMachineMax);
        } else {
            rpm = spindle.min_rpm;
            limits.push(Limit::ChipThinnedByMaxFeed(feed / (rpm * flutes) / thin));
        }
    }
    // 6: the margin off the speed, the feed kept
    let rpm_before_margin = rpm;
    rpm = (rpm * (1.0 - margin)).max(spindle.min_rpm.min(rpm));
    // 7: power, at the final speed
    let available = spindle.power_kw * 1000.0 * (rpm / spindle.rated_rpm).clamp(0.0, 1.0);
    let width = bit.power_width();
    let watts_per_mm_depth = width * feed / 60.0 * m.energy;
    let mut depth = bit.pass_depth;
    let needed = depth * watts_per_mm_depth;
    if needed > available && watts_per_mm_depth > 0.0 && depth > 0.0 {
        let to = available / watts_per_mm_depth;
        limits.push(Limit::DepthForPower { from: depth, to });
        depth = to;
    }
    Recommendation {
        source: Source::Calculated(m.name.clone()),
        feed,
        rpm,
        chip_load: feed / (rpm * flutes) / thin,
        pass_depth: depth,
        passes: passes(setting.cut_depth, depth),
        limits,
        workings: Some(Workings {
            material: m.clone(),
            rpm_from_sfm,
            chip_target: bit.chip_target,
            nudge,
            chip,
            thinning: thin,
            rpm_before_margin,
            margin,
        }),
        power: Some(PowerUse { available, needed }),
    }
}

/// How much further each tooth moves for a thin stepover, and how far that is (mm), for a
/// chip load of `chip` in a material with chip factor `factor`. Where the cut also meets its
/// full width, it goes no further than the bit's thickest chip, the safety `margin` off; the
/// thinning allowed is worked out from the chip before any nudge, so a chip nudged down
/// always feeds slower.
pub fn fed_per_tooth(bit: &BitCut, factor: f64, chip: f64, margin: f64) -> (f64, f64) {
    let thin = thinning(bit.stepover);
    if !bit.meets_full_width || chip <= 0.0 {
        return (thin, chip * thin);
    }
    let (least, most) = band(bit, factor);
    let top = (most * (1.0 - margin)).max(least);
    let before_nudge = (bit.chip_target * factor).clamp(least, top);
    let thin = thin.min(top / before_nudge).max(1.0);
    let per_tooth = (chip * thin).min(top).max(chip);
    (per_tooth / chip, per_tooth)
}

impl BitCut {
    /// The widest the cut gets, mm, for the power it takes.
    pub fn power_width(&self) -> f64 {
        if self.meets_full_width {
            self.diameter
        } else {
            self.stepover.clamp(0.0, 1.0) * self.diameter
        }
    }
}

/// The bit's allowed chip loads in a material with chip factor `factor`: its own, else half
/// to one and a half times its target. Like the target, they are for wood (factor 1), so a
/// metal that takes a third of the wood chip has a third of the band.
pub fn band(bit: &BitCut, factor: f64) -> (f64, f64) {
    let least = if bit.chip_min > 0.0 {
        bit.chip_min
    } else {
        bit.chip_target * 0.5
    };
    let most = if bit.chip_max > 0.0 {
        bit.chip_max
    } else {
        bit.chip_target * 1.5
    };
    let factor = if factor > 0.0 { factor } else { 1.0 };
    (least.min(most) * factor, most.max(least) * factor)
}

/// What a cut result says about a bit cutting a material, after a job.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CutResult {
    /// Burn marks or dust: the chip was too thin. The chip load goes up 10%.
    BurnOrDust,
    /// Chatter, tear-out or bogging: too much. The chip load goes down 10%.
    ChatterOrBogging,
    /// A clean cut: the numbers are marked proven.
    Clean,
}

/// How much one nudge moves the chip load.
pub const NUDGE_STEP: f64 = 0.10;

/// One cut result, kept so it can be undone.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NudgeStep {
    /// When, seconds since 1970 (UTC).
    pub at: u64,
    pub result: CutResult,
    /// The factor and proven mark before it, for Undo.
    pub factor_before: f64,
    pub proven_before: bool,
}

/// A bit's adjustment for one material, from cut results.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChipNudge {
    pub material: String,
    /// What the chip load is multiplied by (1 for none).
    pub factor: f64,
    /// A clean cut was reported at this factor.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub proven: bool,
    /// Every result, oldest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub history: Vec<NudgeStep>,
}

impl ChipNudge {
    pub fn new(material: &str) -> Self {
        Self {
            material: material.to_owned(),
            factor: 1.0,
            proven: false,
            history: vec![],
        }
    }

    /// Takes in a cut result reported `at` (seconds since 1970).
    pub fn report(&mut self, result: CutResult, at: u64) {
        self.history.push(NudgeStep {
            at,
            result,
            factor_before: self.factor,
            proven_before: self.proven,
        });
        match result {
            CutResult::BurnOrDust => {
                self.factor *= 1.0 + NUDGE_STEP;
                self.proven = false;
            }
            CutResult::ChatterOrBogging => {
                self.factor *= 1.0 - NUDGE_STEP;
                self.proven = false;
            }
            CutResult::Clean => self.proven = true,
        }
    }

    /// Undoes the last result; whether there was one.
    pub fn undo(&mut self) -> bool {
        let Some(step) = self.history.pop() else {
            return false;
        };
        self.factor = step.factor_before;
        self.proven = step.proven_before;
        true
    }
}

#[cfg(test)]
#[path = "feeds_speeds_tests.rs"]
mod tests;
