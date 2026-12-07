//! Edit ▸ Options ▸ Add-ons: every add-on installed, of every kind (tools, modules, icon
//! themes, language packs and gadgets), each with its version, an Update button when a newer
//! release is out, and its settings: a module's own, as its `module.toml` asks for them (a
//! key or password typed hidden), or a button to the page where they are. Like every Options
//! page, settings typed here are used once Apply is pressed; an update starts straight away.

use crate::addons::Installed;
use crate::modules::Asked;
use crate::options::ModuleSettings;
use eframe::egui;
use powerwhittle_bug_report::hint::HoverHint;
use powerwhittle_i18n::{tr, tr_or};
use std::collections::HashMap;

/// What the page lists.
pub(super) struct Listed<'a> {
    /// The add-ons installed.
    pub installed: &'a [Installed],
    /// The modules loaded, with the settings each asks for.
    pub modules: &'a [Asked],
    /// The newer version of each add-on with one out, by id.
    pub updates: &'a HashMap<String, String>,
    /// An install or update is under way.
    pub busy: bool,
    /// The name of each Options page, by its key.
    pub page_name: &'a dyn Fn(&str) -> Option<String>,
    /// The name of a PowerWhittle tool, by its id.
    pub tool_name: &'a dyn Fn(&str) -> String,
}

/// What was pressed on the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Press {
    /// Update the add-on with this id.
    Update(String),
    /// Show the Options page with this key.
    Page(&'static str),
    /// Get More Add-ons…: Gadgets ▸ Add-ons.
    GetMore,
}

/// One add-on's row: installed, or a module loaded without an install record (put in the
/// add-ons folder by hand).
struct Row<'a> {
    id: &'a str,
    name: &'a str,
    kind: &'a str,
    installed: Option<&'a Installed>,
    module: Option<&'a Asked>,
}

/// The rows, by name: every add-on installed, then any module loaded that is not.
fn rows<'a>(listed: &Listed<'a>) -> Vec<Row<'a>> {
    let mut rows: Vec<Row<'a>> = (listed.installed.iter())
        .map(|a| Row {
            id: &a.id,
            name: &a.name,
            kind: &a.kind,
            installed: Some(a),
            module: listed.modules.iter().find(|m| m.id == a.id),
        })
        .collect();
    for m in listed.modules {
        if !listed.installed.iter().any(|a| a.id == m.id) {
            rows.push(Row {
                id: &m.id,
                name: &m.name,
                kind: crate::modules::MODULE,
                installed: None,
                module: Some(m),
            });
        }
    }
    rows.sort_by_key(|r| r.name.to_lowercase());
    rows
}

/// The Options page where add-on `id` of `kind` keeps its settings, when they are not on
/// this one.
pub(super) fn settings_page(id: &str, kind: &str) -> Option<&'static str> {
    match kind {
        "icons" => Some(crate::options::ICONS),
        "language" => Some(crate::options::LANGUAGE),
        _ if id == crate::clipart::ADV_LIB_TAG => Some(crate::options::LIBRARY),
        _ => None,
    }
}

/// What kind of add-on `kind` is, in words.
fn kind_words(kind: &str) -> String {
    match kind {
        "tool" => tr!("addons-kind-tool"),
        "icons" => tr!("addons-kind-icons"),
        "language" => tr!("addons-kind-language"),
        "gadget" => tr!("addons-kind-gadget"),
        crate::modules::MODULE => tr!("addons-kind-module"),
        other => other.to_owned(),
    }
}

/// The page. The module settings as typed now, when something was; `press` is set to what
/// was pressed.
pub(super) fn show(
    ui: &mut egui::Ui,
    listed: &Listed<'_>,
    edited: &ModuleSettings,
    press: &mut Option<Press>,
) -> Option<ModuleSettings> {
    let mut settings = edited.clone();
    ui.label(tr!("addons-page-about"));
    let rows = rows(listed);
    if rows.is_empty() {
        ui.add_space(4.0);
        ui.weak(tr!("addons-none-installed"));
    }
    for row in &rows {
        ui.add_space(4.0);
        ui.group(|ui| {
            ui.set_width(ui.available_width());
            heading(ui, row, listed, press);
            where_settings_are(ui, row, listed, press);
            if let Some(module) = row.module {
                module_settings(ui, module, &mut settings);
            }
        });
    }
    ui.add_space(4.0);
    // always there: more can be installed beside those already in
    if ui
        .button(tr!("addons-get-more"))
        .on_hover_hint(tr!("addons-get-more.tooltip"))
        .clicked()
    {
        *press = Some(Press::GetMore);
    }
    (settings != *edited).then_some(settings)
}

/// An add-on's name and kind, its version, and Update when a newer one is out.
fn heading(ui: &mut egui::Ui, row: &Row<'_>, listed: &Listed<'_>, press: &mut Option<Press>) {
    ui.horizontal_wrapped(|ui| {
        ui.strong(row.name);
        ui.weak(kind_words(row.kind));
    });
    ui.horizontal_wrapped(|ui| {
        match row.installed {
            Some(a) => ui.label(crate::addons::installed_line(&a.version, a.signed)),
            None => ui.weak(tr!("addons-put-in-by-hand")),
        };
        if let Some(newer) = listed.updates.get(row.id) {
            let button = egui::Button::new(tr!("addons-update-to", version = newer.as_str()));
            if ui
                .add_enabled(!listed.busy, button)
                .on_hover_hint(tr!("addons-update-to.tooltip"))
                .clicked()
            {
                *press = Some(Press::Update(row.id.to_owned()));
            }
        }
    });
}

/// Where an add-on's settings are when not here: a button to their page, the tool it works
/// through, or that it has none.
fn where_settings_are(
    ui: &mut egui::Ui,
    row: &Row<'_>,
    listed: &Listed<'_>,
    press: &mut Option<Press>,
) {
    let page = settings_page(row.id, row.kind);
    if let Some(key) = page
        && let Some(name) = (listed.page_name)(key)
    {
        ui.horizontal_wrapped(|ui| {
            ui.label(tr!("addons-settings-on-page"));
            if ui.link(&name).clicked() {
                *press = Some(Press::Page(key));
            }
        });
    }
    if let Some(module) = row.module
        && module.uses_google_ai
        && let Some(name) = (listed.page_name)(crate::options::GOOGLE_AI)
    {
        ui.horizontal_wrapped(|ui| {
            ui.label(tr!("modules-uses-google-ai"));
            if ui.link(&name).clicked() {
                *press = Some(Press::Page(crate::options::GOOGLE_AI));
            }
        });
    }
    if let Some(tool) = crate::addons::tool_of(row.id) {
        let tool = (listed.tool_name)(tool);
        ui.weak(tr!("addons-used-by-tool", tool = tool.as_str()));
    }
    let has_own = row.module.is_some_and(|m| !m.settings.is_empty());
    let uses_google = row.module.is_some_and(|m| m.uses_google_ai);
    if page.is_none() && !has_own && !uses_google {
        ui.weak(tr!("addons-no-settings"));
    }
}

/// A module's own settings, as its `module.toml` asks for them.
fn module_settings(ui: &mut egui::Ui, module: &Asked, settings: &mut ModuleSettings) {
    if module.settings.is_empty() {
        return;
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

#[cfg(test)]
mod tests {
    use super::*;

    fn installed(id: &str, name: &str, kind: &str) -> Installed {
        Installed {
            id: id.into(),
            name: name.into(),
            kind: kind.into(),
            version: "1.0.0".into(),
            signed: true,
        }
    }

    /// Tools, modules, icon themes and language packs are listed together, by name, with a
    /// module loaded but never installed through Gadgets ▸ Add-ons among them.
    #[test]
    fn every_kind_of_add_on_is_listed_by_name() {
        let installed = [
            installed("depth", "Depth (Relief from Photo)", "tool"),
            installed("icons-3d", "3D Icons", "icons"),
            installed("weather", "Weather", "module"),
        ];
        let modules = [
            Asked {
                id: "weather".into(),
                name: "Weather".into(),
                settings: vec![],
                uses_google_ai: false,
            },
            Asked {
                id: "by-hand".into(),
                name: "By Hand".into(),
                settings: vec![],
                uses_google_ai: true,
            },
        ];
        let updates = HashMap::new();
        let listed = Listed {
            installed: &installed,
            modules: &modules,
            updates: &updates,
            busy: false,
            page_name: &|_| None,
            tool_name: &str::to_owned,
        };
        let rows = rows(&listed);
        let names: Vec<&str> = rows.iter().map(|r| r.name).collect();
        assert_eq!(
            names,
            [
                "3D Icons",
                "By Hand",
                "Depth (Relief from Photo)",
                "Weather"
            ]
        );
        assert!(rows[1].installed.is_none() && rows[1].module.is_some());
        assert!(
            rows[3].module.is_some(),
            "an installed module has its settings"
        );
    }

    #[test]
    fn settings_kept_elsewhere_are_pointed_to() {
        assert_eq!(
            settings_page(crate::clipart::ADV_LIB_TAG, "tool"),
            Some(crate::options::LIBRARY)
        );
        assert_eq!(
            settings_page("icons-3d", "icons"),
            Some(crate::options::ICONS)
        );
        assert_eq!(
            settings_page("language-ru", "language"),
            Some(crate::options::LANGUAGE)
        );
        assert_eq!(settings_page("depth", "tool"), None);
    }
}
