//! Golden G-code: jobs kept in `tests/golden/` with the G-code they make. Some are parts that
//! came off a real machine right; the standard parts ([`standard`]) use each kind of toolpath
//! once and were never cut. Each build recalculates every toolpath of each job, writes it
//! through the same post, and compares the result with the G-code on file, move by move. A
//! change that moves the bit anywhere fails here until someone has checked the new output (see
//! `tests/golden/README.md` for adding a part and updating one).
//!
//! Numbers are compared to within [`TOLERANCE`], so a last-digit difference between Linux,
//! Windows and macOS arithmetic is not a failure; comments are compared as words.

use powerwhittle_core::bit_numbers::BitNumbers;
use powerwhittle_core::document::Document;
use powerwhittle_post::Post;
use std::fs;
use std::path::{Path, PathBuf};

mod standard;
mod warnings;

/// How far apart two numbers in the G-code may be and still be the same (mm or inch, feed or
/// speed): well under anything a hobby machine can cut.
const TOLERANCE: f64 = 0.002;

/// Where the parts are kept, from the repository's top.
fn golden_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/golden")
}

/// One part: its folder holds the job (`*.pwjob`), `post.txt` naming the post it was cut with
/// (a built-in post's file name, such as `grbl_arcs_mm.pp`) and `expected.nc`.
struct Part {
    name: String,
    job: PathBuf,
    post: String,
    expected: PathBuf,
}

fn parts() -> Vec<Part> {
    let Ok(entries) = fs::read_dir(golden_dir()) else {
        return vec![];
    };
    let mut parts: Vec<Part> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .map(|dir| {
            let name = dir
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            let job = fs::read_dir(&dir)
                .expect("a part's folder can be read")
                .filter_map(Result::ok)
                .map(|e| e.path())
                .find(|p| p.extension().is_some_and(|e| e == "pwjob" || e == "ccjob"))
                .unwrap_or_else(|| panic!("{name}: no job file (.pwjob)"));
            let post = fs::read_to_string(dir.join("post.txt"))
                .unwrap_or_else(|_| panic!("{name}: no post.txt naming the post it was cut with"))
                .trim()
                .to_owned();
            Part {
                name,
                job,
                post,
                expected: dir.join("expected.nc"),
            }
        })
        .collect();
    parts.sort_by(|a, b| a.name.cmp(&b.name));
    parts
}

/// The part's job with every toolpath recalculated by today's code.
fn job_today(part: &Part) -> Result<Document, String> {
    let bytes = fs::read(&part.job).map_err(|e| format!("could not read the job: {e}"))?;
    let mut doc: Document =
        powerwhittle_core::file::load_job(&bytes).map_err(|e| format!("could not load: {e:?}"))?;
    // the Options setting that cuts toolpaths round keep-out zones rather than refusing
    // them (not saved with a job): a part with a zone is checked cutting round it
    doc.clip_keep_out = true;
    let change = crate::commands::registry()
        .recalculate_all(&doc)
        .map_err(|e| format!("could not recalculate: {e}"))?;
    doc.apply(&change)
        .map_err(|e| format!("could not apply the new toolpaths: {e:?}"))?;
    Ok(doc)
}

/// The part's job with every toolpath recalculated by today's code, written through its post.
fn gcode_today(part: &Part) -> Result<String, String> {
    let doc = job_today(part)?;
    let (_, text) = powerwhittle_post::BUILT_IN
        .iter()
        .find(|(file, _)| *file == part.post)
        .ok_or_else(|| format!("no built-in post called {}", part.post))?;
    let post = Post::parse(text)?;
    let numbers = BitNumbers::of_job(&doc, &[], true);
    // fixed so the file's date and name never differ
    let made = chrono::NaiveDate::from_ymd_opt(2026, 1, 1)
        .and_then(|d| d.and_hms_opt(0, 0, 0))
        .expect("a real date");
    let path = Path::new("golden.nc");
    crate::files::render_through(&post, &numbers, &doc, path, Some(path), made, &[])
}

/// A G-code line as its words, numbers parsed, comments dropped (they carry dates and names).
fn words(line: &str) -> Vec<Word> {
    let code = line.split(['(', ';']).next().unwrap_or("");
    let mut out = vec![];
    let mut chars = code.trim().chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_whitespace() {
            continue;
        }
        let mut number = String::new();
        while let Some(&d) = chars.peek() {
            if d.is_ascii_digit() || d == '.' || d == '-' || d == '+' {
                number.push(d);
                chars.next();
            } else {
                break;
            }
        }
        out.push(match number.parse::<f64>() {
            Ok(n) => Word::Number(c.to_ascii_uppercase(), n),
            Err(_) => Word::Text(format!("{c}{number}")),
        });
    }
    out
}

#[derive(Debug)]
enum Word {
    Number(char, f64),
    Text(String),
}

fn same(ours: &[Word], theirs: &[Word]) -> bool {
    ours.len() == theirs.len()
        && ours.iter().zip(theirs).all(|pair| match pair {
            (Word::Number(letter, value), Word::Number(other, was)) => {
                letter == other && (value - was).abs() <= TOLERANCE
            }
            (Word::Text(word), Word::Text(was)) => word.eq_ignore_ascii_case(was),
            _ => false,
        })
}

/// The lines that move the machine or set it up, comments and blank lines left out.
fn code_lines(text: &str) -> Vec<(usize, &str)> {
    text.lines()
        .enumerate()
        .map(|(i, l)| (i + 1, l))
        .filter(|(_, l)| !words(l).is_empty())
        .collect()
}

/// Where `today` first parts from `expected`, said for a person: the line on file and the
/// line made today, or which one ran out first.
fn first_difference(expected: &str, today: &str) -> Option<String> {
    let (e, t) = (code_lines(expected), code_lines(today));
    for (i, (&(el, eline), &(tl, tline))) in e.iter().zip(&t).enumerate() {
        if !same(&words(eline), &words(tline)) {
            return Some(format!(
                "code line {} differs:\n  on file (line {el}): {eline}\n  today   (line {tl}): {tline}",
                i + 1
            ));
        }
    }
    match e.len().cmp(&t.len()) {
        std::cmp::Ordering::Equal => None,
        std::cmp::Ordering::Greater => Some(format!(
            "today's G-code stops after {} code lines; the file on record goes on to {}",
            t.len(),
            e.len()
        )),
        std::cmp::Ordering::Less => Some(format!(
            "today's G-code has {} code lines; the file on record stops at {}",
            t.len(),
            e.len()
        )),
    }
}

#[test]
fn every_golden_part_still_makes_the_same_gcode() {
    // writing the files again on purpose, after checking today's output
    let update = std::env::var_os("GOLDEN_GCODE_UPDATE").is_some();
    let mut failed = vec![];
    for part in parts() {
        let today = match gcode_today(&part) {
            Ok(t) => t,
            Err(e) => {
                failed.push(format!("{}: {e}", part.name));
                continue;
            }
        };
        if update {
            fs::write(&part.expected, &today).expect("expected.nc can be written");
            continue;
        }
        let expected = fs::read_to_string(&part.expected)
            .unwrap_or_else(|_| panic!("{}: no expected.nc", part.name));
        if let Some(why) = first_difference(&expected, &today) {
            failed.push(format!("{}: {why}", part.name));
        }
    }
    assert!(
        failed.is_empty(),
        "The G-code for a golden part has changed.\n\n{}\n\n\
         If the change is meant, check the new G-code (cut a cut part again), then write the files \
         again: GOLDEN_GCODE_UPDATE=1 cargo nextest run -p powerwhittle golden_gcode \
         (tests/golden/README.md).",
        failed.join("\n\n")
    );
}

/// What `t` gets wrong as a cut in `doc`'s stock: no moves at all, or a move below the stock's
/// underside or further outside its sides than a bit's width.
fn out_of_place(doc: &Document, t: &powerwhittle_core::toolpath::Toolpath) -> Option<String> {
    if t.moves.is_empty() {
        return Some("makes no moves".into());
    }
    let job = &doc.job;
    let reach = t.tool.diameter.max(1.0);
    t.moves.iter().find_map(|m| {
        let p = m.to;
        let outside = p.x < -reach
            || p.y < -reach
            || p.x > job.width + reach
            || p.y > job.height + reach
            || p.z < -job.thickness - 0.01;
        outside.then(|| format!("goes to {p:?}, outside the stock"))
    })
}

#[test]
fn every_toolpath_of_every_part_cuts_and_stays_in_its_stock() {
    let mut wrong = vec![];
    for part in parts() {
        let doc = job_today(&part).unwrap_or_else(|e| panic!("{}: {e}", part.name));
        for t in doc.toolpaths.values() {
            if let Some(why) = out_of_place(&doc, t) {
                wrong.push(format!("{}, {}: {why}", part.name, t.name));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn numbers_a_hair_apart_are_the_same_and_a_real_move_is_not() {
    assert!(same(
        &words("G1 X10.0004 Y5 F1200"),
        &words("g1 x10 y5.0 f1200 (note)")
    ));
    assert!(!same(&words("G1 X10.01 Y5"), &words("G1 X10 Y5")));
    assert!(!same(&words("G1 X10 Y5"), &words("G1 X10 Y5 Z-1")));
    assert!(!same(&words("G0 X10"), &words("G1 X10")));
    // a comment-only line is no code line, so a changed date in one is not a difference
    let a = "(made 2025-01-01)\nG0 Z5\nG1 X1\n";
    let b = "(made 2026-12-13)\nG0 Z5.0\nG1 X1\n";
    assert_eq!(first_difference(a, b), None);
    let shorter = first_difference("G0 Z5\nG1 X1\n", "G0 Z5\n").unwrap();
    assert!(shorter.contains("stops after 1"), "{shorter}");
    let moved = first_difference("G0 Z5\nG1 X1\n", "G0 Z5\nG1 X2\n").unwrap();
    assert!(
        moved.contains("G1 X1") && moved.contains("G1 X2"),
        "{moved}"
    );
}
