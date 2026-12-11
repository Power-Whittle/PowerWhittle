//! PowerWhittle: a free, source-available app for 2D/3D design and CNC toolpaths.

// release builds on Windows open no console window behind the app
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

/// A piece of the app's text known by its English words, in the language in use:
/// `t!("Clear with bigger bits first")`, or a `&str` constant's: `t!(INSIDE_GROUP)`. For text
/// that is only words; a sentence with a value put in uses a key of its own
/// (`tr!("status-exported", path = …)`). See [`words`].
macro_rules! t {
    ($english:literal) => {
        powerwhittle_i18n::text($english)
    };
    ($constant:ident) => {
        powerwhittle_i18n::text($constant)
    };
}

mod addons;
mod announcements;
mod app;
mod axes;
mod bars;
mod borders;
mod busy;
mod clicked_shape;
mod clipart;
mod clo;
mod commands;
mod compute;
mod credits;
mod custom_toolbars;
mod depth;
mod display;
#[cfg(test)]
mod error_messages;
mod file_filters;
mod files;
mod flyout;
mod form;
mod form_sets;
mod frame_rate;
mod gadgets;
mod generated;
mod google_ai;
mod gui;
mod hints;
mod icon_themes;
mod icons;
mod languages;
mod lettered;
mod messages;
mod modules;
mod options;
mod pages;
mod polyline;
mod preview_detail;
mod shortcut;
mod spacemouse;
mod startup;
mod tool_model;
mod tool_names;
mod toolpath_order;
mod trust;
mod update;
mod view2d;
mod view3d;
mod words;

// shared with the windows drawn by other crates (Machine Configuration)
use powerwhittle_bug_report::marks;

fn main() {
    // the command line first: --version and --help print and stop, touching nothing (a closed
    // pipe or, on Windows, no console to print to is no reason to panic)
    let (start, logging) = match startup::parse(std::env::args().skip(1)) {
        Ok(parsed) => parsed,
        Err(why) => {
            eprint!("{why}\n\n{}", startup::help());
            std::process::exit(2);
        }
    };
    let (shots, open) = match start {
        startup::Start::Version => return startup::print(&format!("{}\n", startup::version())),
        startup::Start::Help => return startup::print(&startup::help()),
        startup::Start::Screenshots(dir) => (Some(app::Pictures::Readme(dir)), None),
        startup::Start::HelpPictures(dir, tools) => (Some(app::Pictures::Help(dir, tools)), None),
        startup::Start::TutorialCapture(id, dir) => match app::Pictures::of_tutorial(&id, dir) {
            Ok(pictures) => (Some(pictures), None),
            Err(why) => {
                eprintln!("{why}");
                std::process::exit(2);
            }
        },
        startup::Start::App(open) => (None, open),
    };
    // the first start after the rename from Cut Craft: the settings come over before
    // anything reads them (the log saying how comes once the log is set up)
    let brought = powerwhittle_core::file::bring_over_old_settings();
    // the log and, on a panic, the crash log the next start offers to report
    powerwhittle_bug_report::logs::install(
        files::config_dir().as_deref(),
        logging.echo,
        logging.verbosity,
    );
    match brought {
        Ok(true) => log::info!("settings brought over from the Cut Craft settings folder"),
        Ok(false) => {}
        Err(e) => log::warn!("could not bring the Cut Craft settings over: {e}"),
    }
    // a window that can't open says why, rather than nothing happening
    startup::explain_failures();
    // what the last update set aside, now that the new version is the one running
    if let Some(program) = powerwhittle_updater::this_install().program() {
        powerwhittle_updater::clean_up(program);
    }
    app::run(
        &format!("PowerWhittle {}", powerwhittle_build_name::this_name()),
        shots,
        open.as_deref(),
    );
}
