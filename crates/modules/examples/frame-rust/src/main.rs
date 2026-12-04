//! Frame Selection, written as a module's program in Rust (docs/modules.md, "Write it in
//! Rust"). `main` is all the module needs; the work is in [`frame`], which takes and gives
//! PowerWhittle's own types, so moving the tool into PowerWhittle as a built-in command
//! later moves [`frame`] unchanged into the command's `run` ("Migrate it into PowerWhittle").

use powerwhittle_core::geometry::{Path, Point, Rect};
use std::process::ExitCode;

fn main() -> ExitCode {
    powerwhittle_modules::protocol::serve(|request| match request.tool.as_str() {
        "frame" => {
            let gap = request
                .params
                .get("gap")
                .and_then(serde_json::Value::as_f64)
                .unwrap_or(5.0);
            frame(&request.selection, gap)
        }
        other => Err(format!("This module has no tool called {other}.")),
    })
}

/// A rectangle around `selection`, `gap` millimetres out from it all round.
fn frame(selection: &[Path], gap: f64) -> Result<Vec<Path>, String> {
    let all = selection
        .iter()
        .map(Path::bounds)
        .reduce(Rect::union)
        .ok_or("Select the vectors to frame first.")?;
    let (lo, hi) = (all.min, all.max);
    let corners = [
        Point::new(lo.x - gap, lo.y - gap),
        Point::new(hi.x + gap, lo.y - gap),
        Point::new(hi.x + gap, hi.y + gap),
        Point::new(lo.x - gap, hi.y + gap),
    ];
    Ok(vec![Path::polyline(&corners, true)])
}
