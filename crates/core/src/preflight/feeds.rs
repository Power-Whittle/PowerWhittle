//! Each toolpath's feeds and speeds against the material it cuts: whether that material is
//! known at all, and whether the chip and the spindle's power suit it.

use super::{Check, Finding, Limits, MAKERS_SHARE};
use crate::document::{EntityId, Units};
use crate::toolpath::{MoveKind, Toolpath};
use crate::toolpath_feeds::{Allowed, Judged, Unsure};

/// How far past what the material allows a chip load or the power may be before it is said,
/// as a share: feeds and speeds are rounded to whole numbers.
const SLACK: f64 = 0.02;

/// Every toolpath that cuts with its bit's own feeds because its material is not named or
/// not known, in one warning about the first of them: once put right, it is about the next.
pub(super) fn materials(
    toolpaths: &[&Toolpath],
    ids: &[Option<EntityId>],
    limits: &Limits,
    found: &mut Vec<Finding>,
) {
    let (unsure, which): (Vec<String>, Vec<Option<EntityId>>) = toolpaths
        .iter()
        .zip(&limits.feeds)
        .zip(ids)
        .filter(|((t, _), _)| !t.moves.is_empty())
        .filter_map(|((t, judged), &id)| {
            let why = why(judged.unsure.as_ref()?);
            Some((format!("{}: {why}", t.name), id))
        })
        .unzip();
    let Some(&first) = which.first() else {
        return;
    };
    let unknown = Finding::warning(
        Check::Material,
        format!(
            "Some toolpaths cut with their bit's own feeds and speeds, not ones for your \
             material ({}). Too fast can break the bit, too slow can burn the work. Open each \
             one, press Pick Material… (or Use These Feeds, where the material is named by then) \
             and Calculate. If the bit's own feeds suit your material, tick this",
            unsure.join("; ")
        ),
    );
    found.push(unknown.about(first));
}

/// Why a toolpath's material is not known: "layer Letters has no material".
fn why(unsure: &Unsure) -> String {
    let layers = unsure.layers.join(", ");
    let (layer, has) = if unsure.layers.len() == 1 {
        ("layer", "has")
    } else {
        ("layers", "have")
    };
    match &unsure.material {
        None if layers.is_empty() => "no material is set".to_owned(),
        None => format!("{layer} {layers} {has} no material"),
        Some(name) if layers.is_empty() => format!("{name} is not in the Materials Library"),
        Some(name) => format!("{name}, on {layer} {layers}, is not in the Materials Library"),
    }
}

/// Whether `toolpath`'s chip is one the material allows its bit, and whether the spindle has
/// the power for it.
pub(super) fn chip(
    toolpath: &Toolpath,
    judged: &crate::toolpath_feeds::Judged,
    units: Units,
    found: &mut Vec<Finding>,
) {
    let (Some(allowed), Some(per_tooth)) = (&judged.allowed, toolpath.tool.chip_load()) else {
        return;
    };
    let (name, bit) = (&toolpath.name, &toolpath.tool.name);
    let chip = per_tooth / allowed.thinning;
    let length = |mm: f64| {
        let decimals = if units == Units::Inch { 4 } else { 3 };
        format!("{:.decimals$} {}", mm / units.per(), units.suffix())
    };
    // what picking the bit gives cannot always be had: a slow machine thins the chip
    let as_picked = judged.compared.as_ref().is_some_and(|picked| {
        picked
            .chip_load()
            .is_some_and(|p| (p - per_tooth).abs() <= p * SLACK)
    });
    let material = &allowed.material;
    if per_tooth > 0.0 && chip < allowed.least * (1.0 - SLACK) {
        let fix = if as_picked {
            "The machine cannot feed this bit any faster: a bit with fewer flutes takes a \
             thicker chip at the same feed"
        } else {
            "Open the toolpath and press Use These Feeds, or raise the feed rate or lower the \
             spindle speed"
        };
        found.push(Finding::warning(
            Check::ChipLoad,
            format!(
                "{name}: each tooth of {bit} takes only {}, thinner than the {} it needs in \
                 {material}. It rubs instead of cutting, which burns the work and blunts the \
                 bit. {fix}",
                length(chip),
                length(allowed.least)
            ),
        ));
    } else if chip > allowed.most * (1.0 + SLACK) {
        found.push(Finding::warning(
            Check::ChipLoad,
            format!(
                "{name}: each tooth of {bit} takes {}, thicker than the {} it can take in \
                 {material}, which can break the bit. Open the toolpath and press Use These \
                 Feeds, or lower the feed rate or raise the spindle speed",
                length(chip),
                length(allowed.most)
            ),
        ));
    }
    power(toolpath, allowed, found);
}

/// Whether the spindle has the power for `toolpath`'s deepest pass, on a machine that gives
/// its power.
fn power(toolpath: &Toolpath, allowed: &Allowed, found: &mut Vec<Finding>) {
    let Some(width) = allowed.width.filter(|_| allowed.spindle.power_kw > 0.0) else {
        return;
    };
    let tool = &toolpath.tool;
    let deepest = (toolpath.moves.iter())
        .filter(|m| m.kind == MoveKind::Cut)
        .map(|m| -m.to.z)
        .fold(0.0, f64::max);
    let mut above = 0.0;
    let mut pass = 0.0_f64;
    for z in tool.pass_depths(deepest) {
        pass = pass.max(-z - above);
        above = -z;
    }
    let needed = pass * width * tool.feed_rate / 60.0 * allowed.energy;
    let available = allowed.spindle.power_at(tool.spindle_speed);
    if needed > available * (1.0 + SLACK) {
        found.push(Finding::warning(
            Check::ChipLoad,
            format!(
                "{}: cutting {} this deep and fast takes about {needed:.0} W, and the spindle \
                 gives {available:.0} W at {:.0} rpm, so it may slow down or stall. Open the \
                 toolpath and press Use These Feeds, or cut less deep on each pass",
                toolpath.name, allowed.material, tool.spindle_speed
            ),
        ));
    }
}

/// Whether each bit is from a maker's catalogue, and its feeds and speeds near the maker's
/// figures, as the Bit Library has them ([`Limits::library`]).
pub(super) fn library(
    toolpath: &Toolpath,
    limits: &Limits,
    judged: Option<&Judged>,
    units: crate::document::Units,
    found: &mut Vec<Finding>,
) {
    let Some(library) = &limits.library else {
        return;
    };
    let (name, tool) = (&toolpath.name, &toolpath.tool);
    let compared = match judged {
        Some(judged) => judged.compared.as_ref(),
        None => library.get(&tool.name),
    };
    let Some(listed) = compared else {
        found.push(Finding::warning(
            Check::GenericTool,
            format!(
                "{name}: {} is not in the Bit Library, so its feeds and speeds cannot be \
                 compared with a maker's figures. Pick the bit with the toolpath's Select…, \
                 or add it to the Bit Library",
                tool.name
            ),
        ));
        return;
    };
    let maker = listed.manufacturer.trim();
    if maker.is_empty() {
        found.push(Finding::warning(
            Check::GenericTool,
            format!(
                "{name}: {} is a generic bit, not one from a maker's catalogue, so its feeds \
                 and speeds are starting values, not figures made for your bit. Watch the \
                 first cut with a hand near the stop button, or pick your own bit from a \
                 maker's catalogue in the Bit Library",
                tool.name
            ),
        ));
        return;
    }
    let mut changed = vec![];
    let mut compare = |what: &str, ours: f64, makers: f64, shown: &dyn Fn(f64) -> String| {
        if makers > 0.0 && (ours - makers).abs() > makers * MAKERS_SHARE {
            let share = 100.0 * (ours - makers).abs() / makers;
            let way = if ours > makers { "above" } else { "below" };
            changed.push(format!(
                "{what} of {} is {share:.0}% {way} the {} picking it gives",
                shown(ours),
                shown(makers)
            ));
        }
    };
    let rate = |v: f64| units.feed(v, 0);
    compare("feed rate", tool.feed_rate, listed.feed_rate, &rate);
    compare("plunge rate", tool.plunge_rate, listed.plunge_rate, &rate);
    if toolpath.power.is_empty() {
        compare(
            "spindle speed",
            tool.spindle_speed,
            listed.spindle_speed,
            &|v| format!("{v:.0} rpm"),
        );
    }
    if !changed.is_empty() {
        found.push(Finding::warning(
            Check::MakersFigures,
            format!(
                "{name}: {}'s {}. Faster than {maker}'s figures, or the feeds worked out \
                 from them for the material, can break the bit; slower can rub and burn the \
                 wood. If you did not mean to change them, pick the bit again with the \
                 toolpath's Select… to put them back",
                tool.name,
                changed.join("; ")
            ),
        ));
    }
}

#[cfg(test)]
#[path = "feeds_tests.rs"]
mod tests;
