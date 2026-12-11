//! Machine Configuration's settings that a check before cutting sends the person to: each
//! is brought into sight and ringed ([`marks::spotlight`]) until it is changed.

use super::{Machine, egui};
use powerwhittle_bug_report::marks;
use serde_json::{Value, json};

/// One of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setting {
    /// The bed's width and height.
    Bed,
    /// How far Z travels.
    ZTravel,
    /// The spindle's slowest and fastest speed.
    Spindle,
    /// Rotary (4th axis).
    Rotary,
    /// Automatic Tool Changer: whether there is one, and its slots.
    ToolChanger,
    /// Bit Changes: files or pauses, and Group by bit.
    BitChanges,
    /// The firmware the controller runs.
    Firmware,
}

impl Setting {
    pub const ALL: [Self; 7] = [
        Self::Bed,
        Self::ZTravel,
        Self::Spindle,
        Self::Rotary,
        Self::ToolChanger,
        Self::BitChanges,
        Self::Firmware,
    ];

    /// The name it is ringed by.
    #[must_use]
    pub fn mark(self) -> &'static str {
        match self {
            Self::Bed => "machine:bed",
            Self::ZTravel => "machine:z-travel",
            Self::Spindle => "machine:spindle",
            Self::Rotary => "machine:rotary",
            Self::ToolChanger => "machine:tool-changer",
            Self::BitChanges => "machine:bit-changes",
            Self::Firmware => "machine:firmware",
        }
    }

    /// What `machine` has it set to, to tell when it is changed.
    #[must_use]
    pub fn of(self, machine: &Machine) -> Value {
        match self {
            Self::Bed => json!([machine.width, machine.height]),
            Self::ZTravel => json!(machine.depth),
            Self::Spindle => json!(machine.spindle),
            Self::Rotary => json!([machine.rotary, machine.rotary_axis]),
            Self::ToolChanger => json!(machine.slots),
            Self::BitChanges => json!([machine.hand_changes, machine.group_by_bit]),
            Self::Firmware => json!(machine.firmware),
        }
    }

    /// Notes that it is drawn at `rect`, ringing it when it is the one sent to.
    pub(super) fn note(self, ui: &egui::Ui, rect: egui::Rect) {
        marks::note(ui, self.mark(), rect);
    }

    /// Draws it with `add`, noting all the room it takes; nothing noted when it draws nothing
    /// (the rotary of a machine without one).
    pub(super) fn drawn(self, ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
        let rect = ui.scope(add).response.rect;
        if rect.height() > 0.0 {
            self.note(ui, rect);
        }
    }

    /// `Some(true)` to unfold its section while it is being brought into sight.
    pub(super) fn unfolded(self, ui: &egui::Ui) -> Option<bool> {
        marks::sought(ui.ctx(), self.mark()).then_some(true)
    }
}
