//! PowerWhittle's English is American English: center, color, gray, millimeter, catalog,
//! molding, canceled, organize. These check the English the app and its help show keeps to
//! it, and that Find Tool still finds a tool by its British spelling.

use super::bit_words::{files, root, shown_lines};
use super::*;
use std::path::PathBuf;

/// Pieces of British spellings: a word holding one is British ("centred", "greyed out").
const BRITISH_PIECES: &[&str] = &[
    "centre",
    "colour",
    "behaviour",
    "favour",
    "neighbour",
    "honour",
    "flavour",
    "harbour",
    "labour",
    "grey",
    "metre",
    "litre",
    "fibre",
    "calibre",
    "catalogue",
    "mould",
    "chequer",
    "aluminium",
    "licence",
    "anticlockwise",
    "judgement",
    "acknowledgement",
];

/// Whole British words.
const BRITISH_WORDS: &[&str] = &[
    "whilst",
    "programme",
    "programmes",
    "amongst",
    "learnt",
    "spelt",
    "misspelt",
    "cancelled",
    "cancelling",
    "labelled",
    "labelling",
    "unlabelled",
    "relabelled",
    "modelled",
    "modelling",
    "modeller",
    "travelled",
    "travelling",
    "levelled",
    "levelling",
    "bevelled",
    "chiselled",
    "swivelling",
    "spiralling",
    "signalled",
    "analyse",
    "analysed",
    "analysing",
];

/// Verbs Americans spell with -ize, before the ending ("organ" for organise, organisation).
const IZE_STEMS: &[&str] = &[
    "organ", "reorgan", "recogn", "unrecogn", "minim", "maxim", "optim", "unoptim", "custom",
    "normal", "serial", "deserial", "stabil", "capital", "raster", "vector", "special", "visual",
    "initial", "synchron", "summar", "priorit", "categor", "color", "author", "final", "random",
    "standard",
];

const IZE_ENDINGS: &[&str] = &[
    "ise", "ised", "ises", "ising", "iser", "isers", "isation", "isations",
];

/// Whether `word` (lower case) is spelled the British way.
fn is_british(word: &str) -> bool {
    BRITISH_PIECES.iter().any(|piece| word.contains(piece))
        || BRITISH_WORDS.contains(&word)
        || IZE_STEMS.iter().any(|stem| {
            word.strip_prefix(stem)
                .is_some_and(|ending| IZE_ENDINGS.contains(&ending))
        })
}

/// The British words in `text`, each with where: `place` and the line. Words joined to
/// others by `_` are names in code (`fill_colour`), not words shown, and link targets and
/// `code` are left out.
fn british_words(place: &str, text: &str, found: &mut Vec<String>) {
    for (n, line) in text.lines().enumerate() {
        let shown = without_code(line);
        let chars: Vec<char> = shown.chars().collect();
        let mut at = 0;
        while at < chars.len() {
            if !chars[at].is_alphabetic() {
                at += 1;
                continue;
            }
            let start = at;
            while at < chars.len() && chars[at].is_alphabetic() {
                at += 1;
            }
            let joined = |i: Option<&char>| i.is_some_and(|c| *c == '_' || c.is_ascii_digit());
            if joined(start.checked_sub(1).and_then(|i| chars.get(i))) || joined(chars.get(at)) {
                continue;
            }
            let word: String = chars[start..at].iter().collect::<String>().to_lowercase();
            if is_british(&word) {
                found.push(format!("{place}:{}: {word:?} in {line:?}", n + 1));
            }
        }
    }
}

/// `line` without its `code`, link targets `](...)` and paths: names, not words.
fn without_code(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(at) = rest.find(['`', ']']) {
        out.push_str(&rest[..at]);
        let (open, close) = if rest[at..].starts_with('`') {
            ("`", '`')
        } else if rest[at..].starts_with("](") {
            ("](", ')')
        } else {
            out.push(']');
            rest = &rest[at + 1..];
            continue;
        };
        let after = &rest[at + open.len()..];
        rest = after.find(close).map_or("", |end| &after[end + 1..]);
    }
    out.push_str(rest);
    out.split_whitespace()
        .filter(|w| !w.contains('/'))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Names that keep their British spelling because they are saved in people's files: the
/// group a Bit Library keeps makers' catalogs in, the Analyse sub-tab an options file may name, and
/// the Materials Library's own material
/// names (a job names its material, and a library saved before keeps its edits by name).
/// Renaming one needs a migration of what is saved.
const KEPT_NAMES: &[&str] = &["Catalogues", "Analyse"];

/// Files whose shown words are saved names ([`KEPT_NAMES`]): the Materials Library's
/// materials, and the words that sort them into classes.
const SAVED_NAME_FILES: &[&str] = &["material_library.rs", "material_class.rs"];

/// The words a Rust file shows ([`shown_lines`]): its doc comments' text and its string
/// literals' contents. A literal with no spaces that is not one capitalized word is a name
/// (a Fluent key, an id, a field: `"status-cancelled"`, `"colour"`), not words.
fn shown_words(lines: &str) -> String {
    let mut out = Vec::new();
    for line in lines.lines() {
        let code = line.trim_start();
        if code.starts_with("///") || code.starts_with("//!") {
            out.push(code[3..].to_owned());
            continue;
        }
        let mut words = Vec::new();
        let mut rest = line;
        while let Some(open) = rest.find('"') {
            let after = &rest[open + 1..];
            let mut end = None;
            let mut escaped = false;
            for (i, c) in after.char_indices() {
                match c {
                    _ if escaped => escaped = false,
                    '\\' => escaped = true,
                    '"' => {
                        end = Some(i);
                        break;
                    }
                    _ => {}
                }
            }
            // a string carried on to the next line: the rest of this one
            let literal = &after[..end.unwrap_or(after.len())];
            let one_capitalized_word = literal.len() > 1
                && literal.starts_with(|c: char| c.is_ascii_uppercase())
                && literal[1..].chars().all(|c| c.is_ascii_lowercase());
            let is_name = !literal.contains(' ') && !one_capitalized_word;
            if !is_name && !KEPT_NAMES.contains(&literal) {
                words.push(literal);
            }
            rest = end.map_or("", |e| &after[e + 1..]);
        }
        out.push(words.join(" | "));
    }
    out.join("\n")
}

/// The words of a help page or Fluent file people read: not a page's header (`see-also:`
/// names pages), not a Fluent key or comment, and not the `{ $values }` placed in the words.
fn shown_text(file: &std::path::Path, text: &str) -> String {
    let lines: Vec<&str> = if file.extension().is_some_and(|e| e == "ftl") {
        text.lines()
            .map(|line| match line.split_once(" = ") {
                Some((key, words)) if !key.starts_with(' ') || key.trim().starts_with('.') => words,
                // a comment, or a key whose words start on the next line
                _ if line.starts_with('#') || line.trim_end().ends_with(" =") => "",
                _ => line,
            })
            .collect()
    } else {
        let mut header = text.starts_with("---");
        text.lines()
            .enumerate()
            .map(|(n, line)| {
                if header {
                    header = n == 0 || line != "---";
                    ""
                } else {
                    line
                }
            })
            .collect()
    };
    lines
        .iter()
        .map(|line| without_values(line))
        .collect::<Vec<_>>()
        .join("\n")
}

/// `line` without its Fluent placeables (`{ $colours }`): names the code fills in.
fn without_values(line: &str) -> String {
    let mut out = String::new();
    let mut depth = 0;
    for c in line.chars() {
        match c {
            '{' => depth += 1,
            '}' if depth > 0 => depth -= 1,
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out
}

#[test]
fn the_english_words_are_american() {
    let root = root();
    let mut found = Vec::new();
    let mut texts = Vec::new();
    files(&root.join("crates/i18n/locales/en"), "ftl", &mut texts);
    files(&root.join("crates/help/pages"), "md", &mut texts);
    for file in &texts {
        let text = std::fs::read_to_string(file).unwrap();
        british_words(
            &file.display().to_string(),
            &shown_text(file, &text),
            &mut found,
        );
    }
    let mut code = Vec::new();
    for dir in [
        "app/src",
        "tool-database/src",
        "machines/src",
        "core/src",
        "commands",
    ] {
        files(&root.join("crates").join(dir), "rs", &mut code);
    }
    let mut gadgets = Vec::new();
    files(&root.join("crates/app/gadgets"), "lua", &mut gadgets);
    // tests, the British words Find Tool finds tools by, and saved names may say them
    let left_out = ["tests.rs", "american_words.rs", "tool_names.rs"];
    let is_left_out = |f: &&PathBuf| {
        left_out
            .iter()
            .chain(SAVED_NAME_FILES)
            .any(|name| f.ends_with(name))
            || f.to_string_lossy().ends_with("_tests.rs")
            || f.components().any(|c| c.as_os_str() == "tests")
    };
    for file in code.iter().filter(|f| !is_left_out(f)) {
        let source = std::fs::read_to_string(file).unwrap();
        let docs_shown =
            file.components().any(|c| c.as_os_str() == "commands") || source.contains("JsonSchema");
        british_words(
            &file.display().to_string(),
            &shown_words(&shown_lines(&source, docs_shown)),
            &mut found,
        );
    }
    for file in &gadgets {
        // a gadget's form words are its string literals, as a Rust file's are
        let source = std::fs::read_to_string(file).unwrap();
        british_words(
            &file.display().to_string(),
            &shown_words(&source),
            &mut found,
        );
    }
    assert!(
        found.is_empty(),
        "these are British spellings; PowerWhittle writes American English \
         (CONTRIBUTING.md, American English):\n{}",
        found.join("\n")
    );
}

#[test]
fn the_check_finds_british_spellings() {
    let mut found = Vec::new();
    british_words("x", "Centre the colour, then minimise it", &mut found);
    british_words("x", "Greyed out until it is cancelled", &mut found);
    assert_eq!(found.len(), 5, "{found:#?}");
}

#[test]
fn the_check_leaves_names_and_american_words_alone() {
    let mut found = Vec::new();
    british_words("x", "Center the color, then minimize it", &mut found);
    british_words("x", "the fill_colour field in `centre.rs`", &mut found);
    british_words("x", "see [Molding](tools/moulding_toolpath.md)", &mut found);
    british_words(
        "x",
        "otherwise, raise the analyses; a tool installed",
        &mut found,
    );
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn find_tool_finds_a_tool_by_its_british_spelling() {
    for (id, name, typed) in [
        ("moulding_toolpath", "Molding Toolpath", "moulding"),
        ("layer_colour", "Layer Color", "colour"),
        ("center_mark", "Center Mark", "Centre"),
        ("gray", "Grayscale", "grey"),
    ] {
        assert!(found_by(id, name, typed), "{typed:?} finds {name}");
    }
    assert!(found_by("moulding_toolpath", "Molding Toolpath", "molding"));
    assert!(!found_by("draw_circle", "Draw Circle", "colour"));
}

#[test]
fn shown_words_are_words_not_names() {
    let shown = shown_words(
        "    tr!(\"status-cancelled-nothing-done\");\n    \
         #[schemars(extend(\"x-kind\" = \"colour\"))]\n    \
         label: \"Centre\",\n    \
         hint: \"Pick the colour you want\",\n    \
         /// Draws it grey\n    \
         let folder = \"Catalogues\";",
    );
    let mut found = Vec::new();
    british_words("x", &shown, &mut found);
    assert_eq!(found.len(), 3, "Centre, colour and grey: {found:#?}");
}

#[test]
fn a_help_pages_header_and_fluent_values_are_not_words() {
    let page = "---\nreviewed: 2026-12-26\nsee-also: favourites, toolbars\n---\n\nPick a color.";
    let ftl = "status-traced = Colors to trace: { $colours }\nstatus-x =\n    In the center";
    let mut found = Vec::new();
    british_words(
        "x",
        &shown_text(std::path::Path::new("a.md"), page),
        &mut found,
    );
    british_words(
        "x",
        &shown_text(std::path::Path::new("a.ftl"), ftl),
        &mut found,
    );
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn find_tool_still_finds_a_british_name_and_words_like_analysis() {
    // a gadget of the user's own keeps the name they gave it
    assert!(found_by("gadget_mine", "Centre Finder", "centre"));
    assert!(found_by("gadget_mine", "Centre Finder", "center"));
    assert!(found_by("analysis", "Toolpath Analysis", "analysis"));
    assert!(found_by("analyze", "Analyze", "analyse"));
}
