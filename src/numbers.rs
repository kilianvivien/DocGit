//! The numbers of headings and lists. They are never part of the text: they follow the order of
//! the blocks. The pages, the Word copies and the page on screen (`web/numbers.ts`) count alike.
use crate::document::{Block, Form, Style};

/// The number of one block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Number {
    /// With those above it, such as 1 and 2 for `1.2`.
    pub parts: Vec<usize>,
    /// Whether the first of them is that of an article.
    pub article: bool,
    /// `None` for a number that stands under the headings, such as `1.2`.
    pub form: Option<Form>,
    pub label: String,
}

#[derive(Default)]
pub struct Numbers {
    articles: usize,
    headings: [usize; 3],
    article: bool,
    items: [usize; 4],
    forms: [Form; 4],
}

/// `a`, `b` … `z`, `aa`, `bb`, as in Word.
fn letters(n: usize) -> String {
    let letter = char::from(b'a' + ((n - 1) % 26) as u8);
    String::from(letter).repeat((n - 1) / 26 + 1)
}

fn roman(mut n: usize) -> String {
    let mut out = String::new();
    for (value, text) in [
        (1000, "m"),
        (900, "cm"),
        (500, "d"),
        (400, "cd"),
        (100, "c"),
        (90, "xc"),
        (50, "l"),
        (40, "xl"),
        (10, "x"),
        (9, "ix"),
        (5, "v"),
        (4, "iv"),
        (1, "i"),
    ] {
        while n >= value {
            out += text;
            n -= value;
        }
    }
    out
}

impl Numbers {
    /// The number of the next block, if it has one.
    pub fn next(&mut self, block: &Block) -> Option<Number> {
        let form = block.layout.form;
        match &block.style {
            Style::Heading {
                level,
                numbered: true,
            } => {
                let at = *level as usize - 1;
                self.items = [0; 4];
                self.headings[at + 1..].fill(0);
                if form == Form::Usual {
                    self.articles += 1;
                    self.headings = [0; 3];
                    self.headings[at] = self.articles;
                    self.article = true;
                } else {
                    if self.headings[..at].iter().all(|n| *n == 0) {
                        self.article = false;
                    }
                    self.headings[at] += 1;
                }
                Some(self.under(0))
            }
            Style::Item { level, ordered } => {
                let at = *level as usize - 1;
                if !ordered {
                    self.items[at..].fill(0);
                    return None;
                }
                self.items[at + 1..].fill(0);
                if self.forms[at] != form {
                    (self.items[at], self.forms[at]) = (0, form);
                }
                self.items[at] += 1;
                let n = self.items[at];
                let label = match form {
                    Form::Decimal => return Some(self.under(at + 1)),
                    Form::Usual => format!("{n}."),
                    Form::Letter => letters(n) + ")",
                    Form::Roman => roman(n) + ")",
                };
                Some(Number {
                    parts: vec![n],
                    article: false,
                    form: Some(form),
                    label,
                })
            }
            // A text between two clauses does not stop them, but any other list ends there.
            _ => {
                let clauses = (self.items.iter().zip(&self.forms))
                    .take_while(|(n, form)| **n > 0 && **form == Form::Decimal)
                    .count();
                self.items[clauses..].fill(0);
                None
            }
        }
    }

    /// The number of the last heading with the first `depth` levels of clauses.
    fn under(&self, depth: usize) -> Number {
        let clauses = self.items[..depth].iter().zip(&self.forms);
        // `1.1` can also stand under `1.`, but not under a letter.
        let clauses = clauses.filter(|(_, form)| matches!(form, Form::Decimal | Form::Usual));
        let parts: Vec<usize> = (self.headings.iter())
            .chain(clauses.map(|(n, _)| n))
            .copied()
            .filter(|n| *n > 0)
            .collect();
        let label: Vec<_> = parts.iter().map(usize::to_string).collect();
        let label = label.join(".");
        Number {
            article: self.article && self.headings.iter().any(|n| *n > 0),
            label: match (depth, parts.len()) {
                (0, 1) if self.article => format!("Article {label}"),
                _ => label,
            },
            parts,
            form: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_look_as_they_should() {
        assert_eq!([1, 26, 27, 53].map(letters), ["a", "z", "aa", "aaa"]);
        assert_eq!([4, 9, 14, 40].map(roman), ["iv", "ix", "xiv", "xl"]);
    }
}
