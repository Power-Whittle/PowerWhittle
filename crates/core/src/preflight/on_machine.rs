//! Whether one toolpath's speeds suit the machine and its bit is in the tool changer, each
//! speed past the machine's limit with the number to use instead.

use super::{Check, Finding, Limits};
use crate::check_place::Instead;
use crate::document::Units;
use crate::toolpath::{MoveKind, Tool, Toolpath};

pub(super) fn check(
    toolpath: &Toolpath,
    laser: bool,
    limits: &Limits,
    units: Units,
    found: &mut Vec<Finding>,
) {
    let (name, tool) = (&toolpath.name, &toolpath.tool);
    if !laser && tool.spindle_speed > 0.0 {
        spindle(name, tool, limits, found);
    }
    let sideways = sideways(limits);
    if sideways > 0.0 && tool.feed_rate > sideways {
        let fast = Finding::warning(
            Check::MachineSpeeds,
            format!(
                "{name}: the feed rate of {} is {}, faster than {} moves ({}). It will cut slower \
             than planned; lower the feed rate to match",
                tool.name,
                units.feed(tool.feed_rate, 0),
                limits.name,
                units.feed(sideways, 0)
            ),
        );
        found.push(fast.instead(Instead::Feed(sideways)));
    }
    let z = limits.max_rate[2];
    let plunges = toolpath.moves.iter().any(|m| m.kind == MoveKind::Plunge);
    if z > 0.0 && plunges && tool.plunge_rate > z {
        let fast = Finding::warning(
            Check::MachineSpeeds,
            format!(
                "{name}: the plunge rate of {} is {}, faster than {} moves in Z ({}). Lower the \
             plunge rate to match",
                tool.name,
                units.feed(tool.plunge_rate, 0),
                limits.name,
                units.feed(z, 0)
            ),
        );
        found.push(fast.instead(Instead::Plunge(z)));
    }
    // a bit given no number (auto numbering off) is refused by `magazine::check` instead
    let refused = limits.numbers.not_numbered().contains(&tool.name.as_str());
    if !limits.slots.is_empty()
        && !refused
        && !limits
            .slots
            .iter()
            .any(|s| s.as_deref() == Some(tool.name.as_str()))
    {
        let saved_as = limits.numbers.of(&tool.name).map_or_else(String::new, |n| {
            format!(" It is saved as T{n}, past the last slot.")
        });
        found.push(Finding::warning(
            Check::ToolChanger,
            format!(
                "{name}: {} is not loaded in the tool changer of {}, so the machine will stop \
             and ask for it.{saved_as} Load it in a slot in Machine Configuration; if it is no \
             longer in the Bit Library, pick a tool again with the toolpath's Select…",
                tool.name, limits.name
            ),
        ));
    }
}

/// How fast the machine moves both across and along its bed, mm a minute; 0 when it does
/// not say.
fn sideways(limits: &Limits) -> f64 {
    let [x, y, _] = limits.max_rate;
    match (x > 0.0, y > 0.0) {
        (true, true) => x.min(y),
        (true, false) => x,
        (false, true) => y,
        (false, false) => 0.0,
    }
}

/// Whether the spindle turns as slow or as fast as `tool` asks.
fn spindle(name: &str, tool: &Tool, limits: &Limits, found: &mut Vec<Finding>) {
    let [slowest, fastest] = limits.spindle;
    if slowest > 0.0 && tool.spindle_speed < slowest {
        let slow = Finding::warning(
            Check::SpindleRange,
            format!(
                "{name}: {} turns at {:.0} rpm, but the spindle of {} turns no slower than \
                 {slowest:.0} rpm. Raise the spindle speed (and the feed rate with it, to \
                 keep the chip load)",
                tool.name, tool.spindle_speed, limits.name
            ),
        );
        // the feed goes up with it: no one number is safe when the machine cannot follow
        let most = sideways(limits);
        let feed = tool.feed_rate * slowest / tool.spindle_speed;
        let follows = most <= 0.0 || feed <= most;
        found.push(if follows {
            slow.instead(Instead::Spindle(slowest))
        } else {
            slow
        });
    }
    if fastest > 0.0 && tool.spindle_speed > fastest {
        let fast = Finding::warning(
            Check::SpindleRange,
            format!(
                "{name}: {} turns at {:.0} rpm, but the spindle of {} turns no faster than \
                 {fastest:.0} rpm. Lower the spindle speed (and the feed rate with it, to \
                 keep the chip load)",
                tool.name, tool.spindle_speed, limits.name
            ),
        );
        found.push(fast.instead(Instead::Spindle(fastest)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is found of a bit fed at `feed` and plunged at `plunge` mm a minute, turning at
    /// `rpm`, on a machine that moves at 4,000 (1,000 in Z) and turns 10,000 to 24,000.
    fn instead(feed: f64, plunge: f64, rpm: f64) -> Vec<Option<Instead>> {
        let tool = Tool {
            feed_rate: feed,
            plunge_rate: plunge,
            spindle_speed: rpm,
            ..Tool::default()
        };
        let mut toolpath = super::super::tests::slot("Slot", 0.0, 0.0, 50.0, 1.0);
        toolpath.tool = tool;
        let limits = Limits {
            max_rate: [5000.0, 4000.0, 1000.0],
            spindle: [10000.0, 24000.0],
            ..Limits::default()
        };
        let mut found = vec![];
        check(&toolpath, false, &limits, Units::Mm, &mut found);
        found.into_iter().map(|f| f.instead).collect()
    }

    #[test]
    fn a_speed_past_the_machines_says_the_machines_own_to_use_instead() {
        assert_eq!(instead(4000.0, 1000.0, 24000.0), []);
        assert_eq!(
            instead(6000.0, 1000.0, 24000.0),
            [Some(Instead::Feed(4000.0))],
            "the slower of X and Y"
        );
        assert_eq!(
            instead(4000.0, 1500.0, 24000.0),
            [Some(Instead::Plunge(1000.0))]
        );
        assert_eq!(
            instead(4000.0, 1000.0, 30000.0),
            [Some(Instead::Spindle(24000.0))]
        );
    }

    #[test]
    fn a_spindle_is_sped_up_only_when_the_machine_can_feed_as_fast() {
        assert_eq!(
            instead(1000.0, 500.0, 5000.0),
            [Some(Instead::Spindle(10000.0))]
        );
        assert_eq!(instead(3000.0, 500.0, 5000.0), [None], "6,000 is past it");
    }
}
