//! Edit ▸ Options' Apply, Cancel and Close: changes wait until Apply, Cancel throws them
//! away, and Close with changes not applied asks which first, so nothing is lost or kept
//! by surprise.

use super::CutCraftApp;
use crate::options::Options;
use eframe::egui;
use powerwhittle_tool_database::feeds_page::FeedsPage;

#[cfg(test)]
pub(super) use powerwhittle_bug_report::unapplied::{ALL_APPLIED, ASK, NOT_APPLIED};
pub(super) use powerwhittle_bug_report::unapplied::{Answer, Button};

impl CutCraftApp {
    /// The options as the Options window shows them: with any changes not applied yet.
    pub(super) fn edited_options(&self) -> &Options {
        self.options_editor.window.shown(&self.options)
    }

    /// `edited` is what the Options window now shows: kept until Apply, unless it is the
    /// options as they already are.
    pub(super) fn options_edited(&mut self, edited: Options) {
        self.options_editor.window.edited(&self.options, edited);
    }

    /// There are changes in the Options window that Apply hasn't used yet.
    pub(super) fn options_dirty(&self) -> bool {
        self.options_editor.window.dirty()
            || (self.options_editor.feeds.as_ref()).is_some_and(FeedsPage::dirty)
    }

    /// Uses the changes waiting in the Options window, and keeps them. False when some must
    /// wait (Feeds and Speeds' while a window with the same numbers is open).
    fn apply_options(&mut self, ctx: &egui::Context) -> bool {
        if let Some(edited) = self.options_editor.window.take_changes() {
            self.options_changed(ctx, edited);
        }
        self.apply_feeds_page()
    }

    fn close_options(&mut self) {
        self.options_editor.close();
        self.capture = None;
        self.shortcut_find.lookup = false;
    }

    /// One of the buttons at the foot of the Options window was pressed (or its own close
    /// box, as Close).
    pub(super) fn options_button(&mut self, ctx: &egui::Context, button: Button) {
        match button {
            Button::Apply => {
                self.apply_options(ctx);
            }
            Button::Close if self.options_dirty() => self.options_editor.window.closing = true,
            Button::Cancel | Button::Close => self.close_options(),
        }
    }

    /// The answer to Close's question.
    pub(super) fn options_answer(&mut self, ctx: &egui::Context, answer: Answer) {
        match answer {
            Answer::ApplyAndClose => {
                if self.apply_options(ctx) {
                    self.close_options();
                } else {
                    // what could not be applied is still there, the status bar saying why
                    self.options_editor.window.closing = false;
                }
            }
            Answer::Discard => self.close_options(),
            Answer::KeepEditing => self.options_editor.window.closing = false,
        }
    }
}

/// The foot of the Options window: whether there are changes waiting, then Close, Cancel
/// and Apply, always in the same places. What was pressed, if anything.
pub(super) fn footer(ui: &mut egui::Ui, dirty: bool) -> Option<Button> {
    powerwhittle_bug_report::unapplied::footer(ui, dirty)
}

/// Close's question, over the Options window. The answer, once given.
pub(super) fn question(ctx: &egui::Context) -> Option<Answer> {
    powerwhittle_bug_report::unapplied::question(ctx, "options_apply_question")
}
