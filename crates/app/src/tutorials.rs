//! `powerwhittle --tutorial-capture ID DIR`: the frames a tutorial video is made from, taken by
//! the app of its own window, so a video can be made again whenever the interface changes.
//!
//! A [`Tutorial`] is a list of [`Beat`]s, one for each spoken line of its script, named as the
//! script names them. Each beat is set up as a help tour's step is
//! ([`super::help_pictures::set_up`]), then the whole window is saved, with nothing drawn over
//! it, as `DIR/frames/NN-<beat id>.png`. `DIR/timeline.json` ([`Timeline`]) says where in each
//! frame the thing the line is about was, so the video's rings, zooms and pointer land on it.

use super::CutCraftApp;
use super::help_pictures::{Mark, set_up, settled, where_is};
use eframe::egui;
use serde::Serialize;
use std::path::{Path, PathBuf};

#[path = "tutorials/overview.rs"]
mod overview;

/// Every tutorial that can be captured.
pub(super) const TUTORIALS: &[Tutorial] = &[overview::TUTORIAL];

/// The window a tutorial is laid out in, points: a full HD screen's.
pub(super) const LAYOUT: [f32; 2] = [1920.0, 1080.0];
/// The sizes a frame is tried at, pixels, the first the desktop gives: twice the video's size,
/// so a zoom stays sharp, or what fits a smaller screen.
const SIZES: [[u32; 2]; 2] = [[3840, 2160], [2560, 1440]];
/// How long the desktop has to make the window a size, seconds, before the next is tried.
const RESIZE_SECONDS: f64 = 3.0;

/// One moment of a tutorial: what is on screen while one line is spoken.
pub struct Beat {
    /// The line's id in the script.
    pub id: &'static str,
    /// Sets the app up, on top of the beat before.
    pub setup: fn(&mut CutCraftApp, &egui::Context),
    /// What the line is about.
    pub mark: Mark,
    /// Where the pointer rests: a place by name and how far across and down it (0 to 1).
    /// `None`: off the window, so nothing is lit by it.
    pub pointer: Option<(&'static str, [f32; 2])>,
}

/// A tutorial's beats, in the order they are spoken.
pub struct Tutorial {
    pub id: &'static str,
    pub beats: &'static [Beat],
}

/// The tutorial called `id`, or what to say when there is none.
pub fn tutorial(id: &str) -> Result<&'static Tutorial, String> {
    TUTORIALS.iter().find(|t| t.id == id).ok_or_else(|| {
        let known: Vec<_> = TUTORIALS.iter().map(|t| t.id).collect();
        format!(
            "There is no tutorial called \"{id}\". Try one of: {}",
            known.join(", ")
        )
    })
}

/// A place in a frame, pixels from its top left corner.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
struct Place {
    x: u32,
    y: u32,
    width: u32,
    height: u32,
}

impl Place {
    /// `rect` (points) in a frame of `window` pixels, the part outside it cut off; `None` when
    /// none of it is in the frame.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "clamped to the frame, a few thousand pixels"
    )]
    fn of(rect: egui::Rect, pixels_per_point: f32, window: [u32; 2]) -> Option<Self> {
        let along = |from: f32, to: f32, most: u32| {
            let pixel = |at: f32| (at * pixels_per_point).round().clamp(0.0, most as f32) as u32;
            (pixel(from), pixel(to))
        };
        let (left, right) = along(rect.min.x, rect.max.x, window[0]);
        let (top, bottom) = along(rect.min.y, rect.max.y, window[1]);
        (right > left && bottom > top).then(|| Self {
            x: left,
            y: top,
            width: right - left,
            height: bottom - top,
        })
    }
}

/// A beat as `timeline.json` has it.
#[derive(Debug, Serialize)]
struct Shown {
    /// Its place in the tutorial, from 1.
    index: usize,
    id: &'static str,
    /// Its picture, from the folder `timeline.json` is in.
    frame: String,
    /// The name of what the line is about ([`crate::marks`]), if it is about one thing.
    target: Option<String>,
    /// Where that is in the frame.
    rect: Option<Place>,
}

/// A frame's size in pixels.
#[derive(Debug, Default, Serialize)]
struct Size {
    width: u32,
    height: u32,
}

/// What `timeline.json` holds.
#[derive(Debug, Serialize)]
struct Timeline {
    tutorial: &'static str,
    window: Size,
    pixels_per_point: f32,
    beats: Vec<Shown>,
}

impl Timeline {
    fn new(tutorial: &'static str) -> Self {
        Self {
            tutorial,
            window: Size::default(),
            pixels_per_point: 1.0,
            beats: vec![],
        }
    }

    /// Adds `beat`, its target at `place` (points) in a frame of `window` pixels; its picture's
    /// file, from the timeline's folder.
    fn add(
        &mut self,
        beat: &Beat,
        place: Option<egui::Rect>,
        window: [u32; 2],
        pixels_per_point: f32,
    ) -> String {
        let [width, height] = window;
        (self.window, self.pixels_per_point) = (Size { width, height }, pixels_per_point);
        let index = self.beats.len() + 1;
        let frame = format!("frames/{index:02}-{}.png", beat.id);
        self.beats.push(Shown {
            index,
            id: beat.id,
            frame: frame.clone(),
            target: beat.mark.name(),
            rect: place.and_then(|rect| Place::of(rect, pixels_per_point, window)),
        });
        frame
    }

    /// Writes `timeline.json` in `dir`.
    fn write(&self, dir: &Path) -> Result<PathBuf, String> {
        let path = dir.join("timeline.json");
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        powerwhittle_core::file::write_atomic(&path, (json + "\n").as_bytes())
            .map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(path)
    }

    /// The beats whose target was not on screen.
    fn lost(&self) -> Vec<String> {
        (self.beats.iter())
            .filter(|b| b.target.is_some() && b.rect.is_none())
            .map(|b| format!("{}: {}", b.id, b.target.as_deref().unwrap_or_default()))
            .collect()
    }
}

/// Sets `beat` up, letting go of where its places were drawn before, so they are found only
/// if this beat draws them.
pub(super) fn start(beat: &Beat, app: &mut CutCraftApp, ctx: &egui::Context) {
    if let Mark::At(name) = beat.mark {
        crate::marks::forget(ctx, name);
    }
    if let Some((name, _)) = beat.pointer {
        crate::marks::forget(ctx, name);
    }
    set_up(beat.setup, beat.mark, app, ctx);
}

/// Where the pointer rests in `beat`, once the place it rests on is drawn.
pub(super) fn pointer(beat: &Beat, ctx: &egui::Context) -> Option<egui::Pos2> {
    let (name, [across, down]) = beat.pointer?;
    Some(crate::marks::get(ctx, name)?.lerp_inside(egui::vec2(across, down)))
}

/// Where the run is.
pub struct Capture {
    dir: PathBuf,
    tutorial: &'static Tutorial,
    timeline: Timeline,
    /// Which of [`SIZES`] the window is being made, and since when.
    size: usize,
    asked_size: Option<f64>,
    /// The window is that size: the beats can start.
    sized: bool,
    since: Option<f64>,
    asked: bool,
    shot: powerwhittle_bug_report::Shot,
    /// Where the capture last put the pointer, and where the beat wants it.
    at: Option<egui::Pos2>,
    to: Option<egui::Pos2>,
    /// A beat has just started: the pointer leaves the window first, wherever it is.
    leaving: bool,
}

impl Capture {
    pub fn new(ctx: &egui::Context, tutorial: &'static Tutorial, dir: PathBuf) -> Self {
        crate::marks::switch_on(ctx);
        // dialogs drawn inside the main window, so its picture shows them
        ctx.set_embed_viewports(true);
        ctx.set_theme(egui::ThemePreference::Light);
        Self {
            dir,
            tutorial,
            timeline: Timeline::new(tutorial.id),
            size: 0,
            asked_size: None,
            sized: false,
            since: None,
            asked: false,
            shot: powerwhittle_bug_report::Shot::default(),
            at: None,
            to: None,
            leaving: false,
        }
    }

    /// Takes the pointer off the window for a new beat: the last beat's, or the desktop's own,
    /// which may have been over the window since it opened.
    fn let_go(&mut self) {
        (self.to, self.leaving) = (None, true);
    }

    /// The pointer's move to where the beat wants it, when it is not there yet.
    pub fn pointer_move(&mut self) -> Option<egui::Event> {
        if std::mem::take(&mut self.leaving) {
            self.at = None;
            return Some(egui::Event::PointerGone);
        }
        let moved = self.at != self.to;
        self.at = self.to;
        moved.then(|| {
            self.to
                .map_or(egui::Event::PointerGone, egui::Event::PointerMoved)
        })
    }

    /// Once a frame, after drawing: makes the window the size, then sets up each beat, waits,
    /// and captures and saves it; after the last, writes the timeline and quits.
    pub fn step(&mut self, app: &mut CutCraftApp, ctx: &egui::Context) {
        ctx.request_repaint();
        let now = ctx.input(|i| i.time);
        if !self.sized {
            match self.make_size(ctx, now) {
                Ok(sized) => self.sized = sized,
                Err(why) => fail(&why),
            }
            return;
        }
        let Some(beat) = self.tutorial.beats.get(self.timeline.beats.len()) else {
            self.finish();
        };
        let Some(since) = self.since else {
            start(beat, app, ctx);
            self.let_go();
            self.since = Some(now);
            return;
        };
        self.to = pointer(beat, ctx);
        if !settled(app, now - since) {
            return;
        }
        if !self.asked {
            powerwhittle_bug_report::take_screenshot(ctx, &self.shot);
            self.asked = true;
            return;
        }
        let Some(image) = powerwhittle_bug_report::taken(&self.shot) else {
            return;
        };
        if let Err(why) = self.save(beat, &image, where_is(app, ctx, beat.mark), ctx) {
            fail(&why);
        }
        (self.since, self.asked) = (None, false);
    }

    /// Saves `image` as `beat`'s frame, and puts it on the timeline.
    fn save(
        &mut self,
        beat: &Beat,
        image: &egui::ColorImage,
        place: Option<egui::Rect>,
        ctx: &egui::Context,
    ) -> Result<(), String> {
        let got = image.size.map(|n| u32::try_from(n).unwrap_or(u32::MAX));
        if got != SIZES[self.size] {
            return Err(format!(
                "the window changed size while {} was captured: {} by {} pixels",
                beat.id, got[0], got[1]
            ));
        }
        let file = self.timeline.add(beat, place, got, ctx.pixels_per_point());
        let path = self.dir.join(file);
        let png = powerwhittle_bug_report::png(image)?;
        powerwhittle_core::file::write_atomic(&path, &png)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        println!("{}", path.display());
        Ok(())
    }

    /// Asks the desktop for each of [`SIZES`] in turn until the window is one, the app drawn so
    /// that it is always [`LAYOUT`] points; whether it is that size yet.
    #[expect(clippy::cast_precision_loss, reason = "a few thousand pixels")]
    fn make_size(&mut self, ctx: &egui::Context, now: f64) -> Result<bool, String> {
        let Some([width, height]) = SIZES.get(self.size).copied() else {
            let [width, height] = SIZES[SIZES.len() - 1];
            return Err(format!(
                "the desktop would not make the window {width} by {height} pixels. Run this on \
                 a bigger screen, or on a virtual one (see BUILDING.md)"
            ));
        };
        let scale = width as f32 / LAYOUT[0];
        if (ctx.pixels_per_point() - scale).abs() > 1e-3 {
            // takes effect next frame; the size is asked for after that, in its points
            ctx.set_pixels_per_point(scale);
            return Ok(false);
        }
        let is = ctx.viewport_rect().size() * scale;
        if (is - egui::vec2(width as f32, height as f32))
            .abs()
            .max_elem()
            < 0.5
        {
            return Ok(true);
        }
        let asked = *self.asked_size.get_or_insert_with(|| {
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(LAYOUT.into()));
            now
        });
        if now - asked > RESIZE_SECONDS {
            log::warn!("no {width} by {height} window: it stayed {is:?} pixels");
            (self.size, self.asked_size) = (self.size + 1, None);
        }
        Ok(false)
    }

    /// Writes the timeline and quits; with an error when a beat's target was not found.
    fn finish(&self) -> ! {
        match self.timeline.write(&self.dir) {
            Ok(path) => println!("{}", path.display()),
            Err(why) => fail(&why),
        }
        let lost = self.timeline.lost();
        if !lost.is_empty() {
            fail(&format!(
                "these beats' targets were not on screen:\n{}",
                lost.join("\n")
            ));
        }
        std::process::exit(0);
    }
}

/// Stops the run, saying why.
fn fail(why: &str) -> ! {
    log::error!("tutorial capture: {why}");
    eprintln!("{why}");
    std::process::exit(1);
}

#[cfg(test)]
#[path = "tutorials/tests.rs"]
mod tests;
