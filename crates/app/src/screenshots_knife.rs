//! `--screenshots` scenes for Drag Knife's help: a knife turned by the knife axis (C).

use super::{CutCraftApp, View};
use eframe::egui;

/// A star cut by a knife turned by the knife axis (C), on a small flat job: the toolpath
/// made, on a grblHAL machine whose Fourth axis is Knife (C).
fn knife_star(app: &mut CutCraftApp) {
    use powerwhittle_core::document::{Document, Job};
    (app.form, app.info, app.machine_window, app.post_window) = (None, None, None, None);
    (app.preview.material, app.player.playback) = (None, None);
    app.machines.add();
    if let Some(m) = app.machines.active_mut() {
        m.name = "Vinyl Cutter".into();
        m.controller = "grblHAL".into();
        m.firmware = Some(powerwhittle_machines::Firmware::GrblHal);
        m.knife = true;
    }
    app.doc = Document::default();
    app.screen = super::super::Screen::Job;
    app.doc.job = Job {
        width: 120.0,
        height: 90.0,
        thickness: 3.0,
        ..Job::default()
    };
    let o = app.doc.job.area().min;
    let star = serde_json::json!({ "center": { "x": o.x + 60.0, "y": o.y + 45.0 }, "outer_radius": 38.0, "inner_radius": 16.0, "points": 5, "rotation": 90.0 });
    let _ = app.apply("draw_star", &star);
    if let Some(mut params) =
        (app.registry.get("drag_knife_toolpath")).map(powerwhittle_core::DynCommand::default_params)
    {
        app.fill_knife_axis("drag_knife_toolpath", &mut params);
        let _ = app.apply("drag_knife_toolpath", &params);
    }
    app.doc.selection.clear();
    app.form = None;
}

/// Help: Drag Knife ▸ the preview playing part way round the star, the blade standing in
/// its holder turned along the cut, its arrow ahead.
pub(super) fn knife_blade_preview(app: &mut CutCraftApp, _: &egui::Context) {
    knife_star(app);
    app.display.animate_preview = true;
    let ids: Vec<_> = app.doc.toolpaths.keys().copied().collect();
    app.play(&ids, true, |app| {
        app.player.playing = false;
        // part way round, cutting nearest along X: the blade seen most side on
        let Some(p) = app.player.playback.as_mut() else {
            return;
        };
        let length = p.length();
        let times: Vec<f64> = (35..95).map(|i| length * f64::from(i) / 100.0).collect();
        let mut at = |d| {
            p.seek(d);
            let z = p.tool().map_or(f64::INFINITY, |(tip, _)| tip.z);
            let side_on = p
                .blade()
                .map_or(0.0, |b| (b.rem_euclid(180.0) - 90.0).abs());
            (z, side_on)
        };
        let seen: Vec<(f64, f64, f64)> = (times.into_iter())
            .map(|d| {
                let (z, side_on) = at(d);
                (d, z, side_on)
            })
            .collect();
        let lowest = seen.iter().map(|s| s.1).fold(f64::INFINITY, f64::min);
        let best = (seen.iter())
            .filter(|s| s.1 <= lowest + 1e-6)
            .max_by(|a, b| a.2.total_cmp(&b.2))
            .map(|s| s.0);
        app.player.goal = Some(best.unwrap_or(0.3 * length));
    });
    app.view = View::ThreeD;
    app.framing =
        crate::view3d::Framing::default().zoomed_about(egui::Vec2::ZERO, super::ZOOM_3D * 1.5);
}

/// Help: Drag Knife ▸ the star's toolpath in the 2D view, a blade and its arrow along it.
pub(super) fn knife_blade_marks(app: &mut CutCraftApp, _: &egui::Context) {
    knife_star(app);
    app.view = View::TwoD;
}
