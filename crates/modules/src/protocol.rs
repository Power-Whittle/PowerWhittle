//! How PowerWhittle and a module's program talk, version [`crate::manifest::PROTOCOL`].
//!
//! PowerWhittle starts the program in the module's folder with one argument, `run`, writes
//! one [`Request`] as JSON to its standard input and closes it. The program writes one
//! [`Reply`] as JSON to its standard output and exits. Anything it writes to standard
//! error is kept for when it fails. Lengths are in millimetres, whatever units the job is
//! shown in; vectors are PowerWhittle's own paths, as its job files keep them.
//!
//! The program runs on its own: a crash in it never closes PowerWhittle, and it is stopped
//! after [`TIME_LIMIT`].

use powerwhittle_core::geometry::Path;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

/// The longest a module's program may take over one tool before it is stopped: a picture
/// drawn on the web can take a minute or two.
pub const TIME_LIMIT: Duration = Duration::from_mins(10);

/// What PowerWhittle hands the program.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Request {
    /// The exchange's version.
    pub protocol: u32,
    /// The tool's id within its module, as its `module.toml` names it.
    pub tool: String,
    /// The tool's form settings.
    pub params: Value,
    /// The module's own settings (Settings ▸ Modules), keys included.
    pub settings: Map<String, Value>,
    /// The job's material: width, height and thickness, in millimetres.
    pub material: Material,
    /// The units the job is shown in (`"mm"` or `"inch"`), for any words the program writes.
    pub units: String,
    /// The selected vectors, in the order they were picked; construction lines left out.
    pub selection: Vec<Path>,
}

/// The material's size, in millimetres.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Material {
    pub width: f64,
    pub height: f64,
    pub thickness: f64,
}

/// What the program answers.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Reply {
    /// The vectors it made: added to the job and selected.
    #[serde(default)]
    pub vectors: Vec<Path>,
    /// Why it could not, worded for the user and saying what to do: shown as the tool's
    /// error, and nothing is changed.
    #[serde(default)]
    pub error: Option<String>,
    /// How many pictures it asked Google AI for, whether or not it then made anything:
    /// counted against the day's limit (only for a module that `uses` the key).
    #[serde(default)]
    pub ai_pictures_made: u32,
}

/// The whole of a module's program written in Rust, on the program's side: when started with
/// `run`, reads PowerWhittle's request from standard input, hands it to `answer`, and writes
/// what it made (or why not, worded for the user) to standard output.
///
/// ```no_run
/// fn main() -> std::process::ExitCode {
///     powerwhittle_modules::protocol::serve(|request| Ok(request.selection.clone()))
/// }
/// ```
pub fn serve(answer: impl FnOnce(&Request) -> Result<Vec<Path>, String>) -> std::process::ExitCode {
    use std::process::ExitCode;
    if std::env::args().nth(1).as_deref() != Some("run") {
        eprintln!("This is a PowerWhittle module's program: PowerWhittle runs it.");
        return ExitCode::from(2);
    }
    let mut input = String::new();
    if let Err(e) = std::io::stdin().read_to_string(&mut input) {
        eprintln!("no request came ({e})");
        return ExitCode::FAILURE;
    }
    let request: Request = match serde_json::from_str(&input) {
        Ok(request) => request,
        Err(e) => {
            eprintln!("the request would not read ({e}); is PowerWhittle newer than this module?");
            return ExitCode::FAILURE;
        }
    };
    let reply = match answer(&request) {
        Ok(vectors) => Reply {
            vectors,
            ..Reply::default()
        },
        Err(why) => Reply {
            error: Some(why),
            ..Reply::default()
        },
    };
    match serde_json::to_string(&reply) {
        Ok(json) => {
            println!("{json}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("the reply would not write ({e})");
            ExitCode::FAILURE
        }
    }
}

/// Runs the plain Lua `script` on `request`, in the sandbox gadgets run in (no files,
/// programs or network): its `function run(request)` returns the reply as a table, or calls
/// `error("…", 0)` with why, worded for the user. `name` is the module's name. A reply that
/// says why it made nothing (`error`) is still a reply, for what it counted.
pub fn run_script(
    name: &str,
    script: &std::path::Path,
    request: &Request,
) -> Result<Reply, String> {
    use powerwhittle_scripting::ScriptError;
    let failed = |why: String| format!("The {name} module failed: {why}");
    let source = std::fs::read_to_string(script)
        .map_err(|e| failed(format!("its script would not read ({e}). Install it again")))?;
    let input = serde_json::to_value(request).map_err(|e| failed(e.to_string()))?;
    let file = script
        .file_name()
        .map_or_else(|| name.to_owned(), |f| f.to_string_lossy().into_owned());
    let answer = powerwhittle_scripting::run_script(
        &file,
        &source,
        &input,
        powerwhittle_scripting::gadget_limits(),
    )
    .map_err(|e| match e {
        // its own words, as a program's `error` is shown
        ScriptError::Failed(why) => why,
        ScriptError::Syntax(why) => failed(format!("its script has a mistake in it: {why}")),
        ScriptError::TooLong => {
            format!("The {name} module took too long and was stopped; nothing was changed")
        }
        ScriptError::OutOfMemory => {
            format!("The {name} module used too much memory and was stopped; nothing was changed")
        }
        ScriptError::TooManyCommands(_) => failed(e.to_string()),
    })?;
    serde_json::from_value(json_lists(answer))
        .map_err(|e| failed(format!("its script answered with something odd ({e})")))
}

/// Lua has one kind of table, so an empty list arrives as `{}`: made a list again.
fn json_lists(value: Value) -> Value {
    match value {
        Value::Object(map) if map.is_empty() => Value::Array(Vec::new()),
        Value::Object(map) => {
            Value::Object(map.into_iter().map(|(k, v)| (k, json_lists(v))).collect())
        }
        Value::Array(items) => Value::Array(items.into_iter().map(json_lists).collect()),
        other => other,
    }
}

/// Runs `program` (in `folder`) on `request` and reads its reply, or says why there is none,
/// worded for the user. `name` is the module's name, as the user knows it. A reply that says
/// why it made nothing (`error`) is still a reply, for what it counted.
pub fn run(
    name: &str,
    program: &std::path::Path,
    folder: &std::path::Path,
    request: &Request,
    limit: Duration,
) -> Result<Reply, String> {
    let mut command = Command::new(program);
    command
        .arg("run")
        .current_dir(folder)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        // no console window flashing up
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = command.spawn().map_err(|e| {
        format!(
            "The {name} module's program would not start ({e}). Remove the module in \
             Help ▸ Add-ons and install it again"
        )
    })?;
    let input = serde_json::to_vec(request).expect("a request always serializes");
    let mut stdin = child.stdin.take().expect("stdin was piped");
    // written on its own thread: a program that answers before reading all of it must not
    // leave PowerWhittle waiting on a full pipe
    let writer = std::thread::spawn(move || {
        let _ = stdin.write_all(&input);
    });
    let mut stdout = child.stdout.take().expect("stdout was piped");
    let mut stderr = child.stderr.take().expect("stderr was piped");
    // each read on its own thread, so a program filling one pipe never blocks on the other
    let errors = std::thread::spawn(move || {
        let mut err = Vec::new();
        let _ = stderr.read_to_end(&mut err);
        err
    });
    let (done, finished) = mpsc::channel();
    std::thread::spawn(move || {
        let mut out = Vec::new();
        let _ = stdout.read_to_end(&mut out);
        let _ = done.send(out);
    });
    let Ok(out) = finished.recv_timeout(limit) else {
        let _ = child.kill();
        let _ = child.wait();
        return Err(format!(
            "The {name} module took longer than {} minutes and was stopped. Try again, or \
             with fewer or smaller shapes selected",
            limit.as_secs().div_ceil(60)
        ));
    };
    let _ = writer.join();
    let err = errors.join().unwrap_or_default();
    let status = child
        .wait()
        .map_err(|e| format!("The {name} module: {e}"))?;
    let said = String::from_utf8_lossy(&err);
    let said = last_line(&said);
    match serde_json::from_slice::<Reply>(&out) {
        // its own words, for the tool to show once it has counted what it made
        Ok(reply) if reply.error.is_some() || status.success() => Ok(reply),
        _ if !status.success() => Err(match said {
            Some(said) => format!("The {name} module failed: {said}"),
            None => format!("The {name} module failed ({status}) without saying why"),
        }),
        Ok(reply) => Ok(reply),
        Err(e) => Err(format!(
            "The {name} module gave an answer PowerWhittle cannot read ({e}). Update the \
             module in Help ▸ Add-ons"
        )),
    }
}

/// The last line with words on it, where a program usually says why it stopped.
fn last_line(text: &str) -> Option<&str> {
    text.lines().map(str::trim).rfind(|line| !line.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_line_with_words_says_why() {
        assert_eq!(last_line("warming up\nno key set\n\n"), Some("no key set"));
        assert_eq!(last_line("  \n"), None);
    }

    #[test]
    fn a_reply_reads_with_nothing_in_it() {
        let reply: Reply = serde_json::from_str("{}").unwrap();
        assert_eq!(reply, Reply::default());
    }
}
