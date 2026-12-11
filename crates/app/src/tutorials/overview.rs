//! "Getting around PowerWhittle": the window, the views, the way from a drawing to a file the
//! machine reads, and where help is. One beat for each line of its script.

use super::super::help_tours::{
    CIRCLE_R, CIRCLE_X, CIRCLE_Y, RECT_H, RECT_Y, RECT2_X, calculate, fresh_job, on_ribbon_tab,
    select, two_shapes,
};
use super::super::{CutCraftApp, View};
use super::{Beat, Mark, Tutorial};
use eframe::egui;

pub(super) const TUTORIAL: Tutorial = Tutorial {
    id: "overview",
    beats: &[
        Beat {
            id: "open-result",
            setup: |app, ctx| {
                fresh_job(app, ctx);
                app.open_sample();
                preview(app, ctx, 1.5);
            },
            mark: Mark::None,
            pointer: None,
        },
        // the window
        Beat {
            id: "whole-window",
            setup: fresh_job,
            mark: Mark::None,
            pointer: None,
        },
        Beat {
            id: "ribbon",
            setup: |_, _| {},
            mark: Mark::At("ribbon-tab:Design"),
            pointer: None,
        },
        Beat {
            id: "lists",
            setup: |_, _| {},
            mark: Mark::At("list:Sheets"),
            pointer: None,
        },
        Beat {
            id: "view",
            setup: |_, _| {},
            mark: Mark::At("view2d"),
            pointer: None,
        },
        Beat {
            id: "status-bar",
            setup: |_, _| {},
            mark: Mark::At("status-bar"),
            // over the board, clear of the words in its middle: the bar says where
            pointer: Some(("view2d", [0.4, 0.3])),
        },
        // looking at your work
        Beat {
            id: "view-2d",
            setup: drawn,
            mark: Mark::At("view2d"),
            pointer: None,
        },
        Beat {
            id: "view-3d",
            setup: |app, _| app.view = View::ThreeD,
            mark: Mark::At("view-cube"),
            pointer: None,
        },
        Beat {
            id: "view-home",
            setup: |_, _| {},
            mark: Mark::At("view-cube-home"),
            pointer: None,
        },
        // from drawing to cutting
        Beat {
            id: "material",
            setup: fresh_job,
            mark: Mark::At("tool:setup_material"),
            pointer: None,
        },
        Beat {
            id: "draw",
            setup: drawn,
            mark: Mark::At("tool:draw_rectangle"),
            pointer: None,
        },
        Beat {
            id: "toolpath",
            setup: |app, _| {
                toolpaths_page(app);
                select(app, RECT2_X, RECT_Y + RECT_H / 2.0);
            },
            mark: Mark::At("tool:profile_toolpath"),
            pointer: None,
        },
        Beat {
            id: "preview",
            setup: |app, ctx| {
                cut(app, ctx);
                preview(app, ctx, 1.3);
            },
            mark: Mark::None,
            pointer: None,
        },
        Beat {
            id: "save",
            setup: |app, _| app.view = View::TwoD,
            mark: Mark::At("tool:save_toolpaths"),
            pointer: None,
        },
        // getting help
        Beat {
            id: "tooltip",
            setup: |app, ctx| {
                drawn(app, ctx);
                // the pictures' run shows no tooltips; this beat is about one
                ctx.all_styles_mut(|style| style.interaction.tooltip_delay = 0.0);
            },
            mark: Mark::At("tool:draw_circle"),
            pointer: Some(("tool:draw_circle", [0.5, 0.5])),
        },
        Beat {
            id: "help-page",
            setup: |app, ctx| {
                ctx.all_styles_mut(|style| style.interaction.tooltip_delay = f32::INFINITY);
                // F1 with Draw Circle's form open
                app.invoke(ctx, "draw_circle");
                app.invoke(ctx, "tool_help");
            },
            mark: Mark::None,
            pointer: None,
        },
        Beat {
            id: "layouts",
            setup: |app, ctx| {
                app.info = None;
                drawn(app, ctx);
                app.invoke(ctx, "interface_layout");
            },
            mark: Mark::None,
            pointer: None,
        },
    ],
};

/// A new job with a circle and a rectangle drawn on it, the 2D view.
fn drawn(app: &mut CutCraftApp, ctx: &egui::Context) {
    fresh_job(app, ctx);
    two_shapes(app);
}

/// The Ribbon on Toolpaths, and the toolpath list open on the left.
fn toolpaths_page(app: &mut CutCraftApp) {
    on_ribbon_tab(app, "Toolpaths");
    app.show_inspector_tab("Toolpaths");
    // a setting this board's size can reach, so no red note says the preview is coarser than
    // asked, which an overview has no room to explain
    app.display.detail = 0;
}

/// The circle pocketed and the rectangle cut out, the toolpaths listed.
fn cut(app: &mut CutCraftApp, ctx: &egui::Context) {
    for (x, y, tool) in [
        (CIRCLE_X - CIRCLE_R, CIRCLE_Y, "pocket_toolpath"),
        (RECT2_X, RECT_Y + RECT_H / 2.0, "profile_toolpath"),
    ] {
        select(app, x, y);
        app.invoke(ctx, tool);
        calculate(app, ctx);
        app.form = None;
    }
    app.doc.selection.clear();
    toolpaths_page(app);
}

/// Every toolpath cut into the material in the 3D view, `zoom` times closer than fitted.
fn preview(app: &mut CutCraftApp, ctx: &egui::Context, zoom: f32) {
    app.display.animate_preview = false;
    app.invoke(ctx, "preview_all_toolpaths");
    app.view = View::ThreeD;
    app.framing = crate::view3d::Framing::default().zoomed_about(egui::Vec2::ZERO, zoom);
}
