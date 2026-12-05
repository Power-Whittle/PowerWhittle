//! Generate Border's form, beyond its settings: whether the shared Google AI key is kept
//! (Options ▸ Google AI) and how many pictures today's limit leaves, how to get the Borders
//! add-on, and Generate, which runs it in the background (`crate::borders`) and adds the
//! border it saves to the Library, under Generated ▸ Borders.

use super::CutCraftApp;
use eframe::egui;
use powerwhittle_bug_report::hint::HoverHint;
use powerwhittle_i18n::tr;
use serde_json::Value;

/// The form's id.
pub(super) const ID: &str = "generate_border";

/// Generate Border's state between frames.
#[derive(Default)]
pub(super) struct BorderForm {
    /// What the last Generate said, and whether it went wrong.
    note: Option<(String, bool)>,
    generating: Option<crate::borders::Generating>,
    /// The pictures asked of Google for the border being made: the picture, and its depth
    /// when Google works that out.
    asking: u32,
    /// Generate pressed, its settings: started on the next frame.
    pub pending: Option<Value>,
}

/// The pictures Google is asked for to make a border with depth from `depth_from`.
fn pictures_for(depth_from: cmd_generate_border::DepthFrom) -> u32 {
    match depth_from {
        cmd_generate_border::DepthFrom::Google => 2,
        cmd_generate_border::DepthFrom::DepthAddOn => 1,
    }
}

/// Of the `asking` pictures, those Google had drawn once a generation stopped at `stage`.
fn pictures_drawn(asking: u32, stage: crate::borders::Stage) -> u32 {
    match stage {
        crate::borders::Stage::Picture => 0,
        crate::borders::Stage::Depth => 1,
        crate::borders::Stage::Saving => asking,
    }
}

impl CutCraftApp {
    /// Generate pressed: the border asked for in the background, or why it can't be yet
    /// (said in red at the foot of the form, never as a pop-up).
    fn generate_border(&mut self, params: Value, ctx: &egui::Context) {
        let refuse = |app: &mut Self, why: String| {
            app.border.note = Some((why, true));
        };
        if self.border.generating.is_some() {
            return;
        }
        let params: cmd_generate_border::Params = match serde_json::from_value(params) {
            Ok(p) => p,
            Err(e) => return refuse(self, e.to_string()),
        };
        if let Err(e) = params.check() {
            return refuse(self, e.to_string());
        }
        let Some(program) = self.addons.dir().and_then(crate::borders::find) else {
            return refuse(self, tr!("border-needs-addon"));
        };
        let Some(key) = self.google_ai.key() else {
            return refuse(self, tr!("border-needs-key"));
        };
        let asking = pictures_for(params.depth_from);
        if let Some(left) = self.google_ai.left(self.options.google_ai.daily_limit)
            && left < asking
        {
            return refuse(
                self,
                tr!("border-limit-reached", left = left, asking = asking),
            );
        }
        let depth = self.addons.dir().and_then(crate::depth::find);
        if params.depth_from == cmd_generate_border::DepthFrom::DepthAddOn && depth.is_none() {
            return refuse(self, tr!("border-needs-depth-addon"));
        }
        let Some(root) = crate::borders::library_root() else {
            return refuse(self, tr!("border-no-documents"));
        };
        // each program it starts is asked about: the Borders add-on's, and the Depth
        // add-on's when the depth comes from it
        if !self.may_run_add_on(crate::borders::ADDON_ID, "The Borders add-on", &program) {
            return;
        }
        if params.depth_from == cmd_generate_border::DepthFrom::DepthAddOn
            && let Some(depth) = &depth
            && !self.may_run_add_on(crate::depth::ADDON_ID, "The Depth add-on", &depth.program)
        {
            return;
        }
        let job = crate::borders::Job {
            program,
            key,
            depth,
            params,
            folder: crate::borders::folder(&root),
        };
        match crate::borders::Generating::start(job, ctx) {
            Ok(running) => {
                self.border.note = None;
                self.border.generating = Some(running);
                self.border.asking = asking;
            }
            Err(e) => self.border.note = Some((e, true)),
        }
    }

    /// Once a frame: Generate's border started once pressed, and once made, put in the
    /// Library and shown there.
    pub(super) fn follow_border(&mut self, ctx: &egui::Context) {
        if let Some(params) = self.border.pending.take() {
            self.generate_border(params, ctx);
        }
        let Some(running) = self.border.generating.as_ref() else {
            return;
        };
        // how far it got, read before the answer: a failure stops where it was
        let stage = running.stage();
        let Some(answer) = running.answer() else {
            return;
        };
        self.border.generating = None;
        let drawn = match &answer {
            Ok(_) => self.border.asking,
            Err(_) => pictures_drawn(self.border.asking, stage),
        };
        if drawn > 0
            && let Err(e) = self.google_ai.add(drawn)
        {
            self.status.set_message(&e);
        }
        match answer {
            Ok(files) => {
                let name = files
                    .depth
                    .file_stem()
                    .map_or_else(String::new, |s| s.to_string_lossy().into_owned());
                if let Some(root) = crate::borders::library_root()
                    && let Err(e) = self.clipart.add(root)
                {
                    self.status.set_message(&e);
                }
                if let Some(folder) = files.depth.parent() {
                    self.clipart.choose(Some(folder.to_path_buf()));
                }
                let said = tr!("border-saved", name = name);
                self.status.set_message(&said);
                self.border.note = Some((said, false));
            }
            Err(e) => self.border.note = Some((e, true)),
        }
    }

    /// Under Generate Border's settings: what is sent where, whether the key is kept, and
    /// how it is going.
    pub(super) fn border_section(&mut self, ui: &mut egui::Ui) {
        let installed = self.addons.dir().and_then(crate::borders::find).is_some();
        ui.group(|ui| {
            ui.set_width(ui.available_width());
            ui.strong(tr!("border-google-title"));
            ui.label(tr!("border-sent-to-google"));
            self.border_key_line(ui);
        });
        if !installed {
            ui.group(|ui| {
                ui.set_width(ui.available_width());
                ui.label(tr!("border-needs-addon"));
                self.border_install(ui);
            });
        }
        if let Some(running) = &self.border.generating {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(tr!(running.stage().key()));
            });
        }
        if let Some((note, wrong)) = &self.border.note {
            if *wrong {
                ui.colored_label(ui.visuals().error_fg_color, note);
            } else {
                ui.label(note);
            }
        }
    }

    /// Whether the shared Google AI key is kept (never the key itself), what today's limit
    /// leaves, and Google AI Settings… to change either.
    fn border_key_line(&mut self, ui: &mut egui::Ui) {
        if self.google_ai.keys.is_none() {
            return;
        }
        ui.label(if self.google_ai.is_kept() {
            tr!("border-key-kept")
        } else {
            tr!("border-no-key")
        });
        if let Some(left) = self.google_ai.left(self.options.google_ai.daily_limit) {
            ui.label(tr!("border-pictures-left", left = left));
        }
        if ui
            .button(tr!("border-google-settings"))
            .on_hover_hint(tr!("border-google-settings.tooltip"))
            .clicked()
        {
            self.open_google_ai_options(ui.ctx());
        }
    }

    /// Install Borders Add-on, or how its install is going.
    fn border_install(&mut self, ui: &mut egui::Ui) {
        use crate::addons::Phase;
        match &self.addons.phase {
            Phase::Finding(_) | Phase::Installing { .. } | Phase::Asking(_) => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(tr!("border-addon-installing"));
                });
            }
            phase => {
                if let Phase::Failed(e) = phase {
                    ui.colored_label(ui.visuals().error_fg_color, e);
                }
                let can = self.addons.dir().is_some();
                if ui
                    .add_enabled(can, egui::Button::new(tr!("border-addon-install")))
                    .on_hover_hint(tr!("border-addon-install.tooltip"))
                    .on_disabled_hover_text(tr!("depth-addon-install.disabled"))
                    .clicked()
                {
                    let borders = powerwhittle_updater::addon::OFFICIAL
                        .iter()
                        .find(|a| a.id == crate::borders::ADDON_ID)
                        .expect("Borders is an official add-on");
                    self.addons.install_from(ui.ctx(), borders.repo);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::borders::Stage;
    use cmd_generate_border::DepthFrom;

    #[test]
    fn a_border_counts_the_pictures_google_drew_for_it() {
        assert_eq!(
            pictures_for(DepthFrom::Google),
            2,
            "the picture and its depth"
        );
        assert_eq!(pictures_for(DepthFrom::DepthAddOn), 1, "the picture alone");
        assert_eq!(
            pictures_drawn(2, Stage::Picture),
            0,
            "stopped before any came"
        );
        assert_eq!(pictures_drawn(2, Stage::Depth), 1, "the picture came");
        assert_eq!(pictures_drawn(2, Stage::Saving), 2);
        assert_eq!(pictures_drawn(1, Stage::Saving), 1);
    }
}
