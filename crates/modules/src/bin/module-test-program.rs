//! A module's program, as small as one can be: what the module tests run, and an example for
//! anyone writing a module. It answers `run` with the request on standard input.
//!
//! - `frame`: a rectangle around the selected vectors, `gap` millimetres out (5 by default).
//! - `no_key`: refuses unless the module's `api_key` setting is set, as a module that reaches
//!   a web service would.
//! - `crash`: fails, saying why on standard error.
//! - `slow`: takes far too long.
//! - `picture`: as a module that draws with Google AI: refuses unless PowerWhittle handed it
//!   the Google AI key, then frames the selection and says it asked Google for 2 pictures.
//! - `picture_fails`: asks Google for 1 picture, then says it could make nothing of it.

use powerwhittle_core::geometry::{Path, Point};
use powerwhittle_modules::protocol::{Reply, Request};
use std::io::Read;

fn main() {
    if std::env::args().nth(1).as_deref() != Some("run") {
        eprintln!("usage: module-test-program run < request.json");
        std::process::exit(2);
    }
    let mut input = String::new();
    std::io::stdin()
        .read_to_string(&mut input)
        .expect("a request");
    let request: Request = serde_json::from_str(&input).expect("a request PowerWhittle sent");
    let reply = match request.tool.as_str() {
        "no_key" if request.settings.get("api_key").is_none() => Reply {
            error: Some("Set your API key in Settings ▸ Modules first.".into()),
            ..Reply::default()
        },
        "frame" | "no_key" => frame(&request),
        "picture" if request.settings.get("google_ai_key").is_none() => Reply {
            error: Some("No Google AI key was handed over.".into()),
            ..Reply::default()
        },
        "picture" => Reply {
            ai_pictures_made: 2,
            ..frame(&request)
        },
        "picture_fails" => Reply {
            error: Some("Google drew nothing usable; try other words.".into()),
            ai_pictures_made: 1,
            ..Reply::default()
        },
        "crash" => {
            eprintln!("warming up\nthe picture service is down");
            std::process::exit(3);
        }
        "slow" => {
            std::thread::sleep(std::time::Duration::from_secs(30));
            Reply::default()
        }
        other => Reply {
            error: Some(format!("This module has no tool called {other}.")),
            ..Reply::default()
        },
    };
    println!("{}", serde_json::to_string(&reply).expect("a reply"));
}

fn frame(request: &Request) -> Reply {
    let gap = request
        .params
        .get("gap")
        .and_then(serde_json::Value::as_f64)
        .unwrap_or(5.0);
    let mut bounds = request.selection.iter().map(Path::bounds);
    let Some(first) = bounds.next() else {
        return Reply {
            error: Some("Select the vectors to frame first.".into()),
            ..Reply::default()
        };
    };
    let all = bounds.fold(first, powerwhittle_core::geometry::Rect::union);
    let (lo, hi) = (all.min, all.max);
    let corners = [
        Point::new(lo.x - gap, lo.y - gap),
        Point::new(hi.x + gap, lo.y - gap),
        Point::new(hi.x + gap, hi.y + gap),
        Point::new(lo.x - gap, hi.y + gap),
    ];
    Reply {
        vectors: vec![Path::polyline(&corners, true)],
        ..Reply::default()
    }
}
