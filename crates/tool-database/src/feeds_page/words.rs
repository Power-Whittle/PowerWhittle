//! The words for where a bit's feeds and speeds came from, and for what limited them.

use powerwhittle_core::document::Units;
use powerwhittle_core::feeds_source::{FeedsFrom, FeedsSource};
use powerwhittle_core::feeds_speeds::{Assumption, Limit};
use powerwhittle_i18n::tr;

/// Where the feeds came from, in a line: the same words wherever it is said.
pub fn source_line(source: &FeedsSource) -> String {
    match (&source.from, source.active) {
        (FeedsFrom::NoMaterial, _) => tr!("feeds-source-none"),
        (FeedsFrom::Unknown(m), false) => tr!("feeds-source-unknown", material = m.clone()),
        (FeedsFrom::Unknown(m), true) => {
            tr!("feeds-source-unknown-active", material = m.clone())
        }
        (FeedsFrom::Category { class, material }, false) => tr!(
            "feeds-source-category",
            class = class.name().to_owned(),
            material = material.clone()
        ),
        (FeedsFrom::Category { class, material }, true) => tr!(
            "feeds-source-category-active",
            class = class.name().to_owned(),
            material = material.clone()
        ),
        (FeedsFrom::Material(m), false) => tr!("feeds-source-material", material = m.clone()),
        (FeedsFrom::BitData(m), false) => tr!("feeds-source-bit-data", material = m.clone()),
        (FeedsFrom::Material(m) | FeedsFrom::BitData(m), true) => {
            tr!("feeds-source-active", material = m.clone())
        }
        (FeedsFrom::NotByMaterial, _) => tr!("feeds-source-not-by-material"),
    }
}

/// A chip load (mm) in the job's units, as bit makers give it: 0.127 mm, 0.0050 in.
pub(super) fn chip_load(mm: f64, units: Units) -> String {
    let places = if units == Units::Inch { 4 } else { 3 };
    format!("{:.places$} {}", mm / units.per(), units.suffix())
}

/// What a limit did to the numbers, in a sentence.
pub(super) fn limit_line(limit: &Limit, units: Units) -> String {
    match limit {
        Limit::RpmAtMax => tr!("feeds-limit-rpm-max"),
        Limit::RpmAtMin => tr!("feeds-limit-rpm-min"),
        Limit::ChipRaisedToMin => tr!("feeds-limit-chip-raised"),
        Limit::ChipLoweredToMax => tr!("feeds-limit-chip-lowered"),
        Limit::FeedAtMachineMax => tr!("feeds-limit-feed-max"),
        Limit::ChipThinnedByMaxFeed(chip) => {
            tr!("feeds-limit-chip-thin", chip = chip_load(*chip, units))
        }
        Limit::DepthForPower { from, to } => tr!(
            "feeds-limit-power",
            from = units.length(*from, 2),
            to = units.length(*to, 2)
        ),
        Limit::Assumed(Assumption::SpindleRange) => tr!("feeds-assumed-range"),
        Limit::Assumed(Assumption::Power) => tr!("feeds-assumed-power"),
        Limit::Assumed(Assumption::RatedRpm) => tr!("feeds-assumed-rated"),
    }
}
