//! Calculation edit boxes: a number field may hold a formula, worked out when it is entered.
//! `+ - * / ^`, brackets, and words for stored values: W, X or width the material width, H, Y
//! or height its height, T, Z or thickness its thickness, P or pi π, and a document variable
//! by its name (or `{name}`, as it once had to be). Document variables may be formulas of their
//! own ([`resolve`]).
//!
//! Units: a quantity may have one written after it (`"` or `in`, `'` or `ft`, `mm`, `cm`,
//! `m`). Each quantity is converted to the working units first (the box's, or those a prefix
//! such as `in|` says); then the sum is worked out as usual. A bare number in a + or − is in
//! the working units; beside × or ÷ it is a count. Written together is one quantity
//! (`3-1/2"` is three and a half inches), spaces separate pieces (`3 - 1/2"` is a sum), and
//! side by side two pieces add up only as a tape reads, feet then inches (`2' 3-1/2"`).

mod old;
mod read;

pub use old::upgraded;

/// What the letters stand for, in the units the box shows, and the document variables.
#[derive(Clone, Debug, Default)]
pub struct Values {
    pub width: f64,
    pub height: f64,
    pub thickness: f64,
    pub variables: std::collections::BTreeMap<String, f64>,
    /// Millimeters in one of the box's units; `None` for a box that is no length (a count,
    /// an angle), which takes no units.
    pub units: Option<f64>,
}

/// Why a formula comes to no number, as the box says it.
#[derive(Clone, Debug, PartialEq)]
pub enum Problem {
    Empty,
    /// Not a number or a sum: a sign with nothing after it, a stray bracket.
    NotASum,
    MissingBracket,
    /// A name that is no variable (never taken as 1).
    NoVariable(String),
    /// A unit with no number before it.
    UnitAlone(String),
    /// A unit after something that has units already.
    UnitsTwice(String),
    /// Two lengths multiplied without a prefix saying the units to work in.
    NeedsWorkingUnits,
    /// Units in a box that is no length.
    NotALength,
    /// A prefix that is no unit.
    UnknownUnits(String),
    /// Two pieces side by side that are no tape reading: what was written first, then next.
    SideBySide(String, String),
    /// A name with a quote in it.
    QuoteInName(String),
    DividedByZero,
}

impl Problem {
    /// What the box says, in the language shown.
    pub fn words(&self) -> String {
        use powerwhittle_i18n::tr;
        match self {
            Self::Empty => tr!("formula-empty"),
            Self::NotASum => tr!("formula-not-a-sum"),
            Self::MissingBracket => tr!("formula-missing-bracket"),
            Self::NoVariable(name) => tr!("formula-no-variable", name = name.clone()),
            Self::UnitAlone(unit) => tr!("formula-unit-alone", unit = unit.clone()),
            Self::UnitsTwice(unit) => tr!("formula-units-twice", unit = unit.clone()),
            Self::NeedsWorkingUnits => tr!("formula-needs-working-units"),
            Self::NotALength => tr!("formula-not-a-length"),
            Self::UnknownUnits(prefix) => tr!("formula-unknown-units", prefix = prefix.clone()),
            Self::SideBySide(a, b) => tr!("formula-side-by-side", a = a.clone(), b = b.clone()),
            Self::QuoteInName(name) => tr!("formula-quote-in-name", name = name.clone()),
            Self::DividedByZero => tr!("formula-divided-by-zero"),
        }
    }
}

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.words())
    }
}

/// The value of `text`, a number or a formula; a trailing `=` is allowed. `None` when it is
/// not one ([`work_out`] says why).
pub fn evaluate(text: &str, values: &Values) -> Option<f64> {
    work_out(text, values).ok()
}

/// The value of `text` in the box's units, or why it has none.
pub fn work_out(text: &str, values: &Values) -> Result<f64, Problem> {
    let text = read::plain(text);
    let text = text.trim().trim_end_matches('=');
    let tokens = read::pieces(text)?;
    read::Reader::new(text, tokens, values).formula()
}

/// Millimeters in one of the unit `word` names: `in`, `ft`, `mm`, `cm` in any case, and `m`
/// (only small: `M` is free for a variable).
fn unit_mm(word: &str) -> Option<f64> {
    if word == "m" {
        return Some(1000.0);
    }
    match word.to_ascii_lowercase().as_str() {
        "in" => Some(25.4),
        "ft" => Some(304.8),
        "mm" => Some(1.0),
        "cm" => Some(10.0),
        _ => None,
    }
}

/// What a word means when it is one of the material's or a constant: `w` or `width`, `t` or
/// `thickness`, `p` or `pi`; any case. Whether it is a length.
fn material_word(word: &str, v: &Values) -> Option<(f64, bool)> {
    match word.to_ascii_lowercase().as_str() {
        "w" | "x" | "width" => Some((v.width, true)),
        "h" | "y" | "height" => Some((v.height, true)),
        "t" | "z" | "thickness" => Some((v.thickness, true)),
        "p" | "pi" => Some((std::f64::consts::PI, false)),
        _ => None,
    }
}

/// The document variable named `name`: written as named, or failing that in any case.
fn variable(name: &str, v: &Values) -> Option<f64> {
    v.variables.get(name).copied().or_else(|| {
        v.variables
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, &value)| value)
    })
}

/// `formula` with each whole name in `renames` (any case, braced or not) made the new one.
/// A number's own digits, and a name that only starts like one, are let be.
pub fn rename_in(formula: &str, renames: &[(&str, &str)]) -> String {
    let mut out = String::new();
    let mut chars = formula.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_ascii_alphabetic() {
            let mut word = String::from(c);
            while let Some(&next) = chars.peek() {
                if !(next.is_ascii_alphanumeric() || next == '_') {
                    break;
                }
                word.push(next);
                chars.next();
            }
            let now = renames
                .iter()
                .find(|(was, _)| was.eq_ignore_ascii_case(&word))
                .map_or(word.as_str(), |(_, now)| now);
            out.push_str(now);
        } else if c.is_ascii_digit() || c == '.' {
            out.push(c);
            while let Some(&next) = chars.peek() {
                if !(next.is_ascii_alphanumeric() || next == '.') {
                    break;
                }
                out.push(next);
                chars.next();
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Whether `name` is kept for the material, a constant or a unit, so a document variable
/// cannot have it: `width` `height` `thickness` `pi`, the letters T Z W H P, the units `in`
/// `ft` `mm` `cm` `m`, and any name with a quote in it. X and Y are free: a variable named `x`
/// is used in place of the material's width.
pub fn is_taken(name: &str) -> bool {
    name.contains(['"', '\'', '″', '′', '”', '’', '“', '‘'])
        || unit_mm(name).is_some()
        || matches!(
            name.to_ascii_lowercase().as_str(),
            "width" | "height" | "thickness" | "pi" | "t" | "z" | "w" | "h" | "p"
        )
}

/// The names a formula uses, braced or not, other than the units and the names kept for the
/// material and π: X and Y are in, as a variable may have one.
fn names_in(text: &str) -> Vec<String> {
    let text = read::plain(text);
    read::pieces(&text)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|t| match t.piece {
            read::Piece::Braced(name) => Some(name),
            read::Piece::Name(word) if !is_taken(&word) => Some(word),
            _ => None,
        })
        .collect()
}

/// Every document variable worked out from what was typed for it (`sums`, by name): a number,
/// or a sum of numbers, the material (`material`, its variables unused) and other variables,
/// in any order. Says which variable cannot be worked out, and why, when one cannot.
pub fn resolve(
    sums: &std::collections::BTreeMap<String, String>,
    material: &Values,
) -> Result<std::collections::BTreeMap<String, f64>, String> {
    let worked = resolve_each(sums, material);
    match worked.iter().find_map(|(_, w)| w.as_ref().err()) {
        Some(why) => Err(why.clone()),
        None => Ok(worked
            .into_iter()
            .filter_map(|(name, w)| w.ok().map(|v| (name, v)))
            .collect()),
    }
}

/// Each document variable on its own: what it comes to, or why it cannot be worked out, so
/// a list of them can show every row's value and only the rows in trouble say so.
pub fn resolve_each(
    sums: &std::collections::BTreeMap<String, String>,
    material: &Values,
) -> std::collections::BTreeMap<String, Result<f64, String>> {
    let defined = |n: &str| sums.keys().find(|k| k.eq_ignore_ascii_case(n)).cloned();
    let uses =
        |sum: &str| -> Vec<String> { names_in(sum).iter().filter_map(|n| defined(n)).collect() };
    let mut known = Values {
        variables: std::collections::BTreeMap::new(),
        ..material.clone()
    };
    let mut out = std::collections::BTreeMap::new();
    // each pass works out those whose variables are all worked out: one named like a letter
    // of the material must be, or the letter would be read as the material
    let mut left: Vec<(&String, &String)> = sums.iter().collect();
    loop {
        let before = left.len();
        left.retain(|(name, sum)| {
            if !uses(sum).iter().all(|u| known.variables.contains_key(u)) {
                return true;
            }
            let worked = work_out(sum, &known);
            if let Ok(value) = worked {
                known.variables.insert((*name).clone(), value);
            }
            out.insert(
                (*name).clone(),
                worked.map_err(|why| why_not(name, sum, &why, sums)),
            );
            false
        });
        if left.is_empty() || left.len() == before {
            break;
        }
    }
    // those left wait on a variable that is waiting too, or on one that failed
    for (name, sum) in &left {
        let failed: Vec<String> = uses(sum)
            .into_iter()
            .filter(|u| matches!(out.get(u), Some(Err(_))))
            .collect();
        let why = if let Some(first) = failed.first() {
            format!("{name} uses {first}, which cannot be worked out")
        } else {
            let waiting: Vec<&str> = left
                .iter()
                .filter(|(_, s)| !uses(s).is_empty())
                .map(|(n, _)| n.as_str())
                .collect();
            format!(
                "{} use each other, so none of them can be worked out",
                waiting.join(", ")
            )
        };
        out.insert((*name).clone(), Err(why));
    }
    out
}

/// Why `name`'s `sum` is no number though every variable it uses is: a name that is no
/// variable and no letter of the material, or what the formula itself says (`why`).
fn why_not(
    name: &str,
    sum: &str,
    why: &Problem,
    sums: &std::collections::BTreeMap<String, String>,
) -> String {
    let defined = |n: &str| sums.keys().any(|k| k.eq_ignore_ascii_case(n));
    let material = |n: &str| material_word(n, &Values::default()).is_some();
    match names_in(sum)
        .into_iter()
        .find(|n| !defined(n) && !material(n))
    {
        Some(missing) => format!("{name} uses {missing}, which is not a variable"),
        None => format!("{name}: {why}"),
    }
}

#[cfg(test)]
mod tests;
