//! Bare braces in page text, which visitors would see as they're written (Language specification →
//! Markup → Text, rule 1): `<h1>Hello {name}</h1>`. And a name in braces in a quoted attribute value, where
//! any other brace is text: `title="Hello {name}"`.
//!
//! **A pair is one mistake**, said at its `{`, whatever stands between the two: text, tags or more pairs.
//! **An element's closing tag tells that the text is its own**, so its braces wait for that. In `<div>
//! <p>hi</p> }` the `<div>` is left open, and the `}` closes the body around it.
//!
//! **`\@{` takes its `}` along**: both are text, as in `\@{name}`. An `@` straight before a bare `{` is
//! always an escape's, since the two start an insertion otherwise.

use laros_base::{TextRange, TextSize};
use laros_diagnostics::{Arg, Code, NoteId, enough_to_show};

use crate::SyntaxKind;
use crate::lexer::{escape_len, range_usize};
use crate::parser::{Parser, note};

use super::attr_fix::takes_only_code;

/// The bare braces in the text of one element, or of content that no element is open around.
#[derive(Debug, Default)]
pub(super) struct TextBraces {
    /// Whether the braces from here on are no mistake of their own: they're CSS's or JavaScript's, or
    /// [belong to a mistake before them](Self::follow).
    is_skipped: bool,
    /// Each `{` that's open where the text was read to, and whether it's a mistake or stands in a pair that
    /// is. Only that of a `\@{` is none.
    open: Vec<bool>,
    /// The end of the last block with a mistake, in the text or [at an `@`](Self::around): an `else` straight
    /// behind it is part of the same mistake.
    mistaken_block: Option<usize>,
    /// Whether an `@if`, or another word like it, was read without its block, since its header has a
    /// mistake: the next pair is that block.
    lacks_block: bool,
    /// Whether the element [has a mistake](has_mistake) before the last `}` that nothing opened. Once it has
    /// one, no later `}` asks again.
    has_mistake: bool,
    found: Vec<BareBrace>,
}

/// A mistake, at the brace that has its error.
#[derive(Debug)]
struct BareBrace {
    at: usize,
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
        let start = usize::from(range.start());
        if self.is_skipped || escape_len(text, start).is_some() {
            return;
        }
        if self.is_in_mistake() && &text[range] == "<" {
            // In `{a < b}` it's code's, and no mistake once the pair has its `@`.
            p.make_part_of_error([range]);
            return;
        }
        for (at, brace) in text[range].match_indices(['{', '}']) {
            let at = start + at;
            if brace == "{" {
                let is_text = text[..at].ends_with('@');
                let is_in_mistake = self.is_in_mistake();
                if !is_text && !is_in_mistake {
                    self.find_pair(text, at);
                }
                self.open.push(!is_text || is_in_mistake);
            } else if let Some(is_mistake) = self.open.pop() {
                if is_mistake {
                    self.mistaken_block = Some(at + brace.len());
                }
            } else if self.found.is_empty() && !self.has_mistake {
                self.has_mistake = has_mistake(p);
                if !self.has_mistake {
                    self.found.push(BareBrace { at, keyword: None });
                }
            }
        }
    }

    /// Whether what stands here is no page's text, so a `${` in it is JavaScript's own, as in
    /// `<script>`, or part of a mistake that's told: `{ok ? `a ${b}` : c}`.
    pub(super) fn is_code(&self) -> bool {
        self.is_skipped || self.is_in_mistake()
    }

    /// Whether the text was read to a place between two braces that are a mistake.
    fn is_in_mistake(&self) -> bool {
        self.open.last() == Some(&true)
    }

    /// Reads an `@if`, or anything else with a block that starts at an `@`, with `parse`, and notes what a
    /// mistake in it leaves to the text behind it.
    pub(super) fn around(&mut self, p: &mut Parser<'_>, parse: impl FnOnce(&mut Parser<'_>)) {
        let before = p.checkpoint();
        parse(p);
        let is_mistaken = p.mistakes_since(before).any(may_leave_a_brace);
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
        let head = keyword.map_or(at, |keyword| keyword.start);
        let between = self.mistaken_block.and_then(|end| text.get(end..head));
        let is_elses = between.is_some_and(|between| between.trim() == "else");
        if !std::mem::take(&mut self.lacks_block) && !is_elses {
            self.found.push(BareBrace { at, keyword });
        }
    }

    /// Reports what was found, once the text is known to be the element's.
    pub(super) fn report(self, p: &mut Parser<'_>) {
        for BareBrace { at, keyword } in self.found {
            let braces = &p.text()[at..];
            if let Some(Keyword { start, word, .. }) = keyword.filter(|it| !it.is_escaped) {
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
            if let Some(Keyword { word, .. }) = keyword {
                let said = Arg::Note(
                    NoteId::BracesBehindAnEscape,
                    [Arg::Text(word.into())].into(),
                );
                let args = [said, note(NoteId::PutABackslashInFrontOfEach)];
                p.error_at(Code::S191, range_usize(at, at + 1), args);
                continue;
            }
            let brace = Arg::Text(format!("\\{}", &braces[..1]).into());
            let help = Arg::Note(NoteId::WriteAValueOrABrace, [brace].into());
            let args = [note(NoteId::BracesShowUpOnThePage), help];
            match name_in_braces(braces) {
                Some((name, len)) => {
                    let range = range_usize(at, at + len);
                    let right = format!("@{{{name}}}");
                    p.error_with_unsafe_fix(Code::S191, range, args, range, right);
                }
                None => p.error_at(Code::S191, range_usize(at, at + 1), args),
            }
        }
    }
}

/// Whether the element being read has a mistake already, from its start tag on: a `}` too many may be the
/// rest of that one, as in `<p @click={a > b}>c</p>`.
fn has_mistake(p: &Parser<'_>) -> bool {
    match p.open_elements.last() {
        Some(element) => p.mistakes_since(element.opened).any(may_leave_a_brace),
        None => p.codes_since(0).any(may_leave_a_brace),
    }
}

/// Whether a brace behind a mistake may be the rest of it. The value of a `${name}` is read as it was meant,
/// and only its sign is wrong, so in `${name}}` the last `}` is a mistake of its own.
fn may_leave_a_brace(mistake: Code) -> bool {
    mistake != Code::S193
}

/// The name in `text`, which a value has in its quotes, when that's nothing but a name in braces, as in
/// `value="{count}"`: what's meant is the name's value. In any other, braces are text.
pub(super) fn name_as_value(text: &str) -> Option<&str> {
    let braces = text.strip_prefix('$').unwrap_or(text);
    let (name, len) = name_in_braces(braces)?;
    (len == braces.len()).then_some(name)
}

/// A name in braces, in the text of a value.
#[derive(Debug, Clone, Copy)]
pub(super) struct NameInBraces<'a> {
    pub(super) name: &'a str,
    /// Where the braces start and end.
    pub(super) start: usize,
    pub(super) end: usize,
    /// Whether they were most likely meant as text: a `\` and letters stand straight in front of them, as
    /// in a pattern's `\p{L}`.
    pub(super) is_likely_text: bool,
}

/// The names in braces in `text`, of a quoted value, from byte `from` to byte `to`. A `{` behind an `@` or a
/// `\` of its own belongs to a hole or an escape, so it's none of them.
pub(super) fn names_in(
    text: &str,
    from: usize,
    to: usize,
) -> impl Iterator<Item = NameInBraces<'_>> {
    let mut at = from;
    let mut is_behind_text = false;
    std::iter::from_fn(move || {
        while let Some(brace) = text[at..to].find('{') {
            // `\frac{a}{b}` has two of one kind.
            is_behind_text &= brace == 0;
            let start = at + brace;
            let before = &text[..start];
            let slashes = before
                .bytes()
                .rev()
                .take_while(|&byte| byte == b'\\')
                .count();
            let is_bare = slashes % 2 == 0 && !before.ends_with('@');
            let found = name_in_braces(&text[start..to]).filter(|_| is_bare);
            let Some((name, len)) = found else {
                at = start + 1;
                continue;
            };
            at = start + len;
            let word = before.trim_end_matches(|c: char| c.is_ascii_alphabetic());
            is_behind_text |= word.len() < before.len() && word.ends_with('\\');
            return Some(NameInBraces {
                name,
                start,
                end: at,
                is_likely_text: is_behind_text,
            });
        }
        None
    })
}

/// Reports the `names` in braces in the quoted value at `value`, its quotes included, of the attribute
/// `attribute`: each one's value may be meant, or the braces themselves. The help shows the whole value with
/// all of its braces as text.
pub(super) fn report_names_in_value(
    p: &mut Parser<'_>,
    attribute: &str,
    value: TextRange,
    names: &[NameInBraces<'_>],
) {
    let text = p.text();
    let holds_text = !attribute.starts_with("on:") && !takes_only_code(attribute);
    let keep = (holds_text && !names.is_empty()).then(|| {
        let mut out = format!("{attribute}=");
        let mut at = usize::from(value.start());
        for name in names {
            out += &text[at..name.start];
            out += &as_text(&text[name.start..name.end]);
            at = name.end;
        }
        out += &text[at..usize::from(value.end())];
        let shown = Arg::Text(enough_to_show(&out).into());
        Arg::Note(NoteId::KeepBracesAsText, [shown].into())
    });
    for name in names {
        let braces = range_usize(name.start, name.end);
        let is_whole = braces.len() + TextSize::of("\"\"") == value.len();
        let (said, insert, replaced) = if is_whole {
            (NoteId::AValueNeedsAnAtSign, NoteId::UseWithoutQuotes, value)
        } else {
            (NoteId::BracesAreJustText, NoteId::InsertAValue, braces)
        };
        let insert = Arg::Note(insert, [Arg::Text(name.name.into())].into());
        let help = match keep.clone() {
            Some(keep) if name.is_likely_text => Arg::Note(NoteId::TwoLines, [keep, insert].into()),
            Some(keep) => Arg::Note(NoteId::TwoLines, [insert, keep].into()),
            None => insert,
        };
        let right = format!("@{{{}}}", name.name);
        p.error_with_unsafe_fix(Code::S191, braces, [note(said), help], replaced, right);
    }
}

/// `braces`, one pair or two with a name in them, as text.
pub(super) fn as_text(braces: &str) -> String {
    braces.replace('{', "\\{").replace('}', "\\}")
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
