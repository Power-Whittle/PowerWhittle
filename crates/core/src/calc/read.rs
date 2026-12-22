//! Reading a formula: its pieces (numbers, names, units, signs, and whether a space comes
//! before each), then the sum they make, each quantity converted to the working units first.

use super::{Problem, Values, material_word, unit_mm, variable};

/// One piece of a formula.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Piece {
    /// A number, and whether it is whole (no point), as a mixed number's parts are.
    Number(f64, bool),
    Name(String),
    /// `{name}`, as variables once had to be written.
    Braced(String),
    /// `"`: inches.
    Inches,
    /// `'`: feet.
    Feet,
    /// `+ - * / ^ ( ) |`
    Sign(char),
}

/// A piece, whether a space comes before it, and where it is in the formula.
#[derive(Clone, Debug)]
pub(super) struct Token {
    pub piece: Piece,
    pub gap: bool,
    pub span: std::ops::Range<usize>,
}

/// `text` with the signs and quotes a keyboard or a printed page may give made plain ones:
/// curly quotes, the minus, times and divide signs.
pub(super) fn plain(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '″' | '”' | '“' => '"',
            '′' | '’' | '‘' => '\'',
            '\u{2212}' => '-',
            '×' => '*',
            '÷' => '/',
            other => other,
        })
        .collect()
}

/// The pieces of `text` (already [`plain`]).
pub(super) fn pieces(text: &str) -> Result<Vec<Token>, Problem> {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let end = |i: usize| chars.get(i).map_or(text.len(), |(at, _)| *at);
    let mut out = Vec::new();
    let mut i = 0;
    let mut gap = false;
    while let Some(&(start, c)) = chars.get(i) {
        if c.is_whitespace() {
            gap = true;
            i += 1;
            continue;
        }
        let from = i;
        let piece = if c.is_ascii_digit() || c == '.' {
            while chars
                .get(i)
                .is_some_and(|(_, c)| c.is_ascii_digit() || *c == '.')
            {
                i += 1;
            }
            let number = &text[start..end(i)];
            let n: f64 = number.parse().map_err(|_| Problem::NotASum)?;
            Piece::Number(n, !number.contains('.'))
        } else if c.is_ascii_alphabetic() || c == '_' {
            while chars
                .get(i)
                .is_some_and(|(_, c)| c.is_ascii_alphanumeric() || *c == '_')
            {
                i += 1;
            }
            Piece::Name(text[start..end(i)].to_owned())
        } else if c == '{' {
            i += 1;
            while chars.get(i).is_some_and(|(_, c)| *c != '}') {
                i += 1;
            }
            if chars.get(i).is_none() {
                return Err(Problem::MissingBracket);
            }
            let name = text[end(from + 1)..end(i)].trim().to_owned();
            i += 1;
            Piece::Braced(name)
        } else {
            i += 1;
            match c {
                '"' => Piece::Inches,
                '\'' => Piece::Feet,
                '+' | '-' | '*' | '/' | '^' | '(' | ')' | '|' => Piece::Sign(c),
                _ => return Err(Problem::NotASum),
            }
        };
        out.push(Token {
            piece,
            gap,
            span: start..end(i),
        });
        gap = false;
    }
    Ok(out)
}

/// What a quantity is: a length (in the working units), a bare number that takes the
/// working units beside a length in a + or −, or a ratio of two lengths, the same in any
/// units.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Dim {
    Bare,
    Length,
    Ratio,
}

#[derive(Clone, Copy, Debug)]
struct Q {
    v: f64,
    dim: Dim,
}

/// A quantity as written: whether it is a number written out (not a name or a bracket),
/// and the unit after it, if any (millimetres in one).
struct Written {
    q: Q,
    literal: bool,
    unit: Option<f64>,
}

pub(super) struct Reader<'a> {
    text: &'a str,
    tokens: Vec<Token>,
    at: usize,
    values: &'a Values,
    /// Millimetres in one of the working units; none in a box that is no length.
    work: Option<f64>,
    /// A prefix said the working units.
    prefixed: bool,
}

impl<'a> Reader<'a> {
    pub(super) fn new(text: &'a str, tokens: Vec<Token>, values: &'a Values) -> Self {
        Self {
            text,
            tokens,
            at: 0,
            values,
            work: values.units,
            prefixed: false,
        }
    }

    fn peek(&self) -> Option<&Piece> {
        self.tokens.get(self.at).map(|t| &t.piece)
    }

    fn piece_at(&self, at: usize) -> Option<(&Piece, bool)> {
        self.tokens.get(at).map(|t| (&t.piece, t.gap))
    }

    fn eat(&mut self, c: char) -> bool {
        let found = self.peek() == Some(&Piece::Sign(c));
        if found {
            self.at += 1;
        }
        found
    }

    /// The whole formula, in the box's units.
    pub(super) fn formula(&mut self) -> Result<f64, Problem> {
        if self.tokens.is_empty() {
            return Err(Problem::Empty);
        }
        self.prefix()?;
        let q = self.sum()?;
        if self.peek().is_some() {
            return Err(Problem::NotASum);
        }
        let v = match (self.work, self.values.units, q.dim) {
            (Some(work), Some(shown), Dim::Bare | Dim::Length) => q.v * work / shown,
            _ => q.v,
        };
        if v.is_finite() {
            Ok(v)
        } else {
            Err(Problem::DividedByZero)
        }
    }

    /// `in|`, `mm|`… at the start: the units the formula works in.
    fn prefix(&mut self) -> Result<(), Problem> {
        if self.piece_at(1).map(|(p, _)| p) != Some(&Piece::Sign('|')) {
            return Ok(());
        }
        let mm = match self.peek() {
            Some(Piece::Name(word)) => {
                unit_mm(word).ok_or_else(|| Problem::UnknownUnits(word.clone()))?
            }
            Some(Piece::Inches) => 25.4,
            Some(Piece::Feet) => 304.8,
            _ => return Err(Problem::NotASum),
        };
        if self.values.units.is_none() {
            return Err(Problem::NotALength);
        }
        self.work = Some(mm);
        self.prefixed = true;
        self.at = 2;
        Ok(())
    }

    /// Terms joined by `+` and `-`: a bare number beside a length is one in working units.
    fn sum(&mut self) -> Result<Q, Problem> {
        let mut v = self.product()?;
        loop {
            let sign = if self.eat('+') {
                1.0
            } else if self.eat('-') {
                -1.0
            } else {
                return Ok(v);
            };
            let w = self.product()?;
            let dim = match (v.dim, w.dim) {
                (Dim::Length, _) | (_, Dim::Length) => Dim::Length,
                (Dim::Ratio, Dim::Ratio) => Dim::Ratio,
                _ => Dim::Bare,
            };
            v = Q {
                v: v.v + sign * w.v,
                dim,
            };
        }
    }

    /// Signed powers joined by `*` and `/`.
    fn product(&mut self) -> Result<Q, Problem> {
        let mut v = self.unary()?;
        loop {
            if self.eat('*') {
                let w = self.unary()?;
                let dim = match (v.dim, w.dim) {
                    (Dim::Length, Dim::Length) => self.both_lengths()?,
                    (Dim::Length, _) | (_, Dim::Length) => Dim::Length,
                    (Dim::Ratio, Dim::Ratio) => Dim::Ratio,
                    _ => Dim::Bare,
                };
                v = Q { v: v.v * w.v, dim };
            } else if self.eat('/') {
                let w = self.unary()?;
                if w.v == 0.0 {
                    return Err(Problem::DividedByZero);
                }
                let dim = match (v.dim, w.dim) {
                    (Dim::Length, Dim::Length) | (Dim::Ratio, Dim::Ratio) => Dim::Ratio,
                    (Dim::Length, _) => Dim::Length,
                    (_, Dim::Length) => self.both_lengths()?,
                    _ => Dim::Bare,
                };
                v = Q { v: v.v / w.v, dim };
            } else {
                return Ok(v);
            }
        }
    }

    /// What multiplying two lengths gives: a length in the working units once a prefix has
    /// said them; refused without one, as it would change with the job's units.
    fn both_lengths(&self) -> Result<Dim, Problem> {
        if self.prefixed {
            Ok(Dim::Length)
        } else {
            Err(Problem::NeedsWorkingUnits)
        }
    }

    /// A leading sign applies after the power: -2^2 is -4.
    fn unary(&mut self) -> Result<Q, Problem> {
        if self.eat('-') {
            let q = self.unary()?;
            return Ok(Q { v: -q.v, ..q });
        }
        if self.eat('+') {
            return self.unary();
        }
        self.power()
    }

    /// `a ^ b`, right to left.
    fn power(&mut self) -> Result<Q, Problem> {
        let base = self.quantity()?;
        if self.eat('^') {
            let exponent = self.unary()?;
            if exponent.dim == Dim::Length {
                return Err(Problem::NeedsWorkingUnits);
            }
            let dim = match base.dim {
                Dim::Length => self.both_lengths()?,
                d => d,
            };
            return Ok(Q {
                v: base.v.powf(exponent.v),
                dim,
            });
        }
        Ok(base)
    }

    /// Whether what comes next starts a quantity of its own.
    fn starts_quantity(&self) -> bool {
        matches!(
            self.peek(),
            Some(Piece::Number(..) | Piece::Name(_) | Piece::Braced(_) | Piece::Sign('('))
        )
    }

    /// A quantity, and side by side with it the inches of a tape reading (`2' 3-1/2"`).
    /// Anything else beside it is refused: multiplying needs `*`.
    fn quantity(&mut self) -> Result<Q, Problem> {
        let start = self.tokens.get(self.at).map_or(0, |t| t.span.start);
        let first = self.measured()?;
        if !self.starts_quantity() {
            return Ok(first.q);
        }
        let first_text = self.text[start..self.tokens[self.at - 1].span.end].to_owned();
        let next_text = self.tokens[self.at].span.clone();
        let feet = first.literal && first.unit == Some(304.8);
        if feet {
            let second = self.measured()?;
            if second.literal && second.unit == Some(25.4) {
                return Ok(Q {
                    v: first.q.v + second.q.v,
                    dim: Dim::Length,
                });
            }
        }
        Err(Problem::SideBySide(
            first_text,
            self.text[next_text].to_owned(),
        ))
    }

    /// A quantity and the unit written after it, converted into the working units.
    fn measured(&mut self) -> Result<Written, Problem> {
        let (mut q, literal) = self.atom()?;
        let unit = match self.peek() {
            Some(Piece::Inches) => Some((25.4, "\"".to_owned())),
            Some(Piece::Feet) => Some((304.8, "'".to_owned())),
            Some(Piece::Name(word)) => unit_mm(word).map(|mm| (mm, word.clone())),
            _ => None,
        };
        let Some((mm, word)) = unit else {
            return Ok(Written {
                q,
                literal,
                unit: None,
            });
        };
        self.at += 1;
        if q.dim == Dim::Length {
            return Err(Problem::UnitsTwice(word));
        }
        let Some(working) = self.work else {
            return Err(Problem::NotALength);
        };
        q = Q {
            v: q.v * mm / working,
            dim: Dim::Length,
        };
        Ok(Written {
            q,
            literal,
            unit: Some(mm),
        })
    }

    /// Whether the pieces from `at` on are `-` `n` `/` `d` written together, `n` and `d`
    /// whole: the fraction a mixed number adds to its whole number.
    fn mixed_at(&self, at: usize) -> Option<f64> {
        let together = |i: usize| self.piece_at(i).filter(|(_, gap)| !gap).map(|(p, _)| p);
        let whole = |i: usize| match together(i) {
            Some(Piece::Number(n, true)) => Some(*n),
            _ => None,
        };
        (together(at) == Some(&Piece::Sign('-'))).then_some(())?;
        let top = whole(at + 1)?;
        (together(at + 2) == Some(&Piece::Sign('/'))).then_some(())?;
        Some(top / whole(at + 3)?)
    }

    /// Whether the piece at `at` is a unit.
    fn unit_at(&self, at: usize) -> bool {
        match self.piece_at(at).map(|(p, _)| p) {
            Some(Piece::Inches | Piece::Feet) => true,
            Some(Piece::Name(w)) => unit_mm(w).is_some(),
            _ => false,
        }
    }

    /// A number (a mixed number such as `1-1/2`, a fraction with a unit such as `1/2"`),
    /// a name, `{name}`, or a bracket; whether it is a number written out.
    fn atom(&mut self) -> Result<(Q, bool), Problem> {
        let bare = |v| Q { v, dim: Dim::Bare };
        let Some(piece) = self.peek().cloned() else {
            return Err(Problem::NotASum);
        };
        self.at += 1;
        match piece {
            Piece::Sign('(') => {
                let q = self.sum()?;
                if self.eat(')') {
                    Ok((q, false))
                } else {
                    Err(Problem::MissingBracket)
                }
            }
            Piece::Braced(name) => {
                if name.contains(['"', '\'']) {
                    return Err(Problem::QuoteInName(name));
                }
                variable(&name, self.values)
                    .map(|v| (bare(v), false))
                    .ok_or(Problem::NoVariable(name))
            }
            Piece::Name(word) => {
                if unit_mm(&word).is_some() {
                    return Err(Problem::UnitAlone(word));
                }
                if let Some(v) = variable(&word, self.values) {
                    return Ok((bare(v), false));
                }
                let Some((v, length)) = material_word(&word, self.values) else {
                    return Err(Problem::NoVariable(word));
                };
                Ok(match (length, self.work, self.values.units) {
                    (true, Some(working), Some(shown)) => (
                        Q {
                            v: v * shown / working,
                            dim: Dim::Length,
                        },
                        false,
                    ),
                    _ => (bare(v), false),
                })
            }
            Piece::Number(n, whole) => {
                // 1-1/2: a whole number, and a fraction written onto it
                if whole && let Some(fraction) = self.mixed_at(self.at) {
                    self.at += 4;
                    return Ok((bare(n + fraction), true));
                }
                // 1/2": a fraction written together, with a unit after it, is one quantity
                if whole
                    && self.piece_at(self.at) == Some((&Piece::Sign('/'), false))
                    && let Some((Piece::Number(d, true), false)) = self.piece_at(self.at + 1)
                    && self.unit_at(self.at + 2)
                {
                    let d = *d;
                    if d == 0.0 {
                        return Err(Problem::DividedByZero);
                    }
                    self.at += 2;
                    return Ok((bare(n / d), true));
                }
                Ok((bare(n), true))
            }
            Piece::Inches => Err(Problem::UnitAlone("\"".to_owned())),
            Piece::Feet => Err(Problem::UnitAlone("'".to_owned())),
            Piece::Sign(_) => Err(Problem::NotASum),
        }
    }
}
