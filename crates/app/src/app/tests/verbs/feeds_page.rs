//! Edit ▸ Options ▸ Feeds and Speeds, and the Options window's buttons.

use super::super::*;
use crate::app::options_apply::{Answer, Button};
use powerwhittle_core::feeds_speeds::SpindleLimits;
use powerwhittle_tool_database::feeds_page::FeedsPage;

impl Harness {
    /// Opens Options on Feeds and Speeds as a click does, then works on the page with the
    /// bits and the machine's limits beside it.
    pub(in super::super) fn on_feeds_page<T>(
        &mut self,
        work: impl FnOnce(&mut FeedsPage, &ToolDatabase, SpindleLimits) -> T,
    ) -> T {
        self.open_options_at(crate::options::FEEDS);
        self.frame(vec![]);
        self.frame(vec![]);
        let limits = self.app.spindle_limits();
        let page = self.app.options_editor.feeds.as_mut();
        work(page.expect("the page is shown"), &self.app.tools, limits)
    }

    /// Presses `button` at the foot of the Options window.
    pub(in super::super) fn press_options_button(&mut self, button: Button) {
        self.app.options_button(&self.ctx, button);
        self.frame(vec![]);
    }

    /// Gives Close's question in the Options window this answer.
    pub(in super::super) fn answer_options(&mut self, answer: Answer) {
        self.app.options_answer(&self.ctx, answer);
        self.frame(vec![]);
    }

    /// The surface speed the Materials Library keeps for `name`, when it has its own.
    pub(in super::super) fn kept_surface_speed(&self, name: &str) -> Option<f64> {
        self.app.materials.get(name).and_then(|m| m.sfm)
    }
}
