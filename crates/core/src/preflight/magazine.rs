//! Bits not in the tool changer's magazine while auto numbering is off: they have no number
//! to be written with, so a toolpath using one is a must fix ([`crate::bit_numbers`]).

use super::{Check, Finding, Limits, Place, Toolpath, machine_name};

/// Bits the toolpaths use that are not in the machine's tool changer while its "Allow auto
/// tool numbering for bits not in the magazine" is off: they have no number to be saved
/// with, so each is a must fix, naming the toolpaths that use it.
pub(super) fn check(toolpaths: &[&Toolpath], limits: &Limits, found: &mut Vec<Finding>) {
    let refused = limits.numbers.not_numbered();
    for bit in refused {
        let using: Vec<&str> = toolpaths
            .iter()
            .filter(|t| t.tool.name == bit)
            .map(|t| t.name.as_str())
            .collect();
        if using.is_empty() {
            continue;
        }
        let missing = Finding::error(
            Check::ToolChanger,
            format!(
                "{}: {}",
                using.join(", "),
                crate::bit_numbers::not_in_magazine(bit, &machine_name(limits))
            ),
        );
        found.push(missing.at(&[Place::ToolChanger, Place::MachineToolChanger]));
    }
}
