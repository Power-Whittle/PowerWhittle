//! Every window keeps its size while it is open: one whose contents ask for a little more room
//! than it has widens a little more every frame. Each window is opened at several text sizes
//! and watched, and a window added to the app without a line in [`WINDOWS`] fails
//! `every_window_is_watched`.

use super::*;
use crate::form::form_tabs::FormTab;

/// The text sizes watched, percent: the smallest and largest, the default, and some between
/// (what does not fit, and how borders round, differ with each).
const TEXT_SIZES: [f32; 5] = [80.0, 100.0, 115.0, 150.0, 200.0];

/// Frames a window gets to settle: scroll bars, pictures and wrapped text take a few.
const SETTLE: usize = 12;

/// Frames it is then watched for: the slowest creep seen was a thirty-second of a point each.
const WATCHED: usize = 30;

/// A window of the app's.
struct Window {
    /// The file that shows it, from `crates/`.
    file: &'static str,
    id: fn() -> egui::Id,
    /// Opens it, on the job [`ready`] makes.
    open: fn(&mut Harness),
}

/// A window whose id is `Id::unique` of one name.
macro_rules! window {
    ($file:literal, $id:expr, $open:expr) => {
        Window {
            file: $file,
            id: || egui::Id::unique($id),
            open: $open,
        }
    };
}

/// Opens the form of tool `id` on its tab `tab`, with the window its button opens (`key`).
fn form_window(h: &mut Harness, id: &str, tab: FormTab, key: &'static str) {
    h.open_tool_form(id);
    h.form_tab(tab);
    h.given_form_window_open(key);
}

/// Where this test may keep `name`: its own, as the tests run side by side.
fn scratch(name: &str) -> std::path::PathBuf {
    let test = format!("{}-{:?}", std::process::id(), std::thread::current().id());
    std::env::temp_dir().join(format!("pw-window-sizes-{test}-{name}"))
}

/// Every window, by the file that shows it.
const WINDOWS: &[Window] = &[
    window!("app/src/addons.rs", "addons_window", Harness::open_add_ons),
    window!(
        "app/src/app/actions.rs",
        ("info", "Keyboard Shortcuts"),
        |h| {
            h.invoke("keyboard_shortcuts");
        }
    ),
    window!("app/src/app/announcements.rs", "announcements", |h| {
        h.invoke("announcements");
    }),
    window!("app/src/app/videos.rs", "video_link", |h| {
        h.given_unopened_video("https://www.youtube.com/watch?v=ecUECPzlHjQ");
    }),
    window!("app/src/app/backups.rs", "back_up_settings", |h| {
        h.invoke("back_up_settings");
    }),
    window!(
        "app/src/app/backups/restoring.rs",
        "restore_settings",
        |h| {
            let dir = scratch("restore");
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("words.txt"), "Whittle\n").unwrap();
            h.given_config_folder(dir.clone());
            let auto = h.automatic_backups().unwrap();
            auto.make(powerwhittle_backup::Reason::Weekly, 1).unwrap();
            h.restore_from(&auto.kept()[0].path);
            let _ = std::fs::remove_dir_all(dir);
        }
    ),
    window!("app/src/app/canvas_2d.rs", "guide_properties", |h| {
        use powerwhittle_core::document::Guide;
        h.given_document(|d| d.guides.push(Guide::vertical(50.0)));
        h.given_guide_props(GuideProps {
            index: 0,
            position: 50.0,
            angle: 90.0,
            locked: false,
            new_at: 25.0,
            relative: true,
            count: 1,
        });
    }),
    window!("app/src/app/custom_toolbars.rs", "toolbar_rename", |h| {
        h.rename_toolbar("My tools");
    }),
    window!(
        "app/src/app/customize_toolbars.rs",
        "customize_toolbars",
        |h| {
            h.invoke("customize_toolbars");
        }
    ),
    window!(
        "app/src/app/cut_list_window.rs",
        "cut_list_optimizer",
        |h| {
            h.invoke("cut_list_optimizer");
        }
    ),
    window!(
        "app/src/app/cut_list_window.rs",
        "clo-photo-and-areas",
        |h| {
            h.given_document(|d| {
                d.cut_list
                    .stock
                    .push(powerwhittle_core::cut_list::CutStock {
                        id: "sheet".into(),
                        length: 2440.0,
                        width: 1220.0,
                        thickness: 18.0,
                        count: 1,
                        ..Default::default()
                    });
            });
            h.invoke("cut_list_optimizer");
            h.open_cut_list_areas("sheet");
        }
    ),
    window!(
        "app/src/app/cut_list_window.rs",
        "cut_list_optimizer_settings",
        |h| {
            h.invoke("cut_list_optimizer");
            h.press_button("⚙ Settings");
        }
    ),
    window!("app/src/app/cutting.rs", "cutting_window", |h| {
        h.open_tool_form("pocket_toolpath");
        // the Cutting window is Manual's: Auto picks for itself
        h.edit_form(|p| p["clearing"] = "manual".into());
        h.form_tab(FormTab::Own);
        h.given_form_window_open("cutting");
    }),
    window!("app/src/app/depth.rs", "deep_cut", |h| {
        h.open_tool_form("profile_toolpath");
        h.ask_deep_cut(40.0);
    }),
    window!("app/src/app/dialog_windows.rs", "tool_changer", |h| {
        h.edit_machine(|m| m.set_slot_count(6));
        h.invoke("tool_changer");
    }),
    window!("app/src/app/dialog_windows.rs", "save_toolpaths", |h| {
        h.invoke("save_toolpaths");
    }),
    window!("app/src/app/dialog_windows.rs", "job_sheet_editor", |h| {
        h.invoke("job_sheet_editor");
    }),
    window!("app/src/app/dialog_windows.rs", "part_labels", |h| {
        h.invoke("part_labels");
    }),
    window!("app/src/app/dialog_windows.rs", "clearing_settings", |h| {
        h.invoke("clearing_settings");
    }),
    window!("app/src/app/dialog_windows.rs", "export_as_stl", |h| {
        h.invoke("export_as_stl");
    }),
    window!("app/src/app/entry.rs", "entry_window", |h| {
        form_window(h, "profile_toolpath", FormTab::Movement, "edit_entry");
    }),
    window!("app/src/app/final_rendering.rs", "final_rendering", |h| {
        h.invoke("final_rendering");
    }),
    window!(
        "app/src/app/final_rendering.rs",
        "final_rendering_closing",
        |h| {
            h.invoke("final_rendering");
            let fr = &mut h.app.final_rendering;
            fr.saving = Some((
                crate::final_render::Render::waiting(),
                scratch("picture.png"),
                (96, 64),
            ));
            fr.closing = true;
        }
    ),
    window!("app/src/app/first_run/wizard.rs", "first_run", |h| {
        h.invoke("first_run_setup");
    }),
    window!("app/src/app/fit_import.rs", "fit_import_window", |h| {
        let svg = scratch("drawing.svg");
        let drawing = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20mm" height="10mm" viewBox="0 0 20 10"><rect width="20" height="10"/></svg>"#;
        std::fs::write(&svg, drawing).unwrap();
        let shape = *h.doc().vectors.keys().next().unwrap();
        h.import_into(&svg, shape);
        let _ = std::fs::remove_file(svg);
    }),
    window!("app/src/app/form_apply.rs", "recalculate_ask", |h| {
        h.ask_recalculate();
    }),
    window!("app/src/app/gcode_view.rs", "view_gcode", |h| {
        h.invoke("view_gcode");
    }),
    window!("app/src/app/gcode_view.rs", "save_anyway", |h| {
        let asking = super::super::output::Asking {
            problems: vec!["Air cutting".to_owned()],
            ..Default::default()
        };
        h.ask_save_anyway(&h.default_save_form(), asking, false);
    }),
    window!("app/src/app/help.rs", "help", |h| h.invoke("help_contents")),
    window!("app/src/app/layout_choice.rs", "layout_question", |h| {
        h.invoke("interface_layout");
    }),
    window!("app/src/app/layouts.rs", "find_tool", |h| {
        h.invoke("find_tool");
    }),
    window!("app/src/app/new_settings.rs", "new_settings", |h| {
        h.offer_new_settings("view_3d.cube");
    }),
    window!("app/src/app/options_window.rs", "options", |h| {
        h.invoke("options");
    }),
    window!("app/src/app/options_window.rs", "earlier_gcode", |h| {
        h.ask_earlier_gcode(vec!["sign.nc".into(), "sign 2.nc".into()]);
    }),
    Window {
        file: "app/src/app/panels/handles_3d.rs",
        id: || egui::Id::unique(Some("component_settings_3d")),
        open: |h| {
            h.invoke("view_3d");
            h.open_3d_settings();
        },
    },
    window!("app/src/app/panels/toolpaths_page.rs", "reorder_ask", |h| {
        h.ask_reorder(&["Pocket 1", "Profile 2"]);
    }),
    window!("app/src/app/passes.rs", "edit_passes_window", |h| {
        form_window(h, "profile_toolpath", FormTab::Cutting, "edit_passes");
    }),
    window!("app/src/app/send.rs", "machine_files", |h| {
        h.open_machine_files(&scratch("no-such-folder"));
    }),
    window!("app/src/app/snapping.rs", "snapping_options", |h| {
        h.invoke("snap_options");
    }),
    window!(
        "app/src/app/surfacing.rs",
        "surfacing_cutting_window",
        |h| {
            form_window(h, "surfacing_toolpath", FormTab::Own, "surfacing_cutting");
        }
    ),
    window!("app/src/app/tabs.rs", "edit_tabs_window", |h| {
        form_window(h, "profile_toolpath", FormTab::Movement, "edit_tabs");
    }),
    window!("app/src/app/tips.rs", "did_you_know", |h| {
        h.invoke("did_you_know");
    }),
    window!("app/src/app/trace_window.rs", "trace_window", |h| {
        h.invoke("trace_bitmap");
    }),
    window!("app/src/app/units_ask.rs", "units_ask", Harness::ask_units),
    window!(
        "app/src/app/variables_window.rs",
        "document_variables",
        |h| {
            h.invoke("document_variables");
        }
    ),
    window!("app/src/app/view_modes.rs", "measure_inspect", |h| {
        h.invoke("measure_inspect");
    }),
    window!("app/src/busy.rs", "busy_job", |h| {
        h.given_progress_shown_at_once();
        h.start_slow_job("Calculating Pocket", || {
            std::thread::sleep(std::time::Duration::from_secs(60));
        });
    }),
    Window {
        file: "app/src/clipart/large.rs",
        id: || egui::Id::unique(Some("Library")),
        open: |h| h.invoke("clipart_library"),
    },
    window!("app/src/clipart/properties.rs", "library_properties", |h| {
        h.invoke("clipart_library");
        h.open_clipart_properties(std::path::Path::new("Leaves/oak.svg"));
    }),
    window!(
        "app/src/clipart/import_pack.rs",
        "library_import_pack",
        |h| {
            h.invoke("clipart_library");
            h.import_model_pack(std::path::Path::new("Downloads/pack.zip"));
        }
    ),
    window!("app/src/update.rs", "updates_window", Harness::open_updates),
    window!(
        "bug-report/src/unapplied.rs",
        "snapping_apply_question",
        |h| {
            h.ask_unapplied_snapping();
        }
    ),
    window!(
        "machines/src/manager.rs",
        "machine_configuration_management",
        |h| {
            // with a tool changer, and a 4th axis its firmware cannot drive: every section shows
            h.edit_machine(|m| {
                m.set_slot_count(6);
                m.rotary = true;
            });
            h.invoke("machine_configuration");
        }
    ),
    window!("machines/src/manager.rs", "post_processor_content", |h| {
        h.invoke("post_processor_management");
        h.press_button("Inspect ▾");
        h.press_button("View");
    }),
    window!(
        "machines/src/manager/posts.rs",
        "post_processor_management",
        |h| {
            h.invoke("post_processor_management");
        }
    ),
    window!(
        "machines/src/manager/posts.rs",
        "post_processor_capabilities",
        |h| {
            h.invoke("post_processor_management");
            h.edit_post_capabilities();
        }
    ),
    window!(
        "machines/src/manager/posts.rs",
        "post_processor_edit",
        |h| {
            let folder = scratch("posts");
            h.given_posts_folder(folder);
            h.invoke("post_processor_management");
            h.press_button("Inspect ▾");
            h.press_button("Customize");
        }
    ),
    window!(
        "tool-database/src/manager.rs",
        "tool_database_window",
        |h| {
            h.invoke("tool_database");
        }
    ),
    window!(
        "tool-database/src/materials.rs",
        "materials_library_window",
        |h| {
            h.open_materials_library();
        }
    ),
];

/// A job with a machine, two shapes selected, a toolpath, a 3D shape and a picture: what the
/// windows need to open.
fn ready(text_size: f32) -> Harness {
    use powerwhittle_core::bitmap::Bitmap;
    use powerwhittle_core::geometry::{Point, Rect};
    let mut h = Harness::new();
    h.window = vec2(1600.0, 1000.0);
    h.given_text_size(text_size);
    h.given_dialogs_inside_the_window();
    h.given_machine();
    h.rectangle(10.0, 10.0, 40.0, 40.0);
    h.rectangle(30.0, 30.0, 40.0, 40.0);
    h.invoke("select_all_vectors");
    let shapes = h.doc().selection.clone();
    for id in ["profile_toolpath", "create_shape"] {
        let params = h.opening_settings(id);
        h.run(id, &params).unwrap();
    }
    let mut c = Change::builder(h.doc());
    c.add_bitmap(Bitmap {
        name: "photo".into(),
        columns: 2,
        rows: 2,
        grey: vec![0, 255, 255, 0],
        rect: Rect::new(Point::new(0.0, 0.0), Point::new(20.0, 20.0)),
        depth: vec![],
        rgb: vec![],
    });
    h.make(c.finish(), "a picture");
    h.select(shapes);
    let toolpath = *h.doc().toolpaths.keys().next().unwrap();
    h.select_toolpath(toolpath);
    h.frame(vec![]);
    h
}

/// Opens every window in turn at `text_size`, and fails naming each that did not open or did
/// not keep its size.
fn windows_hold_still_at(text_size: f32) {
    let mut wrong = vec![];
    for window in WINDOWS {
        let (mut h, id) = (ready(text_size), (window.id)());
        (window.open)(&mut h);
        for _ in 0..SETTLE {
            h.frame(vec![]);
        }
        let Some(opened) = h.window_size(id) else {
            wrong.push(format!("{id:?} ({}) did not open", window.file));
            continue;
        };
        for _ in 0..WATCHED {
            h.frame(vec![]);
        }
        let now = h.window_size(id);
        if now != Some(opened) {
            wrong.push(format!(
                "{id:?} ({}): {opened:?} became {now:?}",
                window.file
            ));
        }
    }
    let _ = std::fs::remove_dir_all(scratch("posts"));
    assert!(
        wrong.is_empty(),
        "at {text_size}% text, {WATCHED} frames on:\n{}",
        wrong.join("\n")
    );
}

#[test]
fn every_window_holds_still_at_the_smallest_text() {
    windows_hold_still_at(TEXT_SIZES[0]);
}

#[test]
fn every_window_holds_still_at_plain_text() {
    windows_hold_still_at(TEXT_SIZES[1]);
}

#[test]
fn every_window_holds_still_at_the_usual_text() {
    windows_hold_still_at(TEXT_SIZES[2]);
}

#[test]
fn every_window_holds_still_at_large_text() {
    windows_hold_still_at(TEXT_SIZES[3]);
}

#[test]
fn every_window_holds_still_at_the_largest_text() {
    windows_hold_still_at(TEXT_SIZES[4]);
}

/// The `.rs` files under `dir` that ship: no tests.
fn sources(dir: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.is_dir() && !matches!(name.as_str(), "tests" | "target") {
            sources(&path, found);
        } else if path.extension().is_some_and(|e| e == "rs") && !name.ends_with("tests.rs") {
            found.push(path);
        }
    }
}

/// As many windows are watched in each file as it shows, so a new one gets a line in
/// [`WINDOWS`].
#[test]
fn every_window_is_watched() {
    const SHOWS: [&str; 4] = [
        "bug_report::dialog(",
        "bug_report::dialog_with_panels(",
        "egui::Window::new(",
        "egui::Modal::new(",
    ];
    // where `dialog` itself is, not a window of its own
    const DIALOG: &str = "bug-report/src/lib.rs";
    let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let mut files = vec![];
    sources(crates, &mut files);
    let mut wrong = vec![];
    for path in files {
        let file = path.strip_prefix(crates).unwrap().to_string_lossy();
        let file = file.replace('\\', "/");
        if file == DIALOG {
            continue;
        }
        // a Windows checkout ends its lines in \r\n
        let text = std::fs::read_to_string(&path)
            .unwrap()
            .replace("\r\n", "\n");
        let code = text.split("#[cfg(test)]\nmod tests {").next().unwrap();
        let shown: usize = SHOWS.iter().map(|s| code.matches(s).count()).sum();
        let watched = WINDOWS.iter().filter(|w| w.file == file).count();
        if shown != watched {
            wrong.push(format!("{file} shows {shown}, {watched} watched"));
        }
    }
    assert!(
        wrong.is_empty(),
        "each window needs a line in WINDOWS (crates/app/src/app/tests/window_sizes.rs), so \
         it is watched for growing:\n{}",
        wrong.join("\n")
    );
}

/// Machine Configuration's Controller box and Firmware choice share a row at any text size,
/// the name of each on one line, with the next row straight under it.
#[test]
fn the_controller_and_firmware_share_one_row() {
    for text_size in TEXT_SIZES {
        let mut h = ready(text_size);
        h.invoke("machine_configuration");
        for _ in 0..SETTLE {
            h.frame(vec![]);
        }
        let at = |text: &str| {
            *h.texts_at(text)
                .last()
                .unwrap_or_else(|| panic!("no {text}"))
        };
        let (controller, firmware) = (at("Controller"), at("Firmware"));
        assert!(
            (controller.y - firmware.y).abs() < 2.0 && controller.x < firmware.x,
            "{text_size}%: Controller {controller:?}, Firmware {firmware:?}"
        );
        // three rows further on is Z travel: no row between is taller than it should be
        let (one, three) = (
            controller.y - at("Model").y,
            at("Z travel").y - controller.y,
        );
        assert!(
            (one * 3.0 - three).abs() < 6.0,
            "{text_size}%: a row is {one}, the next three {three}"
        );
    }
}

/// On a desktop each dialog is a window of its own: it never asks for another size while it is
/// open, and nothing in it moves by itself.
fn windows_of_their_own_hold_still_at(text_size: f32) {
    let mut wrong = vec![];
    let mut watched = std::collections::BTreeSet::new();
    for window in WINDOWS {
        let mut h = ready(text_size);
        // opened inside the main window, where a click on a dialog's button reaches it
        (window.open)(&mut h);
        let seen = h.given_dialogs_beside_the_window();
        for _ in 0..SETTLE {
            h.frame(vec![]);
        }
        let opened = seen.borrow().clone();
        for _ in 0..WATCHED {
            h.frame(vec![]);
        }
        let now = seen.borrow();
        for (title, (size, words)) in &opened {
            watched.insert(title.clone());
            let (size_now, words_now) = &now[title];
            if size_now != size {
                wrong.push(format!("{title}: {size:?} became {size_now:?}"));
            }
            if let Some((was, is)) = words.iter().zip(words_now).find(|(a, b)| a != b) {
                wrong.push(format!("{title}: {was:?} became {is:?}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(scratch("posts"));
    assert!(
        watched.contains("Machine Configuration Management"),
        "{watched:?}"
    );
    assert!(
        wrong.is_empty(),
        "at {text_size}% text:\n{}",
        wrong.join("\n")
    );
}

#[test]
fn every_window_of_its_own_holds_still_at_plain_text() {
    windows_of_their_own_hold_still_at(TEXT_SIZES[1]);
}

#[test]
fn every_window_of_its_own_holds_still_at_large_text() {
    windows_of_their_own_hold_still_at(TEXT_SIZES[3]);
}
