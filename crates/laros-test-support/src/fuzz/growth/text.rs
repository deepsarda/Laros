//! What is measured: a construct written many times, or a pair of them, at any length.

use super::{GROWTH, LEVELS, SMALL_BYTES};

/// One construct and where it stands: `before`, then `open` n times, `middle`, `close` n times,
/// then `after`. A `#` in `open` is the repetition's number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shape {
    pub name: &'static str,
    /// How many of the language's nesting levels one repetition opens; 0 for a construct in a
    /// row.
    pub levels: usize,
    pub before: &'static str,
    pub open: &'static str,
    pub middle: &'static str,
    pub close: &'static str,
    pub after: &'static str,
}

/// How to write a text of any length: its parts in order, some of them n times.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Text {
    pub(super) name: String,
    /// See [`Shape::levels`].
    pub(super) levels: usize,
    pub(super) parts: Vec<Part>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(super) enum Part {
    Once(&'static str),
    /// Written n times. A `#` in it is the repetition's number.
    Repeated(String),
}

impl Text {
    /// The text of these parts, without the empty ones.
    pub(super) fn new(name: String, levels: usize, parts: impl IntoIterator<Item = Part>) -> Self {
        let is_written = |part: &Part| match part {
            Part::Once(text) => !text.is_empty(),
            Part::Repeated(text) => !text.is_empty(),
        };
        Self {
            name,
            levels,
            parts: parts.into_iter().filter(is_written).collect(),
        }
    }

    /// The text with each repeated part written `count` times.
    #[must_use]
    pub fn text(&self, count: usize) -> String {
        let mut out = String::new();
        for part in &self.parts {
            match part {
                Part::Once(text) => out.push_str(text),
                Part::Repeated(text) if text.contains('#') => {
                    for i in 0..count {
                        out.push_str(&text.replace('#', &i.to_string()));
                    }
                }
                Part::Repeated(text) => out.push_str(&text.repeat(count)),
            }
        }
        out
    }

    /// The counts of the smaller texts to time: for a shape that nests, one whose larger text
    /// stays under the limit and one whose larger text is long past it; for one in a row, a
    /// long one.
    pub(super) fn counts(&self) -> Vec<usize> {
        let per_repetition = (self.text(200).len() - self.text(100).len()).div_ceil(100);
        let long = SMALL_BYTES.div_ceil(per_repetition.max(1));
        let nested = (LEVELS / GROWTH).checked_div(self.levels);
        nested.into_iter().chain([long]).collect()
    }

    /// Its name, how often its repeated parts stand in the larger text, and all its parts.
    pub(super) fn how_to_write(&self, count: usize) -> String {
        let parts = self.parts.iter().map(|part| match part {
            Part::Once(text) => format!("{text:?}"),
            Part::Repeated(text) => format!("{text:?} * n"),
        });
        format!(
            "\n- {}, {} times\n    {}",
            self.name,
            count * GROWTH,
            parts.collect::<Vec<_>>().join(" + ")
        )
    }
}

impl From<&Self> for Text {
    fn from(text: &Self) -> Self {
        text.clone()
    }
}

impl From<&Shape> for Text {
    fn from(shape: &Shape) -> Self {
        Self::new(
            shape.name.to_owned(),
            shape.levels,
            [
                Part::Once(shape.before),
                Part::Repeated(shape.open.to_owned()),
                Part::Once(shape.middle),
                Part::Repeated(shape.close.to_owned()),
                Part::Once(shape.after),
            ],
        )
    }
}
