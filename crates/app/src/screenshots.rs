//! `cut-craft --screenshots DIR`: the README's pictures, taken by the app of its own window.
//! Each scene is set up as a person would leave it, given a moment to settle (the 3D view
//! draws finely once still), captured, and saved as `DIR/NN-name.png`; then the app quits.
//! The pictures show the app's own icons (`assets/icons`); nothing of the user's is read or
//! saved. Every scene is taken in the light theme, except a scene named `…-dark`, which is the
//! scene before it again in the dark theme; it is also saved beside that one as
//! `NN-…-light-and-dark.png`, the two side by side.

use super::{CutCraftApp, Split, View};
use crate::options::WindowLayout;
use eframe::egui;
use powerwhittle_core::component::{Combine, Component};
use powerwhittle_core::document::{Datum, GapFrom, ModelPosition, ZZero};
use powerwhittle_core::geometry::Point;
use std::path::PathBuf;

#[path = "screenshots_knife.rs"]
mod knife;
use knife::{knife_blade_marks, knife_blade_preview};

/// How far the 3D scenes are zoomed in from fitting the whole job.
const ZOOM_3D: f32 = 1.4;
/// How long a scene is left before it is captured, seconds: past the 3D view's settling.
const HOLD_SECONDS: f64 = 1.0;
/// How long a scene in the 3D view is left: its material and previews made, on a slow
/// graphics card too.
const HOLD_3D_SECONDS: f64 = 4.0;
/// The window's size for the pictures, points.
pub const WINDOW: [f32; 2] = [1600.0, 1000.0];
/// Each half's width in a light-and-dark picture, pixels.
const HALF_WIDTH: u32 = 1200;
/// The clear gap between the halves of a light-and-dark picture, pixels.
const HALF_GAP: u32 = 24;
/// The end of a scene's name that takes it again in the dark theme.
const DARK: &str = "-dark";

/// A scene: its file name and how it is set up (each builds on the one before).
type Scene = (&'static str, fn(&mut CutCraftApp, &egui::Context));

const SCENES: &[Scene] = &[
    ("start-page", |_, _| {}),
    ("design-2d", design),
    ("design-2d-dark", |_, _| {}),
    ("model-3d", model),
    ("split-view", |app, _| app.split = Some(Split::SideBySide)),
    ("toolpath-preview", toolpaths),
    ("tool-database", tool_database),
    ("machine-configuration", machine),
    ("import-3d-model", import),
    ("rail-layout", rail),
    ("rail-layout-dark", |_, _| {}),
    ("ribbon-layout", ribbon),
    ("ribbon-layout-dark", |_, _| {}),
    ("canvas-layout", canvas),
    ("canvas-layout-dark", |_, _| {}),
    ("rotary-import", rotary_import),
    // Help: Orientate 3D Model ▸ Changing the model's size
    ("rotary-import-scale-to-fit", |_, _| {}),
    // Help: Orientate 3D Model ▸ On a rotary job (after Import, as it really is)
    ("rotary-imported-as-it-is", |app, _| app.form = None),
    // Help: Toolpaths ▸ Previewing a rotary job
    ("rotary-turning-preview", rotary_turning),
    // Help: Drag Knife ▸ With a knife axis (C): the blade turning in the preview
    ("knife-blade-preview", knife_blade_preview),
    ("knife-blade-marks", knife_blade_marks),
    // Help: Moving around the 2D view ▸ Rotary jobs (the seams and the wrap bands)
    ("rotary-wrap-bands", rotary_wrap_bands),
    ("rotary-wrap-bands-dark", |_, _| {}),
    // Help: Toolpaths ▸ Looking at the G-code
    ("view-gcode", view_gcode),
    // Help: Document Variables, as a spreadsheet
    ("document-variables", document_variables),
    ("number-box-sum", number_box_sum),
    // Help: Updates (one-click install and relaunch)
    ("update-offer", |app, _| {
        update_window(app, update_offer(Ok(())));
    }),
    ("update-downloading", |app, _| {
        update_window(
            app,
            crate::update::Phase::Working(powerwhittle_updater::Step::Downloading {
                done: 9_200_000,
                total: 21_400_000,
            }),
        );
    }),
    ("update-checking", |app, _| {
        update_window(
            app,
            crate::update::Phase::Working(powerwhittle_updater::Step::Checking),
        );
    }),
    ("update-installing", |app, _| {
        update_window(
            app,
            crate::update::Phase::Working(powerwhittle_updater::Step::Installing),
        );
    }),
    ("update-by-hand", |app, _| {
        let bundle = format!(
            "powerwhittle-release-{}-x86_64.flatpak",
            next_version().major
        );
        let steps = powerwhittle_updater::Install::flatpak_steps(&bundle);
        update_window(app, update_offer(Err(steps)));
    }),
    // Help: 3D View ▸ Changing a model's height (each builds on the one before)
    ("height-start", height_start),
    ("height-buttons", |app, _| {
        // one click on the medallion: picked, outlined, its height buttons shown
        let medallion = app
            .doc
            .components
            .iter()
            .find(|(_, k)| k.name == "Medallion")
            .map(|(&id, _)| id);
        app.doc.selected_components = medallion.into_iter().collect();
        app.toggle_transform();
    }),
    ("height-taller", height_taller),
    // Help: Material Setup ▸ Model Position in Material
    ("model-top-at-top", |app, ctx| {
        model_position(app, ctx, GapFrom::Above, 0.0, true);
    }),
    ("model-bottom-on-bottom", |app, ctx| {
        model_position(app, ctx, GapFrom::Below, 0.0, true);
    }),
    ("model-sticks-out", |app, ctx| {
        model_position(app, ctx, GapFrom::Below, 15.0, false);
    }),
    // Help: 3D View ▸ Where zero is
    ("z-zero-top", |app, ctx| {
        z_zero(app, ctx, ZZero::MaterialSurface, Datum::BottomLeft);
    }),
    ("z-zero-bed", |app, ctx| {
        z_zero(app, ctx, ZZero::MachineBed, Datum::BottomLeft);
    }),
    ("z-zero-bed-centre", |app, ctx| {
        z_zero(app, ctx, ZZero::MachineBed, Datum::Centre);
    }),
    // Help: Notes (the four steps make notes-steps.gif)
    ("notes-step-1", |app, ctx| {
        notes(app, ctx, "", false, "");
    }),
    ("notes-step-2", |app, ctx| {
        notes(app, ctx, NOTES_TYPED, false, "");
    }),
    ("notes-step-3", |app, ctx| {
        notes(app, ctx, NOTES_FULL, false, "thickness");
        app.notes_ui.picked = Some("material.thickness".into());
    }),
    ("notes-step-4", |app, ctx| {
        notes(app, ctx, NOTES_FULL, true, "");
    }),
    ("notes-explorer", |app, ctx| {
        notes(app, ctx, NOTES_FULL, false, "pocket");
    }),
    ("notes-gcode", |app, ctx| {
        notes(app, ctx, NOTES_FULL, false, "");
        app.form = None;
        app.doc.notes = NOTES_FULL.into();
        app.doc.notes_in_gcode = true;
        app.view_gcode(app.default_save_form());
        ctx.set_embed_viewports(true);
    }),
    ("help-wiki", |app, _| {
        help_window(app, "pocket_toolpath", "");
    }),
    ("help-question", |app, _| {
        help_window(app, "contents", "how do I cut out a sign with bridges?");
    }),
    // Help: Checks before cutting (each builds on the one before)
    ("checks-running", checks_running),
    ("checks-found", checks_found),
    ("checks-ticked", |app, _| {
        let found = app.save_checks.iter().find_map(|c| c.found.clone());
        for f in found.unwrap_or_default() {
            app.acknowledged.insert(f.message);
        }
    }),
    ("save-anyway-errors", save_anyway_errors),
    ("machine-damage", machine_damage),
    // Help: Checks before cutting ▸ Filling in a safe number
    ("checks-use", checks_use),
    // Help: Checks before cutting ▸ Going to what needs fixing
    ("checks-go-to", |app, ctx| {
        use powerwhittle_core::preflight::{Check, Place};
        let deep = "Profile cuts 2.0 mm below the material, into the spoilboard. Check the \
                    material thickness in Job Setup and the toolpath's cut depth";
        checks_go_to(app, ctx, Check::Spoilboard, deep, Place::Depth);
    }),
    ("checks-go-to-bit", |app, ctx| {
        use powerwhittle_core::preflight::{Check, Place};
        let fast = "Profile: feed 6000 mm/min is faster than Shop Router can go (5000 mm/min)";
        checks_go_to(app, ctx, Check::MachineSpeeds, fast, Place::Bit);
    }),
    // Help: Keeps out of keep-out zones
    ("checks-go-to-clamp", checks_go_to_clamp),
    ("tool-number-taken", tool_number_taken),
    // Help: Post-Processor Management (the filters, then Edit Capabilities)
    ("post-filters", |app, ctx| post_window(app, ctx, false)),
    ("post-filters-rotary", |app, ctx| {
        post_window(app, ctx, true);
        if let Some(w) = &mut app.post_window {
            let f = w.filter_mut();
            // the controller choice and 4th axis ticks show with Show all posts
            f.set_show_all(true);
            (f.arcs, f.straight, f.knife) = (false, false, false);
            f.family = Some(powerwhittle_machines::Family::Grbl);
        }
    }),
    ("post-capabilities", |app, _| {
        if let Some(w) = &mut app.post_window {
            *w.filter_mut() = powerwhittle_machines::Filter::all();
            w.edit_capabilities(&app.posts, "PowerWhittle GRBL Arcs (mm) (*.nc)");
        }
    }),
    // Help: The 4th axis and your firmware (standard GRBL: the 4th axis grayed out)
    ("machine-firmware", machine_firmware),
    ("machine-rotary", |app, _| {
        if let Some(m) = app
            .machine_window
            .as_mut()
            .and_then(|w| w.draft.active_mut())
        {
            m.firmware = Some(powerwhittle_machines::Firmware::FluidNc);
            // the help's winding picture shows a limited rotary
            m.rotary_axis.turning = powerwhittle_core::rotary_axis::Turning::Unwind;
            m.rotary_axis.backlash = 0.2;
        }
    }),
    // Help: Changing settings (Apply, Cancel and Close)
    ("options-not-applied", options_not_applied),
    ("options-apply-question", |app, _| {
        app.options_editor.window.closing = true;
    }),
    ("snapping-not-applied", snapping_not_applied),
    // Help: Moving the views (Options ▸ Mouse and Shortcuts, Trackpad mode and Invert)
    ("options-mouse-controls", |app, ctx| {
        app.snap.close();
        app.post_window = None;
        options_not_applied(app, ctx);
        app.options_editor.open_at(super::shortcuts_page::CATEGORY);
        let mut edited = app.options.clone();
        (edited.controls.trackpad, edited.controls.invert_drag_y) = (true, true);
        app.options_edited(edited);
    }),
    // Help: Changing settings ▸ Job Defaults
    ("options-job-defaults", |app, ctx| {
        (app.form, app.tool_manager, app.materials_window) = (None, None, None);
        app.options_editor.close();
        app.open_job_defaults();
        ctx.set_embed_viewports(true);
    }),
    // Help: Changing settings ▸ Feeds and Speeds
    ("options-feeds", options_feeds),
    // Help: Feeds and speeds by material ▸ On the toolpath's form, and Tell it how it cut
    ("form-feeds-no-material", |app, ctx| {
        form_feeds(app, ctx, "");
    }),
    ("form-feeds-results", |app, ctx| {
        form_feeds(app, ctx, "Walnut");
        if let Some(params) = app.form.as_ref().map(|f| f.params.clone()) {
            let _ = app.apply_form("pocket_toolpath", &params);
        }
    }),
    // Help: Toolpaths ▸ Pressing Calculate again
    ("calculate-again", calculate_again),
    // Help: Your first job (the blank sheet, then the sample sign)
    ("empty-sheet", |app, _| everyday(app)),
    ("sample-project", |app, _| app.open_sample()),
    // Help: Find Tool
    ("find-tool", |app, _| {
        everyday(app);
        draw_shapes(app);
        app.doc.selection = powerwhittle_core::selection::Selection::new();
        app.search = Some("poc".into());
    }),
    // Help: Guide lines
    ("guide-lines", guide_lines),
    // Help: Confirmation Choices
    ("options-confirmations", |app, ctx| {
        everyday(app);
        app.options_editor.open_at("confirmations");
        ctx.set_embed_viewports(true);
    }),
    // Help: Using PowerWhittle in another language (Options ▸ Language)
    ("options-language", |app, ctx| {
        everyday(app);
        app.options_editor.open_at("language");
        // an official pack as it shows once installed: who translated it, how much is done
        let pack = crate::languages::Pack {
            id: "language-ru".into(),
            name: "Русский".into(),
            code: "ru".into(),
            version: "1.0.2".into(),
            signed: true,
            translators: vec!["Ivan".into()],
            from: powerwhittle_updater::addon::Repo::parse(
                powerwhittle_updater::addon::TRANSLATIONS,
            )
            .ok(),
        };
        app.language_packs = Some(vec![(pack, 40)]);
        // picked, not applied: the page shows it with where to report a word
        let mut edited = app.edited_options().clone();
        edited.language.pack = "language-ru".into();
        app.options_edited(edited);
        ctx.set_embed_viewports(true);
    }),
    // Help: Screen readers (Options ▸ Appearance, where the text size is)
    ("options-appearance", |app, ctx| {
        everyday(app);
        app.options_editor.open_at("appearance");
        ctx.set_embed_viewports(true);
    }),
    // Help: Changing settings (a page as it opens: its tile, what it is for, and each
    // setting explained under its name)
    ("options-3d-view", |app, ctx| {
        everyday(app);
        app.options_editor.open_at("view_3d");
        ctx.set_embed_viewports(true);
    }),
    ("options-3d-view-dark", |_, _| {}),
    // Help: Changing settings ▸ Find
    ("options-find", |app, ctx| {
        everyday(app);
        app.options_editor.open_at("view_3d");
        app.options_editor.find = "dark".into();
        ctx.set_embed_viewports(true);
    }),
    // Help: First-Time Setup, a picture of each page of the welcome
    ("welcome-1", |app, ctx| welcome_page(app, ctx, 0)),
    ("welcome-1-dark", |_, _| {}),
    ("welcome-2", |app, ctx| welcome_page(app, ctx, 1)),
    ("welcome-3", |app, ctx| welcome_page(app, ctx, 2)),
    ("welcome-4", |app, ctx| welcome_page(app, ctx, 3)),
    ("welcome-5", |app, ctx| welcome_page(app, ctx, 4)),
    ("welcome-6", |app, ctx| welcome_page(app, ctx, 5)),
    ("welcome-7", |app, ctx| welcome_page(app, ctx, 6)),
    ("welcome-7-dark", |_, _| {}),
    // Help: Changing settings ▸ New settings (offered after an update)
    ("new-settings", |app, ctx| {
        everyday(app);
        app.first_run = None;
        let mut seen = super::new_settings::every_setting_kept();
        seen.retain(|k| !k.starts_with("view_3d.cube") && k != "general.show_tips_at_startup");
        app.options.settings_seen = seen;
        app.new_settings_at_startup(false);
        ctx.set_embed_viewports(true);
    }),
    // Help: Help Contents (the Help window open on it)
    ("help-contents", |app, _| {
        everyday(app);
        help_window(app, "contents", "");
    }),
    // Help: First-Time Setup
    ("first-time-setup", |app, ctx| {
        everyday(app);
        app.open_first_run();
        ctx.set_embed_viewports(true);
    }),
    // Help: Reporting a bug (the details of the computer)
    ("bug-report-form", |app, ctx| {
        ctx.set_embed_viewports(true);
        (app.info, app.form, app.tool_manager) = (None, None, None);
        app.snap.close();
        app.first_run = None;
        powerwhittle_bug_report::open_here(ctx);
    }),
    // Help: 3D View ▸ Which way is X, Y and Z (the view cube's arrows and the zero's)
    ("axis-colours", |app, ctx| {
        height_start(app, ctx);
    }),
    // Help: Transform ▸ Which way the handles go (the move cross along X and Y in 3D)
    ("transform-axis-handles", |app, _| {
        let medallion = app
            .doc
            .components
            .iter()
            .find(|(_, k)| k.name == "Medallion")
            .map(|(&id, _)| id);
        app.doc.selected_components = medallion.into_iter().collect();
        app.toggle_transform();
    }),
    // Help: Orientate 3D Model ▸ Turning the model with the rings
    ("turn-rings", |app, ctx| {
        app.view_tool = None;
        import(app, ctx);
        if let Some(form) = app.form.as_mut() {
            form.params["turn"]["z"] = 30.0.into();
            form.dirty = true;
        }
    }),
    // Help: 3D View ▸ The view cube (from a corner, then a face straight on, light and dark)
    ("view-cube", |app, ctx| {
        height_start(app, ctx);
        app.orbit = crate::view3d::Orbit::default();
    }),
    ("view-cube-front", |app, _| {
        app.orbit = crate::view3d::Orbit::FRONT;
    }),
    ("view-cube-front-dark", |_, _| {}),
    // README: the four layouts (Classic after the others, so their numbers stay put)
    ("classic-layout", classic),
    ("classic-layout-dark", |_, _| {}),
    // Help: Long jobs and the time left (last: its calculation never finishes)
    ("progress-window", progress_window),
];

/// Post-Processor Management on its own, opened for a machine in mm with a 4th axis
/// (`rotary`) or without.
fn post_window(app: &mut CutCraftApp, ctx: &egui::Context, rotary: bool) {
    ctx.set_embed_viewports(true);
    (app.info, app.form, app.tool_manager, app.machine_window) = (None, None, None, None);
    app.gcode_view = None;
    app.machines.add();
    if let Some(m) = app.machines.active_mut() {
        m.name = "Shop Router".into();
        m.inches = false;
        m.rotary = rotary;
        m.firmware = Some(powerwhittle_machines::Firmware::FluidNc);
    }
    app.post_window = None;
    app.invoke(ctx, "post_processor_management");
}

/// The Help window over the job on page `topic`, with `search` typed in its search box.
fn help_window(app: &mut CutCraftApp, topic: &'static str, search: &str) {
    app.updates = crate::update::Updates::default();
    app.form = None;
    search.clone_into(&mut app.help.search);
    app.info = Some(super::Info::Help(topic));
}

/// Notes typed with the toolbar: a heading, a check list and a numbered list.
const NOTES_TYPED: &str = "# Oak sign for the porch\n\
    **Before cutting**\n\
    - [ ] Clamp all four corners\n\
    - [ ] Zero Z on the *top* of the board\n\
    1. Profile the sign out last\n\
    See [the finishing guide](https://example.com/finish) for oil.";

/// The same notes with live variables in.
const NOTES_FULL: &str = "# Oak sign for the porch\n\
    **Before cutting**\n\
    - [x] Clamp all four corners\n\
    - [ ] Zero Z on the *top* of the {{material.thickness}} board ({{material.z_zero}})\n\
    ## Toolpaths ({{toolpaths.run_time}} in all)\n\
    {{toolpaths.list}}\n\
    Machine: {{machine.name}}, printed {{date}}";

/// The sample shapes with a profile and a pocket, and the Notes form open with `text`:
/// written, or in Preview; the Variable Explorer searched for `search`.
fn notes(app: &mut CutCraftApp, ctx: &egui::Context, text: &str, preview: bool, search: &str) {
    app.updates = crate::update::Updates::default();
    ctx.set_embed_viewports(false);
    app.gcode_view = None;
    if app.doc.toolpaths.is_empty() {
        app.form = None;
        app.doc = powerwhittle_core::document::Document::default();
        (app.preview.material, app.player.playback) = (None, None);
        draw_shapes(app);
        toolpaths(app, ctx);
        app.view = View::TwoD;
    }
    if app.form.as_ref().is_none_or(|f| f.id != "notes") {
        app.invoke(ctx, "notes");
    }
    if let Some(form) = app.form.as_mut() {
        form.params["notes"] = serde_json::Value::String(text.into());
    }
    app.notes_ui.preview = preview;
    app.notes_ui.search = search.into();
    app.notes_ui.picked = None;
}

/// A long calculation's progress window: its step, how far it has got and the time left,
/// started from how long the last one took.
fn progress_window(app: &mut CutCraftApp, _: &egui::Context) {
    app.info = None;
    app.snap.close();
    let kind = "screenshots:progress-window";
    powerwhittle_core::eta::record(kind, 150.0);
    let (keep, wait) = std::sync::mpsc::channel::<()>();
    // never told to finish: the app quits once the picture is taken
    std::mem::forget(keep);
    app.in_background(
        "Calculating 3D Finishing",
        kind,
        move || {
            powerwhittle_core::progress::stage("Following the model's surface");
            powerwhittle_core::progress::note("Steep areas take a little longer than flat ones.");
            powerwhittle_core::progress::report(0.2);
            wait.recv().ok();
        },
        |_, ()| {},
    );
}

/// The sample sign's toolpaths on a machine that says what it can do, Save Toolpaths open.
fn checks_job(app: &mut CutCraftApp, ctx: &egui::Context) {
    app.form = None;
    // the help scenes' window and the G-code closed, the Toolpaths page not pinned over the
    // windows
    (app.info, app.gcode_view) = (None, None);
    app.help.search.clear();
    app.pages.set_pinned(super::Page::Toolpaths, false);
    app.doc = powerwhittle_core::document::Document::default();
    draw_shapes(app);
    toolpaths(app, ctx);
    app.invoke(ctx, "reset_preview");
    (app.view, app.split) = (View::TwoD, None);
    app.machines.add();
    if let Some(m) = app.machines.active_mut() {
        m.name = "Shop Router".into();
        (m.width, m.height, m.depth) = (1220.0, 610.0, 100.0);
        m.max_rate = [5000.0, 5000.0, 1500.0];
        m.spindle = [10000.0, 24000.0];
    }
    app.acknowledged.clear();
    app.save_form = Some(app.default_save_form());
    // its window drawn inside PowerWhittle's, where the picture is taken
    ctx.set_embed_viewports(true);
}

/// Snapping Options (F4) with Smart snapping unticked and not applied yet.
fn snapping_not_applied(app: &mut CutCraftApp, _: &egui::Context) {
    app.options_editor.close();
    // Material Setup's page put away, so nothing covers the window
    app.form = None;
    app.pages.set_pinned(super::Page::Toolpaths, false);
    app.view = View::TwoD;
    app.snap.open = true;
    let mut edited = app.options.snapping.clone();
    edited.smart_snapping = !edited.smart_snapping;
    app.snap.edited(&app.options.snapping, edited);
}

/// Edit ▸ Options on Appearance with the dark theme picked and not applied yet.
fn options_not_applied(app: &mut CutCraftApp, ctx: &egui::Context) {
    app.updates = crate::update::Updates::default();
    app.gcode_view = None;
    app.info = None;
    app.options_editor.open_at("appearance");
    let mut edited = app.options.clone();
    edited.appearance.theme = crate::options::Theme::Dark;
    app.options_edited(edited);
    // its window drawn inside PowerWhittle's, where the picture is taken
    ctx.set_embed_viewports(true);
}

/// Edit ▸ Options at Feeds and Speeds, its tester on the job's maple and a small router.
fn options_feeds(app: &mut CutCraftApp, ctx: &egui::Context) {
    everyday(app);
    if app.machines.machines.is_empty() {
        app.machines.add();
    }
    if let Some(m) = app.machines.active_mut() {
        m.name = "Shop Router".into();
        m.spindle = [10000.0, 24000.0];
        (m.spindle_kw, m.rated_rpm) = (1.5, 24000.0);
        m.max_rate = [5000.0, 5000.0, 1500.0];
    }
    app.doc.sheets[0].material = "Hard Maple".into();
    app.options_editor.open_at(crate::options::FEEDS);
    let mut page = app.take_feeds_page();
    (page.bit, page.cut_depth) = ("1/4 in End Mill".into(), 18.0);
    app.options_editor.feeds = Some(page);
    ctx.set_embed_viewports(true);
}

/// A pocket's form open on a rounded rectangle, in a job cut from `material`.
fn form_feeds(app: &mut CutCraftApp, ctx: &egui::Context, material: &str) {
    everyday(app);
    draw_shapes(app);
    app.doc.sheets[0].material = material.into();
    let o = app.doc.job.area().min;
    app.doc.selection = app
        .doc
        .pick(o + Point::new(40.0, 110.0), 2.0)
        .into_iter()
        .collect();
    app.pages.set_pinned(super::Page::Toolpaths, true);
    app.invoke(ctx, "pocket_toolpath");
    app.choose_tool("6 mm End Mill");
}

/// The everyday help pages' start: a new blank job in the 2D view, every window and form
/// put away and nothing pinned over the view.
fn everyday(app: &mut CutCraftApp) {
    app.options_editor.close();
    app.snap.close();
    (app.form, app.info, app.gcode_view, app.save_form) = (None, None, None, None);
    (app.search, app.guide_props, app.first_run) = (None, None, None);
    (app.machine_window, app.post_window) = (None, None);
    (app.tool_manager, app.materials_window) = (None, None);
    app.updates = crate::update::Updates::default();
    (app.preview.material, app.player.playback) = (None, None);
    app.pages.set_pinned(super::Page::Toolpaths, false);
    // a new, unchanged job: nothing to ask about saving, the view fitted to it
    app.reset_job();
    app.view = View::TwoD;
}

/// Two guide lines pulled out of the rulers through the shapes, and Guide Properties open on
/// the upright one.
fn guide_lines(app: &mut CutCraftApp, ctx: &egui::Context) {
    use powerwhittle_core::document::Guide;
    everyday(app);
    app.invoke(ctx, "select");
    draw_shapes(app);
    app.doc.selection = powerwhittle_core::selection::Selection::new();
    let o = app.doc.job.area().min;
    app.set_guides(vec![
        Guide::vertical(o.x + 400.0),
        Guide::horizontal(o.y + 110.0),
    ]);
    app.guide_action(&format!("{}props:0", crate::gui::GUIDE));
}

/// Go to toolpath pressed under what `check` found (`says`) in the job the checks were made
/// for: its form open, the setting at `place` ringed.
fn checks_go_to(
    app: &mut CutCraftApp,
    ctx: &egui::Context,
    check: powerwhittle_core::preflight::Check,
    says: &str,
    place: powerwhittle_core::preflight::Place,
) {
    (app.save_form, app.form) = (None, None);
    let toolpath = app.doc.toolpaths.keys().next().copied();
    let found = powerwhittle_core::preflight::Finding::warning(check, says.to_owned());
    app.go_to(ctx, &found.about(toolpath), place);
}

/// Go to keep-out zone pressed under a cut into a clamp: the toolpath picked, the clamp lit
/// in both views.
fn checks_go_to_clamp(app: &mut CutCraftApp, ctx: &egui::Context) {
    use powerwhittle_core::keep_out::KeepOutZone;
    use powerwhittle_core::preflight::{Check, Finding, Place};
    (app.save_form, app.form) = (None, None);
    app.split = Some(Split::SideBySide);
    let Some((id, toolpath)) = app.doc.toolpaths.iter().next() else {
        return;
    };
    let start = toolpath
        .moves
        .first()
        .map_or(Point::ZERO, |m| Point::new(m.to.x, m.to.y));
    let clamp = powerwhittle_core::geometry::Path::polyline(
        &[(-25.0, -15.0), (25.0, -15.0), (25.0, 15.0), (-25.0, 15.0)]
            .map(|(x, y)| start + Point::new(x, y)),
        true,
    );
    let into = Finding::damage(
        Check::KeepOut,
        "Profile would cut into the keep-out zone \"Clamp 1\"".to_owned(),
    )
    .about(Some(*id));
    app.doc.keep_out = vec![KeepOutZone::new("Clamp 1", clamp)];
    app.go_to(ctx, &into, Place::KeepOut);
}

/// The checks part-way: the settings checked, the machine's being checked.
fn checks_running(app: &mut CutCraftApp, ctx: &egui::Context) {
    checks_job(app, ctx);
    let Some(form) = app.save_form.clone() else {
        return;
    };
    let Some(plan) = app
        .form_post(&form)
        .ok()
        .and_then(|p| app.plan(&form, &p).ok())
    else {
        return;
    };
    app.save_checks = vec![super::SaveChecks {
        plan,
        changes: form.changes,
        revision: app.history.revision(),
        machine: app.machines.active,
        found: None,
    }];
    app.in_background(
        super::CHECKING,
        "check",
        || {
            powerwhittle_core::progress::stage(
                &powerwhittle_core::preflight::Phase::Machine.stage(""),
            );
            powerwhittle_core::progress::report(0.55);
            std::thread::sleep(std::time::Duration::from_secs(3));
        },
        |_, ()| {},
    );
}

/// The checks done: what they found, nothing ticked yet.
fn checks_found(app: &mut CutCraftApp, ctx: &egui::Context) {
    // the pretend run before is let go, so the real checks run
    app.save_checks.clear();
    checks_job(app, ctx);
}

/// Save Anyway asking about a job saved past errors: one that will not run, one ticked in
/// the list already, and a warning to read.
fn save_anyway_errors(app: &mut CutCraftApp, _: &egui::Context) {
    let form = app
        .save_form
        .take()
        .unwrap_or_else(|| app.default_save_form());
    app.gcode_view = None;
    let wont_run = "Profile: End Mill has no feed rate, so the machine would not move while \
                    cutting. Set the feed rate in the toolpath's bit settings";
    let crash = "Pocket: a rapid move at X 40 Y 20 goes 2.0 mm into the material. Raise the \
                 clearance (Z1) in Job Setup, or recalculate the toolpath";
    let warning = "Pocket is out of date: recalculate it so it cuts what the design shows now";
    app.acknowledged.insert(crash.to_owned());
    let asking = super::output::Asking {
        problems: [wont_run, crash, warning].map(str::to_owned).to_vec(),
        errors: [wont_run, crash].map(str::to_owned).to_vec(),
        wont_run: vec![wont_run.to_owned()],
    };
    app.ask_save_anyway(&form, asking, false);
}

/// Save Toolpaths with a job bigger than the bed: refused, with no tick (Protect the
/// Machine).
fn machine_damage(app: &mut CutCraftApp, _: &egui::Context) {
    app.save_anyway = None;
    app.gcode_view = None;
    app.save_form = Some(app.default_save_form());
    let bed = powerwhittle_core::preflight::Finding::damage(
        powerwhittle_core::preflight::Check::Bed,
        "The toolpaths cover 900 mm × 600 mm, more than the bed of Shop Router (800 mm × \
         600 mm). Make the job smaller, split it with Toolpath Tiling (or make its tiles \
         smaller), or pick the right machine"
            .to_owned(),
    );
    for checks in &mut app.save_checks {
        if let Some(found) = &mut checks.found {
            found.retain(|f| f.check != powerwhittle_core::preflight::Check::Bed);
            found.insert(0, bed.clone());
        }
    }
}

/// A feed faster than the machine moves, with Use and the machine's own beside Go to.
fn checks_use(app: &mut CutCraftApp, _: &egui::Context) {
    use powerwhittle_core::preflight::{Check, Finding, Instead};
    let fast = Finding::warning(
        Check::MachineSpeeds,
        "Profile: the feed rate of 6 mm End Mill is 6000 mm/min, faster than Shop Router moves \
         (5000 mm/min). It will cut slower than planned; lower the feed rate to match"
            .to_owned(),
    )
    .about(app.doc.toolpaths.keys().next().copied())
    .instead(Instead::Feed(5000.0));
    for found in app.save_checks.iter_mut().filter_map(|c| c.found.as_mut()) {
        found.retain(|f| f.check != Check::Bed);
        found.insert(0, fast.clone());
    }
}

/// The Bit Library: a bit given a bit number another bit has.
fn tool_number_taken(app: &mut CutCraftApp, ctx: &egui::Context) {
    (app.save_form, app.form, app.split) = (None, None, None);
    // nothing pinned over the Bit Library's window
    app.pages.set_pinned(super::Page::Toolpaths, false);
    if let Some(first) = app.tools.tools.first_mut() {
        first.number = 2;
    }
    if let Some(second) = app.tools.tools.get_mut(1) {
        second.number = 2;
    }
    app.invoke(ctx, "tool_database");
    if let Some(manager) = &mut app.tool_manager {
        manager.pick = Some(powerwhittle_tool_database::Pick::Tool(1));
    }
}

/// The medallion in the 3D view with Material Setup open beside it, its Model Position in
/// Material set to `from` and `gap`; `apply`, pressed Apply (else only typed in).
fn model_position(
    app: &mut CutCraftApp,
    ctx: &egui::Context,
    from: GapFrom,
    gap: f64,
    apply: bool,
) {
    app.updates = crate::update::Updates::default();
    if app.form.as_ref().is_none_or(|f| f.id != "material_setup") {
        app.doc = powerwhittle_core::document::Document::default();
        (app.preview.material, app.player.playback) = (None, None);
        model(app, ctx);
        app.invoke(ctx, "material_setup");
    }
    let position = serde_json::to_value(ModelPosition { from, gap }).expect("serializes");
    if let Some(form) = app.form.as_mut() {
        form.params["position"] = position;
        if apply {
            let params = form.params.clone();
            let _ = app.apply("material_setup", &params);
        }
    }
    app.view = View::ThreeD;
}

/// The medallion in the 3D view with Job Setup's Z Zero Position and XY datum as given: the
/// origin arrows on the material's top or on the bed.
fn z_zero(app: &mut CutCraftApp, ctx: &egui::Context, z_zero: ZZero, datum: Datum) {
    app.updates = crate::update::Updates::default();
    app.form = None;
    (app.preview.material, app.player.playback) = (None, None);
    app.doc = powerwhittle_core::document::Document::default();
    (app.doc.job.z_zero, app.doc.job.datum) = (z_zero, datum);
    model(app, ctx);
    app.form = None;
    app.doc.selection.clear();
    app.doc.selected_components.clear();
    app.view = View::ThreeD;
    app.framing = crate::view3d::Framing::default().zoomed_about(egui::Vec2::ZERO, ZOOM_3D);
}

/// A Profile toolpath calculated, then Calculate pressed again with nothing changed: the
/// form says it is already up to date and offers Calculate as New.
fn calculate_again(app: &mut CutCraftApp, ctx: &egui::Context) {
    app.options_editor.close();
    app.snap.close();
    app.form = None;
    app.gcode_view = None;
    app.updates = crate::update::Updates::default();
    (app.preview.material, app.player.playback) = (None, None);
    app.doc = powerwhittle_core::document::Document::default();
    app.view = View::TwoD;
    draw_shapes(app);
    let o = app.doc.job.area().min;
    app.doc.selection = app
        .doc
        .pick(o + Point::new(40.0, 110.0), 2.0)
        .into_iter()
        .collect();
    app.pages.set_pinned(super::Page::Toolpaths, true);
    app.invoke(ctx, "profile_toolpath");
    for _ in 0..2 {
        if let Some(params) = app.form.as_ref().map(|f| f.params.clone()) {
            let _ = app.apply_form("profile_toolpath", &params);
        }
    }
}

/// The Updates window over the job, at `phase`.
fn update_window(app: &mut CutCraftApp, phase: crate::update::Phase) {
    app.gcode_view = None;
    app.updates.show(phase);
}

/// Version 0.6.14 offered, as GitHub would describe it; `ready` says whether it installs.
/// The release after the one running: what an update offers.
fn next_version() -> powerwhittle_updater::Version {
    let now = powerwhittle_updater::current_version();
    powerwhittle_updater::Version::new(now.major, now.minor + 1, 0)
}

fn update_offer(ready: Result<(), String>) -> crate::update::Phase {
    let version = next_version();
    crate::update::Phase::Found(powerwhittle_updater::Found::Release {
        release: powerwhittle_updater::Release {
            tag: format!("v{version}"),
            version,
            notes: "- Install Now downloads, installs and reopens PowerWhittle on your job\n\
                    - Pocket and Profile remember the last bit you picked"
                .into(),
            page: powerwhittle_updater::RELEASES_PAGE.into(),
            assets: vec![],
        },
        ready,
    })
}

/// Where the run is.
pub struct Shots {
    dir: PathBuf,
    scene: usize,
    /// When the scene was set up (input time); `None` before.
    since: Option<f64>,
    /// Asked for the window's picture, waiting for it.
    asked: bool,
    /// Where it lands.
    shot: powerwhittle_bug_report::Shot,
    /// The scene before's picture: the light half of a `…-dark` scene's pair.
    last: Option<std::sync::Arc<egui::ColorImage>>,
}

impl Shots {
    pub fn new(dir: PathBuf) -> Self {
        Self {
            dir,
            scene: 0,
            since: None,
            asked: false,
            shot: powerwhittle_bug_report::Shot::default(),
            last: None,
        }
    }

    /// Once a frame, after drawing: sets up, waits, captures and saves each scene in turn.
    pub fn step(&mut self, app: &mut CutCraftApp, ctx: &egui::Context) {
        ctx.request_repaint();
        let now = ctx.input(|i| i.time);
        let Some(&(name, setup)) = SCENES.get(self.scene) else {
            std::process::exit(0);
        };
        // POWERWHITTLE_SCENES=options,welcome takes only the scenes whose names hold one of
        // those words (a scene that builds on the one before may then look different)
        if let Ok(only) = std::env::var("POWERWHITTLE_SCENES")
            && !only.split(',').any(|w| !w.is_empty() && name.contains(w))
        {
            self.scene += 1;
            ctx.request_repaint();
            return;
        }
        let Some(since) = self.since else {
            ctx.set_theme(if name.ends_with(DARK) {
                egui::ThemePreference::Dark
            } else {
                egui::ThemePreference::Light
            });
            setup(app, ctx);
            self.since = Some(now);
            return;
        };
        if !self.asked {
            let hold = if app.view == View::ThreeD {
                HOLD_3D_SECONDS
            } else {
                HOLD_SECONDS
            };
            if now - since >= hold {
                powerwhittle_bug_report::take_screenshot(ctx, &self.shot);
                self.asked = true;
            }
            return;
        }
        if let Some(image) = powerwhittle_bug_report::taken(&self.shot) {
            let number = self.scene + 1;
            self.save(&format!("{number:02}-{name}.png"), &image);
            if let (Some(base), Some(light)) = (name.strip_suffix(DARK), &self.last) {
                let pair = side_by_side(light, &image, HALF_WIDTH);
                self.save(&format!("{number:02}-{base}-light-and-dark.png"), &pair);
            }
            self.last = Some(image);
            (self.scene, self.since, self.asked) = (self.scene + 1, None, false);
        }
    }

    /// Saves `image` as `file` in the folder, and says where (or why not).
    fn save(&self, file: &str, image: &egui::ColorImage) {
        let path = self.dir.join(file);
        let saved = powerwhittle_bug_report::png(image)
            .map_err(std::io::Error::other)
            .and_then(|png| powerwhittle_core::file::write_atomic(&path, &png));
        match saved {
            Ok(()) => println!("{}", path.display()),
            Err(e) => eprintln!("{}: {e}", path.display()),
        }
    }
}

/// `light` and `dark` side by side, each made `half` pixels wide (proportions kept), with a
/// clear gap of [`HALF_GAP`] between them.
fn side_by_side(light: &egui::ColorImage, dark: &egui::ColorImage, half: u32) -> egui::ColorImage {
    let [light, dark] = [light, dark].map(|picture| {
        let [w, h] = picture.size.map(|n| u32::try_from(n).unwrap_or(u32::MAX));
        let rgba = picture
            .pixels
            .iter()
            .flat_map(egui::Color32::to_array)
            .collect();
        let whole = image::RgbaImage::from_raw(w, h, rgba).unwrap_or_default();
        let height = (u64::from(half) * u64::from(h) / u64::from(w.max(1))).max(1);
        let height = u32::try_from(height).unwrap_or(u32::MAX);
        image::imageops::resize(&whole, half, height, image::imageops::FilterType::Lanczos3)
    });
    let height = light.height().max(dark.height());
    let mut both = image::RgbaImage::new(2 * half + HALF_GAP, height);
    image::imageops::overlay(&mut both, &light, 0, 0);
    image::imageops::overlay(&mut both, &dark, i64::from(half + HALF_GAP), 0);
    let size = [both.width(), both.height()].map(|n| n as usize);
    egui::ColorImage::from_rgba_premultiplied(size, both.as_raw())
}

/// Variables chained from the material and each other, in their spreadsheet.
fn document_variables(app: &mut CutCraftApp, _: &egui::Context) {
    app.gcode_view = None;
    app.form = None;
    app.pages.set_pinned(super::Page::Toolpaths, false);
    app.doc = powerwhittle_core::document::Document::default();
    draw_shapes(app);
    let variables = serde_json::json!({ "variables": [
        { "name": "depth", "value": "thickness - 2" },
        { "name": "pocket", "value": "depth / 2" },
        { "name": "margin", "value": "6" },
        { "name": "inside", "value": "width - 2 * margin" },
        { "name": "X", "value": "3" },
        { "name": "y", "value": "2" },
        { "name": "Q", "value": "X + y" },
        { "name": "A", "value": "Q + y" },
    ]});
    app.apply("document_variables", &variables)
        .expect("the variables work out");
    app.open_variables();
}

/// A profile toolpath's form whose Cut Depth box holds a sum of a document variable: its ƒ.
fn number_box_sum(app: &mut CutCraftApp, ctx: &egui::Context) {
    app.variables_window = None;
    app.doc.selection = app.doc.vectors.keys().copied().take(1).collect();
    app.invoke(ctx, "profile_toolpath");
    if let Some(form) = app.form.as_mut() {
        let pocket = app.doc.variables.get("pocket").copied().unwrap_or(8.0);
        form.params["depth"] = serde_json::json!(pocket);
        powerwhittle_core::formulas::set(
            &mut form.params,
            "depth",
            Some("pocket"),
            1.0,
            app.doc.job.units,
        );
    }
}

/// A new job with shapes drawn on it, the Design tab open.
fn design(app: &mut CutCraftApp, ctx: &egui::Context) {
    app.invoke(ctx, "new");
    app.job_setup_ok();
    draw_shapes(app);
}

/// A rectangle, circle, star and hexagon drawn on the job, the Design tab open.
fn draw_shapes(app: &mut CutCraftApp) {
    let shapes = [
        (
            "draw_rectangle",
            serde_json::json!({ "x": 40.0, "y": 40.0, "width": 220.0, "height": 140.0, "corners": "rounded", "radius": 15.0 }),
        ),
        (
            "draw_circle",
            serde_json::json!({ "center": { "x": 400.0, "y": 110.0 }, "radius": 70.0 }),
        ),
        (
            "draw_star",
            serde_json::json!({ "center": { "x": 400.0, "y": 290.0 }, "outer_radius": 70.0, "inner_radius": 32.0, "points": 5, "rotation": 90.0 }),
        ),
        (
            "draw_polygon",
            serde_json::json!({ "center": { "x": 150.0, "y": 290.0 }, "radius": 70.0, "sides": 6, "rotation": 0.0 }),
        ),
    ];
    for (id, params) in shapes {
        let _ = app.apply(id, &params);
    }
    app.form = None;
    app.view = View::TwoD;
}

/// A relief beside a dome, in the 3D view.
fn model(app: &mut CutCraftApp, _: &egui::Context) {
    let job = app.doc.job;
    let o = job.area().min;
    let cell = job.model_cell();
    let (centre, size) = (o + Point::new(150.0, 110.0), 95.0);
    let area = powerwhittle_core::geometry::Rect::new(
        centre - Point::splat(size),
        centre + Point::splat(size),
    );
    // a medallion: a raised rim round rings that fade out from the middle
    let medallion = move |p: Point| {
        let r = (p - centre).length() / size;
        (r <= 1.0).then(|| {
            let rim = if r > 0.88 { 6.0 } else { 0.0 };
            let rings = 2.5 * (r * 22.0).cos() * (1.0 - r) + 3.0 * (1.0 - r * r);
            2.0 + rim + rings.max(0.0)
        })
    };
    let mut c = powerwhittle_core::Change::builder(&app.doc);
    c.add_component(Component::from_fn(
        "Medallion",
        Combine::Add,
        area,
        cell,
        medallion,
    ));
    app.record(Ok(c.finish()), "Made a medallion");
    app.doc.selection.clear();
    let circle = app
        .doc
        .vectors
        .iter()
        .find(|(_, p)| (p.bounds().center() - (o + Point::new(400.0, 110.0))).length() < 1.0)
        .map(|(&id, _)| id);
    if let Some(id) = circle {
        app.doc.selection = [id].into();
        let shape = app
            .registry
            .get("create_shape")
            .map(powerwhittle_core::DynCommand::default_params);
        if let Some(params) = shape {
            let _ = app.apply("create_shape", &params);
        }
    }
    app.doc.selection.clear();
    // material thick enough for the model, so it sits in it whole
    let tall = cmd_scale_model_z_height::model_height(&app.doc);
    app.doc.job.thickness = app.doc.job.thickness.max((tall + 4.0).ceil());
    app.form = None;
    app.view = View::ThreeD;
    app.framing = crate::view3d::Framing::default().zoomed_about(egui::Vec2::ZERO, ZOOM_3D);
}

/// A profile and a pocket, previewed cut into the material.
fn toolpaths(app: &mut CutCraftApp, ctx: &egui::Context) {
    app.split = None;
    let o = app.doc.job.area().min;
    let pick = |app: &mut CutCraftApp, at: Point| {
        let id = app.doc.pick(o + at, 2.0);
        app.doc.selection = id.into_iter().collect();
    };
    pick(app, Point::new(40.0, 110.0));
    if let Some(params) = app
        .registry
        .get("profile_toolpath")
        .map(powerwhittle_core::DynCommand::default_params)
    {
        let _ = app.apply("profile_toolpath", &params);
    }
    // the circle, by its left edge
    pick(app, Point::new(330.0, 110.0));
    if let Some(params) = app
        .registry
        .get("pocket_toolpath")
        .map(powerwhittle_core::DynCommand::default_params)
    {
        let _ = app.apply("pocket_toolpath", &params);
    }
    app.doc.selection.clear();
    app.display.animate_preview = false;
    app.invoke(ctx, "preview_all_toolpaths");
    app.view = View::ThreeD;
    app.framing = crate::view3d::Framing::default().zoomed_about(egui::Vec2::ZERO, ZOOM_3D);
}

/// The Bit Library, a tool picked.
fn tool_database(app: &mut CutCraftApp, ctx: &egui::Context) {
    // the Bit Library and Machine Configuration drawn inside the window, so the picture has them
    ctx.set_embed_viewports(true);
    app.invoke(ctx, "reset_preview");
    app.view = View::TwoD;
    app.invoke(ctx, "tool_database");
    if let Some(manager) = &mut app.tool_manager {
        manager.pick = Some(powerwhittle_tool_database::Pick::Tool(1));
    }
}

/// Machine Configuration for a machine on standard GRBL with a rotary added: the 4th axis
/// grayed out, and the warning that says why.
fn machine_firmware(app: &mut CutCraftApp, ctx: &egui::Context) {
    ctx.set_embed_viewports(true);
    (app.info, app.form, app.tool_manager, app.machine_window) = (None, None, None, None);
    app.post_window = None;
    app.machines.add();
    if let Some(m) = app.machines.active_mut() {
        m.name = "Garage Router".into();
        m.manufacturer = "Home built".into();
        m.controller = "Arduino Uno + CNC shield".into();
        (m.width, m.height, m.depth) = (600.0, 400.0, 80.0);
        m.rotary = true;
    }
    app.invoke(ctx, "machine_configuration");
}

/// A machine with a five-slot tool changer, in Machine Configuration.
fn machine(app: &mut CutCraftApp, ctx: &egui::Context) {
    app.tool_manager = None;
    app.machines.add();
    if let Some(m) = app.machines.active_mut() {
        m.name = "Shop Router".into();
        m.manufacturer = "Home built".into();
        m.controller = "FluidNC".into();
        (m.width, m.height) = (1220.0, 610.0);
        m.set_slot_count(5);
        m.slots[0] = Some("6 mm End Mill".into());
        m.slots[1] = Some("3 mm End Mill".into());
        m.slots[2] = Some("90° V-Bit".into());
    }
    app.invoke(ctx, "machine_configuration");
}

/// The Rail layout: the Create Vectors list open beside the rail, Draw Circle's form in the
/// inspector.
fn rail(app: &mut CutCraftApp, ctx: &egui::Context) {
    app.form = None;
    app.view = View::TwoD;
    app.options.general.layout = WindowLayout::Rail;
    let create = (app.tool_model().all_groups().iter()).position(|g| g.name == "Create Vectors");
    app.rail.open = create.map_or(
        super::rail_list::List::Closed,
        super::rail_list::List::Group,
    );
    app.rail.pinned = true;
    app.invoke(ctx, "draw_circle");
}

/// The Ribbon layout on its Toolpaths tab: the toolpath list in the browser on the left,
/// Pocket Toolpath's form in the inspector on the right.
fn ribbon(app: &mut CutCraftApp, ctx: &egui::Context) {
    app.form = None;
    app.options.general.layout = WindowLayout::Ribbon;
    app.ribbon_tab = 2;
    app.inspector_tab = 4;
    app.invoke(ctx, "pocket_toolpath");
}

/// The Canvas layout on its Design tab: the Create Vectors list flown out beside the
/// palette, Draw Circle's form floating on the right, and the Layers list open over the
/// chips.
fn canvas(app: &mut CutCraftApp, ctx: &egui::Context) {
    app.form = None;
    app.options.general.layout = WindowLayout::Canvas;
    app.ribbon_tab = 0;
    app.canvas.group = Some("Create Vectors");
    app.canvas.chip = super::INSPECTOR_TABS.iter().position(|t| *t == "Layers");
    app.invoke(ctx, "draw_circle");
    // the pick closes the list; the picture shows it open
    app.canvas.group = Some("Create Vectors");
}

/// The Classic layout: the shapes drawn, the Design page's tool groups down the left and
/// the Toolpaths page open on the right.
fn classic(app: &mut CutCraftApp, ctx: &egui::Context) {
    everyday(app);
    app.invoke(ctx, "select");
    app.options.general.layout = WindowLayout::Classic;
    draw_shapes(app);
    app.pages.set_pinned(super::Page::Toolpaths, true);
}

/// A full 3D model imported into a rotary job: shown turned round the axis in the stock.
/// A rotary job's 2D view: two slanted lines running off the top seam and coming back in at
/// the bottom, a circle across the bottom seam and one in the middle; the first line picked,
/// so its ghost is picked too.
fn rotary_wrap_bands(app: &mut CutCraftApp, ctx: &egui::Context) {
    use powerwhittle_core::document::{Along, Job};
    use powerwhittle_core::geometry::Path;
    everyday(app);
    app.invoke(ctx, "select");
    app.doc.job = Job::rotary(300.0, 60.0, Along::X);
    let turn = std::f64::consts::PI * 60.0;
    let mut c = powerwhittle_core::Change::builder(&app.doc);
    let line = c.add(Path::polyline(
        &[Point::new(60.0, 15.0), Point::new(130.0, turn + 35.0)],
        false,
    ));
    c.add(Path::polyline(
        &[Point::new(150.0, 15.0), Point::new(220.0, turn + 35.0)],
        false,
    ));
    c.add(Path::circle(Point::new(35.0, 4.0), 22.0));
    c.add(Path::circle(Point::new(260.0, 110.0), 20.0));
    c.select([line]);
    app.record(Ok(c.finish()), "Drew");
    app.camera = None;
}

fn rotary_import(app: &mut CutCraftApp, ctx: &egui::Context) {
    app.options.general.layout = WindowLayout::Ribbon;
    app.form = None;
    app.doc.components.clear();
    app.doc.job = powerwhittle_core::document::Job::rotary(
        200.0,
        90.0,
        powerwhittle_core::document::Along::X,
    );
    import(app, ctx);
    // the Size padlock opened and Scale to Fit Material pressed, as a person would
    if let Some(form) = app.form.as_mut() {
        form.params["size"]["change_size"] = serde_json::Value::Bool(true);
        let doc = powerwhittle_core::document::Document {
            job: app.doc.job,
            ..powerwhittle_core::document::Document::default()
        };
        if let Ok(fits) = serde_json::from_value(form.params.clone())
            .map_err(|e| e.to_string())
            .and_then(|p| cmd_orientate_3d_model::fit_scale(&doc, &p).map_err(|e| e.to_string()))
        {
            form.params["size"]["scale"] = serde_json::json!([fits, fits, fits]);
        }
        form.dirty = true;
    }
    app.framing = crate::view3d::Framing::default();
}

/// A rotary job's preview paused part way: a star and a circle cut round a 60 mm dowel, the
/// dowel turned with A under the bit as the file has it.
fn rotary_turning(app: &mut CutCraftApp, _: &egui::Context) {
    use powerwhittle_core::document::{Along, Document, Job};
    app.form = None;
    app.doc = Document::default();
    app.doc.job = Job::rotary(200.0, 60.0, Along::X);
    let o = app.doc.job.area().min;
    let shapes = [
        (
            "draw_star",
            serde_json::json!({ "center": { "x": o.x + 70.0, "y": o.y + 94.0 }, "outer_radius": 40.0, "inner_radius": 18.0, "points": 5, "rotation": 90.0 }),
            "profile_toolpath",
        ),
        (
            "draw_circle",
            serde_json::json!({ "center": { "x": o.x + 145.0, "y": o.y + 94.0 }, "radius": 30.0 }),
            "pocket_toolpath",
        ),
    ];
    let mut cuts = vec![];
    for (id, params, command) in shapes {
        let _ = app.apply(id, &params);
        cuts.push((app.doc.selection.clone(), command));
    }
    for (selection, command) in cuts {
        app.doc.selection = selection;
        if let Some(mut params) = app
            .registry
            .get(command)
            .map(powerwhittle_core::DynCommand::default_params)
        {
            params["depth"] = 4.0.into();
            let _ = app.apply(command, &params);
        }
    }
    app.doc.selection.clear();
    app.form = None;
    app.display.animate_preview = true;
    let ids: Vec<_> = app.doc.toolpaths.keys().copied().collect();
    app.play(&ids, true, |app| {
        app.player.playing = false;
        let length = (app.player.playback.as_ref())
            .map_or(0.0, powerwhittle_core::playback::Playback::length);
        app.player.goal = Some(0.75 * length);
    });
    app.view = View::ThreeD;
    app.framing = crate::view3d::Framing::default();
}

/// View G-code on the Output tab: the profile and pocket's G-code in its window, on a flat
/// job again (the job is replaced as is: a New would ask about the unsaved rotary one).
fn view_gcode(app: &mut CutCraftApp, ctx: &egui::Context) {
    app.form = None;
    app.doc = powerwhittle_core::document::Document::default();
    draw_shapes(app);
    toolpaths(app, ctx);
    app.invoke(ctx, "reset_preview");
    app.view = View::TwoD;
    app.pages.set_pinned(super::Page::Toolpaths, true);
    app.toolpath_subtab = crate::gui::TOOLPATH_SUBTABS
        .iter()
        .position(|t| t.name == "Output")
        .unwrap_or_default();
    app.view_gcode(app.default_save_form());
    // its window drawn inside PowerWhittle's, where the picture is taken
    ctx.set_embed_viewports(true);
}

/// Orientate 3D Model with a model in the scene: a stepped pyramid, made here.
fn import(app: &mut CutCraftApp, _: &egui::Context) {
    use std::fmt::Write as _;
    app.machine_window = None;
    let path = std::env::temp_dir().join(format!("pyramid-{}.stl", std::process::id()));
    let (w, d, h) = (120.0, 80.0, 30.0);
    let corners = [[0.0, 0.0, 0.0], [w, 0.0, 0.0], [w, d, 0.0], [0.0, d, 0.0]];
    let top = [w / 2.0, d / 2.0, h];
    let mut text = String::from("solid pyramid\n");
    let mut faces: Vec<[[f64; 3]; 3]> = (0..4)
        .map(|i| [corners[i], corners[(i + 1) % 4], top])
        .collect();
    faces.extend([
        [corners[0], corners[2], corners[1]],
        [corners[0], corners[3], corners[2]],
    ]);
    for face in faces {
        text += "facet normal 0 0 0\n outer loop\n";
        for v in face {
            let _ = writeln!(text, "  vertex {} {} {}", v[0], v[1], v[2]);
        }
        text += " endloop\nendfacet\n";
    }
    text += "endsolid pyramid\n";
    if std::fs::write(&path, text).is_ok() {
        app.import_file(&path);
    }
    app.view = View::ThreeD;
    app.framing = crate::view3d::Framing::default().zoomed_about(egui::Vec2::ZERO, ZOOM_3D);
}

/// A flat job again with the medallion in the 3D view, nothing picked: the first step of
/// Help ▸ 3D View ▸ Changing a model's height.
fn height_start(app: &mut CutCraftApp, ctx: &egui::Context) {
    app.updates.open = false;
    ctx.set_embed_viewports(false);
    app.pages.set_pinned(super::Page::Toolpaths, false);
    app.pages.done_with(super::Page::Toolpaths);
    app.form = None;
    app.view_tool = None;
    app.doc = powerwhittle_core::document::Document::default();
    draw_shapes(app);
    model(app, ctx);
    // the medallion in the middle of the view, its height buttons in sight below it
    let medallion_at = egui::vec2(-275.0, 40.0);
    app.framing = crate::view3d::Framing::default()
        .zoomed_about(egui::Vec2::ZERO, ZOOM_3D)
        .zoomed_about(medallion_at, 1.5)
        .panned(egui::vec2(275.0, -90.0));
}

/// The picked medallion's Shape Height raised to 180 %, as a drag up on its Shape Height
/// button leaves it, Transform mode still on.
fn height_taller(app: &mut CutCraftApp, _: &egui::Context) {
    let Some(&id) = app.doc.selected_components.iter().next() else {
        return;
    };
    let mut params = cmd_component_properties::Params::of(id, &app.doc.components[&id]);
    params.shape_height = 180.0;
    if let Ok(params) = serde_json::to_value(&params) {
        let _ = app.apply("component_properties", &params);
    }
    app.status.set_message("Shape height 180%");
}

/// The welcome open at its page `n` (from 0), over a blank job.
fn welcome_page(app: &mut CutCraftApp, ctx: &egui::Context, n: usize) {
    everyday(app);
    app.first_run_at(n);
    ctx.set_embed_viewports(true);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(size: [usize; 2], colour: egui::Color32) -> egui::ColorImage {
        egui::ColorImage::new(size, vec![colour; size[0] * size[1]])
    }

    #[test]
    fn light_and_dark_sit_side_by_side_at_half_width_with_a_clear_gap() {
        let light = plain([40, 20], egui::Color32::WHITE);
        let dark = plain([40, 20], egui::Color32::BLACK);
        let both = side_by_side(&light, &dark, 20);
        assert_eq!(both.size, [2 * 20 + HALF_GAP as usize, 10]);
        let at = |x: usize, y: usize| both.pixels[y * both.size[0] + x];
        assert_eq!(at(5, 5), egui::Color32::WHITE);
        assert_eq!(
            at(20 + HALF_GAP as usize / 2, 5),
            egui::Color32::TRANSPARENT
        );
        assert_eq!(at(both.size[0] - 5, 5), egui::Color32::BLACK);
    }

    #[test]
    fn every_dark_scene_follows_its_light_one() {
        for (i, (name, _)) in SCENES.iter().enumerate() {
            if let Some(base) = name.strip_suffix(DARK) {
                assert!(
                    i > 0 && SCENES[i - 1].0 == base,
                    "{name} must follow {base}"
                );
            }
        }
    }
}
