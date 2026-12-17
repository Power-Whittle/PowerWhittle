//! 3D view ▸ Final Rendering: a lifelike still picture of the piece, path traced on the
//! graphics card ([`crate::final_render`]), in a window of its own.
//!
//! The window shows a small copy, made again whenever a setting or the camera changes; Save
//! PNG makes it at full size and saves it. Each is shown only once its grain is under the
//! quality's target. As carved draws the toolpath preview, run again first when the job's
//! toolpaths have changed since it was made; with no toolpaths shown it draws the model as
//! designed and says so. What can't be drawn (no card, a wrapped rotary view) is said in red at
//! the window's foot.

use super::{CutCraftApp, Dialog, EntityId, Material, egui, filtered_dialog, view3d};
use crate::final_render::{Card, Failure, Job, Kept, Render};
use powerwhittle_bug_report::hint::HoverHint;
use powerwhittle_bug_report::logs;
use powerwhittle_final_render::grid::Grid;
use powerwhittle_final_render::look::{Background, Finish, Light, Lighting, Size, Stock, shine};
use powerwhittle_final_render::picture::Picture;
use powerwhittle_final_render::scene::Scene;
use powerwhittle_final_render::source::{self, Note, Plan, Preview, Source};
use powerwhittle_final_render::warm_up::Quality;
use powerwhittle_i18n::tr;
use std::sync::Arc;

mod panel;
mod turntable;
#[cfg(test)]
pub(super) use turntable::Spinning;

/// The window's own picture is no bigger than this, pixels, so it warms up in a moment.
const LIVE_MOST: (u32, u32) = (1280, 960);
/// The room for it is measured in steps this big, pixels, so a window resized by a hair
/// does not start it again.
const LIVE_STEP: f32 = 32.0;
/// How often the window looks again while a picture is being made, seconds.
const LOOK_AGAIN: f64 = 0.05;

/// What the picture is of and how it looks: the window's settings, kept while the app runs.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Settings {
    pub source: Source,
    pub quality: Quality,
    /// `None`: the job's own material (Job Setup's).
    pub stock: Option<Stock>,
    pub finish: Finish,
    pub lighting: Lighting,
    /// The light moved round with its dial: azimuth and elevation, degrees. `None`: where
    /// `lighting` has it.
    pub sun: Option<(f64, f64)>,
    pub background: Background,
    pub size: Size,
}

impl Settings {
    pub(super) fn light(&self) -> Light {
        let light = self.lighting.light();
        match self.sun {
            Some((azimuth, elevation)) => light.aimed(azimuth, elevation),
            None => light,
        }
    }
}

/// What the material drawn was made from: when any of it changes, it is made again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Drawn {
    source: Source,
    revision: u64,
    preview: u64,
    cells: usize,
}

/// Everything a picture is made from: when any of it changes, the window's picture is made
/// again.
#[derive(Clone, Debug, PartialEq)]
struct Asked {
    drawn: Drawn,
    settings: Settings,
    stock: Stock,
    pub(super) camera: (view3d::Orbit, view3d::Framing),
    width: u32,
    height: u32,
    quality: Quality,
}

/// The window's state while the app runs.
#[derive(Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "separate facts of the window: open, More settings open, previewing, held, closing"
)]
pub(super) struct FinalRendering {
    pub(super) open: bool,
    /// The window's graphics card, when the app draws with one.
    pub(super) card: Option<Card>,
    pub(super) settings: Settings,
    /// More settings is open.
    more: bool,
    /// The camera: the 3D view's when the window opened, then turned and zoomed in the
    /// window; and the 3D view's picture area it frames as.
    pub(super) camera: Option<(view3d::Orbit, view3d::Framing, egui::Rect)>,
    kept: Arc<Kept>,
    /// The material drawn, as the card takes it, and what it was made from.
    drawn: Option<(Drawn, Arc<Material>, Arc<Grid>)>,
    /// The window's picture being made, and what it is made from.
    live: Option<(Asked, Render)>,
    /// The picture showing, and its texture.
    pub(super) shown: Option<(Arc<Picture>, egui::TextureHandle)>,
    /// A picture being made to save, and where.
    pub(super) saving: Option<(Render, std::path::PathBuf, (u32, u32))>,
    /// The preview asked for As carved has not come back yet.
    previewing: bool,
    /// Where the picture went last frame, points.
    area: Option<egui::Rect>,
    /// The picture or the light dial is held: pictures are drafts till it is let go.
    held: bool,
    /// What the last save said: the words, and whether it failed.
    pub(super) said: Option<(String, bool)>,
    /// The turntable: its settings, and the one being made.
    pub(super) turning: turntable::Turning,
    /// The window was closed while a picture was being made: asking whether to stop it.
    pub(super) closing: bool,
}

impl FinalRendering {
    /// The window's graphics card: none in the headless tests, or on a computer the 3D view
    /// draws without one.
    pub(crate) fn set_card(&mut self, card: Card) {
        self.card = Some(card);
    }

    /// Whether the window's picture is being made, or has been.
    #[cfg(test)]
    pub(super) fn making(&self) -> bool {
        self.live.is_some()
    }

    /// The foot line, red when something is in the way: what is in the way first, then what
    /// the last save said, then what the picture is waiting for.
    fn foot(
        &self,
        refusal: Option<String>,
        failed: Option<&Failure>,
        waiting: bool,
        plan: Plan,
    ) -> Option<(String, bool)> {
        let unfinished = self.shown.as_ref().is_some_and(|(p, _)| p.unfinished);
        refusal
            .map(|r| (r, true))
            .or_else(|| failed.map(|f| (failure_words(f), true)))
            .or_else(|| self.said.clone())
            .or_else(|| waiting.then(|| (tr!("final-rendering-preview-first"), false)))
            .or_else(|| {
                (plan.note == Some(Note::NoToolpaths))
                    .then(|| (tr!("final-rendering-no-toolpaths"), false))
            })
            .or_else(|| unfinished.then(|| (tr!("final-rendering-not-finished"), false)))
    }

    /// Everything being made stops, and the material drawn goes (the window closed). A
    /// turntable carries on to save the frames it finished: it was cancelled when asked.
    fn put_away(&mut self) {
        (self.live, self.saving, self.drawn, self.camera) = (None, None, None, None);
        (self.previewing, self.held, self.area, self.closing) = (false, false, None, false);
    }
}

/// `stock`'s stand-in among Final Rendering's materials: the job's material picked in Job
/// Setup (found by its colour), or its own colour.
pub(super) fn stock_of(colour: [u8; 3]) -> Stock {
    use cmd_materials::Material as M;
    match M::of(colour) {
        M::Pine => Stock::Pine,
        M::Maple => Stock::Maple,
        M::BirchPlywood => Stock::BirchPlywood,
        M::Oak => Stock::Oak,
        M::Cedar => Stock::Cedar,
        M::Cherry => Stock::Cherry,
        M::Mahogany => Stock::Mahogany,
        M::Walnut => Stock::Walnut,
        M::Mdf => Stock::Mdf,
        M::HduFoam => Stock::HduFoam,
        M::HdpeWhite => Stock::PlasticWhite,
        M::AcrylicBlack => Stock::AcrylicBlack,
        M::Aluminium => Stock::Aluminium,
        M::Brass => Stock::Brass,
        M::Custom => Stock::Custom(colour),
    }
}

impl CutCraftApp {
    /// Opens Final Rendering, framed as the 3D view is now.
    pub(super) fn open_final_rendering(&mut self) {
        logs::step("Final Rendering opened");
        let fit = (self.drawn_3d.fit()).unwrap_or_else(|| {
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0))
        });
        let fr = &mut self.final_rendering;
        fr.camera = Some((self.orbit, self.framing, fit));
        (fr.open, fr.said) = (true, None);
    }

    /// A stamp of what a preview of `ids` cuts: the job, which toolpaths, and each of the
    /// job's toolpaths (both sides) as they are now. A preview whose stamp is not the one
    /// asked for is out of date.
    pub(super) fn preview_stamp(&self, ids: &[EntityId]) -> u64 {
        use std::hash::{Hash as _, Hasher as _};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        format!("{:?}", self.doc.job).hash(&mut hasher);
        let mut ids = ids.to_vec();
        ids.sort_unstable();
        ids.hash(&mut hasher);
        let both = (self.doc.toolpaths.iter()).chain(self.doc.other_side.toolpaths.iter());
        for (id, toolpath) in both {
            id.hash(&mut hasher);
            super::background::fingerprint(toolpath).hash(&mut hasher);
        }
        hasher.finish()
    }

    /// The toolpaths As carved shows: those ticked in the Toolpath List.
    fn shown_toolpaths(&self) -> Vec<EntityId> {
        (self.doc.toolpaths.iter())
            .filter(|(_, t)| t.visible)
            .map(|(&id, _)| id)
            .collect()
    }

    /// What to draw now, and whether the preview is made again first.
    pub(super) fn final_rendering_plan(&self) -> Plan {
        let shown = self.shown_toolpaths();
        let preview = match (&self.preview.material, self.preview.stamp) {
            (None, _) => Preview::None,
            (Some(_), Some(stamp)) if stamp == self.preview_stamp(&shown) => Preview::UpToDate,
            (Some(_), _) => Preview::OutOfDate,
        };
        source::plan(self.final_rendering.settings.source, shown.len(), preview)
    }

    /// Why nothing can be drawn now, if something is in the way.
    pub(super) fn final_rendering_refusal(&self) -> Option<String> {
        if self.final_rendering.card.is_none() {
            return Some(tr!("final-rendering-no-card"));
        }
        if self.doc.job.rotary.is_some() && self.display.auto_wrapping {
            return Some(tr!("final-rendering-wrapped"));
        }
        None
    }

    /// The material to draw, made again when what it is made from has changed.
    fn final_rendering_material(&mut self, source: Source) -> (Arc<Material>, Arc<Grid>) {
        let drawn = Drawn {
            source,
            revision: self.history.revision(),
            preview: self.preview.generation,
            cells: self.options.performance.still_cells(),
        };
        if let Some((kept, material, grid)) = &self.final_rendering.drawn
            && *kept == drawn
        {
            return (Arc::clone(material), Arc::clone(grid));
        }
        let material = match source {
            Source::AsCarved => self.fine_surface(),
            Source::AsDesigned => {
                let mut model = self.fine_model();
                self.components_painted(&mut model);
                model
            }
        };
        let grid = Arc::new(view3d::render_view::grid_of(&material));
        let material = Arc::new(material);
        self.final_rendering.drawn = Some((drawn, Arc::clone(&material), Arc::clone(&grid)));
        (material, grid)
    }

    /// The job a picture `width` x `height` is made from, at `quality`.
    fn final_rendering_job(
        &mut self,
        source: Source,
        (width, height): (u32, u32),
        quality: Quality,
    ) -> Option<(Asked, Job)> {
        let (orbit, framing, fit) = self.final_rendering.camera?;
        let (material, grid) = self.final_rendering_material(source);
        let fr = &self.final_rendering;
        let stock = (fr.settings.stock).unwrap_or_else(|| stock_of(self.doc.job.colour));
        let scene = Scene {
            view: view3d::render_view::render_view(&material, orbit, framing, fit),
            light: fr.settings.light(),
            stock,
            shine: shine(stock, fr.settings.finish),
            cell: grid.cell,
            painted: !grid.paint.is_empty(),
        };
        let asked = Asked {
            drawn: fr.drawn.as_ref()?.0,
            settings: fr.settings,
            stock,
            camera: (orbit, framing),
            width,
            height,
            quality,
        };
        let job = Job {
            grid,
            kept: Arc::clone(&fr.kept),
            scene,
            width,
            height,
            quality,
            background: fr.settings.background,
            exposure: 1.0,
            seed: 0,
        };
        Some((asked, job))
    }

    /// The window's picture: the size that fits the room it had last frame, a draft while
    /// something is held.
    fn live_size(&self, pixels_per_point: f32) -> Option<(u32, u32)> {
        let area = self.final_rendering.area?;
        let room = |points: f32, most: u32| {
            let pixels = (points * pixels_per_point / LIVE_STEP).floor() * LIVE_STEP;
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "pixels"
            )]
            let pixels = pixels.max(0.0) as u32;
            pixels.min(most)
        };
        let (w, h) = (
            room(area.width(), LIVE_MOST.0),
            room(area.height(), LIVE_MOST.1),
        );
        (w >= 16 && h >= 16).then(|| self.final_rendering.settings.size.fitted(w, h))
    }

    /// Starts the window's picture again when what it is made from has changed.
    fn keep_live_picture(&mut self, plan: Plan, pixels_per_point: f32) {
        let Some(size) = self.live_size(pixels_per_point) else {
            return;
        };
        let fr = &self.final_rendering;
        let quality = if fr.held {
            Quality::Draft
        } else {
            fr.settings.quality
        };
        let Some(card) = fr.card.clone() else {
            return;
        };
        let Some((asked, job)) = self.final_rendering_job(plan.source, size, quality) else {
            return;
        };
        let fr = &mut self.final_rendering;
        if fr.live.as_ref().is_some_and(|(a, _)| *a == asked) {
            return;
        }
        // the one being made stops (its thread lets the card go within a batch) before the
        // next starts
        if let Some((_, old)) = fr.live.take() {
            old.cancel();
        }
        fr.live = Some((asked, Render::start(card, job, false)));
    }

    /// A finished picture shown in the window.
    fn show_picture(&mut self, ctx: &egui::Context, picture: Arc<Picture>) {
        let image = egui::ColorImage::from_rgba_unmultiplied(
            [picture.width as usize, picture.height as usize],
            &picture.rgba,
        );
        let texture = ctx.load_texture("final rendering", image, egui::TextureOptions::LINEAR);
        self.final_rendering.shown = Some((picture, texture));
    }

    /// Save PNG: where, then the picture made at full size.
    fn save_final_rendering(&mut self, plan: Plan) {
        logs::step("Final Rendering: Save PNG");
        let Some(path) = filtered_dialog(Dialog::SaveShadedImage, &self.registry)
            .set_file_name("final-rendering.png")
            .save_file()
        else {
            return;
        };
        self.save_final_rendering_as(plan, path);
    }

    /// The picture made at full size and saved as `path`.
    pub(super) fn save_final_rendering_as(&mut self, plan: Plan, path: std::path::PathBuf) {
        let size = self.final_rendering.settings.size.pixels();
        let quality = self.final_rendering.settings.quality;
        let Some(card) = self.final_rendering.card.clone() else {
            return;
        };
        let Some((_, job)) = self.final_rendering_job(plan.source, size, quality) else {
            return;
        };
        let fr = &mut self.final_rendering;
        // one picture on the card at a time: the window's stops, and starts again after
        if let Some((_, old)) = fr.live.take() {
            old.cancel();
        }
        fr.said = None;
        fr.saving = Some((Render::start(card, job, true), path, size));
    }

    /// A picture made to save, written once it is done.
    fn finish_saving(&mut self, ctx: &egui::Context) {
        let Some((render, path, _)) = &self.final_rendering.saving else {
            return;
        };
        let state = render.state();
        if !state.over {
            return;
        }
        let path = path.clone();
        self.final_rendering.saving = None;
        let shown = path.display().to_string();
        let said = match (state.picture, state.failed) {
            (Some(picture), _) => {
                let written = picture
                    .png()
                    .and_then(|png| std::fs::write(&path, png).map_err(|e| e.to_string()));
                match written {
                    Ok(()) => {
                        log::info!("Final Rendering saved as {shown}");
                        self.show_picture(ctx, Arc::clone(&picture));
                        if picture.unfinished {
                            (tr!("final-rendering-not-finished"), false)
                        } else {
                            (tr!("final-rendering-saved", path = shown), false)
                        }
                    }
                    Err(error) => {
                        log::error!("Final Rendering could not be saved as {shown}: {error}");
                        (
                            tr!("final-rendering-save-failed", path = shown, error = error),
                            true,
                        )
                    }
                }
            }
            (None, Some(failure)) => (failure_words(&failure), true),
            (None, None) => return,
        };
        self.status.set_message(&said.0);
        self.final_rendering.said = Some(said);
    }

    /// The Final Rendering window, while it is open.
    pub(super) fn final_rendering_window(&mut self, ctx: &egui::Context) {
        // a turntable saves its finished frames even after the window closed
        self.finish_turntable();
        if self.final_rendering.turning.spinning.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(LOOK_AGAIN));
        }
        if !self.final_rendering.open {
            if self.final_rendering.camera.is_some() {
                self.final_rendering.put_away();
            }
            return;
        }
        let refusal = self.final_rendering_refusal();
        let plan = self.final_rendering_plan();
        let busy = self.busy.is_some();
        if !busy {
            self.final_rendering.previewing = false;
        }
        if refusal.is_none() && plan.preview_first && !busy && !self.final_rendering.previewing {
            // the preview made again from the toolpaths shown, the other side too
            let shown = self.shown_toolpaths();
            self.final_rendering.previewing = true;
            self.preview_fresh(&shown, |app| app.preview_other_side(true));
        }
        let waiting = plan.preview_first || self.busy.is_some();
        let making = self.final_rendering.saving.is_some()
            || self.final_rendering.turning.spinning.is_some();
        if refusal.is_none() && !waiting && !making {
            self.keep_live_picture(plan, ctx.pixels_per_point());
        }
        self.finish_saving(ctx);
        let can_save = refusal.is_none()
            && !waiting
            && self.final_rendering.saving.is_none()
            && self.final_rendering.turning.spinning.is_none();
        let turn_shown = self.turntable_shown(can_save);
        let live = self.final_rendering.live.as_ref().map(|(_, r)| r.state());
        if let Some(state) = &live
            && let Some(picture) = &state.picture
            && !self
                .final_rendering
                .shown
                .as_ref()
                .is_some_and(|(p, _)| Arc::ptr_eq(p, picture))
        {
            self.show_picture(ctx, Arc::clone(picture));
        }
        let fr = &self.final_rendering;
        let warming = live.as_ref().filter(|s| !s.over).map(|s| s.done);
        let saving = fr
            .saving
            .as_ref()
            .map(|(r, _, (w, h))| (*w, *h, r.state().done));
        if warming.is_some() || saving.is_some() || waiting {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(LOOK_AGAIN));
        }
        let failed = live.as_ref().and_then(|s| s.failed.clone());
        let foot = fr.foot(refusal, failed.as_ref(), waiting, plan);
        let shown = panel::Shown {
            picture: self.final_rendering.shown.as_ref(),
            warming,
            saving,
            foot,
            job_material: job_material_name(self.doc.job.colour),
            can_save,
        };
        let (mut open, mut settings, mut more) = (true, fr.settings, fr.more);
        let mut turning = std::mem::take(&mut self.final_rendering.turning);
        let size = super::settings::compact_dialog_size(ctx, egui::vec2(40.0, 30.0));
        let (mut asked, mut turn_asked) = (None, None);
        powerwhittle_bug_report::dialog_with_panels(
            ctx,
            egui::Id::unique("final_rendering"),
            &tr!("final-rendering-title"),
            size,
            &mut open,
            |ui| {
                let turntable = |ui: &mut egui::Ui| {
                    turn_asked = turntable::section(ui, &mut turning, &turn_shown);
                };
                asked = Some(panel::show(ui, &mut settings, &mut more, &shown, turntable));
            },
        );
        let fr = &mut self.final_rendering;
        (fr.settings, fr.more, fr.turning) = (settings, more, turning);
        // closed while a picture is being made: asked first
        let making = fr.saving.is_some() || fr.turning.spinning.is_some();
        if !open && making {
            fr.closing = true;
        } else {
            fr.open = open;
        }
        self.final_rendering_closing(ctx);
        if let Some(ask) = turn_asked {
            self.turntable_asked(ask, plan);
        }
        let Some(answer) = asked else {
            return;
        };
        let fr = &mut self.final_rendering;
        (fr.area, fr.held) = (Some(answer.area), answer.held);
        for ask in answer.asks {
            self.final_rendering_asked(ask, plan);
        }
    }

    /// Asks, when the window was closed while a picture or turntable was being made, whether
    /// to stop it: Stop and close throws away the picture, or cancels the turntable (its
    /// finished frames are still saved).
    fn final_rendering_closing(&mut self, ctx: &egui::Context) {
        let fr = &mut self.final_rendering;
        let making = fr.saving.is_some() || fr.turning.spinning.is_some();
        if !fr.closing || !making {
            fr.closing = false;
            return;
        }
        let detail = match &fr.turning.spinning {
            Some(spinning) => {
                let (done, count) = spinning.frames();
                tr!(
                    "final-rendering-close-busy-turntable",
                    done = done,
                    count = count
                )
            }
            None => tr!("final-rendering-close-busy-picture"),
        };
        let mut answer = None;
        let modal = egui::Modal::new(egui::Id::unique("final_rendering_closing")).show(ctx, |ui| {
            ui.set_width(ui.spacing().interact_size.x * 9.0);
            ui.heading(tr!("final-rendering-close-busy"));
            ui.label(detail);
            ui.separator();
            ui.horizontal(|ui| {
                if ui
                    .add(super::chrome::primary(
                        ui,
                        tr!("final-rendering-keep-making"),
                    ))
                    .on_hover_hint(tr!("final-rendering-keep-making.tooltip"))
                    .clicked()
                {
                    answer = Some(false);
                }
                if ui
                    .button(tr!("final-rendering-close-anyway"))
                    .on_hover_hint(tr!("final-rendering-close-anyway.tooltip"))
                    .clicked()
                {
                    answer = Some(true);
                }
            });
        });
        if modal.should_close() && answer.is_none() {
            answer = Some(false);
        }
        let Some(close) = answer else {
            return;
        };
        fr.closing = false;
        if close {
            logs::step("Final Rendering: Stop and close");
            if let Some(spinning) = &fr.turning.spinning {
                spinning.cancel();
            }
            fr.saving = None;
            fr.open = false;
        } else {
            logs::step("Final Rendering: Keep making it");
        }
    }

    fn final_rendering_asked(&mut self, ask: panel::Ask, plan: Plan) {
        if ask == panel::Ask::Save {
            self.save_final_rendering(plan);
            return;
        }
        let fr = &mut self.final_rendering;
        match ask {
            panel::Ask::Save => {}
            panel::Ask::Stop => {
                logs::step("Final Rendering: Stop");
                if let Some((render, ..)) = &fr.saving {
                    render.stop();
                } else if let Some((_, render)) = &fr.live {
                    render.stop();
                }
            }
            panel::Ask::TryAgain => {
                logs::step("Final Rendering: Try again");
                (fr.live, fr.said, fr.drawn) = (None, None, None);
                fr.kept = Arc::default();
            }
            panel::Ask::Turn(by) => {
                if let Some((orbit, _, fit)) = &mut fr.camera {
                    *orbit = orbit.dragged_by(by, fit.size(), view3d::Rotation::Turntable);
                }
            }
            panel::Ask::Zoom(factor) => {
                if let Some((_, framing, _)) = &mut fr.camera {
                    framing.zoom = (framing.zoom * factor).clamp(0.05, 50.0);
                }
            }
        }
    }
}

/// The job's own material as More settings names it: Job Setup's, or the job's colour.
fn job_material_name(colour: [u8; 3]) -> String {
    match stock_of(colour) {
        Stock::Custom(_) => tr!("final-rendering-job-colour"),
        own => tr!(
            "final-rendering-job-material",
            name = panel::stock_name(own)
        ),
    }
}

/// What the user is told when a picture could not be made.
fn failure_words(failure: &Failure) -> String {
    match failure {
        Failure::CardTooSmall => tr!("final-rendering-card-too-small"),
        Failure::TooBig => tr!("final-rendering-too-big"),
        Failure::Lost(error) => tr!("final-rendering-lost", error = error.clone()),
    }
}

#[cfg(test)]
mod tests;
