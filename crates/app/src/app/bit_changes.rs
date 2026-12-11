//! Checks before cutting for a job's bit changes (Bit changes you can make): Z zero set
//! again with each bit changed by hand, a controller that refuses the post's bit change
//! (`M6`) left to the sender, and the cutting order Group by bit makes. Worked out from the
//! job, the machine and the plan, beside the checks [`powerwhittle_core::preflight`] makes of
//! the cutting itself.

use super::{EntityId, files};
use powerwhittle_core::document::{Document, ZZero};
use powerwhittle_core::preflight::{Check, Finding, Place};
use powerwhittle_machines::Machine;

/// What the bit changes of `plan` (file by file, in cutting order) need looking at, saved
/// with `changes` for `machine`.
pub(super) fn findings(
    doc: &Document,
    machine: Option<&Machine>,
    plan: &[Vec<EntityId>],
    changes: files::ToolChanges,
) -> Vec<Finding> {
    let cut: Vec<EntityId> = plan
        .iter()
        .flatten()
        .copied()
        .filter(|id| doc.toolpaths.contains_key(id))
        .collect();
    let mut found = vec![];
    if let Some(order) = reordered(doc, &cut) {
        let grouped = Finding::warning(
            Check::BitChanges,
            format!(
                "Group by bit is on (Machine Configuration), so the toolpaths are cut bit by \
                 bit, not in the order they are listed: {order}. Check nothing is cut free \
                 before the work inside it is done; turn Group by bit off to cut in list order"
            ),
        );
        found.push(grouped.at(&[Place::MachineBitChanges]));
    }
    let bits = runs(doc, &cut);
    if bits.len() < 2 || changes == files::ToolChanges::ToolChanger {
        return found;
    }
    let zero = match doc.job.z_zero {
        ZZero::MaterialSurface => "on top of the material",
        ZZero::MachineBed if doc.job.rotary.is_some() => "on the turning axis",
        ZZero::MachineBed => "on the bed",
    };
    let how = if changes == files::ToolChanges::BySender {
        "at each bit change"
    } else {
        "before running each file"
    };
    found.push(Finding::warning(
        Check::BitChanges,
        format!(
            "This job changes bits by hand {} times ({}). Set Z zero again {how} with the \
             new bit, the same way as the first ({zero}): a new bit sits at another height \
             in the collet, and every cut after the change is measured from it",
            bits.len() - 1,
            bits.join(", then ")
        ),
    ));
    // with no machine set up the controller is not known, and it may well be standard GRBL
    if changes == files::ToolChanges::BySender && machine.is_none_or(Machine::refuses_m6) {
        let refused = Finding::warning(
            Check::BitChanges,
            "One file is chosen, with each bit change the post's M6, but standard GRBL \
             refuses M6 itself: set your sender to carry out bit changes (gSender's \
             settings for bit changes) before running it. Or choose Separate file for each \
             bit, or pick the controller's firmware in Machine Configuration if it is not \
             standard GRBL"
                .to_owned(),
        );
        found.push(refused.at(&[Place::MachineFirmware]));
    }
    found
}

/// The bits `cut` uses in the order they are fitted: a bit again each time it comes back
/// after another.
fn runs(doc: &Document, cut: &[EntityId]) -> Vec<String> {
    let mut bits: Vec<String> = vec![];
    for id in cut {
        let name = &doc.toolpaths[id].tool.name;
        if bits.last() != Some(name) {
            bits.push(name.clone());
        }
    }
    bits
}

/// The cutting order of `cut`, by name, when it is not the order the toolpaths are listed
/// in (Group by bit moved some); `None` when it is.
fn reordered(doc: &Document, cut: &[EntityId]) -> Option<String> {
    let listed: Vec<EntityId> = doc
        .toolpaths
        .keys()
        .copied()
        .filter(|id| cut.contains(id))
        .collect();
    (listed != cut).then(|| {
        cut.iter()
            .map(|id| format!("\"{}\"", doc.toolpaths[id].name))
            .collect::<Vec<_>>()
            .join(", ")
    })
}

#[cfg(test)]
#[path = "bit_changes/tests.rs"]
mod tests;
