//! The frame itself: drawing the window, its bars and drop-downs, dropped files, crash
//! reports and the view buttons' actions. The 2D view and the windows have their own files
//! beside this one: `canvas_2d`, `drawing_input`, `selection_2d`, `view_modes`,
//! `node_editing`, `snapping`, `gestures_2d`, `options_window` and `dialog_windows`.

use super::{
    APP_NAME, Align, Change, CutCraftApp, DESIGN_TABS, DROP_SHADE, EntityId, Layout, RESOLUTIONS,
    Screen, Split, UNITS, Value, View, ViewTransform, bordered, egui, file_name, files, page_width,
    paint_focus_ring, show_page,
};
use crate::options::WindowLayout;
use powerwhittle_bug_report::hint::HoverHint;
use powerwhittle_core::document::Units;
use powerwhittle_core::file::{JOB_EXTENSIONS, TEMPLATE_EXTENSIONS};
use powerwhittle_i18n::tr;

/// Where a crash log is kept when the person chose not to send crash logs.
const LAST_CRASH: &str = "last-crash.log";

/// Where a crash log is kept: beside the settings.
#[cfg(not(test))]
fn crash_log_dir() -> Option<std::path::PathBuf> {
    files::config_dir()
}

/// In tests, a scratch folder of this run's own, so a made-up crash never overwrites the
/// person's real `last-crash.log` (#1009).
#[cfg(test)]
fn crash_log_dir() -> Option<std::path::PathBuf> {
    let dir = std::env::temp_dir().join(format!("powerwhittle-tests-{}", std::process::id()));
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

/// The extensions of the files that, dropped or opened with PowerWhittle, open as a job.
const DROPPED_JOBS: [&str; 5] = [
    JOB_EXTENSIONS[0],
    JOB_EXTENSIONS[1],
    JOB_EXTENSIONS[2],
    TEMPLATE_EXTENSIONS[0],
    TEMPLATE_EXTENSIONS[1],
];

/// How far beyond the selection's corners its rotation handles sit, in pick reaches.
pub(super) const ROTATE_OUT: f64 = 2.5;

/// What the status bar says while stepped inside a group.
pub(super) const INSIDE_GROUP: &str = "Inside a group: click an item to move, size or change it on \
     its own, double-click a group in it to go further in or text to edit it; Esc or a \
     double-click on empty space steps out";

/// How big the selection's handles are, as a share of a row: bigger than a node's, as there
/// are only a few and they are what a drag takes hold of.
pub(super) const SELECTION_HANDLE_SHARE: f32 = 0.55;

/// What the 2D view's clicks go to besides selecting: the selection's handles (when nothing
/// else takes them), tracing a bitmap, filleting corners, placing tabs, joining open ends.
#[derive(Clone, Copy, Default)]
#[expect(clippy::struct_excessive_bools, reason = "the view's modes, one each")]
pub(super) struct Modes {
    pub(super) handled: bool,
    pub(super) tracing: bool,
    pub(super) filleting: bool,
    pub(super) placing_tabs: bool,
    pub(super) joining_ends: bool,
}

/// What an empty sheet says in its middle, and the status bar's step for it.
pub(super) const EMPTY_SHEET_TITLE: &str = "Nothing drawn yet";
/// The empty sheet's links, under its hint.
pub(super) const EMPTY_SHEET_RECENT: &str = "Open a recent file";
pub(super) const EMPTY_SHEET_SAMPLE: &str = "Try a sample project";
pub(super) const EMPTY_SHEET_HINT: &str =
    "Draw a shape with the tools on the Design page, or drop a picture, SVG or DXF here.";
pub(super) const EMPTY_SHEET_STEP: &str = "Nothing drawn yet: pick a drawing tool on the Design page, or drop a picture, SVG or DXF \
     on the sheet";

impl CutCraftApp {
    /// One pass of the whole window on the root `ui`; apart from the eframe entry so tests
    /// can drive it headlessly.
    pub(super) fn pass(&mut self, ui: &mut egui::Ui) {
        let ctx = &ui.ctx().clone();
        // an edit last frame left toolpaths out of date: the status bar says so
        self.note_stale();
        // a job opened or made, or another machine chosen: the machine's zones on it
        self.sync_machine_keep_out();
        // View ▸ Show Construction Lines, on whichever job is open
        self.doc.hide_construction = !self.display.construction;
        // nodes picked on a vector since unselected, undone or put away are let go
        self.prune_picked_nodes();
        // a reorder, or its undo, moved toolpaths between ids: what holds them follows
        self.follow_toolpaths();
        // Swap Sides undone or redone: the preview turns over with the job
        self.follow_side();
        // the Depth add-on's answer, when it has one
        self.take_depth();
        // Generate Border's border, started or made
        self.follow_border(ui.ctx());
        self.follow_google_ai();
        // the ADV-Lib and Tag add-on looking at the Library's pictures, its tab shown or not
        self.follow_library_tagging(ctx);
        self.draw_window(ui);
        // a form closed having left toolpaths out of date: recalculate them all?
        self.ask_to_recalculate(ctx);
        // a playing preview cut on a frame's worth
        self.advance_playback(ctx);
        // a slow job's progress, over everything else
        self.busy_window(ctx);
        // an import that doesn't say its units, waiting to be told
        self.units_question(ctx);
        // a save that would replace G-code from an earlier save: Replace or Archive?
        self.earlier_question(ctx);
        // a new toolpath order that left toolpaths cutting what is left out of date
        self.reorder_question(ctx);
        // what the checks before cutting found: save anyway?
        self.save_anyway_question(ctx);
        // Save or Send pressed in Save Toolpaths: once its window has closed
        self.save_when_form_closed(ctx);
        self.dropped_files(ctx);
        self.follow_form(ctx);
        if !self.tracing() {
            self.trace_view = None;
        }
        self.next_import();
        self.autosave(ctx);
        self.report_bugs(ctx);
        self.space_mouse_input(ctx);
        // calls from the Web API, run as clicks would be
        self.web_api_frame(ctx);
        if let Some(mut shots) = self.shots.take() {
            shots.step(self, ctx);
            self.shots = Some(shots);
        }
        if let Some(mut shots) = self.help_shots.take() {
            shots.step(self, ctx);
            self.help_shots = Some(shots);
        }
    }

    /// Whether Model ▸ Model Resolution's item `id` is the job's resolution; `None` for any
    /// other item.
    pub(super) fn resolution_checked(&self, id: &str) -> Option<bool> {
        RESOLUTIONS
            .iter()
            .find(|(item, ..)| *item == id)
            .map(|&(_, resolution, _)| self.doc.job.resolution == resolution)
    }

    /// Whether Edit ▸ Units' item `id` is the job's units; `None` for any other item.
    pub(super) fn units_checked(&self, id: &str) -> Option<bool> {
        UNITS
            .iter()
            .find(|(item, ..)| *item == id)
            .map(|&(_, units, _)| self.doc.job.units == units)
    }

    /// Edit ▸ Units: what every length reads in from now on. Lengths are kept in
    /// millimeters, so the part stays the same size; tools read in their own units.
    pub(super) fn set_units(&mut self, id: &str) {
        let Some(&(_, units, name)) = UNITS.iter().find(|(item, ..)| *item == id) else {
            return;
        };
        let mut c = Change::builder(&self.doc);
        c.set_job(powerwhittle_core::document::Job {
            units,
            ..self.doc.job
        });
        let cell = c.finish();
        let done = format!("Units: {name}; every length now reads in {name}, bits in their own");
        self.record(Ok(cell), &done);
    }

    /// The pointer's position over the 2D view in the job's units: the figures, and the
    /// unit they are in.
    pub(super) fn coordinates(&self) -> Option<(String, &'static str)> {
        let p = self.cursor?;
        Some(match self.doc.job.units {
            Units::Mm => (format!("X {:8.2}  Y {:8.2}", p.x, p.y), "mm"),
            Units::Inch => (format!("X {:8.3}  Y {:8.3}", p.x / 25.4, p.y / 25.4), "in"),
        })
    }

    /// Model ▸ Model Resolution: the job's level of detail for models made from now on, as
    /// Job Setup sets it.
    pub(super) fn set_resolution(&mut self, id: &str) {
        let Some(&(_, resolution, name)) = RESOLUTIONS.iter().find(|(item, ..)| *item == id) else {
            return;
        };
        let mut c = Change::builder(&self.doc);
        c.set_job(powerwhittle_core::document::Job {
            resolution,
            ..self.doc.job
        });
        let cell = c.finish();
        // models already made keep their cells; their detail came from what they were made from
        let done =
            format!("Model resolution: {name}; new models (and those imported again) use it");
        self.record(Ok(cell), &done);
    }

    /// Files dragged over the window are shown a drop will take them; dropped, each is opened,
    /// imported or installed as the menus would.
    pub(super) fn dropped_files(&mut self, ctx: &egui::Context) {
        let (hovering, dropped) = ctx.input(|i| {
            (
                !i.raw.hovered_files.is_empty(),
                i.raw
                    .dropped_files
                    .iter()
                    .map(|f| f.path().to_path_buf())
                    .collect::<Vec<_>>(),
            )
        });
        if hovering {
            let screen = ctx.content_rect();
            let painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::unique("file_drop"),
            ));
            let shade = ctx
                .global_style()
                .visuals
                .extreme_bg_color
                .gamma_multiply(DROP_SHADE);
            painter.rect_filled(screen, 0.0, shade);
            painter.text(
                screen.center(),
                egui::Align2::CENTER_CENTER,
                t!("Drop to open or import"),
                egui::TextStyle::Heading.resolve(&ctx.global_style()),
                ctx.global_style().visuals.strong_text_color(),
            );
        }
        for path in dropped {
            self.drop_file(&path);
        }
    }

    /// Whether dropping `path` imports it into the job (it is not a job, a post-processor or
    /// a bit library).
    pub(super) fn drop_imports(path: &std::path::Path) -> bool {
        let ext = path
            .extension()
            .map_or_default(|e| e.to_string_lossy().to_lowercase());
        !(DROPPED_JOBS.contains(&ext.as_str())
            || ext == "pp"
            || ext == "zip"
            || (files::TOOL_FILE_EXTENSIONS.contains(&ext.as_str()) && ext != "json"))
    }

    /// One dropped file: a job opens; a post-processor installs; a bit library's tools are
    /// added; anything else is imported into the open job.
    pub(super) fn drop_file(&mut self, path: &std::path::Path) {
        let ext = path
            .extension()
            .map_or_default(|e| e.to_string_lossy().to_lowercase());
        match ext.as_str() {
            e if DROPPED_JOBS.contains(&e) => {
                if self.confirm_discard() {
                    self.open_path(path);
                }
            }
            "pp" => self.install_post(path),
            // a zip of models is a model pack, for the Library
            "zip" => self.clipart.import_pack(path.to_path_buf(), None, None),
            e if files::TOOL_FILE_EXTENSIONS.contains(&e) && e != "json" => self.import_tools(path),
            _ if self.screen != Screen::Job => self.status.set_message(&powerwhittle_i18n::tr!(
                "status-open-a-job-to-import",
                file = file_name(path).clone()
            )),
            _ => self.import_file(path),
        }
    }

    /// A crash last time: sent to the crash-report service or offered as a report, as the
    /// person chose (first-time setup, or Edit ▸ Options ▸ Bug Reports), or, if they said no, kept as `last-crash.log` beside
    /// the settings with a word in the status bar.
    pub(super) fn offer_crash(&mut self, ctx: &egui::Context, crash: String) {
        use crate::options::CrashLogs;
        match self.options.bug_reports.crash_logs {
            CrashLogs::DontSend => {
                let kept = crash_log_dir()
                    .map(|d| d.join(LAST_CRASH))
                    .filter(|path| std::fs::write(path, &crash).is_ok());
                self.status.set_message(&kept.map_or_else(
                    || powerwhittle_i18n::tr!("status-closed-with-error"),
                    |p| {
                        powerwhittle_i18n::tr!(
                            "status-closed-with-error-log",
                            path = p.display().to_string()
                        )
                    },
                ));
            }
            CrashLogs::Send => {
                let install = self
                    .options
                    .bug_reports
                    .install_id
                    .get_or_insert_with(powerwhittle_bug_report::relay::new_install_id)
                    .clone();
                self.save_options();
                self.reporter.computer_details = self.options.bug_reports.computer_details;
                self.reporter.send_crash(ctx, crash, &install);
            }
            CrashLogs::Ask => self.reporter.report_crash(crash, false),
        }
    }

    /// Right-click ▸ Report a Bug Here…, over whatever was drawn.
    pub(super) fn report_bugs(&mut self, ctx: &egui::Context) {
        // the reporter is taken out while the app answers its questions
        // what the person said in Options, as it is now
        self.reporter.computer_details = self.options.bug_reports.computer_details;
        self.bug_route();
        let mut reporter = std::mem::replace(
            &mut self.reporter,
            powerwhittle_bug_report::Reporter::new("", None),
        );
        let state = || self.bug_state();
        let pick = || {
            super::filtered_dialog(super::Dialog::BugReportPictures, &self.registry)
                .pick_files()
                .unwrap_or_default()
        };
        // in a language pack, a wrong or missing word goes to its translators
        let translation = || {
            let dir = self.addons.dir()?;
            let chosen = &self.options.language.pack;
            let in_use =
                (crate::languages::installed(dir).into_iter()).find(|p| p.id == *chosen)?;
            let url = crate::languages::wording_issues(&in_use);
            Some((in_use.name, url))
        };
        let host = powerwhittle_bug_report::Host {
            state: &state,
            pick_pictures: &pick,
            translation: &translation,
        };
        let message = reporter.frame(ctx, &host);
        self.reporter = reporter;
        if let Some(message) = message {
            self.status.set_message(&message);
        }
    }

    /// Where Report a Bug sends to, as Options says now: the bug-report service (with this
    /// install's number, made the first time) unless the person chose their own GitHub CLI.
    fn bug_route(&mut self) {
        use powerwhittle_bug_report::send::Route;
        let service = if cfg!(test) {
            // tests never reach the live service
            None
        } else {
            Some(
                powerwhittle_env::var(super::BUG_SERVICE_VARIABLE)
                    .unwrap_or_else(|| super::BUG_SERVICE.to_owned()),
            )
        };
        let reports = &self.options.bug_reports;
        self.reporter.route = match (reports.send_with, service) {
            (crate::options::SendWith::Service, Some(url)) => Route::Service(url),
            _ => Route::Cli,
        };
        if matches!(self.reporter.route, Route::Service(_)) && self.reporter.install.is_empty() {
            let fresh = self.options.bug_reports.install_id.is_none();
            self.reporter.install = (self.options.bug_reports.install_id)
                .get_or_insert_with(powerwhittle_bug_report::relay::new_install_id)
                .clone();
            if fresh {
                self.save_options();
            }
        }
    }

    /// What a bug report says the app was doing.
    pub(super) fn bug_state(&self) -> String {
        let job = &self.doc.job;
        let form = self.form.as_ref().map_or("none", |f| f.id);
        [
            format!(
                "PowerWhittle {} ({}), {}",
                powerwhittle_build_name::this_name(),
                option_env!("POWERWHITTLE_COMMIT").unwrap_or("unknown commit"),
                std::env::consts::OS
            ),
            format!("Screen: {:?}; view: {:?}; split: {:?}", self.screen, self.view, self.split),
            format!(
                "Design tab: {}; form: {form}; view tool: {:?}",
                DESIGN_TABS.get(self.design_tab).copied().unwrap_or_default(),
                self.view_tool
            ),
            format!(
                "Job: {} x {} x {} mm ({:?}); {} vectors ({} selected), {} components, {} toolpaths",
                job.width,
                job.height,
                job.thickness,
                job.units,
                self.doc.vectors.len(),
                self.doc.selection.len(),
                self.doc.components.len(),
                self.doc.toolpaths.len()
            ),
            format!("Status: {}", self.status.message),
        ]
        .join("\n")
    }

    pub(super) fn draw_window(&mut self, ui: &mut egui::Ui) {
        let ctx = &ui.ctx().clone();
        self.icons.preload(ctx, self.options.general.preload_icons);
        // picks are view state: undo or another sheet can take what they name away
        let doc = &mut self.doc;
        doc.selected_components
            .retain(|id| doc.components.contains_key(id));
        doc.selected_bitmaps
            .retain(|id| doc.bitmaps.contains_key(id));
        if ctx.input(|i| i.viewport().close_requested()) && !self.close_requested() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
        paint_focus_ring(ctx);
        let title = match self.screen {
            Screen::Start => APP_NAME.to_owned(),
            _ => self.session.title(APP_NAME, &self.history),
        };
        if title != self.title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.title = title;
        }
        self.share_appearance(ctx);
        self.capture_shortcut(ctx);
        self.polyline_keys(ctx);
        self.click_keys(ctx);
        self.sculpt_keys(ctx);
        self.shaded_image_arrived();
        self.shortcuts(ctx);
        egui::Panel::top("menu_bar").show(ui, |ui| self.menu_bar(ui));
        egui::Panel::bottom("status_bar").show(ui, |ui| self.status_bar(ui));
        // a Mac's window always has its own edges to resize by
        if !self.options.appearance.system_title_bar && !super::mac::is_mac(ctx) {
            super::title_bar::resize_edges(ctx);
        }
        self.tool_database_window(ctx);
        self.machine_windows(ctx);
        self.info_window(ctx);
        self.save_toolpaths_window(ctx);
        self.gcode_window(ctx);
        self.machine_files_window(ctx);
        self.measure_window(ctx);
        self.snap_options_window(ctx);
        self.job_sheet_window(ctx);
        self.cut_list_window(ctx);
        self.final_rendering_window(ctx);
        self.part_labels_window(ctx);
        self.clearing_window(ctx);
        self.stl_window(ctx);
        self.options_window(ctx);
        self.customize_window(ctx);
        // on every screen: Customize Toolbars' Rename opens it from the Start page too
        self.toolbar_rename_window(ctx);
        self.settings_3d_window(ctx);
        self.tool_search(ctx);
        self.guide_window(ctx);
        self.tool_changer_window(ctx);
        self.follow_go_to(ctx);
        self.variables_window(ctx);
        self.fit_import_window(ctx);
        self.updates_window(ctx);
        self.backup_windows(ctx);
        self.clipart_window(ctx);
        self.addons_window(ctx);
        self.welcome_windows(ctx);
        self.fade_screen(ui);
        match self.screen {
            Screen::Start => {
                egui::Panel::left("start_page").show(ui, |ui| self.start_page(ui));
                egui::CentralPanel::default().show(ui, Self::splash);
                self.views_drawn.forget_2d();
                self.cursor = None;
                return;
            }
            Screen::NewJob => {
                // as wide as the Design page the job opens with
                let width = page_width(ui);
                let rect = show_page(egui::Panel::left("design_panel"), width, ui, |ui| {
                    self.form_panel(ui);
                });
                self.page_rects = [Some(rect), None];
            }
            Screen::Job => self.job_layout(ui),
        }
        let frame = super::settings::views_frame(ui.style());
        egui::CentralPanel::default().frame(frame).show(ui, |ui| {
            self.top_bar(ui);
            ui.add(egui::Separator::default().spacing(super::settings::VIEWS_LINE));
            // a preview playing: its controls over whichever view shows, Stop always to hand
            self.playback_bar(ui);
            // the 2D view, the 3D view or both, fading in as they change
            super::chrome::fade_in(
                ui,
                egui::Id::unique("views_fade"),
                (format!("{:?}", self.split), format!("{:?}", self.view)),
            );
            if let Some(split) = self.split {
                self.split_views(ui, split);
                return;
            }
            match self.view {
                View::TwoD => self.view_2d(ui),
                View::ThreeD => {
                    self.view_3d(ui);
                    self.cursor = None;
                }
            }
        });
    }

    /// Options ▸ Appearance's settings that windows and forms read as they draw.
    fn share_appearance(&self, ctx: &egui::Context) {
        crate::form::set_pictures(ctx, self.options.appearance.form_pictures);
        crate::form::row_split::set_rows(ctx, self.options.appearance.setting_rows);
        super::chrome::set_menu_groups(ctx, self.options.appearance.menu_groups);
        // pictures being taken show each screen as it settles, never half faded in
        let taking = self.shots.is_some() || self.help_shots.is_some();
        super::chrome::set_transitions(ctx, self.options.appearance.screen_transitions && !taking);
    }

    /// The Start page, a new job and a job, in each layout, fade in as they change.
    fn fade_screen(&self, ui: &mut egui::Ui) {
        super::chrome::fade_in(
            ui,
            egui::Id::unique("screen_fade"),
            (
                std::mem::discriminant(&self.screen),
                format!("{:?}", self.options.general.layout),
            ),
        );
    }

    /// A job's panels around the views, as its window layout arranges them.
    fn job_layout(&mut self, ui: &mut egui::Ui) {
        self.canvas_bar_rects = [None, None];
        match self.options.general.layout {
            WindowLayout::Classic => self.job_pages(ui),
            WindowLayout::Rail => self.rail_layout(ui),
            WindowLayout::Ribbon => self.ribbon_layout(ui),
            WindowLayout::Canvas => self.canvas_layout(ui),
        }
        // in every layout, beside or over the drawing (Canvas places its own, round its
        // palette)
        if self.options.general.layout != WindowLayout::Canvas {
            let mut room = super::bars::Room::new(ui.available_rect_before_wrap());
            self.placed_bars(ui, &mut room, 0.0);
        }
        self.toolbar_changes(ui.ctx());
    }

    /// The top bar's sheet, layer and level drop-downs, in `room` at most: a command to apply,
    /// if one was picked (actions to invoke go in `clicked`), and how much wider they would be
    /// drawn in full.
    /// `icons`: each drop-down's icon before it (left out on a bar too narrow for them). A
    /// name too long for its share of the room is cut short in its drop-down.
    pub(super) fn drop_downs(
        &self,
        ui: &mut egui::Ui,
        clicked: &mut Option<&'static str>,
        icons: bool,
        room: f32,
    ) -> DropDowns {
        let doc = &self.doc;
        let mut apply = None;
        let edge = ui.spacing().interact_size.y;
        let DropDownPlan {
            names,
            wants,
            found,
            widths,
            icon_room,
        } = self.drop_down_plan(ui, icons, room);
        let mut short = if icons { 0.0 } else { icon_room };
        let mut n = 0;
        let mut drop_down = |ui: &mut egui::Ui, contents: &mut dyn FnMut(&mut egui::Ui)| {
            let ((icon, name), width) = (names[n], widths[n]);
            if icons && let Some(path) = found[n] {
                ui.add(
                    self.icons
                        .image(path)
                        .fit_to_exact_size(egui::vec2(edge, edge)),
                );
            }
            // a name with all it wants is never cut short by a rounding of what it wants
            let cut = width < wants[n] - 0.01;
            let most = if cut {
                width
            } else {
                ui.available_width().max(width)
            };
            let drawn = ui
                .allocate_ui_with_layout(
                    egui::vec2(most, edge),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        egui::ComboBox::from_id_salt(icon)
                            .selected_text(name)
                            .width(width)
                            .truncate()
                            .show_ui(ui, |ui| contents(ui));
                    },
                )
                .response
                .rect
                .width();
            short += (wants[n] - drawn).max(0.0);
            n += 1;
        };
        drop_down(ui, &mut |ui| {
            bordered(ui, 0, |ui| {
                for (i, s) in doc.sheets.iter().enumerate() {
                    if ui.radio(i == doc.active_sheet, &s.name).clicked() {
                        apply = Some(("activate_sheet", serde_json::json!({ "sheet": i })));
                        ui.close();
                    }
                }
            });
            bordered(ui, 1, |ui| {
                if ui.button(tr!("views-add-new-sheet")).clicked() {
                    *clicked = Some("add_sheet");
                    ui.close();
                }
            });
        });
        drop_down(ui, &mut |ui| {
            bordered(ui, 0, |ui| {
                for l in doc.layers.iter().rev() {
                    if ui.radio(l.id == doc.current_layer, &l.name).clicked() {
                        let params = serde_json::json!({ "layer": l.id });
                        apply = Some(("set_current_layer", params));
                        ui.close();
                    }
                }
            });
            bordered(ui, 1, |ui| {
                if ui.button(tr!("views-add-new-layer")).clicked() {
                    *clicked = Some("add_layer");
                    ui.close();
                }
            });
        });
        drop_down(ui, &mut |ui| {
            bordered(ui, 0, |ui| {
                for (&id, l) in doc.levels.iter().rev() {
                    let mut shown = l.visible;
                    if ui.checkbox(&mut shown, &l.name).changed() {
                        let params = cmd_level_properties::Params {
                            visible: shown,
                            ..cmd_level_properties::Params::of(id, l)
                        };
                        let params = serde_json::to_value(params).expect("params serialize");
                        apply = Some(("level_properties", params));
                    }
                }
            });
        });
        DropDowns { apply, short }
    }

    /// What the top bar's drop-downs show and how wide each is, in `room` (with their icons
    /// while `icons`).
    fn drop_down_plan(&self, ui: &egui::Ui, icons: bool, room: f32) -> DropDownPlan<'_> {
        let doc = &self.doc;
        let edge = ui.spacing().interact_size.y;
        let gap = ui.spacing().item_spacing.x;
        let sheet = doc
            .sheets
            .get(doc.active_sheet)
            .map_or("", |s| s.name.as_str());
        let layer = doc.layer(doc.current_layer).map_or("", |l| l.name.as_str());
        // the level new components go on: the picked component's, else the top shown one
        let level = doc
            .levels
            .get(&doc.new_component_level())
            .map_or("", |l| l.name.as_str());
        let names = [
            ("view/interface_layout.png", sheet),
            ("view/layers.png", layer),
            ("view/component_levels.png", level),
        ];
        // each drop-down as wide as its name needs, its icon before it
        let font = egui::TextStyle::Button.resolve(ui.style());
        let s = ui.spacing();
        let wants = names.map(|(_, name)| {
            let text = ui
                .painter()
                .layout_no_wrap(name.to_owned(), font.clone(), egui::Color32::PLACEHOLDER)
                .size()
                .x;
            text + s.icon_width + s.icon_spacing + 2.0 * s.button_padding.x
        });
        let found = names.map(|(icon, _)| self.icons.find(icon, ""));
        let icon_room: f32 = found.iter().flatten().map(|_| edge + gap).sum();
        // what is left once the icons and the room between the drop-downs are taken
        let shared = room - if icons { icon_room } else { 0.0 } - 2.0 * gap;
        DropDownPlan {
            names,
            wants,
            found,
            widths: fair_widths(&wants, shared),
            icon_room,
        }
    }

    /// The top bar's geometry, smart and grid snapping toggles, right to left.
    pub(super) fn snap_toggles(
        &self,
        ui: &mut egui::Ui,
        edge: f32,
        clicked: &mut Option<&'static str>,
    ) {
        let s = &self.options.snapping;
        for (id, on, icon) in [
            ("toggle_grid_snapping", s.snap_to_grid, "grid"),
            ("toggle_smart_snapping", s.smart_snapping, "smart"),
            ("toggle_geometry_snapping", s.geometry_snapping, "geometry"),
        ] {
            let tip = &self.tool_label(id);
            let state = if on { "on" } else { "off" };
            let path = format!("snapping/{icon}_snapping_{state}.png");
            let button = self.icon_button(&path, "", tip, edge).selected(on);
            if ui.add(button).on_hover_hint(tip).clicked() {
                *clicked = Some(id);
            }
        }
    }

    /// A split of the views, or back to one view when it is the split showing.
    pub(super) fn split_toggle(&mut self, split: Split) {
        self.split = (self.split != Some(split)).then_some(split);
    }

    /// One of the top bar's snapping switches, the other way, kept with the options.
    pub(super) fn toggle_snapping(
        &mut self,
        which: fn(&mut powerwhittle_core::snap::SnapOptions) -> &mut bool,
    ) {
        *which(&mut self.options.snapping) ^= true;
        self.save_options();
    }

    /// The top bar over the views: 2D / 3D and the split, the sheet, layer and level
    /// drop-downs, the snap bar and the geometry, smart and grid snapping toggles. The middle is centered
    /// on the bar but never runs over either end: on a narrow bar it sits just after the
    /// left end, and while the bar is too narrow for all of it drawn in full, the 2D and 3D
    /// names are short and the drop-downs have no icons; narrower still, long names are cut
    /// short in their drop-downs, and the middle is clipped to the room between the ends.
    pub(super) fn top_bar(&mut self, ui: &mut egui::Ui) {
        powerwhittle_bug_report::mark(ui, "Top bar");
        let edge = ui.spacing().interact_size.y;
        let gap = ui.spacing().item_spacing.x;
        let (mut clicked, mut apply) = (None::<&str>, None::<(&str, Value)>);
        let height = edge + 2.0 * ui.spacing().button_padding.y;
        let (bar, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), height),
            egui::Sense::hover(),
        );
        // how wide each part is drawn in full (long names, icons), as last measured so
        let ids = TopBarWidths::ids(ui);
        let full = TopBarWidths::read(ui, &ids);
        // drawn short last frame, it takes a little more room to go back to full, so it
        // never flips between the two from one frame to the next
        let was_roomy = ui.data(|d| d.get_temp::<bool>(ids[3])).unwrap_or(true);
        let slack = if was_roomy { 0.0 } else { TOP_BAR_SLACK };
        let roomy = full.left + full.middle + full.right + 4.0 * gap + slack <= bar.width();
        if roomy != was_roomy {
            ui.data_mut(|d| d.insert_temp(ids[3], roomy));
        }
        let (left, left_short) = ui
            .scope_builder(egui::UiBuilder::new().max_rect(bar), |ui| {
                self.top_bar_views(ui, roomy, edge, &mut clicked)
            })
            .inner;
        let right = ui
            .scope_builder(egui::UiBuilder::new().max_rect(bar), |ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    self.snap_toggles(ui, edge, &mut clicked);
                    // left of the toggles, so they stay where they were
                    self.snap_bar(ui);
                    // and the Constraints drop-down left of Snaps, so it too moves nothing
                    self.rule_bar(ui);
                })
                .response
                .rect
                .left()
            })
            .inner;
        // the middle by last frame's width, in the room between the ends: never over them,
        // for the eye or the pointer
        let width_id = ui.scope_id().with("top_bar_middle_width");
        let width: f32 = ui.data(|d| d.get_temp(width_id)).unwrap_or_default();
        let (from, to) = (left + gap, right - gap);
        let room = (to - from).max(0.0);
        let x = middle_left(bar.center().x, width.min(room), (from, to));
        let middle = egui::Rect::from_min_size(egui::pos2(x, bar.top()), egui::vec2(width, height));
        let between = egui::Rect::from_x_y_ranges(from..=from.max(to), bar.y_range());
        let (drawn, short) = ui
            .scope_builder(egui::UiBuilder::new().max_rect(middle), |ui| {
                ui.shrink_clip_rect(between);
                let row = ui.horizontal_centered(|ui| {
                    let start = ui.cursor().min.x;
                    self.side_button(ui, &mut clicked);
                    let used = ui.cursor().min.x - start;
                    let made = self.drop_downs(ui, &mut clicked, roomy, room - used);
                    apply = made.apply;
                    made.short
                });
                (row.response.rect.width(), row.inner)
            })
            .inner;
        if (drawn - width).abs() > 0.5 {
            ui.data_mut(|d| d.insert_temp(width_id, drawn));
            ui.ctx().request_repaint();
        }
        // what each part would take drawn in full, measured short or in full alike
        let now = TopBarWidths {
            left: left - bar.left() + left_short,
            middle: drawn + short,
            right: bar.right() - right,
        };
        now.keep(ui, &ids, &full);
        if let Some((id, params)) = apply
            && let Err(e) = self.apply(id, &params)
        {
            self.status.set_message(&e);
        }
        if let Some(id) = clicked {
            self.invoke(ui.ctx(), id);
        }
    }

    /// The top bar's left end: 2D and 3D (short names unless `roomy`) and the three splits;
    /// where it ends, and how much wider it would be with the long names.
    fn top_bar_views(
        &mut self,
        ui: &mut egui::Ui,
        roomy: bool,
        edge: f32,
        clicked: &mut Option<&'static str>,
    ) -> (f32, f32) {
        let mut longer = 0.0;
        let row = ui.horizontal_centered(|ui| {
            let font = egui::TextStyle::Button.resolve(ui.style());
            let text = |ui: &egui::Ui, words: String| {
                ui.painter()
                    .layout_no_wrap(words, font.clone(), egui::Color32::PLACEHOLDER)
                    .size()
                    .x
            };
            for (view, id, long, short) in [
                (View::TwoD, "view_2d", "views-2d-view", "views-2d"),
                (View::ThreeD, "view_3d", "views-3d-view", "views-3d"),
            ] {
                let tip = self.with_keys(ui.ctx(), id);
                if !roomy {
                    longer += (text(ui, tr!(long)) - text(ui, tr!(short))).max(0.0);
                }
                ui.selectable_value(&mut self.view, view, tr!(if roomy { long } else { short }))
                    .on_hover_hint(tip);
            }
            for (id, icon, split) in [
                (
                    "split_stacked",
                    "view/split_over_and_under.png",
                    Split::Stacked,
                ),
                (
                    "split_side_by_side",
                    "view/split_side_by_side.png",
                    Split::SideBySide,
                ),
                (
                    "split_picture",
                    "view/split_picture_in_picture.png",
                    Split::Picture,
                ),
            ] {
                let tip = self.tool_label(id);
                let button = self
                    .icon_button(icon, "", &tip, edge)
                    .selected(self.split == Some(split));
                if ui.add(button).on_hover_hint(tip).clicked() {
                    *clicked = Some(id);
                }
            }
        });
        (row.response.rect.right(), longer)
    }

    /// A double-sided job's Top Side / Bottom Side button, which swaps them.
    fn side_button(&self, ui: &mut egui::Ui, clicked: &mut Option<&'static str>) {
        if self.doc.job.double_sided.is_none() {
            return;
        }
        let side = if self.doc.bottom_side {
            t!("Bottom Side")
        } else {
            t!("Top Side")
        };
        if ui
            .button(side)
            .on_hover_hint(tr!("views-swap-sides"))
            .clicked()
        {
            *clicked = Some("swap_sides");
        }
    }

    /// A tool's name with its shortcut, as its hover hint shows it: `3D View (F3)`, or the
    /// name alone while it has none; the shortcut as set in Options, as menus show it.
    pub(super) fn with_keys(&self, ctx: &egui::Context, id: &str) -> String {
        self.named_with_keys(ctx, self.tool_label(id), id)
    }

    /// `name` with the shortcut of action `id` beside it, as [`Self::with_keys`]: `Help (F1)`
    /// for the page's own help button, which F1 also opens.
    pub(super) fn named_with_keys(&self, ctx: &egui::Context, name: String, id: &str) -> String {
        match self.keys_of(ctx, id) {
            Some(keys) => format!("{name} ({keys})"),
            None => name,
        }
    }

    /// The shortcut of action `id` as menus show it (`F3`, `⌘K` on a Mac), while it has one.
    pub(super) fn keys_of(&self, ctx: &egui::Context, id: &str) -> Option<String> {
        let keys = self.shortcut_text(id).filter(|k| !k.is_empty())?;
        Some(super::shortcut_label(ctx, &keys).into_owned())
    }

    /// The job the views show: while Job Setup is open, the one being set up.
    pub(super) fn shown_job(&self) -> powerwhittle_core::document::Job {
        self.form
            .as_ref()
            .filter(|f| f.id == "job_setup")
            .and_then(|f| self.registry.get(f.id)?.run_json(&self.doc, &f.params).ok())
            .and_then(|change| change.job().copied())
            .unwrap_or(self.doc.job)
    }

    /// Zoom to Selection: the picked shapes fill the 2D view.
    pub(super) fn zoom_selected(&mut self, ctx: &egui::Context) {
        let margin = ctx.global_style().spacing.interact_size.y;
        match (self.doc.selection_bounds(), self.views_drawn.area_2d()) {
            (Some(bounds), Some(area)) if bounds.size().max_element() > 0.0 => {
                self.camera = Some(ViewTransform::fit(area, margin, bounds));
            }
            _ => self
                .status
                .set_message(&powerwhittle_i18n::tr!("status-select-to-zoom")),
        }
    }
}

/// The post-processor to save through: the machine's default (`default`, or why there is
/// none), or one of `choices`.
pub(super) fn post_combo(
    ui: &mut egui::Ui,
    salt: &str,
    post: &mut Option<String>,
    default: &Result<String, String>,
    choices: &[String],
) {
    let shown = post
        .clone()
        .unwrap_or_else(|| default.clone().unwrap_or_else(|e| e));
    ui.horizontal(|ui| {
        egui::ComboBox::from_id_salt(salt)
            .selected_text(shown)
            .show_ui(ui, |ui| {
                if let Ok(name) = default
                    && ui
                        .selectable_label(
                            post.is_none(),
                            tr!("views-post-default", name = name.as_str()),
                        )
                        .clicked()
                {
                    *post = None;
                }
                for name in choices {
                    let picked = post.as_deref() == Some(name.as_str());
                    if ui.selectable_label(picked, name).clicked() {
                        *post = Some(name.clone());
                    }
                }
            });
        ui.label(tr!("views-post-processor"));
    });
}

/// Quick Engrave's Immediate Output: the toolpath calculated last saved through a post from
/// the form, without closing it. Whether Save Toolpath Now was clicked.
pub(super) fn immediate_output(
    ui: &mut egui::Ui,
    output: &mut super::SaveForm,
    default: &Result<String, String>,
    choices: &[String],
    double_sided: bool,
    ready: bool,
) -> bool {
    let mut save = false;
    ui.group(|ui| {
        ui.set_width(ui.available_width());
        ui.strong(tr!("views-immediate-output"));
        post_combo(ui, "immediate_post", &mut output.post, default, choices);
        if double_sided {
            ui.checkbox(&mut output.add_side, tr!("views-add-side-to-toolpath-name"));
        }
        // ponytail: the Output Direct to Machine needs a transfer driver; none here
        save = ui
            .add_enabled(ready, egui::Button::new(tr!("views-save-toolpath-now")))
            .on_hover_hint(tr!("views-save-the-toolpath-calculated-last"))
            .on_disabled_hover_text(tr!("views-calculate-first-there-is-no"))
            .clicked();
    });
    save
}

/// Why Save Toolpaths and Send to Machine are grayed while a warning is not ticked.
pub(super) const TICK_TO_SAVE: &str =
    "Tick each ✖ and ⚠ under Checks before cutting to say you have read it, then save";

/// Save Toolpaths' bit changes: a file for each tool, the tool changer (when the machine
/// has one), or one file whose bit changes (the post's M6) the sender carries out.
pub(super) fn tool_changes_section(
    ui: &mut egui::Ui,
    changes: &mut files::ToolChanges,
    has_changer: bool,
) {
    use files::ToolChanges;
    ui.strong(tr!("views-tool-changes"));
    ui.radio_value(
        changes,
        ToolChanges::SeparateFiles,
        tr!("views-separate-file-for-each-tool"),
    )
    .on_hover_hint(tr!("views-the-safest-without-a-tool"));
    ui.add_enabled_ui(has_changer, |ui| {
        ui.radio_value(
            changes,
            ToolChanges::ToolChanger,
            tr!("views-tool-changer-atc"),
        )
        .on_hover_hint(tr!("views-one-file-the-machine-s"))
        .on_disabled_hover_text(tr!("views-no-tool-changer-is-set"));
    });
    ui.radio_value(
        changes,
        ToolChanges::BySender,
        tr!("views-one-file-the-sender-changes"),
    )
    .on_hover_hint(tr!("views-each-bit-change-is-m6"));
}

/// What Save Toolpaths says while tiling is on, with `tiles` tiles.
pub(super) fn tiling_on(tiles: usize) -> String {
    tr!("views-tiling-on", tiles = tiles)
}

/// Save Toolpaths' files: what goes in each, why there is a file for each bit, and that
/// each is saved once per tile while tiling is on.
pub(super) fn files_section(
    ui: &mut egui::Ui,
    doc: &powerwhittle_core::document::Document,
    plan: &Result<Vec<Vec<EntityId>>, String>,
    split: Option<&str>,
) {
    let warn = ui.visuals().warn_fg_color;
    // tiling on: each file is saved per tile, never under the name typed alone
    if let Some(tiling) = doc.tiling {
        ui.colored_label(warn, tiling_on(tiling.tiles(doc.job.area()).len()));
    }
    if let Some(why) = split
        && plan.as_ref().is_ok_and(|p| p.len() > 1)
    {
        ui.colored_label(warn, why);
    }
    match plan {
        Ok(plan) => {
            for (n, ids) in plan.iter().enumerate() {
                let names: Vec<String> = ids
                    .iter()
                    .filter_map(|id| doc.toolpaths.get(id))
                    .map(|t| format!("{} ({})", t.name, t.tool.name))
                    .collect();
                ui.label(tr!(
                    "views-file-toolpaths",
                    number = n + 1,
                    toolpaths = names.join(", ")
                ));
            }
        }
        Err(e) => {
            ui.colored_label(warn, e);
        }
    }
}

/// The move handle: a cross of arrows pointing both ways along the job's X (red) and Y
/// (green) through `at`, `along` being which way + X and + Y run on screen, each arm
/// `half` long past the middle and a bit (the 2D and the 3D view alike).
pub(super) fn move_cross(
    painter: &egui::Painter,
    at: egui::Pos2,
    along: [egui::Vec2; 2],
    half: f32,
    width: f32,
) {
    use crate::axes::Axis;
    let reach = half * MOVE_ARM_SHARE;
    for (axis, way) in [Axis::X, Axis::Y].into_iter().zip(along) {
        let way = way.normalized();
        if !way.is_finite() || way == egui::Vec2::ZERO {
            continue;
        }
        let stroke = egui::Stroke::new(width * 1.5, axis.colour());
        crate::axes::both_ways(
            painter,
            at - way * reach,
            at + way * reach,
            stroke,
            reach * 0.45,
        );
    }
}

/// How far the move handle's arrows reach past its middle, in the handle's half size.
const MOVE_ARM_SHARE: f32 = 1.6;

/// The top bar's sheet, layer and level drop-downs, before they are drawn.
struct DropDownPlan<'a> {
    /// Each one's icon (which names its drop-down too) and the name it shows.
    names: [(&'static str, &'a str); 3],
    /// How wide each would be with its whole name.
    wants: [f32; 3],
    /// Each one's icon, where it has one.
    found: [Option<&'a str>; 3],
    /// How wide each is drawn: what it wants, or its share of the room.
    widths: [f32; 3],
    /// How wide their icons are, with the room after each.
    icon_room: f32,
}

/// The top bar's sheet, layer and level drop-downs, as drawn.
pub(super) struct DropDowns {
    /// The command picked in one of them, to apply.
    pub(super) apply: Option<(&'static str, Value)>,
    /// How much wider they would be drawn in full: their icons, and their names whole.
    pub(super) short: f32,
}

/// How much more room, in points, the top bar needs to go back to its full names and icons
/// than it needs to keep them, so it never flips between the two.
const TOP_BAR_SLACK: f32 = 2.0;

/// Shares `room` out among items that each want `wants`: one that wants less than an even
/// share has what it wants, and the rest share what it leaves.
pub(super) fn fair_widths<const N: usize>(wants: &[f32; N], room: f32) -> [f32; N] {
    let mut order: Vec<usize> = (0..N).collect();
    order.sort_by(|&a, &b| wants[a].total_cmp(&wants[b]));
    let mut widths = *wants;
    let mut left = room.max(0.0);
    for (done, &i) in order.iter().enumerate() {
        #[expect(clippy::cast_precision_loss, reason = "a few drop-downs")]
        let share = left / (N - done) as f32;
        widths[i] = wants[i].min(share);
        left -= widths[i];
    }
    widths
}

/// How wide the top bar's three parts are drawn in full (the left end's long names, the
/// middle's icons and whole names), measured whichever way they are drawn: kept between
/// frames, so whether the bar has room for them in full follows what they hold.
#[derive(Clone, Copy, Default)]
struct TopBarWidths {
    left: f32,
    middle: f32,
    right: f32,
}

impl TopBarWidths {
    /// Where the three widths are kept, and whether the bar was drawn in full.
    fn ids(ui: &egui::Ui) -> [egui::Id; 4] {
        let id = ui.scope_id();
        [
            id.with("top_bar_left_full"),
            id.with("top_bar_middle_full"),
            id.with("top_bar_right_full"),
            id.with("top_bar_roomy"),
        ]
    }

    fn read(ui: &egui::Ui, ids: &[egui::Id; 4]) -> Self {
        let get = |id: egui::Id| ui.data(|d| d.get_temp::<f32>(id)).unwrap_or_default();
        Self {
            left: get(ids[0]),
            middle: get(ids[1]),
            right: get(ids[2]),
        }
    }

    /// Keeps these widths, measured this frame, where they changed.
    fn keep(self, ui: &egui::Ui, ids: &[egui::Id; 4], before: &Self) {
        let put = |id: egui::Id, now: f32, was: f32| {
            if (now - was).abs() > 0.5 {
                ui.data_mut(|d| d.insert_temp(id, now));
                ui.ctx().request_repaint();
            }
        };
        put(ids[0], self.left, before.left);
        put(ids[1], self.middle, before.middle);
        put(ids[2], self.right, before.right);
    }
}

/// Where the top bar's middle starts: centered on `centre`, `width` wide, but kept between
/// `room`'s ends; when it is wider than the room it starts at the room's left end.
pub(super) fn middle_left(centre: f32, width: f32, room: (f32, f32)) -> f32 {
    let (from, to) = room;
    (centre - width / 2.0).min(to - width).max(from)
}

#[cfg(test)]
mod middle_tests {
    use super::{fair_widths, middle_left};

    #[test]
    fn drop_downs_that_fit_keep_their_widths() {
        assert_eq!(fair_widths(&[50.0, 80.0, 60.0], 300.0), [50.0, 80.0, 60.0]);
    }

    #[test]
    fn a_long_name_gives_way_before_the_short_ones() {
        // 150 between three: the short one keeps its 30, the others share the 120
        assert_eq!(fair_widths(&[30.0, 200.0, 90.0], 150.0), [30.0, 60.0, 60.0]);
        assert_eq!(fair_widths(&[30.0, 200.0, 90.0], -5.0), [0.0, 0.0, 0.0]);
    }

    #[test]
    fn the_middle_is_centred_while_it_fits() {
        assert!((middle_left(500.0, 200.0, (100.0, 900.0)) - 400.0).abs() < 1e-3);
    }

    #[test]
    fn the_middle_never_runs_over_the_left_end() {
        // centered it would start at 150, inside the left end's 300
        assert!((middle_left(400.0, 500.0, (300.0, 1000.0)) - 300.0).abs() < 1e-3);
    }

    #[test]
    fn the_middle_never_runs_over_the_right_end() {
        assert!((middle_left(500.0, 200.0, (100.0, 560.0)) - 360.0).abs() < 1e-3);
    }

    #[test]
    fn a_middle_too_wide_for_the_room_starts_at_its_left_end() {
        assert!((middle_left(500.0, 600.0, (300.0, 700.0)) - 300.0).abs() < 1e-3);
    }
}
