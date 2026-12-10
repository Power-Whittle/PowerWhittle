//! A toolpath form's Defaults tab ([`crate::form::form_tabs::FormTab::Defaults`]): its saved
//! settings, picked from a drop-down, and what a new form opens with. Kept inside PowerWhittle
//! ([`crate::form_sets`]): nothing is saved to or loaded from a file the user picks.

use super::{CutCraftApp, egui};
use crate::form::{self, Field};
use crate::form_sets::{self, Saved};
use crate::options::Yagni;
use powerwhittle_bug_report::hint::HoverHint;
use powerwhittle_i18n::tr;

/// Whether form `id` (of `fields`) shows its saved settings: a toolpath's always, a drawing
/// tool's once it is switched on in Advanced ▸ Features most people don't need. A form that
/// keeps no saved settings ([`form::form_tabs::has_defaults`]) never does.
pub(crate) fn saves_shown(yagni: &Yagni, id: &str, fields: &[Field]) -> bool {
    form::form_tabs::has_defaults(id, fields) && (form::picks_bits(fields) || yagni.form_saves(id))
}

/// What the Defaults tab is asked to do.
#[derive(Debug, PartialEq)]
pub(crate) enum Ask {
    Use(Saved),
    SaveAs(String),
    Rename(Saved, String),
    Delete(Saved),
    SetDefault,
    Reset,
}

/// A name being typed for Save as… or Rename…, kept between frames.
#[derive(Clone, Debug, Default, PartialEq)]
struct Typing {
    /// Renaming the set of this name; `None` for Save as….
    renaming: Option<String>,
    name: String,
}

fn typing_id(form: &str) -> egui::Id {
    egui::Id::unique(("form_sets_typing", form))
}

fn picked_id(form: &str) -> egui::Id {
    egui::Id::unique(("form_sets_picked", form))
}

impl CutCraftApp {
    /// The Defaults tab's saved settings and default, under its settings (the toolpath's
    /// name).
    pub(super) fn defaults_tab(&mut self, ui: &mut egui::Ui) {
        let Some(form) = self.form.as_ref() else {
            return;
        };
        let (id, tool) = (
            form.id,
            crate::tool_names::form_name(&self.registry, form.id, form.label),
        );
        let Some(templates) = form_sets::templates() else {
            ui.weak(tr!("form-sets-no-folder"));
            return;
        };
        let bit = form.params.get("tool").is_some_and(|t| !t.is_null());
        let sets = form_sets::list(&templates, id);
        let ask = sets_block(ui, id, &sets)
            .or_else(|| default_block(ui, &tool, form_sets::has_default(&templates, id), bit));
        if let Some(ask) = ask {
            self.defaults_ask(&templates, ask);
        }
    }

    /// Close and keep these settings (Wheel Click on Close, unless set otherwise in Options ▸
    /// Mouse and Shortcuts): the open form's settings become what it opens with next time,
    /// and it closes. A drawing tool's saved settings are switched on with it, so its Reset
    /// shows to take them back. Whether the form kept them (one that keeps none closes
    /// as Close does).
    pub(super) fn close_keeping(&mut self) -> bool {
        let Some(form) = self.form.as_ref() else {
            return false;
        };
        if form.new_job || !form::form_tabs::has_defaults(form.id, &form.fields) {
            return false;
        }
        let Some(templates) = form_sets::templates() else {
            self.status.set_message(&tr!("form-sets-no-folder"));
            return false;
        };
        let (id, label) = (form.id, form.label);
        let drawing = !form::picks_bits(&form.fields);
        let tool = crate::tool_names::form_name(&self.registry, id, label);
        let kept = form_sets::set_default(&templates, id, label, &form.params).and_then(|()| {
            if drawing && !self.options.yagni.form_saves(id) {
                self.options.yagni.switch_on(id);
                // its switch must last too, or its Reset would be hidden after a restart
                self.try_save_options()?;
            }
            Ok(())
        });
        match kept {
            Ok(()) => {
                self.status
                    .set_message(&tr!("form-close-keep-done", tool = tool));
                true
            }
            // the form stays open, saying why
            Err(e) => {
                self.status.set_message(&tr!("form-sets-failed", why = e));
                false
            }
        }
    }

    /// Does what the Defaults tab asked, saying so in the status bar.
    pub(super) fn defaults_ask(&mut self, templates: &std::path::Path, ask: Ask) {
        if ask == Ask::Reset {
            // PowerWhittle's own settings; the bit picked stays
            let bit = self.form.as_ref().map(|f| f.params["tool"].clone());
            self.reset_form();
            let kept = if let (Some(bit), Some(form)) = (bit, self.form.as_mut())
                && !bit.is_null()
            {
                form.params["tool"] = bit;
                true
            } else {
                false
            };
            self.fill_form_feeds();
            self.status.set_message(&tr!(if kept {
                "form-sets-reset"
            } else {
                "form-sets-reset-no-bit"
            }));
            return;
        }
        let Some(form) = self.form.as_mut() else {
            return;
        };
        let (id, label) = (form.id, form.label);
        let tool = crate::tool_names::form_name(&self.registry, id, label);
        let loading = matches!(ask, Ask::Use(_));
        let done = match ask {
            Ask::Use(set) => form_sets::load(&set, id, label, &mut form.params).map(|()| {
                form.dirty = true;
                tr!("form-sets-used", name = set.name)
            }),
            Ask::SaveAs(name) => form_sets::save(templates, id, label, &name, &form.params)
                .map(|s| tr!("form-sets-saved", name = s.name)),
            Ask::Rename(set, name) => {
                form_sets::rename(&set, &name).map(|s| tr!("form-sets-renamed", name = s.name))
            }
            Ask::Delete(set) => {
                form_sets::delete(&set).map(|()| tr!("form-sets-deleted", name = set.name))
            }
            Ask::SetDefault => form_sets::set_default(templates, id, label, &form.params)
                .map(|()| tr!("form-sets-default-set", tool = tool)),
            Ask::Reset => return,
        };
        if loading && done.is_ok() {
            // its bit, with the feeds for this job's material
            self.fill_form_feeds();
        }
        match done {
            Ok(said) => self.status.set_message(&said),
            Err(e) => self.status.set_message(&tr!("form-sets-failed", why = e)),
        }
    }
}

/// The saved settings: a drop-down to use one, Save as…, and Rename… and Delete for the one
/// last picked; what was asked.
fn sets_block(ui: &mut egui::Ui, id: &str, sets: &[Saved]) -> Option<Ask> {
    let mut ask = None;
    ui.group(|ui| {
        ui.set_width(ui.available_width());
        ui.strong(tr!("form-sets-heading"));
        let picked_name: Option<String> = ui.data(|d| d.get_temp(picked_id(id)));
        let picked = picked_name.and_then(|n| sets.iter().find(|s| s.name == n).cloned());
        let shown = picked
            .as_ref()
            .map_or_else(|| tr!("form-sets-pick"), |s| s.name.clone());
        ui.add_enabled_ui(!sets.is_empty(), |ui| {
            egui::ComboBox::from_id_salt(("form_sets", id))
                .selected_text(shown)
                .width(ui.available_width() * 0.8)
                .show_ui(ui, |ui| {
                    for set in sets {
                        if ui
                            .selectable_label(picked.as_ref() == Some(set), &set.name)
                            .clicked()
                        {
                            ui.data_mut(|d| d.insert_temp(picked_id(id), set.name.clone()));
                            ask = Some(Ask::Use(set.clone()));
                        }
                    }
                })
                .response
                .on_hover_hint(tr!("form-sets-pick.tooltip"))
        });
        if sets.is_empty() {
            ui.weak(tr!("form-sets-none"));
        }
        let mut typing: Option<Typing> = ui.data(|d| d.get_temp(typing_id(id)));
        if let Some(t) = typing.as_mut() {
            let (done, cancel) = name_row(ui, &mut t.name);
            if done && form_sets::usable_name(&t.name) {
                ask = Some(match &t.renaming {
                    Some(old) => match sets.iter().find(|s| &s.name == old) {
                        Some(set) => Ask::Rename(set.clone(), t.name.clone()),
                        None => Ask::SaveAs(t.name.clone()),
                    },
                    None => Ask::SaveAs(t.name.clone()),
                });
                ui.data_mut(|d| d.insert_temp(picked_id(id), t.name.trim().to_owned()));
                typing = None;
            } else if cancel {
                typing = None;
            }
        } else {
            ui.horizontal_wrapped(|ui| {
                if ui
                    .button(tr!("form-sets-save-as"))
                    .on_hover_hint(tr!("form-sets-save-as.tooltip"))
                    .clicked()
                {
                    typing = Some(Typing::default());
                }
                if let Some(set) = &picked {
                    if ui
                        .button(tr!("form-sets-rename"))
                        .on_hover_hint(tr!("form-sets-rename.tooltip"))
                        .clicked()
                    {
                        typing = Some(Typing {
                            renaming: Some(set.name.clone()),
                            name: set.name.clone(),
                        });
                    }
                    if ui
                        .button(tr!("form-sets-delete"))
                        .on_hover_hint(tr!("form-sets-delete.tooltip"))
                        .clicked()
                    {
                        ask = Some(Ask::Delete(set.clone()));
                    }
                }
            });
        }
        ui.data_mut(|d| match typing {
            Some(t) => {
                d.insert_temp(typing_id(id), t);
            }
            None => d.remove::<Typing>(typing_id(id)),
        });
    });
    ask
}

/// A box to type a set's name in, with Save and Cancel: whether each was pressed (Enter saves).
fn name_row(ui: &mut egui::Ui, name: &mut String) -> (bool, bool) {
    ui.horizontal(|ui| {
        let edit = ui.add(
            egui::TextEdit::singleline(name)
                .hint_text(tr!("form-sets-name-hint"))
                .desired_width(ui.available_width() * 0.5),
        );
        let entered = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        let usable = form_sets::usable_name(name);
        let save = ui
            .add_enabled(usable, egui::Button::new(tr!("form-sets-save")))
            .on_disabled_hover_text(tr!("form-sets-name-unusable"))
            .clicked();
        let cancel = ui.button(tr!("form-cancel")).clicked();
        (save || (entered && usable), cancel)
    })
    .inner
}

/// Set as Default and Reset side by side, for a form of `tool`; `has` whether the user has a
/// default of their own, `bit` whether the form has a bit (which Reset keeps); what was asked.
fn default_block(ui: &mut egui::Ui, tool: &str, has: bool, bit: bool) -> Option<Ask> {
    let mut ask = None;
    ui.group(|ui| {
        ui.set_width(ui.available_width());
        ui.strong(tr!("form-sets-default-heading"));
        ui.horizontal_wrapped(|ui| {
            if ui
                .button(tr!("form-sets-set-default"))
                .on_hover_hint(tr!("form-sets-set-default.tooltip", tool = tool))
                .clicked()
            {
                ask = Some(Ask::SetDefault);
            }
            if ui
                .button(tr!("form-reset"))
                .on_hover_hint(if bit {
                    tr!("form-tab-reset-hint")
                } else {
                    tr!("form-tab-reset-hint-no-bit")
                })
                .clicked()
            {
                ask = Some(Ask::Reset);
            }
        });
        let default = if has {
            tr!("form-sets-default-yours", tool = tool)
        } else {
            tr!("form-sets-default-built-in", tool = tool)
        };
        // one line under both buttons: what a new form opens with, and what Reset keeps
        ui.weak(if bit {
            format!("{default} {}", tr!("form-tab-reset-note"))
        } else {
            default
        });
    });
    ask
}
