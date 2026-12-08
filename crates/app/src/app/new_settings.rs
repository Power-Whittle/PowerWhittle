//! New settings since this computer last had PowerWhittle: at the first start after an update
//! that added settings, a window shows each one under its page's tile, explained, ready to
//! change there and then, with Use These Settings, Show Me in Options (where they are marked
//! New) and Ask Me Next Time.
//!
//! What is new is found, not written down: the options file keeps the key of every setting
//! this computer has had ([`crate::options::Options::settings_seen`]), and any setting in the
//! Options window that is not among them is new. So a setting added to the code is offered
//! with nothing more to do, whatever version it ships in. A first start, and an install from
//! before this was kept, have every setting marked seen without being asked.

use super::{CutCraftApp, egui};
use crate::form::{Field, Kind};
use powerwhittle_i18n::tr;

/// The Advanced page is never offered: its settings are for those who go looking.
const NOT_OFFERED: &[&str] = &["advanced"];

/// A setting by its page's key and its own, as kept: `view_3d.cube_size`.
fn kept(page: &str, key: &str) -> String {
    format!("{page}.{key}")
}

/// The Options window's pages, with their settings, in the language in use.
fn pages() -> Vec<Field> {
    let schema = serde_json::to_value(schemars::schema_for!(crate::options::Options))
        .expect("a schema serialises");
    crate::form::fields(&schema)
}

/// Every setting there is, by page key and setting key.
pub(super) fn every_setting(pages: &[Field]) -> Vec<(String, String)> {
    pages
        .iter()
        .flat_map(|p| match &p.kind {
            Kind::Group(inner) => inner
                .iter()
                .map(|s| (p.key.clone(), s.key.clone()))
                .collect(),
            _ => vec![],
        })
        .collect()
}

/// The settings not seen on this computer before, by page key and setting key, in the
/// Options window's order. None while nothing was ever kept (a first start, or an install
/// from before this was), as then every setting would look new.
pub(super) fn unseen(seen: &[String], pages: &[Field]) -> Vec<(String, String)> {
    if seen.is_empty() {
        return vec![];
    }
    every_setting(pages)
        .into_iter()
        .filter(|(p, k)| !NOT_OFFERED.contains(&p.as_str()) && !seen.contains(&kept(p, k)))
        .collect()
}

/// Every setting there is, as seen: kept so only those added later are offered.
pub(super) fn all_seen(pages: &[Field]) -> Vec<String> {
    every_setting(pages)
        .iter()
        .map(|(p, k)| kept(p, k))
        .collect()
}

/// Every setting there is, as kept in the options file (`page.setting`).
pub(super) fn every_setting_kept() -> Vec<String> {
    all_seen(&pages())
}
/// The window while it is open: the settings offered, and the options as changed in it.
pub(super) struct Offer {
    pub new: Vec<(String, String)>,
    pub edited: crate::options::Options,
}

/// What the window's buttons asked for.
enum Answer {
    Use,
    ShowInOptions,
    Later,
}

impl CutCraftApp {
    /// At start, after the first-time setup and the layout question are decided: the new
    /// settings offered when there are some, and marked New in Options this run. A first
    /// start, or one from before this was kept, marks them all seen instead.
    pub(super) fn new_settings_at_startup(&mut self, asking_already: bool) {
        let pages = pages();
        if self.options.settings_seen.is_empty() {
            self.options.settings_seen = all_seen(&pages);
            self.save_options();
            return;
        }
        let new = unseen(&self.options.settings_seen, &pages);
        if new.is_empty() {
            return;
        }
        self.options_editor.new.clone_from(&new);
        if !asking_already {
            self.new_settings = Some(Offer {
                new,
                edited: self.options.clone(),
            });
        }
    }

    /// Every setting marked seen, so none is offered again.
    pub(super) fn settings_all_seen(&mut self) {
        self.options.settings_seen = all_seen(&pages());
    }

    /// The New Settings window, while it is open.
    pub(super) fn new_settings_window(&mut self, ctx: &egui::Context) {
        let Some(mut offer) = self.new_settings.take() else {
            return;
        };
        let pages = pages();
        let mut answer = None;
        let units = self.doc.job.units;
        let look = crate::form::Look::plain(units, crate::form::material(&self.doc, units));
        egui::Modal::new(egui::Id::unique("new_settings")).show(ctx, |ui| {
            powerwhittle_bug_report::mark(ui, "New settings");
            ui.set_width(ui.spacing().interact_size.x * 16.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("✨").size(ui.spacing().interact_size.y * 1.8));
                ui.vertical(|ui| {
                    ui.heading(tr!("new-settings-title"));
                    ui.label(tr!("new-settings-intro", count = offer.new.len()));
                });
            });
            ui.separator();
            let mut values = serde_json::to_value(&offer.edited).expect("options serialise");
            let mut changed = false;
            let tall = 0.6 * ui.ctx().content_rect().height();
            egui::ScrollArea::vertical()
                .max_height(tall)
                .show(ui, |ui| {
                    for page in &pages {
                        let keys: Vec<String> = offer
                            .new
                            .iter()
                            .filter(|(p, _)| *p == page.key)
                            .map(|(_, k)| k.clone())
                            .collect();
                        let Kind::Group(inner) = &page.kind else {
                            continue;
                        };
                        let shown: Vec<&Field> =
                            inner.iter().filter(|f| keys.contains(&f.key)).collect();
                        if shown.is_empty() {
                            continue;
                        }
                        ui.horizontal(|ui| {
                            super::options_guide::tile(ui, &page.key, ui.spacing().interact_size.y);
                            ui.strong(&page.label);
                        });
                        changed |= crate::form::explained(ui, vec![], |ui| {
                            crate::form::show_some(ui, &shown, &mut values[&page.key], &look)
                        });
                        ui.add_space(6.0);
                    }
                });
            if changed && let Ok(options) = serde_json::from_value(values) {
                offer.edited = options;
            }
            ui.separator();
            answer = answer_buttons(ui);
        });
        match answer {
            None => self.new_settings = Some(offer),
            Some(Answer::Later) => {}
            Some(Answer::Use) => {
                let mut options = offer.edited;
                options.settings_seen = all_seen(&pages);
                self.options_changed(ctx, options);
                self.status.set_message(&tr!("new-settings-used"));
            }
            Some(Answer::ShowInOptions) => {
                self.settings_all_seen();
                self.save_options();
                if let Some((page, _)) = offer.new.first()
                    && let Some(key) = super::options_guide::GUIDES
                        .iter()
                        .find(|g| g.key == page)
                        .map(|g| g.key)
                {
                    self.options_editor.open_at(key);
                }
            }
        }
    }
}

/// The window's three answers along its foot, Use These Settings first; the one pressed.
fn answer_buttons(ui: &mut egui::Ui) -> Option<Answer> {
    let mut answer = None;
    ui.horizontal(|ui| {
        let buttons = [
            (
                Answer::Use,
                super::chrome::primary(ui, tr!("new-settings-use")),
                tr!("new-settings-use.tooltip"),
            ),
            (
                Answer::ShowInOptions,
                egui::Button::new(tr!("new-settings-show-in-options")),
                tr!("new-settings-show-in-options.tooltip"),
            ),
            (
                Answer::Later,
                egui::Button::new(tr!("new-settings-later")),
                tr!("new-settings-later.tooltip"),
            ),
        ];
        for (said, button, tip) in buttons {
            if ui.add(button).on_hover_text(tip).clicked() {
                answer = Some(said);
            }
        }
    });
    answer
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_first_start_offers_nothing_and_then_only_settings_added_later() {
        let pages = pages();
        assert!(unseen(&[], &pages).is_empty(), "nothing kept yet");
        let mut seen = all_seen(&pages);
        assert!(unseen(&seen, &pages).is_empty(), "all seen");
        seen.retain(|k| k != "view_3d.cube_size");
        assert_eq!(
            unseen(&seen, &pages),
            vec![("view_3d".to_owned(), "cube_size".to_owned())]
        );
    }

    #[test]
    fn advanced_settings_are_never_offered() {
        let pages = pages();
        let seen = vec!["general.nothing".to_owned()];
        assert!(
            unseen(&seen, &pages).iter().all(|(p, _)| p != "advanced"),
            "the Advanced page is for those who go looking"
        );
        assert!(unseen(&seen, &pages).len() > 20);
    }

    #[test]
    fn a_setting_kept_from_an_older_version_that_is_gone_now_is_no_trouble() {
        let pages = pages();
        let mut seen = all_seen(&pages);
        seen.push("view_3d.retired_setting".into());
        assert_eq!(unseen(&seen, &pages), Vec::<(String, String)>::new());
    }
}
