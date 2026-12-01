//! Advanced ▸ Features most people don't need ("YAGNI": you aren't gonna need it): parts of
//! PowerWhittle kept, but hidden until someone switches them on. One master switch hides them
//! all without forgetting which ones were on.
//!
//! The first is a drawing tool's saved settings (Saved settings, Set as Default and Reset at
//! a form's foot or on its Defaults tab), switched on tool by tool. Toolpaths always have
//! theirs. The second is a toolpath preview's Close up slider: the few minutes of machine
//! time either side of the bit, under Progress.

use super::{Deserialize, JsonSchema, Serialize};
use std::collections::BTreeSet;

/// Features most people don't need, each switched on by hand.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Yagni {
    /// The master switch: off hides every feature here, keeping each one's own switches.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub on: bool,
    /// The drawing tools (by id) whose forms show their saved settings.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub form_saves: BTreeSet<String>,
    /// The drawing tools with saved settings were looked for once, on the first start with
    /// this switch, and switched on ([`Self::first_look`]).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub form_saves_looked: bool,
    /// A toolpath preview shows its Close up slider under Progress.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub close_up: bool,
}

impl Yagni {
    /// Whether drawing tool `id`'s form shows its saved settings.
    pub fn form_saves(&self, id: &str) -> bool {
        self.on && self.form_saves.contains(id)
    }

    /// Whether a toolpath preview shows its Close up slider.
    pub fn close_up(&self) -> bool {
        self.on && self.close_up
    }

    /// Switches drawing tool `id`'s saved settings on (it was just given some), and the
    /// master switch with it. The other tools keep their own switches.
    pub fn switch_on(&mut self, id: &str) {
        self.on = true;
        self.form_saves.insert(id.to_owned());
    }

    /// Once, on the first start with this switch: every drawing tool off but those in
    /// `saved` (they have saved settings or a default), and the master on when any is.
    /// Whether anything changed, to be kept.
    pub fn first_look(&mut self, saved: impl IntoIterator<Item = String>) -> bool {
        if self.form_saves_looked {
            return false;
        }
        self.form_saves_looked = true;
        self.form_saves = saved.into_iter().collect();
        self.on |= !self.form_saves.is_empty();
        true
    }
}
