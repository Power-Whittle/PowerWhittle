//! Edit ▸ Options ▸ Modules: each installed module under its name, with the settings its
//! `module.toml` asks for, such as the key it needs for a web service. A key or password is
//! typed hidden. Like every Options page, what is typed is used once Apply is pressed.

use crate::modules::Asked;
use crate::options::ModuleSettings;
use eframe::egui;
use powerwhittle_bug_report::hint::HoverHint;
use powerwhittle_i18n::{tr, tr_or};

/// The page: `modules` are those loaded, `edited` their settings as edited so far. The
/// settings as typed now, when something was; `get_more` turns true when Get Modules… is
/// pressed.
pub(super) fn show(
    ui: &mut egui::Ui,
    modules: &[Asked],
    edited: &ModuleSettings,
    get_more: &mut bool,
) -> Option<ModuleSettings> {
    let mut settings = edited.clone();
    for module in modules {
        ui.add_space(4.0);
        ui.strong(&module.name);
        if module.uses_google_ai {
            ui.label(tr!("modules-uses-google-ai"));
        }
        if module.settings.is_empty() {
            if !module.uses_google_ai {
                ui.weak(tr!("modules-no-settings"));
            }
            continue;
        }
        egui::Grid::new(("module_settings", &module.id))
            .num_columns(2)
            .show(ui, |ui| {
                for def in &module.settings {
                    let words = format!("module-setting-{}-{}", module.id, def.key);
                    ui.label(tr_or(&words, &def.name));
                    let mut value = settings.get(&module.id, &def.key, def.secret).to_owned();
                    let mut field = egui::TextEdit::singleline(&mut value)
                        .password(def.secret)
                        .desired_width(280.0);
                    if def.secret {
                        field = field.hint_text(tr!("modules-secret"));
                    }
                    let typed = ui.add(field);
                    let typed = if def.secret {
                        typed.on_hover_hint(tr!("modules-secret.tooltip"))
                    } else {
                        typed
                    };
                    if typed.changed() {
                        settings.set(&module.id, &def.key, def.secret, &value);
                    }
                    ui.end_row();
                }
            });
    }
    if modules.is_empty() {
        ui.weak(tr!("modules-none-installed"));
    }
    ui.add_space(4.0);
    // always there: more modules can be installed beside those already in
    *get_more |= ui
        .button(tr!("modules-get-more"))
        .on_hover_hint(tr!("modules-get-more.tooltip"))
        .clicked();
    (settings != *edited).then_some(settings)
}
