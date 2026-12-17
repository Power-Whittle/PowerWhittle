//! Final Rendering's turntable: the piece turning (a full turn, or a swing either side of the
//! view), from the window's camera, each frame made on the card as a still is and saved as a
//! looping GIF, numbered PNG frames, or both ([`crate::final_render::turntable`]).
//!
//! The light keeps its place beside the camera, as a lamp in a room does while the piece
//! turns under it, so the shadows move over the piece the way a real turntable shows them.

use super::super::{CutCraftApp, Dialog, filtered_dialog, view3d};
use super::Plan;
use crate::final_render::Job;
use crate::final_render::turntable::{Output, Problem, Progress, Saved, Turntable};
use eframe::egui;
use powerwhittle_bug_report::hint::HoverHint;
use powerwhittle_bug_report::logs;
use powerwhittle_bug_report::number::Number;
use powerwhittle_core::eta::{Estimate, Estimator};
use powerwhittle_final_render::look::Light;
use powerwhittle_final_render::scene::View;
use powerwhittle_final_render::turntable::{self, LENGTHS, RATES, SWINGS, Settings, Turn};
use powerwhittle_i18n::tr;
use std::path::{Path, PathBuf};
use std::time::Instant;

/// The turntable's part of the window, kept while the app runs.
#[derive(Default)]
pub(in crate::app) struct Turning {
    pub(in crate::app) settings: Settings,
    /// The section is open.
    open: bool,
    /// Its own settings are open.
    more: bool,
    /// The turntable being made.
    pub(in crate::app) spinning: Option<Spinning>,
}

/// A turntable being made, and how long it has taken.
pub(in crate::app) struct Spinning {
    turntable: Turntable,
    started: Instant,
    estimator: Estimator,
}

impl Spinning {
    /// A turntable of `count` frames that never starts: for tests of the window, with no card.
    #[cfg(test)]
    pub(in crate::app) fn waiting(count: usize) -> Self {
        Self {
            turntable: Turntable::waiting(count),
            started: Instant::now(),
            estimator: Estimator::new(None),
        }
    }

    /// Where it is, and the time so far and left.
    fn now(&mut self) -> (Progress, String) {
        let progress = self.turntable.progress();
        let elapsed = self.started.elapsed();
        let estimate: Estimate = self
            .estimator
            .update(elapsed.as_secs_f64(), Some(f64::from(progress.share())));
        (progress, crate::busy::time_line(elapsed, estimate))
    }

    /// Stops now: the frame being made is dropped, the finished ones kept.
    pub(in crate::app) fn cancel(&self) {
        self.turntable.cancel();
    }

    /// Frames finished, of how many.
    pub(in crate::app) fn frames(&self) -> (usize, usize) {
        let p = self.turntable.progress();
        (p.finished, p.count)
    }
}

/// What was pressed in the turntable's section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ask {
    Save,
    Cancel,
}

/// What the section shows this frame.
pub(super) struct Shown {
    /// Being made: where it is, and the time line.
    pub busy: Option<(Progress, String)>,
    pub can_save: bool,
    /// The saved picture's size, pixels.
    pub size: (u32, u32),
}

/// Each frame's camera: `orbit` spun about `axis` by each of `angles`, degrees.
pub(super) fn frame_orbits(
    orbit: view3d::Orbit,
    axis: powerwhittle_core::glam::DVec3,
    angles: &[f64],
) -> Vec<view3d::Orbit> {
    // a turn of `angle` degrees: one second at `angle` degrees a second
    (angles.iter())
        .map(|&angle| orbit.spun_about(axis, 1.0, angle))
        .collect()
}

/// `light` as it was beside the camera of `from`, put in the same place beside the camera of
/// `to`.
pub(super) fn light_beside_camera(light: Light, from: &View, to: &View) -> Light {
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let towards = light.towards();
    let along = [
        dot(towards, from.right),
        dot(towards, from.up),
        dot(towards, from.forward),
    ];
    let moved = std::array::from_fn(|i| {
        along[0] * to.right[i] + along[1] * to.up[i] + along[2] * to.forward[i]
    });
    light.pointing(moved)
}

/// Where a turntable goes: the GIF picked, the folder picked, or with both a folder named
/// for the GIF beside it.
pub(super) fn output(gif: Option<PathBuf>, folder: Option<PathBuf>, fps: u32) -> Output {
    let stem = gif.as_deref().and_then(Path::file_stem).map_or_else(
        || "final-rendering".to_owned(),
        |s| s.to_string_lossy().into_owned(),
    );
    let frames = match (&gif, folder) {
        (Some(gif), Some(_)) => Some(gif.with_file_name(format!("{stem}_frames"))),
        (_, folder) => folder,
    };
    Output {
        gif,
        frames,
        stem,
        fps,
    }
}

/// What the user is told when a turntable is over.
pub(super) fn said(over: &Result<Saved, Problem>) -> (String, bool) {
    let saved = match over {
        Ok(saved) => saved,
        Err(Problem::Card(failure)) => return (super::failure_words(failure), true),
        Err(Problem::File(error)) => {
            return (
                tr!("final-rendering-turn-failed", error = error.clone()),
                true,
            );
        }
    };
    let path = (saved.gif.as_ref().or(saved.frames.as_ref()))
        .map_or_else(String::new, |p| p.display().to_string());
    if saved.kept == 0 {
        (tr!("final-rendering-turn-nothing"), false)
    } else if saved.cancelled {
        (
            tr!(
                "final-rendering-turn-cancelled",
                kept = saved.kept,
                count = saved.count,
                path = path
            ),
            false,
        )
    } else if saved.unfinished {
        (tr!("final-rendering-turn-not-finished", path = path), false)
    } else {
        (tr!("final-rendering-turn-saved", path = path), false)
    }
}

/// The turntable section: its basics on the first line, the rest in Turntable settings.
pub(super) fn section(ui: &mut egui::Ui, turning: &mut Turning, shown: &Shown) -> Option<Ask> {
    let mut ask = None;
    let header = egui::CollapsingHeader::new(tr!("final-rendering-turntable"))
        .id_salt("final_rendering_turntable")
        .open(Some(turning.open))
        .show(ui, |ui| {
            ask = basics(ui, &mut turning.settings, shown);
            let more = egui::CollapsingHeader::new(tr!("final-rendering-turn-more"))
                .id_salt("final_rendering_turntable_more")
                .open(Some(turning.more))
                .show(ui, |ui| details(ui, &mut turning.settings));
            let more = more.header_response;
            if more.clicked() {
                turning.more = !turning.more;
            }
            more.on_hover_hint(tr!("final-rendering-turn-more.tooltip"));
        });
    let header = header.header_response;
    if header.clicked() {
        turning.open = !turning.open;
    }
    header.on_hover_hint(tr!("final-rendering-turntable.tooltip"));
    ask
}

fn basics(ui: &mut egui::Ui, settings: &mut Settings, shown: &Shown) -> Option<Ask> {
    let mut ask = None;
    let idle = shown.busy.is_none();
    ui.horizontal_wrapped(|ui| {
        ui.add_enabled_ui(idle, |ui| {
            ui.label(tr!("final-rendering-turn"))
                .on_hover_hint(tr!("final-rendering-turn.tooltip"));
            for (turn, key) in [
                (Turn::Full, "final-rendering-turn-full"),
                (Turn::Swing, "final-rendering-turn-swing"),
            ] {
                ui.selectable_value(&mut settings.turn, turn, tr!(key))
                    .on_hover_hint(tr!(&format!("{key}.tooltip")));
            }
            ui.separator();
            let name = tr!("final-rendering-turn-length");
            ui.label(&name)
                .on_hover_hint(tr!("final-rendering-turn-length.tooltip"));
            ui.add(
                Number::new(&mut settings.seconds)
                    .range(LENGTHS)
                    .speed(0.1)
                    .max_decimals(1)
                    .suffix(" s")
                    .name(name),
            );
            ui.separator();
            ui.checkbox(&mut settings.gif, tr!("final-rendering-turn-gif"))
                .on_hover_hint(tr!("final-rendering-turn-gif.tooltip"));
            ui.checkbox(&mut settings.frames, tr!("final-rendering-turn-frames"))
                .on_hover_hint(tr!("final-rendering-turn-frames.tooltip"));
            ui.separator();
            let key = match (settings.gif, settings.frames) {
                (true, true) => "final-rendering-turn-save-both",
                (false, true) => "final-rendering-turn-save-frames",
                _ => "final-rendering-turn-save-gif",
            };
            let any = settings.gif || settings.frames;
            let save = ui
                .add_enabled(shown.can_save && any, egui::Button::new(tr!(key)))
                .on_hover_hint(tr!(&format!("{key}.tooltip")))
                .on_disabled_hover_text(if any {
                    tr!(&format!("{key}.tooltip"))
                } else {
                    tr!("final-rendering-turn-pick")
                });
            if save.clicked() {
                ask = Some(Ask::Save);
            }
        });
    });
    if let Some((progress, time)) = &shown.busy {
        ui.horizontal_wrapped(|ui| {
            let words = if progress.gif {
                tr!("final-rendering-turn-making-gif", count = progress.finished)
            } else {
                tr!(
                    "final-rendering-turn-progress",
                    frame = (progress.finished + 1).min(progress.count),
                    count = progress.count
                )
            };
            ui.add(
                egui::ProgressBar::new(progress.share())
                    .text(words)
                    .desired_width(ui.spacing().interact_size.x * 6.0),
            );
            ui.label(time);
            if !progress.gif
                && ui
                    .button(tr!("final-rendering-turn-cancel"))
                    .on_hover_hint(tr!("final-rendering-turn-cancel.tooltip"))
                    .clicked()
            {
                ask = Some(Ask::Cancel);
            }
        });
    } else {
        let (width, height) = shown.size;
        ui.weak(tr!(
            "final-rendering-turn-count",
            frames = settings.count(),
            width = width,
            height = height
        ));
    }
    ask
}

fn details(ui: &mut egui::Ui, settings: &mut Settings) {
    egui::Grid::new("final_rendering_turntable_details")
        .num_columns(2)
        .show(ui, |ui| {
            let name = tr!("final-rendering-turn-fps");
            ui.label(&name)
                .on_hover_hint(tr!("final-rendering-turn-fps.tooltip"));
            ui.horizontal(|ui| {
                let mut fps = settings.fps();
                let changed = ui
                    .add(Number::new(&mut fps).range(RATES).speed(0.2).name(name))
                    .changed();
                if changed {
                    settings.fps = Some(fps);
                }
                if ui
                    .add_enabled(
                        settings.fps.is_some(),
                        egui::Button::new(tr!("final-rendering-turn-usual")),
                    )
                    .on_hover_hint(tr!("final-rendering-turn-usual.tooltip"))
                    .clicked()
                {
                    settings.fps = None;
                }
            });
            ui.end_row();
            let name = tr!("final-rendering-turn-swing-width");
            ui.label(&name)
                .on_hover_hint(tr!("final-rendering-turn-swing-width.tooltip"));
            ui.add_enabled(
                settings.turn == Turn::Swing,
                Number::new(&mut settings.swing)
                    .range(SWINGS)
                    .speed(0.5)
                    .max_decimals(0)
                    .suffix("°")
                    .name(name),
            );
            ui.end_row();
        });
}

impl CutCraftApp {
    /// What the turntable section shows this frame, and its result once it is over.
    pub(super) fn turntable_shown(&mut self, can_save: bool) -> Shown {
        let busy = (self.final_rendering.turning.spinning.as_mut()).map(Spinning::now);
        Shown {
            busy,
            can_save,
            size: self.final_rendering.settings.size.pixels(),
        }
    }

    /// A turntable over: what it left said, and the window's picture made again.
    pub(super) fn finish_turntable(&mut self) {
        let fr = &mut self.final_rendering;
        let Some(spinning) = &fr.turning.spinning else {
            return;
        };
        let Some(over) = spinning.turntable.progress().over else {
            return;
        };
        fr.turning.spinning = None;
        let said = said(&over);
        self.status.set_message(&said.0);
        self.final_rendering.said = Some(said);
    }

    /// The turntable section's ask.
    pub(super) fn turntable_asked(&mut self, ask: Ask, plan: Plan) {
        match ask {
            Ask::Cancel => {
                logs::step("Final Rendering: Cancel turntable");
                if let Some(spinning) = &self.final_rendering.turning.spinning {
                    spinning.cancel();
                }
            }
            Ask::Save => self.save_turntable(plan),
        }
    }

    /// Asks where the GIF or frames go, then makes them.
    fn save_turntable(&mut self, plan: Plan) {
        let settings = self.final_rendering.turning.settings;
        logs::step(match (settings.gif, settings.frames) {
            (true, true) => "Final Rendering: Save GIF and frames",
            (false, true) => "Final Rendering: Save PNG frames",
            _ => "Final Rendering: Save GIF",
        });
        let gif = if settings.gif {
            let Some(path) = filtered_dialog(Dialog::SaveTurntableGif, &self.registry)
                .set_file_name("final-rendering.gif")
                .save_file()
            else {
                return;
            };
            Some(path)
        } else {
            None
        };
        let folder = match (&gif, settings.frames) {
            // beside the GIF: `output` names it
            (Some(gif), true) => gif.parent().map(Path::to_path_buf),
            (None, true) => {
                let Some(folder) = super::super::dialogs::file_dialog().pick_folder() else {
                    return;
                };
                Some(folder)
            }
            (_, false) => None,
        };
        let output = output(gif, folder, settings.fps());
        self.save_turntable_as(plan, output);
    }

    /// Makes the turntable and saves it as `output` says.
    pub(in crate::app) fn save_turntable_as(&mut self, plan: Plan, output: Output) {
        let Some(card) = self.final_rendering.card.clone() else {
            return;
        };
        let Some(jobs) = self.turntable_jobs(plan) else {
            return;
        };
        let fr = &mut self.final_rendering;
        // one picture on the card at a time: the window's stops, and starts again after
        if let Some((_, old)) = fr.live.take() {
            old.cancel();
        }
        fr.said = None;
        fr.turning.spinning = Some(Spinning {
            turntable: Turntable::start(card, jobs, output),
            started: Instant::now(),
            estimator: Estimator::new(None),
        });
    }

    /// One job a frame, each turned from the window's camera, its light beside the camera and
    /// its own seed.
    fn turntable_jobs(&mut self, plan: Plan) -> Option<Vec<Job>> {
        let size = self.final_rendering.settings.size.pixels();
        let quality = self.final_rendering.settings.quality;
        let (_, base) = self.final_rendering_job(plan.source, size, quality)?;
        let (orbit, framing, fit) = self.final_rendering.camera?;
        let (material, _) = self.final_rendering_material(plan.source);
        let axis = view3d::Orbit::spin_axis(
            (self.doc.job.rotary)
                .filter(|_| self.display.auto_wrapping)
                .map(|r| r.along),
        );
        let settings = self.final_rendering.turning.settings;
        let orbits = frame_orbits(orbit, axis, &settings.angles());
        let jobs = (orbits.into_iter().enumerate())
            .map(|(i, orbit)| {
                let view = view3d::render_view::render_view(&material, orbit, framing, fit);
                let mut job = base.clone();
                job.scene.light = light_beside_camera(base.scene.light, &base.scene.view, &view);
                job.scene.view = view;
                job.seed = turntable::seed(i);
                job
            })
            .collect();
        Some(jobs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use powerwhittle_core::glam::DVec3;
    use powerwhittle_final_render::look::Lighting;

    #[test]
    fn a_flat_job_turns_about_its_vertical_and_a_wrapped_rotary_one_round_its_axis() {
        use powerwhittle_core::document::Along;
        assert_eq!(view3d::Orbit::spin_axis(None), DVec3::Z);
        assert_eq!(view3d::Orbit::spin_axis(Some(Along::X)), DVec3::X);
        assert_eq!(view3d::Orbit::spin_axis(Some(Along::Y)), DVec3::Y);
    }

    #[test]
    fn each_frame_s_camera_is_the_view_s_turned_by_its_angle() {
        let orbit = view3d::Orbit::default();
        let orbits = frame_orbits(orbit, DVec3::Z, &[0.0, 90.0, 180.0]);
        assert!(
            (orbits[0].yaw - orbit.yaw).abs() < 1e-12 && orbits[0].pitch == orbit.pitch,
            "the first frame is the view in the window"
        );
        let step = |a: &view3d::Orbit, b: &view3d::Orbit| {
            (b.yaw - a.yaw)
                .rem_euclid(std::f64::consts::TAU)
                .to_degrees()
        };
        assert!((step(&orbits[0], &orbits[1]) - 90.0).abs() < 1e-9);
        assert!((step(&orbits[1], &orbits[2]) - 90.0).abs() < 1e-9);
        assert_eq!(orbits[2].pitch, orbit.pitch, "the tilt is kept");
    }

    fn view(right: [f64; 3], up: [f64; 3], forward: [f64; 3]) -> View {
        View {
            middle: [0.0; 3],
            radius: 1.0,
            right,
            up,
            forward,
            half: 1.0,
            pan: [0.0; 2],
            eye: None,
        }
    }

    #[test]
    fn the_light_keeps_its_place_beside_the_camera() {
        let light = Lighting::Workshop.light().aimed(135.0, 50.0);
        let from = view([1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]);
        // the camera gone a quarter of the way round the job
        let to = view([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0]);
        let moved = light_beside_camera(light, &from, &to);
        let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        for (a, b) in [
            (from.right, to.right),
            (from.up, to.up),
            (from.forward, to.forward),
        ] {
            assert!((dot(light.towards(), a) - dot(moved.towards(), b)).abs() < 1e-9);
        }
        assert!((moved.elevation - 50.0).abs() < 1e-9, "as high as it was");
        assert_eq!(moved.size, light.size);
    }

    #[test]
    fn frames_with_a_gif_go_in_a_folder_named_for_it_beside_it() {
        let dir = std::env::temp_dir();
        let both = output(Some(dir.join("sign.gif")), Some(dir.clone()), 24);
        assert_eq!(both.stem, "sign");
        assert_eq!(both.frames, Some(dir.join("sign_frames")));
        let gif = output(Some(dir.join("sign.gif")), None, 15);
        assert_eq!((gif.frames, gif.fps), (None, 15));
        let frames = output(None, Some(dir.join("shots")), 24);
        assert_eq!(frames.stem, "final-rendering");
        assert_eq!(frames.frames, Some(dir.join("shots")));
    }

    #[test]
    fn a_cancelled_turntable_says_how_many_frames_it_kept_and_where() {
        let saved = Saved {
            kept: 12,
            count: 90,
            cancelled: true,
            unfinished: false,
            gif: Some(PathBuf::from("sign.gif")),
            frames: None,
        };
        let (words, red) = said(&Ok(saved.clone()));
        assert!(words.contains("12") && words.contains("90") && words.contains("sign.gif"));
        assert!(!red);
        let (words, _) = said(&Ok(Saved { kept: 0, ..saved }));
        assert!(words.contains("nothing"));
        let (words, red) = said(&Err(Problem::File("disk full".into())));
        assert!(red && words.contains("disk full"));
        let (words, red) = said(&Err(Problem::Card(crate::final_render::Failure::TooBig)));
        assert!(red && words.contains("Preview tab"), "{words}");
    }
}
