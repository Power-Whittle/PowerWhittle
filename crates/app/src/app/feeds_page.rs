//! Edit ▸ Options ▸ Feeds and Speeds: the page's numbers are the Materials Library's, the
//! bits' and the machine's own, so Apply puts its changes onto each as it is by then and saves
//! each in its own file. While a window that holds a copy of one of them is open the page
//! waits, as that window's OK would put the old numbers back.

use super::CutCraftApp;
use eframe::egui;
use powerwhittle_i18n::tr;
use powerwhittle_tool_database::feeds_page::{FeedsPage, Look};

impl CutCraftApp {
    /// Whether the Bit Library, the Materials Library or Machine Configuration is open.
    pub(super) fn feeds_page_blocked(&self) -> bool {
        self.tool_manager.is_some()
            || self.materials_window.is_some()
            || self.machine_window.is_some()
    }

    /// The page to draw this frame, taken from the window until it is put back: opened on
    /// the job's material, and on the library as it is now while nothing waits.
    pub(super) fn take_feeds_page(&mut self) -> FeedsPage {
        let mut page = self.options_editor.feeds.take().unwrap_or_else(|| {
            FeedsPage::new(&self.materials, &self.tools, self.doc.job_material())
        });
        page.refresh(&self.materials);
        page
    }

    /// The page drawn this frame goes back to the window, its numbers as PowerWhittle came
    /// with them when `reset` is this page's key.
    pub(super) fn put_back_feeds_page(&mut self, page: Option<FeedsPage>, reset: Option<&str>) {
        let Some(mut page) = page else {
            return;
        };
        if reset == Some(crate::options::FEEDS) {
            page.reset();
        }
        self.options_editor.feeds = Some(page);
    }

    /// Keeps and saves the page's changes. False when they must wait for another window to
    /// close, which the status bar says: they stay on the page.
    pub(super) fn apply_feeds_page(&mut self) -> bool {
        let Some(mut page) = self.options_editor.feeds.take_if(|p| p.dirty()) else {
            return true;
        };
        if self.feeds_page_blocked() {
            self.options_editor.feeds = Some(page);
            self.status.set_message(&tr!("feeds-page-not-applied"));
            return false;
        }
        let done = tr!("feeds-page-applied");
        let mut wrong = vec![];
        self.materials = page.library_onto(&self.materials);
        wrong.extend(self.save_materials().err());
        if page.bits_changed() {
            self.tools = page.tools_onto(&self.tools);
            self.tools_changed(&done);
            wrong.extend(self.said_instead_of(&done));
        }
        let mut machines = false;
        for (name, spindle) in page.spindles_changed() {
            if let Some(m) = (self.machines.machines.iter_mut()).find(|m| m.name == *name) {
                m.spindle = [spindle.min_rpm, spindle.max_rpm];
                (m.spindle_kw, m.rated_rpm) = (spindle.power_kw, spindle.rated_rpm);
                machines = true;
            }
        }
        if machines {
            self.machines_changed(&done);
            wrong.extend(self.said_instead_of(&done));
        }
        page.applied(&self.materials);
        self.options_editor.feeds = Some(page);
        // the checks made so far, and the bit in an open form, used the numbers replaced
        self.forget_save_checks();
        self.refresh_form_tool();
        let said = if wrong.is_empty() {
            done
        } else {
            wrong.join(". ")
        };
        self.status.set_message(&said);
        true
    }

    /// What the status bar says, when it is not `done`: a save that went wrong.
    fn said_instead_of(&self, done: &str) -> Option<String> {
        (self.status.message != done).then(|| self.status.message.clone())
    }
}

/// Draws `page` under the Options page `key`, when that is Feeds and Speeds.
pub(super) fn section(ui: &mut egui::Ui, key: &str, page: Option<&mut FeedsPage>, look: &Look) {
    if key == crate::options::FEEDS
        && let Some(page) = page
    {
        powerwhittle_tool_database::feeds_page::show(ui, page, look);
    }
}
