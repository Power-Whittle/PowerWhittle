//! Calculation edit boxes: a number field may hold a sum, worked out when it is entered.
//! `+ - * / ^`, brackets, and words for stored values: W, X or width the material width, H, Y
//! or height its height, T, Z or thickness its thickness, P or pi π, I to inches (÷ 25.4), M
//! to millimetres (× 25.4), `'` after a number for feet (× 12), and a document variable by
//! its name (or `{name}`, as it once had to be). Document variables may be sums of their own
//! ([`resolve`]).

/// What the letters stand for, in the units the field shows, and the document variables.
#[derive(Clone, Debug, Default)]
pub struct Values {
    pub width: f64,
    pub height: f64,
    pub thickness: f64,
    pub variables: std::collections::BTreeMap<String, f64>,
}

/// The value of `text`, a number or a sum; a trailing `=` is allowed. `None` when it is not one.
pub fn evaluate(text: &str, values: &Values) -> Option<f64> {
    let text = text.trim().trim_end_matches('=');
    let tokens: Vec<char> = text.chars().filter(|c| !c.is_whitespace()).collect();
    let mut p = Parser {
        tokens: &tokens,
        at: 0,
        values,
    };
    let v = p.sum()?;
    (p.at == tokens.len() && v.is_finite()).then_some(v)
}

struct Parser<'a> {
    tokens: &'a [char],
    at: usize,
    values: &'a Values,
}

impl Parser<'_> {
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

    /// Terms joined by `+` and `-`.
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

    /// Signed powers joined by `*` and `/`.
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

    /// A leading sign applies after the power: -2^2 is -4.
    fn unary(&mut self) -> Option<f64> {
        if self.eat('-') {
            return Some(-self.unary()?);
        }
        if self.eat('+') {
            return self.unary();
        }
        self.power()
    }

    /// `a ^ b`, right to left.
    fn power(&mut self) -> Option<f64> {
        let base = self.feet()?;
        if self.eat('^') {
            return Some(base.powf(self.unary()?));
        }
        Some(base)
    }

    /// A number, or with `'` after it that many feet in inches: 2' is 24.
    fn feet(&mut self) -> Option<f64> {
        let v = self.atom()?;
        Some(if self.eat('\'') { v * 12.0 } else { v })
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
        material_word(&word, self.values).or_else(|| variable(&word, self.values))
    }
}

/// What a word means when it is one of the material's or a constant: `w` or `width`, `t` or
/// `thickness`, `p` or `pi`, `i` and `m` for inches and millimetres; any case.
fn material_word(word: &str, v: &Values) -> Option<f64> {
    match word.to_ascii_lowercase().as_str() {
        "w" | "x" | "width" => Some(v.width),
        "h" | "y" | "height" => Some(v.height),
        "t" | "z" | "thickness" => Some(v.thickness),
        "p" | "pi" => Some(std::f64::consts::PI),
        "i" => Some(1.0 / 25.4),
        "m" => Some(25.4),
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

/// Whether `name` belongs to the material or a constant (`t`, `width`, `pi`…), so a
/// document variable cannot have it.
pub fn is_taken(name: &str) -> bool {
    material_word(name, &Values::default()).is_some()
}

/// The names a sum uses, braced or not, other than the material's and the constants.
fn names_in(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut chars = text.chars().filter(|c| !c.is_whitespace()).peekable();
    while let Some(c) = chars.next() {
        if c == '{' {
            let name: String = chars.by_ref().take_while(|&c| c != '}').collect();
            names.push(name);
        } else if c.is_ascii_alphabetic() {
            let mut word = String::from(c);
            while let Some(&next) = chars.peek() {
                if !(next.is_ascii_alphanumeric() || next == '_') {
                    break;
                }
                word.push(next);
                chars.next();
            }
            if !is_taken(&word) {
                names.push(word);
            }
        } else if c.is_ascii_digit() || c == '.' {
            // a number's own digits, and a letter straight after one is not a name here
            while chars
                .peek()
                .is_some_and(|c| c.is_ascii_alphanumeric() || *c == '.')
            {
                chars.next();
            }
        }
    }
    names
}

/// Every document variable worked out from what was typed for it (`sums`, by name): a number,
/// or a sum of numbers, the material (`material`, its variables unused) and other variables,
/// in any order. Says which variable cannot be worked out, and why, when one cannot.
pub fn resolve(
    sums: &std::collections::BTreeMap<String, String>,
    material: &Values,
) -> Result<std::collections::BTreeMap<String, f64>, String> {
    let mut known = Values {
        variables: std::collections::BTreeMap::new(),
        ..material.clone()
    };
    // each pass works out those whose variables are all known; a pass with none is stuck
    let mut left: Vec<(&String, &String)> = sums.iter().collect();
    while !left.is_empty() {
        let before = left.len();
        left.retain(|(name, sum)| match evaluate(sum, &known) {
            Some(value) => {
                known.variables.insert((*name).clone(), value);
                false
            }
            None => true,
        });
        if left.len() == before {
            return Err(stuck(&left, sums));
        }
    }
    Ok(known.variables)
}

/// Why none of `left` could be worked out: a name that is no variable, variables that use
/// each other, or a sum that is not one.
fn stuck(left: &[(&String, &String)], sums: &std::collections::BTreeMap<String, String>) -> String {
    let known = |n: &str| sums.keys().any(|k| k.eq_ignore_ascii_case(n));
    for (name, sum) in left {
        if let Some(missing) = names_in(sum).into_iter().find(|n| !known(n)) {
            return format!("{name} uses {missing}, which is not a variable");
        }
    }
    let waiting: Vec<&str> = left
        .iter()
        .filter(|(_, sum)| !names_in(sum).is_empty())
        .map(|(name, _)| name.as_str())
        .collect();
    if waiting.is_empty() {
        let (name, sum) = left[0];
        return format!("{name}: \"{sum}\" is not a number or a sum");
    }
    format!(
        "{} use each other, so none of them can be worked out",
        waiting.join(", ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const JOB: Values = Values {
        width: 600.0,
        height: 300.0,
        thickness: 18.0,
        variables: std::collections::BTreeMap::new(),
    };

    fn calc(text: &str) -> Option<f64> {
        evaluate(text, &JOB)
    }

    #[test]
    fn sums_follow_the_usual_order() {
        assert_eq!(calc("12.5"), Some(12.5));
        assert_eq!(calc("3+(4/5)"), Some(3.8));
        assert_eq!(calc("2 + 3 * 4 ="), Some(14.0));
        assert_eq!(calc("-2^2"), Some(-4.0));
        assert_eq!(calc("2^3^2"), Some(512.0));
        assert_eq!(calc("(1+2)*-3"), Some(-9.0));
    }

    #[test]
    fn letters_stand_for_the_material_and_constants() {
        assert_eq!(calc("w/2="), Some(300.0));
        assert_eq!(calc("H*2"), Some(600.0));
        assert_eq!(calc("t-0.25"), Some(17.75));
        assert_eq!(calc("x+y+z"), Some(918.0));
        assert!((calc("P*10^2").unwrap() - 314.159_265).abs() < 1e-5);
        assert!((calc("25.4*i").unwrap() - 1.0).abs() < 1e-12);
        assert!((calc("2*M").unwrap() - 50.8).abs() < 1e-12);
        assert_eq!(calc("2'+10"), Some(34.0), "feet and inches");
    }

    #[test]
    fn document_variables_go_in_braces() {
        let values = Values {
            variables: [("depth".to_owned(), 6.0), ("Pass_2".to_owned(), 1.5)].into(),
            ..JOB
        };
        assert_eq!(evaluate("{depth}*2", &values), Some(12.0));
        assert_eq!(evaluate("{depth}-{Pass_2}+t", &values), Some(22.5));
        assert_eq!(evaluate("{missing}", &values), None);
        assert_eq!(evaluate("{depth", &values), None);
    }

    #[test]
    fn a_variable_is_used_by_its_name_alone() {
        let values = Values {
            variables: [("depth".to_owned(), 6.0), ("Pass_2".to_owned(), 1.5)].into(),
            ..JOB
        };
        assert_eq!(evaluate("depth*2", &values), Some(12.0));
        assert_eq!(evaluate("depth - Pass_2 + t", &values), Some(22.5));
        assert_eq!(evaluate("DEPTH/2", &values), Some(3.0), "any case");
        assert_eq!(
            evaluate("(depth+{depth})/4", &values),
            Some(3.0),
            "braces still do"
        );
        assert_eq!(evaluate("depths", &values), None, "not a variable");
    }

    #[test]
    fn the_material_has_words_as_well_as_letters() {
        assert_eq!(calc("thickness - 2"), Some(16.0));
        assert_eq!(calc("Width/2 + height"), Some(600.0));
        assert!((calc("pi*2").unwrap() - std::f64::consts::TAU).abs() < 1e-12);
    }

    fn sums(list: &[(&str, &str)]) -> std::collections::BTreeMap<String, String> {
        list.iter()
            .map(|(n, s)| ((*n).to_owned(), (*s).to_owned()))
            .collect()
    }

    #[test]
    fn variables_are_worked_out_from_each_other_in_any_order() {
        let worked = resolve(
            &sums(&[
                ("pocket", "depth / 2"),
                ("depth", "thickness - 2"),
                ("margin", "6"),
                ("inside", "width - 2*margin"),
            ]),
            &JOB,
        )
        .unwrap();
        assert_eq!(worked["depth"], 16.0);
        assert_eq!(worked["pocket"], 8.0);
        assert_eq!(worked["inside"], 588.0);
        assert_eq!(worked["margin"], 6.0);
    }

    #[test]
    fn a_variable_that_cannot_be_worked_out_says_why() {
        let loop_ = resolve(&sums(&[("a", "b + 1"), ("b", "a * 2")]), &JOB).unwrap_err();
        assert!(loop_.contains("each other"), "{loop_}");
        let own = resolve(&sums(&[("a", "a + 1")]), &JOB).unwrap_err();
        assert!(
            own.contains("each other") || own.contains("itself"),
            "{own}"
        );
        let missing = resolve(&sums(&[("a", "depht * 2")]), &JOB).unwrap_err();
        assert!(missing.contains("depht"), "{missing}");
        let bad = resolve(&sums(&[("a", "2 +")]), &JOB).unwrap_err();
        assert!(bad.contains("not a number or a sum"), "{bad}");
    }

    #[test]
    fn the_materials_names_are_kept_for_the_material() {
        for name in ["t", "W", "x", "Thickness", "pi", "M"] {
            assert!(is_taken(name), "{name}");
        }
        for name in ["depth", "d", "tt", "width2"] {
            assert!(!is_taken(name), "{name}");
        }
    }

    #[test]
    fn anything_else_is_not_a_number() {
        for bad in ["", "2+", "(1", "1)", "q", "1..2", "1/0", "abc"] {
            assert_eq!(calc(bad), None, "{bad:?}");
        }
    }
}
