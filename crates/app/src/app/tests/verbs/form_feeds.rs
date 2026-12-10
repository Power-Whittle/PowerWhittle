//! A toolpath form's feeds: the line under its bit, and what is pressed there.

use super::super::*;
use crate::app::form_feeds::Ask;

impl Harness {
    /// The line saying where the open form's feeds come from, and whether it is a warning.
    pub(in super::super) fn form_feeds_line(&self) -> Option<(String, bool)> {
        self.app.form_feeds().map(|s| (s.line, s.unsure))
    }

    /// Whether the form offers Use These Feeds.
    pub(in super::super) fn offers_these_feeds(&self) -> bool {
        self.app.form_feeds().is_some_and(|s| s.now.is_some())
    }

    /// Whether the form offers Pick Material….
    pub(in super::super) fn offers_material(&self) -> bool {
        self.app.form_feeds().is_some_and(|s| s.offers_material)
    }

    /// The cut-result buttons: `None` hidden, else whether they can be pressed.
    pub(in super::super) fn cut_results(&self) -> Option<bool> {
        let results = self.app.form_feeds()?.results?;
        Some(results.ready == crate::app::form_feeds::Ready::Yes)
    }

    /// Presses one of the buttons under the form's bit.
    pub(in super::super) fn press_form_feeds(&mut self, ask: Ask) {
        self.app.feeds_asked(ask);
        self.frame(vec![]);
    }

    /// The open form's Calculate; the form stays open.
    pub(in super::super) fn calculate_form(&mut self) {
        let form = self.app.form.as_ref().expect("a form is open");
        let (id, params) = (form.id, form.params.clone());
        self.app.apply_form(id, &params).unwrap();
        self.frame(vec![]);
    }
}
