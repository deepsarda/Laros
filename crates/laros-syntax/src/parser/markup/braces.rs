//! Bare braces in page text, which visitors would see as they're written (Language specification →
//! Markup → Text, rule 1): `<h1>Hello {name}</h1>`.
//!
//! **A pair is one mistake**, said at its `{`, whatever stands between the two: text, tags or more pairs.
//! **An element's closing tag tells that the text is its own**, so its braces wait for that. In `<div>
//! <p>hi</p> }` the `<div>` is left open, and the `}` closes the body around it.

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code};

use crate::SyntaxKind;
use crate::lexer::{is_escaped_brace, range_usize};
use crate::parser::Parser;

/// The bare braces in the text of one element, or of content that no element is open around.
#[derive(Debug, Default)]
pub(super) struct TextBraces {
    /// Whether the braces from here on are no mistake of their own: they're CSS's or JavaScript's, or
    /// [belong to a mistake before them](Self::follow).
    is_skipped: bool,
    /// How many `{` are open where the text was read to.
    open: usize,
    /// The end of the last block with a mistake, in the text or [at an `@`](Self::around): an `else` straight
    /// behind it is part of the same mistake.
    mistaken_block: Option<usize>,
    /// Whether an `@if`, or another word like it, was read without its block, since its header has a
    /// mistake: the next pair is that block.
    lacks_block: bool,
    found: Vec<BareBrace>,
}

/// A mistake, at the brace that has its error.
#[derive(Debug)]
struct BareBrace {
    at: usize,
    /// The word that lacks its `@`, when the brace opens its block, and where that word starts.
    keyword: Option<(usize, &'static str)>,
}

impl TextBraces {
    /// For the text of the element on top of [`Parser::open_elements`], or of none.
    pub(super) fn new(p: &Parser<'_>) -> Self {
        // Type checking looks at what these two hold.
        let element = p.open_elements.last();
        Self {
            is_skipped: element.is_some_and(|it| matches!(it.name.as_str(), "script" | "style")),
            ..Self::default()
        }
    }

    /// Notes that the text goes on behind a tag, an element or an `@{ }`, which ends with `close`. Without
    /// that, what's read as text may be the rest of a mistake there, as it is in `<p title=@{a>{b}</p>`. The
    /// `>` of a `=>` ends no tag: `<p on:click=() => { save() }>`.
    pub(super) fn follow(&mut self, p: &Parser<'_>, close: char) {
        let is_whole = p.last_token_range().is_some_and(|last| {
            let read = &p.text()[..usize::from(last.end())];
            read.ends_with(close) && !read.ends_with("=>")
        });
        self.is_skipped |= !is_whole;
    }

    /// Counts the braces in the text at `range`, a token of it.
    pub(super) fn read(&mut self, p: &mut Parser<'_>, range: TextRange) {
        let text = p.text();
        if self.is_skipped || is_escaped_brace(&text[range]) {
            return;
        }
        if self.open > 0 && &text[range] == "<" {
            // In `{a < b}` it's code's, and no mistake once the pair has its `@`.
            p.make_part_of_error([range]);
            return;
        }
        let start = usize::from(range.start());
        for (at, brace) in text[range].match_indices(['{', '}']) {
            let at = start + at;
            if brace == "{" {
                if self.open == 0 {
                    self.find_pair(text, at);
                }
                self.open += 1;
            } else if self.open > 0 {
                self.open -= 1;
                self.mistaken_block = Some(at + brace.len());
            } else if self.found.is_empty() && !has_mistake(p) {
                self.found.push(BareBrace { at, keyword: None });
            }
        }
    }

    /// Reads an `@if`, or anything else with a block that starts at an `@`, with `parse`, and notes what a
    /// mistake in it leaves to the text behind it.
    pub(super) fn around(&mut self, p: &mut Parser<'_>, parse: impl FnOnce(&mut Parser<'_>)) {
        let before = p.checkpoint();
        parse(p);
        let is_mistaken = p.mistakes_since(before).next().is_some();
        match p.last_token_range() {
            Some(last) if &p.text()[last] == "}" => {
                self.mistaken_block = is_mistaken.then(|| last.end().into());
            }
            _ => self.lacks_block = true,
        }
    }

    /// Finds the pair that opens at byte `at` of `text`, unless it's part of a mistake before it.
    fn find_pair(&mut self, text: &str, at: usize) {
        let keyword = keyword_before(text, at);
        let head = keyword.map_or(at, |(start, _)| start);
        let between = self.mistaken_block.and_then(|end| text.get(end..head));
        let is_elses = between.is_some_and(|between| between.trim() == "else");
        if !std::mem::take(&mut self.lacks_block) && !is_elses {
            self.found.push(BareBrace { at, keyword });
        }
    }

    /// Reports what was found, once the text is known to be the element's.
    pub(super) fn report(self, p: &mut Parser<'_>) {
        for BareBrace { at, keyword } in self.found {
            if let Some((start, word)) = keyword {
                let end = start + word.len();
                // The `<` of `if (a < b) {` is code's too.
                p.make_part_of_error([range_usize(end, at)]);
                p.error_at(
                    Code::S192,
                    range_usize(start, end),
                    [Arg::Text(word.into())],
                );
                continue;
            }
            let args = [Arg::Text(format!("\\{}", &p.text()[at..=at]).into())];
            let (before, braces) = p.text().split_at(at);
            // `@@{name}` was written to be seen.
            match name_in_braces(braces).filter(|_| !before.ends_with('@')) {
                Some((name, len)) => {
                    let start = at - usize::from(before.ends_with('$'));
                    let range = range_usize(start, at + len);
                    report_name(p, range, args, range, name);
                }
                None => p.error_at(Code::S191, range_usize(at, at + 1), args),
            }
        }
    }
}

/// Reports the braces at `range` that hold nothing but `name`, with the fix that writes it as code in the
/// place of `replaced`. `${name}` has none: JSX shows the `$`, and a JavaScript string doesn't, so nobody
/// knows whether it's to stay.
fn report_name(
    p: &mut Parser<'_>,
    range: TextRange,
    args: [Arg; 1],
    replaced: TextRange,
    name: &str,
) {
    if p.text()[range].starts_with('$') {
        p.error_at(Code::S191, range, args);
    } else {
        p.error_with_unsafe_fix(Code::S191, range, args, replaced, format!("@{{{name}}}"));
    }
}

/// Whether the element being read has a mistake already, from its start tag on: a `}` too many may be the
/// rest of that one, as in `<p @click={a > b}>c</p>`.
fn has_mistake(p: &Parser<'_>) -> bool {
    match p.open_elements.last() {
        Some(element) => p.mistakes_since(element.opened).next().is_some(),
        None => p.recorded_errors() > 0,
    }
}

/// The name in `text`, which a value has in its quotes, when that's nothing but a name in braces, as in
/// `value="{count}"`: what's meant is the name's value. In any other, braces are text.
pub(super) fn name_as_value(text: &str) -> Option<&str> {
    let braces = text.strip_prefix('$').unwrap_or(text);
    let (name, len) = name_in_braces(braces)?;
    (len == braces.len()).then_some(name)
}

/// Reports the quoted value at `value`, its quotes included, when a [name's value](name_as_value) is meant.
/// A `${name}` was read as that already, with an error at its sign (`S193`).
pub(super) fn report_value_in_braces(p: &mut Parser<'_>, value: TextRange) {
    let text = p.text()[value].trim_matches('"');
    let Some(name) = name_as_value(text).filter(|_| !text.starts_with('$')) else {
        return;
    };
    let start = usize::from(value.start()) + 1;
    let range = range_usize(start, start + text.len());
    // A `\` is text there.
    let args = [Arg::Text("@{\"{\"}".into())];
    report_name(p, range, args, value, name);
}

/// The `if`, `for` or `match` in `text` whose parentheses stand straight before the `{` at byte `brace`, and
/// where it starts. As after an `@if`, each of the three may stand on a line of its own.
fn keyword_before(text: &str, brace: usize) -> Option<(usize, &'static str)> {
    /// How far back the `(` is looked for, in bytes: each `{` behind a `)` looks.
    const LONGEST_HEADER: usize = 1024;
    let is_blank = |c: char| c.is_ascii_whitespace();
    let header = text[..brace].trim_end_matches(is_blank);
    if !header.ends_with(')') {
        return None;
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
    ["if", "for", "match"].into_iter().find_map(|word| {
        let rest = before.strip_suffix(word)?;
        let is_whole = !rest.ends_with(|c: char| c.is_alphanumeric() || matches!(c, '_' | '@'));
        is_whole.then_some((rest.len(), word))
    })
}

/// The name, or the path of names, that's alone in the braces at the start of `text`, one pair or two, and
/// the length of it all: `{user.name}`, `{{ name }}`.
fn name_in_braces(text: &str) -> Option<(&str, usize)> {
    let (open, close) = if text.starts_with("{{") {
        ("{{", "}}")
    } else {
        ("{", "}")
    };
    let blanks = [' ', '\t'];
    let inner = text.strip_prefix(open)?.trim_start_matches(blanks);
    let is_in_path = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '.');
    let len = inner.find(|c| !is_in_path(c))?;
    let (path, after) = inner.split_at(len);
    let rest = after.trim_start_matches(blanks).strip_prefix(close)?;
    let is_name = |part: &str| {
        !part.is_empty()
            && !part.starts_with(|c: char| c.is_ascii_digit())
            && !SyntaxKind::from_keyword(part).is_reserved_keyword()
    };
    let is_path = path.split('.').all(is_name);
    is_path.then_some((path, text.len() - rest.len()))
}
