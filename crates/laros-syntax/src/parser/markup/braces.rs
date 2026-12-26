//! Bare braces in page text, which visitors would see as they're written (Language specification →
//! Markup → Text, rule 1): `<h1>Hello {name}</h1>`.
//!
//! **A pair is one mistake**, whatever stands between the two: text, tags or more pairs. It's said at its
//! `{`, or over all of it where that's a name or [a form of another language](Form).
//! **An element's closing tag tells that the text is its own**, so its braces wait for that. In `<div>
//! <p>hi</p> }` the `<div>` is left open, and the `}` closes the body around it.
//!
//! **`\@{` takes its `}` along**: both are text, as in `\@{name}`. An `@` straight before a bare `{` is
//! always an escape's, since the two start an insertion otherwise.

use laros_base::TextRange;
use laros_diagnostics::messages::{S191, S192};
use laros_diagnostics::words::Place;

use crate::lexer::{escape_len, range_usize};
use crate::parser::Parser;

use super::forms_in_braces::{Form, comment_in};
use super::names_in_braces::name_in_braces;

/// The bare braces in the text of one element, or of content that no element is open around.
#[derive(Debug, Default)]
pub(super) struct TextBraces {
    /// Whether the text is CSS or JavaScript, whose braces are its own.
    is_code: bool,
    /// Each `{` that's open where the text was read to.
    open: Vec<OpenBrace>,
    /// Where the last pair that's a mistake ends: an `else` straight behind it is part of the same mistake.
    pair_end: Option<usize>,
    /// Up to where no `/*` starts [a comment](Self::comment_in): each has no `{` in front, or its `*/` no `}`
    /// behind it.
    no_comment_before: usize,
    found: Vec<BareBrace>,
}

/// A `{` that waits for its `}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OpenBrace {
    /// That of a `\@{`, which is text.
    Escaped,
    /// It starts the last mistake that was [found](TextBraces::found).
    Mistake,
    /// It stands in a pair that's a mistake, or goes on with one: `} else {`.
    PartOfOne,
}

/// A mistake, at the brace that starts it.
#[derive(Debug)]
struct BareBrace {
    at: usize,
    /// Where the pair ends, if it does.
    end: Option<usize>,
    /// The word whose block the brace opens.
    keyword: Option<Keyword>,
}

/// A word in page text that stands in front of a block, as one of markup's keywords does.
#[derive(Debug, Clone, Copy)]
struct Keyword {
    start: usize,
    word: &'static str,
    /// Whether it's written to be seen, `\@if`. Otherwise it lacks its `@`.
    is_escaped: bool,
}

impl TextBraces {
    /// For the text of the element on top of [`Parser::open_elements`], or of none.
    pub(super) fn new(p: &Parser<'_>) -> Self {
        // Type checking looks at what these two hold.
        let element = p.open_elements.last();
        Self {
            is_code: element.is_some_and(|it| matches!(it.name.as_str(), "script" | "style")),
            ..Self::default()
        }
    }

    /// Whether the text is CSS or JavaScript, where a `${` is no mistake either.
    pub(super) const fn is_code(&self) -> bool {
        self.is_code
    }

    /// Whether the text was read to a place between two braces that are a mistake.
    fn is_in_mistake(&self) -> bool {
        self.open
            .last()
            .is_some_and(|&open| open != OpenBrace::Escaped)
    }

    /// Counts the braces in the text at `range`, a token of it.
    pub(super) fn read(&mut self, text: &str, range: TextRange) {
        let start = usize::from(range.start());
        if self.is_code || escape_len(text, start).is_some() {
            return;
        }
        for (at, brace) in text[range].match_indices(['{', '}']) {
            let at = start + at;
            if brace == "{" {
                let open = self.open_at(text, at);
                self.open.push(open);
                continue;
            }
            let end = Some(at + 1);
            match self.open.pop() {
                Some(OpenBrace::Escaped) => {}
                Some(open) => {
                    if open == OpenBrace::Mistake
                        && let Some(found) = self.found.last_mut()
                    {
                        found.end = end;
                    }
                    self.pair_end = end;
                }
                None => self.found.push(BareBrace {
                    at,
                    end: None,
                    keyword: None,
                }),
            }
        }
    }

    /// What the `{` at byte `at` of `text` is.
    fn open_at(&mut self, text: &str, at: usize) -> OpenBrace {
        if self.is_in_mistake() {
            return OpenBrace::PartOfOne;
        }
        if text[..at].ends_with('@') {
            return OpenBrace::Escaped;
        }
        let keyword = keyword_before(text, at);
        let head = keyword.map_or(at, |keyword| keyword.start);
        let between = self.pair_end.and_then(|end| text.get(end..head));
        if between.is_some_and(|between| between.trim() == "else") {
            return OpenBrace::PartOfOne;
        }
        self.found.push(BareBrace {
            at,
            end: None,
            keyword,
        });
        OpenBrace::Mistake
    }

    /// Where a comment as React writes it, `{/* a note */}`, starts and ends in the text at `range`, a token
    /// of it, if one does. What it holds is no brace, no value and no tag, so it may end behind that token.
    /// A `/*` with no `{` in front is text, like the one in `image/*`.
    pub(super) fn comment_in(&mut self, p: &Parser<'_>, range: TextRange) -> Option<TextRange> {
        let text = p.text_in_reach();
        let mut from = usize::from(range.start()).max(self.no_comment_before);
        while !self.is_code
            && let Some(at) = text[..range.end().into()].get(from..)?.find("/*")
        {
            let before = text[from..from + at].trim_end();
            let start = before.strip_suffix('{').map(|before| from + before.len());
            from += at + "/*".len();
            if let Some(start) = start {
                let close = text[from..].find("*/");
                from = close.map_or(text.len(), |close| from + close + "*/".len());
                let behind = text[from..].trim_start();
                if behind.starts_with('}') {
                    return Some(range_usize(start, text.len() - behind.len() + 1));
                }
            }
            self.no_comment_before = from;
        }
        None
    }

    /// Notes the [comment](Self::comment_in) at `range`, which was read as one text.
    pub(super) fn read_comment(&mut self, range: TextRange) {
        if !self.is_in_mistake() {
            self.found.push(BareBrace {
                at: range.start().into(),
                end: Some(range.end().into()),
                keyword: None,
            });
        }
    }

    /// Reports what was found, once the text is known to be the element's.
    pub(super) fn report(self, p: &mut Parser<'_>) {
        // How many of Svelte's blocks are open.
        let mut blocks = 0_usize;
        for brace in &self.found {
            let form = match brace.end {
                Some(end) if brace.keyword.is_none() => Form::of(&p.text()[brace.at + 1..end - 1]),
                _ => None,
            };
            match form {
                Some(Form::GoesOn) if blocks > 0 => {}
                Some(Form::Closes) if blocks > 0 => blocks -= 1,
                Some(Form::Opens(row)) => {
                    blocks += 1;
                    brace.report_form(p, row);
                }
                Some(Form::Alone(row)) => brace.report_form(p, row),
                Some(Form::GoesOn | Form::Closes) | None => brace.report(p),
            }
        }
    }
}

impl BareBrace {
    /// Reports the pair as the form of another language that has the row `row`.
    fn report_form(&self, p: &mut Parser<'_>, row: &'static str) {
        let end = self.end.unwrap_or(self.at + 1);
        p.error_of_word(row, Place::PageText, range_usize(self.at, end));
    }

    /// Reports any other brace.
    fn report(&self, p: &mut Parser<'_>) {
        let braces = &p.text()[self.at..];
        let first = range_usize(self.at, self.at + 1);
        let whole = self.end.map(|end| range_usize(self.at, end));
        if let Some(keyword) = self.keyword {
            keyword.report(p, first, whole);
        } else if braces.starts_with('}') {
            p.error_with_unsafe_fix(S191::ClosingBrace {}, first, first, "");
        } else if let Some(whole) = whole
            && let Some(comment) = comment_in(&p.text()[whole])
        {
            let word = "{/* … */}";
            if comment.contains("<!--") || comment.contains("-->") {
                // It would end the comment of Laros early.
                p.error_of_word(word, Place::PageText, whole);
            } else {
                let change = (whole, format!("<!--{comment}-->"));
                p.error_of_word_with_changes(word, Place::PageText, whole, [change]);
            }
        } else if let Some((name, len)) = name_in_braces(braces) {
            let range = range_usize(self.at, self.at + len);
            let right = format!("@{{{name}}}");
            p.error_with_unsafe_fix(S191::Name { name }, range, range, right);
        } else {
            p.error_at(S191::AnythingElse {}, first);
        }
    }
}

impl Keyword {
    /// Reports the word whose block starts with the brace at `first`, and is at `block` if it ends.
    fn report(self, p: &mut Parser<'_>, first: TextRange, block: Option<TextRange>) {
        let word = self.word;
        if !self.is_escaped {
            let at = range_usize(self.start, self.start + word.len());
            p.error_with_unsafe_fix(S192 { word }, at, at, format!("@{word}"));
            return;
        }
        let message = S191::BehindAnEscapedWord { word };
        let Some(end) = block.map(|block| usize::from(block.end())) else {
            p.error_at(message, first);
            return;
        };
        let changes = [(first, r"\{"), (range_usize(end - 1, end), r"\}")];
        let changes = changes.map(|(at, text)| (at, text.to_owned()));
        p.error_with_changes(message, first, changes);
    }
}

/// The `if`, `for` or `match` in `text` whose parentheses stand straight before the `{` at byte `brace`, or
/// one of markup's keywords with a `\@`, like `\@else`. As after an `@if`, each of the three may stand on a
/// line of its own.
fn keyword_before(text: &str, brace: usize) -> Option<Keyword> {
    /// How far back the `(` is looked for, in bytes: each `{` behind a `)` looks.
    const LONGEST_HEADER: usize = 1024;
    let is_blank = |c: char| c.is_ascii_whitespace();
    let header = text[..brace].trim_end_matches(is_blank);
    if !header.ends_with(')') {
        let start = header.strip_suffix(r"\@else")?.len() + r"\@".len();
        return Some(Keyword {
            start,
            word: "else",
            is_escaped: true,
        });
    }
    let mut open = 0_usize;
    let mut before = header.bytes().enumerate().rev().take(LONGEST_HEADER);
    let paren = before.find_map(|(at, byte)| {
        match byte {
            b')' => open += 1,
            b'(' => open -= 1,
            _ => {}
        }
        (open == 0).then_some(at)
    })?;
    let before = text[..paren].trim_end_matches(is_blank);
    ["if", "for", "match", "catch"]
        .into_iter()
        .find_map(|word| {
            let rest = before.strip_suffix(word)?;
            let is_escaped = rest.ends_with(r"\@");
            let is_whole = !rest.ends_with(|c: char| c.is_alphanumeric() || matches!(c, '_' | '@'));
            // `catch (…) {` alone is JavaScript's.
            let lacks_its_at = is_whole && word != "catch";
            (is_escaped || lacks_its_at).then_some(Keyword {
                start: rest.len(),
                word,
                is_escaped,
            })
        })
}
