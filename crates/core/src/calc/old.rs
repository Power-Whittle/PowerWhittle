//! Formulas written before units came in: I meant inches (÷ 25.4) and M millimeters
//! (× 25.4), `'` after something twelve of it whatever the box's units, and spaces were
//! ignored (so `3-1/2` was three take away a half). [`upgraded`] writes one in today's
//! language so it still comes to the same number.

use super::{Values, variable, work_out};

/// `formula`, as written before units, rewritten so it comes to the same number now with
/// `values`: `2*M` in a millimeter box becomes `2"`, `3-1/2` becomes `3 - 1/2`. `None` when it
/// needs no change, or never came to a number. A rewrite that cannot be checked equal
/// becomes the number it came to.
pub fn upgraded(formula: &str, values: &Values) -> Option<String> {
    let old = old_value(formula, values)?;
    let same = |text: &str| {
        work_out(text, values).is_ok_and(|v| (v - old).abs() <= 1e-9 * old.abs().max(1.0))
    };
    if same(formula) {
        return None;
    }
    let tokens = tokens(formula);
    let smart = written(&in_units(&tokens, values), values);
    if same(&smart) {
        return Some(smart);
    }
    let exact = written(&tokens, values);
    if same(&exact) {
        return Some(exact);
    }
    let number = format!("{old:.9}");
    Some(
        number
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_owned(),
    )
}

/// A piece of an old formula (spaces dropped).
#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Number(String),
    Word(String),
    Braced(String),
    Sign(char),
    /// Written as it is: a number with its unit.
    Raw(String),
}

fn tokens(formula: &str) -> Vec<Tok> {
    let chars: Vec<char> = formula
        .trim()
        .trim_end_matches('=')
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(&c) = chars.get(i) {
        let run = |i: &mut usize, keep: &dyn Fn(char) -> bool| {
            let start = *i;
            while chars.get(*i).is_some_and(|&c| keep(c)) {
                *i += 1;
            }
            chars[start..*i].iter().collect::<String>()
        };
        if c.is_ascii_digit() || c == '.' {
            out.push(Tok::Number(run(&mut i, &|c| {
                c.is_ascii_digit() || c == '.'
            })));
        } else if c.is_ascii_alphabetic() {
            out.push(Tok::Word(run(&mut i, &|c| {
                c.is_ascii_alphanumeric() || c == '_'
            })));
        } else if c == '{' {
            i += 1;
            let name = run(&mut i, &|c| c != '}');
            i += 1;
            out.push(Tok::Braced(name));
        } else {
            out.push(Tok::Sign(c));
            i += 1;
        }
    }
    out
}

/// Whether `word` was the old inch (`i`) or millimeter (`m`) letter here: not a variable.
fn old_letter(word: &str, letter: &str, values: &Values) -> bool {
    word.eq_ignore_ascii_case(letter) && variable(word, values).is_none()
}

/// `tokens` with a number converted by I or M written with its unit instead, where the box
/// is in the units it converted to: `2*M` in a millimeter box is `2"`.
fn in_units(tokens: &[Tok], values: &Values) -> Vec<Tok> {
    let (to, from, unit) = match values.units {
        Some(mm) if (mm - 1.0).abs() < 1e-12 => ("m", "i", "\""),
        Some(mm) if (mm - 25.4).abs() < 1e-12 => ("i", "m", "mm"),
        _ => return tokens.to_vec(),
    };
    let letter = |t: &Tok, l: &str| matches!(t, Tok::Word(w) if old_letter(w, l, values));
    let mut out = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        let three = tokens.get(i..i + 3);
        let n = match three {
            Some([Tok::Number(n), Tok::Sign('*'), l]) if letter(l, to) => Some(n),
            Some([l, Tok::Sign('*'), Tok::Number(n)]) if letter(l, to) => Some(n),
            Some([Tok::Number(n), Tok::Sign('/'), l]) if letter(l, from) => Some(n),
            _ => None,
        };
        if let Some(n) = n {
            out.push(Tok::Raw(format!("{n}{unit}")));
            i += 3;
        } else {
            out.push(tokens[i].clone());
            i += 1;
        }
    }
    out
}

/// `tokens` written in today's language: I and M as the numbers they were, `'` as twelve
/// of what is before it (left as feet only after a number in an inch box), and a space each
/// side of a + or − between two quantities, so nothing reads as a mixed number.
fn written(tokens: &[Tok], values: &Values) -> String {
    let inch_box = values.units.is_some_and(|mm| (mm - 25.4).abs() < 1e-12);
    // each quantity whole, so `'` can take the one before it; and whether it is one
    let mut parts: Vec<(String, bool)> = Vec::new();
    let mut open: Vec<usize> = Vec::new();
    for t in tokens {
        match t {
            Tok::Number(n) => parts.push((n.clone(), true)),
            Tok::Raw(r) => parts.push((r.clone(), true)),
            Tok::Braced(name) => parts.push((format!("{{{name}}}"), true)),
            Tok::Word(w) if old_letter(w, "i", values) => parts.push(("(1/25.4)".into(), true)),
            Tok::Word(w) if old_letter(w, "m", values) => parts.push(("25.4".into(), true)),
            Tok::Word(w) => {
                // a variable as it is named: `m` alone would be meters now
                let named = values
                    .variables
                    .keys()
                    .find(|k| k.eq_ignore_ascii_case(w))
                    .cloned()
                    .unwrap_or_else(|| w.clone());
                parts.push((named, true));
            }
            Tok::Sign('(') => {
                open.push(parts.len());
                parts.push(("(".into(), false));
            }
            Tok::Sign(')') => {
                parts.push((")".into(), true));
                if let Some(at) = open.pop() {
                    let group: String = parts.drain(at..).map(|(p, _)| p).collect();
                    parts.push((group, true));
                }
            }
            Tok::Sign('\'') => {
                if let Some((before, true)) = parts.pop() {
                    let number = before.parse::<f64>().is_ok();
                    let feet = if inch_box && number {
                        format!("{before}'")
                    } else {
                        format!("({before}*12)")
                    };
                    parts.push((feet, true));
                }
            }
            Tok::Sign(c @ ('+' | '-')) if parts.last().is_some_and(|(_, q)| *q) => {
                parts.push((format!(" {c} "), false));
            }
            Tok::Sign(c) => parts.push((c.to_string(), false)),
        }
    }
    parts.into_iter().map(|(p, _)| p).collect()
}

/// What `text` came to before units: the reader as it was.
fn old_value(text: &str, values: &Values) -> Option<f64> {
    let text = text.trim().trim_end_matches('=');
    let tokens: Vec<char> = text.chars().filter(|c| !c.is_whitespace()).collect();
    let mut p = Old {
        tokens: &tokens,
        at: 0,
        values,
    };
    let v = p.sum()?;
    (p.at == tokens.len() && v.is_finite()).then_some(v)
}

struct Old<'a> {
    tokens: &'a [char],
    at: usize,
    values: &'a Values,
}

impl Old<'_> {
    fn peek(&self) -> Option<char> {
        self.tokens.get(self.at).copied()
    }

    fn eat(&mut self, c: char) -> bool {
        let found = self.peek() == Some(c);
        if found {
            self.at += 1;
        }
        found
    }

    fn sum(&mut self) -> Option<f64> {
        let mut v = self.product()?;
        loop {
            if self.eat('+') {
                v += self.product()?;
            } else if self.eat('-') {
                v -= self.product()?;
            } else {
                return Some(v);
            }
        }
    }

    fn product(&mut self) -> Option<f64> {
        let mut v = self.unary()?;
        loop {
            if self.eat('*') {
                v *= self.unary()?;
            } else if self.eat('/') {
                v /= self.unary()?;
            } else {
                return Some(v);
            }
        }
    }

    fn unary(&mut self) -> Option<f64> {
        if self.eat('-') {
            return Some(-self.unary()?);
        }
        if self.eat('+') {
            return self.unary();
        }
        self.power()
    }

    fn power(&mut self) -> Option<f64> {
        let base = self.atom()?;
        let base = if self.eat('\'') { base * 12.0 } else { base };
        if self.eat('^') {
            return Some(base.powf(self.unary()?));
        }
        Some(base)
    }

    fn atom(&mut self) -> Option<f64> {
        if self.eat('{') {
            let start = self.at;
            while self.peek().is_some_and(|c| c != '}') {
                self.at += 1;
            }
            let name: String = self.tokens[start..self.at].iter().collect();
            return self
                .eat('}')
                .then(|| self.values.variables.get(&name).copied())
                .flatten();
        }
        if self.eat('(') {
            let v = self.sum()?;
            return self.eat(')').then_some(v);
        }
        let c = self.peek()?;
        if c.is_ascii_digit() || c == '.' {
            let start = self.at;
            while self.peek().is_some_and(|c| c.is_ascii_digit() || c == '.') {
                self.at += 1;
            }
            let number: String = self.tokens[start..self.at].iter().collect();
            return number.parse().ok();
        }
        if !c.is_ascii_alphabetic() {
            return None;
        }
        let start = self.at;
        while self
            .peek()
            .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            self.at += 1;
        }
        let word: String = self.tokens[start..self.at].iter().collect();
        variable(&word, self.values).or_else(|| match word.to_ascii_lowercase().as_str() {
            "w" | "x" | "width" => Some(self.values.width),
            "h" | "y" | "height" => Some(self.values.height),
            "t" | "z" | "thickness" => Some(self.values.thickness),
            "p" | "pi" => Some(std::f64::consts::PI),
            "i" => Some(1.0 / 25.4),
            "m" => Some(25.4),
            _ => None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn box_in(units: f64) -> Values {
        Values {
            width: 600.0,
            height: 300.0,
            thickness: 18.0,
            variables: std::collections::BTreeMap::new(),
            units: Some(units),
        }
    }

    #[test]
    fn a_number_converted_by_i_or_m_is_written_with_its_unit() {
        let mm = box_in(1.0);
        assert_eq!(upgraded("2*M", &mm).as_deref(), Some("2\""));
        assert_eq!(upgraded("M*0.5 + 3", &mm).as_deref(), Some("0.5\" + 3"));
        let inch = Values {
            width: 24.0,
            height: 12.0,
            thickness: 0.75,
            ..box_in(25.4)
        };
        assert_eq!(upgraded("50.8*i", &inch).as_deref(), Some("50.8mm"));
        assert_eq!(upgraded("t - 3/M", &inch).as_deref(), Some("t - 3mm"));
    }

    #[test]
    fn what_has_no_unit_form_keeps_its_number() {
        let mm = box_in(1.0);
        // in an inch box, M made millimeters of inches: no unit says that, so the number does
        let inch = box_in(25.4);
        let now = upgraded("W*M", &inch).unwrap();
        assert_eq!(work_out(&now, &inch).unwrap(), 600.0 * 25.4, "{now}");
        let now = upgraded("2^3*M", &mm).unwrap();
        assert!(
            (work_out(&now, &mm).unwrap() - 8.0 * 25.4).abs() < 1e-9,
            "{now}"
        );
        let now = upgraded("W*i", &mm).unwrap();
        assert!(
            (work_out(&now, &mm).unwrap() - 600.0 / 25.4).abs() < 1e-9,
            "{now}"
        );
    }

    #[test]
    fn written_together_it_now_reads_as_a_mixed_number_so_it_is_spaced() {
        let mm = box_in(1.0);
        assert_eq!(upgraded("3-1/2", &mm).as_deref(), Some("3 - 1/2"));
        assert_eq!(
            upgraded("t-1/2*2", &mm),
            None,
            "a letter starts no mixed number"
        );
    }

    #[test]
    fn feet_stay_feet_only_in_an_inch_box() {
        let inch = box_in(25.4);
        assert_eq!(upgraded("2'+10", &inch), None, "24 + 10 either way");
        let mm = box_in(1.0);
        let now = upgraded("2'+10", &mm).unwrap();
        assert_eq!(work_out(&now, &mm).unwrap(), 34.0, "{now}");
        let now = upgraded("(1+1)'", &mm).unwrap();
        assert_eq!(work_out(&now, &mm).unwrap(), 24.0, "{now}");
    }

    #[test]
    fn a_variable_named_m_is_still_the_variable() {
        let mm = Values {
            variables: [("M".to_owned(), 5.0)].into(),
            ..box_in(1.0)
        };
        assert_eq!(upgraded("M*2", &mm), None);
        assert_eq!(upgraded("m*2", &mm).as_deref(), Some("M*2"));
    }

    #[test]
    fn a_formula_that_never_worked_is_left_alone() {
        assert_eq!(upgraded("depht*2", &box_in(1.0)), None);
        assert_eq!(upgraded("2+", &box_in(1.0)), None);
    }
}
