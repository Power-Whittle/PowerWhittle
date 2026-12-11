//! The Options window: its categories, asking about unapplied changes, and applying them.

use super::{CutCraftApp, Value, dialog_size, egui};
use crate::options::{WARNING, WARNING_MORE};
use powerwhittle_bug_report::hint::HoverHint;
use powerwhittle_i18n::tr;

/// Options ▸ Backups' key: its settings, then [`super::backups::list_ui`].
const BACKUPS: &str = "backups";

impl CutCraftApp {
    /// Edit ▸ Options: the sections; changes wait for Apply, and Cancel throws them away.
    #[expect(
        clippy::too_many_lines,
        reason = "the one Options window, with the extras some pages show under their settings"
    )]
    pub(super) fn options_window(&mut self, ctx: &egui::Context) {
        let mut open = self.options_editor.window.open;
        let fields = self.options_categories();
        let mut values = serde_json::to_value(self.edited_options()).expect("options serialise");
        let dirty = self.options_dirty();
        let closing = self.options_editor.window.closing;
        let mut button = None;
        let mut answer = None;
        let mut changed = None;
        let mut reset = None;
        if let Some(key) = self.options_editor.take_goto()
            && let Some(at) = fields.iter().position(|f| f.key == key)
        {
            self.options_editor.page = at;
        }
        // Mouse and Shortcuts lists every action's shortcuts under its settings
        let on_shortcuts = fields
            .get(self.options_editor.page)
            .is_some_and(|f| f.key == super::shortcuts_page::CATEGORY);
        let (rows, totals, free) = if on_shortcuts {
            self.shortcut_list_state()
        } else {
            (vec![], vec![], None)
        };
        let grouped =
            self.edited_options().controls.shortcut_list == crate::options::ShortcutLayout::Groups;
        let names = self.shortcut_actions();
        let label_of = |id: &str| {
            names
                .iter()
                .find(|(a, _)| a == id)
                .map_or_else(|| id.to_owned(), |(_, label)| label.clone())
        };
        let on_job_defaults = fields
            .get(self.options_editor.page)
            .is_some_and(|f| f.key == crate::options::JOB_DEFAULTS);
        let (job_fields, mut job_params, job_error) = if on_job_defaults {
            self.job_defaults_state()
        } else {
            (vec![], Value::Null, None)
        };
        let on_language = fields
            .get(self.options_editor.page)
            .is_some_and(|f| f.key == crate::options::LANGUAGE);
        if on_language && self.language_packs.is_none() {
            let dir = self.addons.dir().map(std::path::Path::to_path_buf);
            self.language_packs = Some(dir.map_or_default(|dir| {
                crate::languages::installed(&dir)
                    .into_iter()
                    .map(|p| {
                        let percent = crate::languages::coverage(&dir, &p);
                        (p, percent)
                    })
                    .collect()
            }));
        } else if !on_language {
            self.language_packs = None;
        }
        let language_packs = self.language_packs.clone().unwrap_or_default();
        let on_icons = fields
            .get(self.options_editor.page)
            .is_some_and(|f| f.key == crate::options::ICONS);
        if on_icons && self.icon_sets.is_none() {
            self.icon_sets = Some(
                self.addons
                    .dir()
                    .map_or_default(crate::icon_themes::installed),
            );
        } else if !on_icons {
            self.icon_sets = None;
        }
        let icon_sets = self.icon_sets.clone().unwrap_or_default();
        let chosen_icons = self.edited_options().icons.set.clone();
        let mut icons_picked = None;
        let on_modules = fields
            .get(self.options_editor.page)
            .is_some_and(|f| f.key == crate::options::MODULES);
        let (modules, installed, updates) = self.addons_page_state(ctx, on_modules);
        let addons_busy = self.addons.busy();
        let edited_modules = self.edited_options().modules.clone();
        let mut modules_edited = None;
        let mut addons_pressed = None;
        let page_name = |key: &str| {
            fields
                .iter()
                .find(|f| f.key == key)
                .map(|f| f.label.clone())
        };
        let on_backups = fields
            .get(self.options_editor.page)
            .is_some_and(|f| f.key == BACKUPS);
        let backups_listed = if on_backups {
            self.backups_listed()
        } else {
            self.forget_backups_listed();
            vec![]
        };
        let mut backups_pressed = None;
        let chosen_language = self.edited_options().language.pack.clone();
        let mut language_picked = None;
        let capture = self.capture.clone();
        let edited_web_api = self.edited_options().web_api.clone();
        // Advanced ▸ YAGNI features
        let yagni = self.edited_options().yagni.clone();
        let yagni_tools = self.yagni_tools();
        let mut yagni_edited = None;
        let web_api_state = self.web_api_state().clone();
        let on_feeds = fields
            .get(self.options_editor.page)
            .is_some_and(|f| f.key == crate::options::FEEDS);
        let mut feeds = on_feeds.then(|| self.take_feeds_page());
        let (feeds_limits, feeds_blocked) = (self.spindle_limits(), self.feeds_page_blocked());
        let find = &mut self.shortcut_find;
        let mut shortcut_edit = None;
        let mut web_api_pressed = None;
        let google_ai = &mut self.google_ai;
        let google_ai_limit = self
            .options_editor
            .window
            .shown(&self.options)
            .google_ai
            .daily_limit;
        let unsigned_remembered = self.trust.remembered();
        let mut forget_unsigned = false;
        let mut customize = false;
        // Get Language Packs…, Get Icon Themes… or Get More Add-ons…: Gadgets ▸ Add-ons opens
        let mut get_addons = false;
        let addons = &self.addons;
        let mut job_edited = false;
        let feeds_look = powerwhittle_tool_database::feeds_page::Look {
            tools: &self.tools,
            limits: feeds_limits,
            machine: self.machines.active().map(|m| m.name.as_str()),
            units: self.doc.job.units,
            blocked: feeds_blocked,
        };
        let (icons, materials) = (&self.icons, &self.materials);
        let registry = &self.registry;
        let tool_name = |id: &str| crate::tool_names::name_of(registry, id);
        let new_settings = self.options_editor.new.clone();
        let mut help_asked: Option<&'static str> = None;
        let find_words = &mut self.options_editor.find;
        let show_advanced = &mut self.options_editor.show_advanced;
        let page = &mut self.options_editor.page;
        *page = (*page).min(fields.len().saturating_sub(1));
        // wider than the other dialogs: the list of pages, and each setting explained beside
        // its control
        let size = dialog_size(ctx) * egui::vec2(1.4, 1.0);
        let id = egui::Id::unique("options");
        // the categories down the left, the chosen one's settings beside them
        let title = tr!("tools-options");
        powerwhittle_bug_report::dialog_with_panels(ctx, id, &title, size, &mut open, |ui| {
            // the window's own close box asks first too, while changes wait
            powerwhittle_bug_report::unapplied::hold_close(ui, dirty);
            // while a shortcut is being set, Esc and F1 are keys for it, not for the window
            if capture.is_some() || find.lookup {
                powerwhittle_bug_report::keep_keys(ui);
            }
            egui::Panel::bottom("options_buttons")
                .frame(super::chrome::nested())
                .show(ui, |ui| {
                    button = super::options_apply::footer(ui, dirty);
                });
            if closing {
                answer = super::options_apply::question(ui.ctx());
            }
            egui::Panel::left("options_categories")
                .resizable(false)
                .exact_size(ui.spacing().interact_size.x * 5.3)
                .show(ui, |ui| {
                    // Find, over the list: any setting on any page, by its name or what it does
                    ui.add(
                        egui::TextEdit::singleline(find_words)
                            .hint_text(tr!("options-find-hint"))
                            .desired_width(f32::INFINITY),
                    );
                    ui.add_space(4.0);
                    // Show advanced settings stays in sight under the list, however long
                    egui::Panel::bottom("options_advanced_tick")
                        .frame(super::chrome::nested())
                        .show(ui, |ui| {
                            ui.checkbox(show_advanced, tr!("views-show-advanced-settings"))
                                .on_hover_text(tr!("views-list-settings-for-how-hard"));
                        });
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        super::options_guide::page_list(
                            ui,
                            &fields,
                            page,
                            find_words,
                            &new_settings,
                        );
                    });
                });
            egui::CentralPanel::default().show(ui, |ui| {
                let Some(category) = fields.get(*page) else {
                    return;
                };
                // another page fades in
                super::chrome::fade_in(ui, egui::Id::unique("options_page_fade"), *page);
                // its tile, name and what it is for, over its settings
                if super::options_guide::heading(ui, &category.key, &category.label) {
                    help_asked = super::options_guide::of(&category.key).map(|g| g.help);
                }
                if category.key == "advanced" {
                    ui.colored_label(ui.visuals().warn_fg_color, t!(WARNING));
                    ui.label(t!(WARNING_MORE));
                    ui.separator();
                }
                let units = self.doc.job.units;
                let look = crate::form::Look::plain(units, crate::form::material(&self.doc, units));
                egui::Panel::bottom("options_reset")
                    .frame(super::chrome::nested())
                    .show(ui, |ui| {
                        if ui
                            .button(tr!("views-reset-to-defaults"))
                            .on_hover_text(tr!("views-put-every-setting-on-this"))
                            .clicked()
                        {
                            reset = Some(category.key.clone());
                        }
                    });
                // the Find box and Show stay in sight above the long list
                if category.key == super::shortcuts_page::CATEGORY {
                    egui::Panel::top("shortcut_find")
                        .frame(super::chrome::nested())
                        .show(ui, |ui| super::shortcuts_page::find_bar(ui, find, grouped));
                }
                egui::ScrollArea::vertical().show(ui, |ui| {
                    if category.key == "general" {
                        customize = customize_section(ui);
                    }
                    // the page's name is over it: no frame round it; each setting says what
                    // it does under its name, and those new since the last version say so
                    let new_here: Vec<String> = new_settings
                        .iter()
                        .filter(|(p, _)| *p == category.key)
                        .map(|(_, k)| k.clone())
                        .collect();
                    let edited = crate::form::explained(ui, new_here, |ui| {
                        crate::form::section_contents(ui, category, &mut values, &look)
                    });
                    if edited {
                        changed = serde_json::from_value::<crate::options::Options>(values).ok();
                    }
                    if category.key == crate::options::JOB_DEFAULTS {
                        job_edited = super::setup_material::job_defaults_section(
                            ui,
                            &job_fields,
                            &mut job_params,
                            job_error.as_deref(),
                            icons,
                            materials,
                        );
                    }
                    super::feeds_page::section(ui, &category.key, feeds.as_mut(), &feeds_look);
                    if category.key == crate::options::LANGUAGE {
                        language_picked = super::language_page::show(
                            ui,
                            &language_packs,
                            &chosen_language,
                            *show_advanced,
                            &mut get_addons,
                        );
                    }
                    if category.key == crate::options::ICONS {
                        icons_picked =
                            super::icons_page::show(ui, &icon_sets, &chosen_icons, &mut get_addons);
                    }
                    if category.key == crate::options::MODULES {
                        let listed = super::addons_page::Listed {
                            installed: &installed,
                            modules: &modules,
                            updates: &updates,
                            busy: addons_busy,
                            page_name: &page_name,
                            tool_name: &tool_name,
                        };
                        modules_edited = super::addons_page::show(
                            ui,
                            &listed,
                            &edited_modules,
                            &mut addons_pressed,
                        );
                        addons.progress(ui);
                    }
                    if category.key == "advanced" {
                        yagni_edited =
                            super::yagni_page::section(ui, &yagni, yagni_tools, &tool_name);
                    }
                    if category.key == "confirmations" {
                        forget_unsigned = unsigned_code_section(ui, unsigned_remembered);
                    }
                    if category.key == BACKUPS {
                        backups_pressed = super::backups::list_ui(ui, &backups_listed);
                    }
                    if category.key == crate::options::GOOGLE_AI {
                        super::google_ai_page::section(ui, google_ai, google_ai_limit);
                    }
                    if category.key == "web_api" {
                        web_api_pressed =
                            super::web_api::options_section(ui, &web_api_state, &edited_web_api);
                    }
                    if category.key == super::shortcuts_page::CATEGORY {
                        let list = super::shortcuts_page::List {
                            rows: &rows,
                            totals: &totals,
                            free: free.as_deref(),
                            grouped,
                        };
                        shortcut_edit = super::shortcuts_page::show(
                            ui,
                            &list,
                            capture.as_ref(),
                            find,
                            &label_of,
                        );
                    }
                });
            });
        });
        self.put_back_feeds_page(feeds, reset.as_deref());
        if let Some(page) = reset {
            if page == crate::options::JOB_DEFAULTS {
                self.options_editor.job_defaults_form = None;
            }
            changed = Some(self.edited_options().reset(&page));
        }
        // leaving the page stops waiting for a shortcut
        if !on_shortcuts {
            self.capture = None;
            self.shortcut_find.lookup = false;
        }
        if let Some(pack) = language_picked {
            let mut options = changed
                .take()
                .unwrap_or_else(|| self.edited_options().clone());
            options.language.pack = pack;
            changed = Some(options);
        }
        let mut changed = self.with_yagni(changed, yagni_edited);
        if let Some(set) = icons_picked {
            let mut options = changed
                .take()
                .unwrap_or_else(|| self.edited_options().clone());
            options.icons.set = set;
            changed = Some(options);
        }
        let changed = self.with_modules(changed, modules_edited);
        // kept until Apply
        if let Some(options) = changed {
            self.options_edited(options);
        }
        if job_edited {
            self.job_defaults_edited(job_params);
        }
        // the close box is Close: it asks first while changes wait
        if !open {
            button = Some(super::options_apply::Button::Close);
        }
        if let Some(button) = button {
            self.options_button(ctx, button);
        }
        if let Some(answer) = answer {
            self.options_answer(ctx, answer);
        }
        if forget_unsigned {
            self.trust.forget();
            self.status.set_message(&tr!("options-unsigned-forgotten"));
        }
        // Tell me more: the page's help, in place of whatever was showing
        let showing = self.info.take();
        self.info = help_asked.map(super::settings::Info::Help).or(showing);
        if customize {
            self.open_customize();
        }
        self.addons_page_pressed(ctx, addons_pressed, get_addons);
        if let Some(pressed) = web_api_pressed {
            self.web_api_pressed(pressed);
        }
        if let Some(pressed) = backups_pressed {
            self.backups_pressed(pressed);
        }
        // after the page's settings, so they don't put back the shortcuts as they were
        if let Some(edit) = shortcut_edit {
            self.apply_shortcut_edit(edit);
        }
    }

    /// `changed` (the options as edited this frame, if they were) with the YAGNI switches
    /// `yagni`, when those were changed.
    fn with_yagni(
        &self,
        changed: Option<crate::options::Options>,
        yagni: Option<crate::options::Yagni>,
    ) -> Option<crate::options::Options> {
        let Some(yagni) = yagni else {
            return changed;
        };
        let mut options = changed.unwrap_or_else(|| self.edited_options().clone());
        options.yagni = yagni;
        Some(options)
    }

    /// What the Add-ons page lists, while it is the page shown (`on`): the modules loaded,
    /// every add-on installed, and the newer version of each with one out. Being shown, it
    /// asks once for newer versions.
    fn addons_page_state(
        &mut self,
        ctx: &egui::Context,
        on: bool,
    ) -> (
        Vec<crate::modules::Asked>,
        Vec<crate::addons::Installed>,
        std::collections::HashMap<String, String>,
    ) {
        if !on {
            return Default::default();
        }
        self.addons.check_updates(ctx);
        let installed = self
            .addons
            .dir()
            .map_or_default(crate::addons::installed_all);
        let updates = (self.addons.updates.iter())
            .map(|(id, offer)| (id.clone(), offer.release.version.to_string()))
            .collect();
        (crate::modules::with_settings(), installed, updates)
    }

    /// Does what was pressed on the Add-ons page, and opens Gadgets ▸ Add-ons when that or
    /// another page's Get… button (`get_addons`) asked for it.
    fn addons_page_pressed(
        &mut self,
        ctx: &egui::Context,
        pressed: Option<super::addons_page::Press>,
        get_addons: bool,
    ) {
        use super::addons_page::Press;
        match pressed {
            Some(Press::Update(id)) => self.addons.update(ctx, &id),
            Some(Press::Page(key)) => self.options_editor.open_at(key),
            Some(Press::GetMore) => self.invoke(ctx, "addons"),
            None if get_addons => self.invoke(ctx, "addons"),
            None => {}
        }
    }

    /// `changed` with the module settings `modules`, when those were changed.
    fn with_modules(
        &self,
        changed: Option<crate::options::Options>,
        modules: Option<crate::options::ModuleSettings>,
    ) -> Option<crate::options::Options> {
        let Some(modules) = modules else {
            return changed;
        };
        let mut options = changed.unwrap_or_else(|| self.edited_options().clone());
        options.modules = modules;
        Some(options)
    }

    /// The Options window's categories, each with its settings: Advanced only once asked
    /// for, and its Wayland choice only on Wayland.
    fn options_categories(&self) -> Vec<crate::form::Field> {
        let schema = serde_json::to_value(schemars::schema_for!(crate::options::Options))
            .expect("a schema serialises");
        let mut fields = crate::form::fields(&schema);
        for f in &mut fields {
            if let crate::form::Kind::Group(inner) = &mut f.kind
                && f.key == "advanced"
                && !crate::options::Advanced::wayland()
            {
                inner.retain(|f| f.key != "wayland_native");
            }
        }
        if !self.options_editor.show_advanced {
            fields.retain(|f| f.key != "advanced");
        }
        fields
    }

    /// Options changed in the Options window: what they change, done, and kept.
    /// Save Toolpaths' question when the files would replace G-code from an earlier save:
    /// Replace, Archive (kept aside) or Cancel, with the answer kept as the default if asked.
    pub(super) fn earlier_question(&mut self, ctx: &egui::Context) {
        use crate::options::EarlierGcode;
        const SHOWN: usize = 8;
        let Some(ask) = self.earlier_ask.as_mut() else {
            return;
        };
        let mut answer: Option<Option<EarlierGcode>> = None;
        let modal = egui::Modal::new(egui::Id::unique("earlier_gcode")).show(ctx, |ui| {
            ui.set_width(ui.spacing().interact_size.x * 11.0);
            ui.heading(tr!("views-replace-the-earlier-g-code"));
            ui.label(if ask.sending {
                tr!("views-these-files-from-an-earlier-2")
            } else {
                tr!("views-these-files-from-an-earlier")
            });
            for file in ask.earlier.iter().take(SHOWN) {
                ui.label(format!("• {}", super::file_name(file)));
            }
            if ask.earlier.len() > SHOWN {
                ui.label(tr!("views-and-more", count = ask.earlier.len() - SHOWN));
            }
            ui.add_space(ui.spacing().item_spacing.y);
            ui.checkbox(&mut ask.remember, tr!("views-do-this-every-time"))
                .on_hover_hint(tr!("views-keep-this-answer-and-stop"));
            ui.separator();
            ui.horizontal(|ui| {
                if ui
                    .add(super::chrome::primary(ui, tr!("views-replace")))
                    .on_hover_hint(tr!("views-delete-the-earlier-files-older"))
                    .clicked()
                {
                    answer = Some(Some(EarlierGcode::Replace));
                }
                if ui
                    .button(tr!("views-archive"))
                    .on_hover_hint(tr!("views-move-the-earlier-files-into"))
                    .clicked()
                {
                    answer = Some(Some(EarlierGcode::Archive));
                }
                if ui
                    .button(tr!("views-cancel"))
                    .on_hover_hint(tr!("views-save-nothing-and-leave-the"))
                    .clicked()
                {
                    answer = Some(None);
                }
            });
        });
        // Esc or a click beside it is Cancel
        if answer.is_none() && modal.should_close() {
            answer = Some(None);
        }
        if let Some(choice) = answer {
            let remember = ask.remember;
            self.answer_earlier(choice, remember);
        }
    }

    pub(super) fn options_changed(
        &mut self,
        ctx: &egui::Context,
        mut options: crate::options::Options,
    ) {
        // the Preview tab's detail stays as it was moved, unless the default changed
        let now = self.display.detail;
        options.apply_to(&mut self.display);
        if options.performance.preview_detail == self.options.performance.preview_detail {
            self.display.detail = now;
        }
        ctx.set_theme(options.appearance.theme.preference());
        let frame = options.appearance.system_title_bar;
        if frame != self.options.appearance.system_title_bar {
            if super::mac::is_mac(ctx) {
                // a Mac's window can't change its title bar while open
                self.status
                    .set_message(&powerwhittle_i18n::tr!("status-title-bar-next-start"));
            } else {
                ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(frame));
            }
        }
        // the checks ran on the moves thinned as they were: checked again as now saved
        let (new, old) = (&options.toolpaths, &self.options.toolpaths);
        if (new.tolerance_2d, new.tolerance_3d, new.tolerance_vcarve)
            != (old.tolerance_2d, old.tolerance_3d, old.tolerance_vcarve)
        {
            self.forget_save_checks();
        }
        if options.toolpaths.preview_multiplier != self.options.toolpaths.preview_multiplier {
            self.player.speed = options.toolpaths.preview_speed();
        }
        let language =
            (options.language != self.options.language).then(|| options.language.pack.clone());
        let icons = (options.icons != self.options.icons).then(|| options.icons.set.clone());
        options.apply();
        // the window never changes the toolbars of your own or Favourites: changes made
        // while it was open (menus, Customize Toolbars) stay
        options.toolbars.clone_from(&self.options.toolbars);
        options.favourites.clone_from(&self.options.favourites);
        self.options = options;
        self.save_options();
        if let Some(pack) = language {
            self.use_language(&pack);
        }
        if let Some(set) = icons {
            self.use_icons(&set);
        }
        // clipping turned on or off: the toolpaths made again with or without it
        if self.sync_machine_keep_out() {
            self.keep_out_changed();
        }
    }
}

/// Options ▸ Confirmations: how much unsigned code the user said to run without asking,
/// and a button that forgets those answers (at once: not a setting Apply keeps). Whether it
/// was pressed.
fn unsigned_code_section(ui: &mut egui::Ui, remembered: usize) -> bool {
    ui.separator();
    ui.strong(tr!("options-unsigned-heading"));
    ui.label(tr!("options-unsigned-remembered", count = remembered));
    ui.add_enabled(
        remembered > 0,
        egui::Button::new(tr!("options-unsigned-forget")),
    )
    .on_hover_text(tr!("options-unsigned-forget.tooltip"))
    .clicked()
}

/// Options ▸ General, at its top: the button that opens Customize Toolbars (at once: not a
/// setting Apply keeps). Whether it was pressed.
fn customize_section(ui: &mut egui::Ui) -> bool {
    let pressed = ui
        .button(tr!("options-customize-toolbars"))
        .on_hover_text(tr!("options-customize-toolbars.tooltip"))
        .clicked();
    ui.separator();
    pressed
}
