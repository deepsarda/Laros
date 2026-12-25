//! The `}`s that no `{` was opened for, counted ahead of the cursor. After `A => a() }` an arm may
//! follow because that `}` came too early, and only one left over further on tells so
//! ([`arms`](super::arms)).
//!
//! **What's counted is code's.** The text of an element may hold any `}`, and so may a string or a
//! comment in the CSS of a `style`. So an element is passed whole, and CSS is read as CSS.
//!
//! **Code in markup is counted on its own**: the block of an `@for`, or an `@{ }`. When a `}` in it
//! came too early, its last one stands after it, as text of the element around it or as junk in
//! that one's tag. So that's where one left over is looked for, up to what can't be left of the code.
//!
//! No text is read twice for it, however many `}`s come too early: what's left over is kept for each
//! stretch of code, and where each element ends is kept too.

use std::collections::BTreeMap;

use crate::SyntaxKind;
use crate::lexer::{Mode, escape_len};
use crate::parser::ahead::{Ahead, code_at, token_at};
use crate::parser::tag_starts::TagStarts;
use crate::parser::{Nest, Parser};

/// How many `}`s are left over and weren't skipped yet, by the code they were counted for: where
/// that starts for code in markup, and `None` for the file's own.
#[derive(Debug, Default)]
pub(in crate::parser) struct SpareBraces(BTreeMap<Option<usize>, usize>);

/// The code around the cursor that stands in an element, down to the innermost one.
#[derive(Debug, Clone, Copy)]
struct CodeInMarkup {
    /// Where it starts, after its `{` or its `@{`.
    start: usize,
    /// How many of its braces are open around the cursor, that one included.
    open: usize,
    /// How the text after it is read: as the element's content, or in its start tag.
    after: Mode,
}

/// Whether the code around the cursor has `count` more `}`s than it has `{`s for, which are then
/// counted as skipped.
pub(super) fn take_spare_braces(p: &mut Parser<'_>, count: usize) -> bool {
    // The line's rest is the string's text, or the quoted value's.
    if p.in_one_line_hole() {
        return false;
    }
    let code = code_in_markup(p);
    // As they're written they end the code, and any text may follow: `@{ match (a) { b => c }} d => e`.
    if code.is_some_and(|code| code.after == Mode::Content && code.open <= count) {
        return false;
    }
    let key = code.map(|code| code.start);
    let known = p.spare_braces.0.get(&key).copied();
    let spare = match (known, code) {
        (Some(spare), _) => spare,
        (None, Some(code)) => left_after(p, code),
        (None, None) => left_in_file(p),
    };
    let left = spare.checked_sub(count);
    p.spare_braces.0.insert(key, left.unwrap_or(spare));
    left.is_some()
}

fn code_in_markup(p: &Parser<'_>) -> Option<CodeInMarkup> {
    let element = p.nest.iter().rposition(|open| open.nest == Nest::Element)?;
    let mut braces = p.nest[element + 1..]
        .iter()
        .filter(|open| open.nest.close() == Some(SyntaxKind::R_BRACE));
    let first = braces.next()?;
    let in_content = p.is_in_content_of(p.nest[element].at.start().into());
    Some(CodeInMarkup {
        start: first.at.end().into(),
        open: 1 + braces.count(),
        after: if in_content { Mode::Content } else { Mode::Tag },
    })
}

/// How many `}`s of the file's own code no `{` was opened for.
fn left_in_file(p: &mut Parser<'_>) -> usize {
    let mut code = Braces::from(0, SyntaxKind::SEMI);
    let (mut open, mut spare) = (0_usize, 0);
    while let Some(brace) = code.next(p) {
        match brace {
            Brace::Open => open += 1,
            Brace::Close if open == 0 => spare += 1,
            Brace::Close => open -= 1,
        }
    }
    spare
}

/// How many `}`s are left over straight after `code`, as its `}`s are written: before its element's
/// closing tag or its tag's end, and before the next `@{ }`, block or value, which start code of
/// their own. The elements between are passed.
fn left_after(p: &mut Parser<'_>, code: CodeInMarkup) -> usize {
    let mut braces = Braces::from(code.start, SyntaxKind::L_BRACE);
    let mut open = 1_usize;
    while open > 0 {
        match braces.next(p) {
            Some(Brace::Open) => open += 1,
            Some(Brace::Close) => open -= 1,
            None => return 0,
        }
    }
    let (mut at, mut spare) = (braces.at, 0);
    loop {
        let token = token_at(p, code.after, at);
        at = match token.kind {
            SyntaxKind::MARKUP_TEXT
            | SyntaxKind::ATTR_NAME
            | SyntaxKind::ATTR_TEXT
            | SyntaxKind::L_BRACE => {
                let text = &p.text()[token.start..token.end];
                let is_escape = escape_len(p.text(), token.start).is_some();
                for byte in text.bytes().filter(|_| !is_escape) {
                    match byte {
                        b'{' => open += 1,
                        b'}' if open == 0 => spare += 1,
                        b'}' => open -= 1,
                        _ => {}
                    }
                }
                token.end
            }
            // Content stops before a tag.
            SyntaxKind::EOF if code.after == Mode::Content && at_start_tag(p, token) => {
                match p.end_of_element(token.start) {
                    Some(end) => end,
                    None => return spare,
                }
            }
            _ => return spare,
        };
    }
}

/// Whether the tag that content stops before at `end` is a start tag. The text may end there instead.
fn at_start_tag(p: &Parser<'_>, end: Ahead) -> bool {
    let rest = &p.text()[end.start..];
    rest.starts_with('<') && !rest.starts_with("</")
}

/// A brace of code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Brace {
    Open,
    Close,
}

/// Code read for its braces.
struct Braces {
    /// The byte offset it's read up to.
    at: usize,
    /// The kind of the token before that.
    before: SyntaxKind,
    /// Whether a tag can start there.
    tags: TagStarts,
}

impl Braces {
    /// The braces of the code from byte `at` on, after a token of kind `before`.
    const fn from(at: usize, before: SyntaxKind) -> Self {
        Self {
            at,
            before,
            tags: TagStarts::after(before),
        }
    }

    /// The next one. `None` where the text ends, or a `style` that nothing closes takes the rest.
    fn next(&mut self, p: &mut Parser<'_>) -> Option<Brace> {
        loop {
            let token = code_at(p, self.at);
            // One whose tags don't match is read as code: where its text ends isn't known.
            if let Some(end) = p.end_of_element_in_code(token, &self.tags) {
                // Another may stand straight after it, as after a `;`.
                self.pass(end, SyntaxKind::SEMI);
                continue;
            }
            if starts_style(p, token, self.before) {
                let open = code_at(p, token.end);
                self.pass(end_of_css(p, open.end)?, SyntaxKind::R_BRACE);
                continue;
            }
            self.pass(token.end, token.kind);
            match token.kind {
                SyntaxKind::EOF => return None,
                SyntaxKind::L_BRACE | SyntaxKind::AT_BRACE => return Some(Brace::Open),
                SyntaxKind::R_BRACE => return Some(Brace::Close),
                _ => {}
            }
        }
    }

    /// Goes on to byte `at`, past a token of kind `last`, or what stands there as one does.
    fn pass(&mut self, at: usize, last: SyntaxKind) {
        self.at = at;
        self.before = last;
        self.tags.pass(last);
    }
}

/// Whether `token`, after one of kind `before`, starts a body's `style { … }`.
fn starts_style(p: &Parser<'_>, token: Ahead, before: SyntaxKind) -> bool {
    let starts_statement = token.break_before
        || matches!(
            before,
            SyntaxKind::L_BRACE | SyntaxKind::R_BRACE | SyntaxKind::SEMI
        );
    token.kind == SyntaxKind::NAME
        && starts_statement
        && &p.text()[token.start..token.end] == "style"
        && code_at(p, token.end).kind == SyntaxKind::L_BRACE
}

/// Where the CSS from byte `at` on ends, after the `}` that closes the `style` it's in.
fn end_of_css(p: &Parser<'_>, mut at: usize) -> Option<usize> {
    let mut rules = 0_usize;
    loop {
        let token = token_at(p, Mode::Css, at);
        match token.kind {
            SyntaxKind::EOF => return None,
            SyntaxKind::CSS_L_BRACE => rules += 1,
            SyntaxKind::CSS_R_BRACE if rules == 0 => return Some(token.end),
            SyntaxKind::CSS_R_BRACE => rules -= 1,
            _ => {}
        }
        at = token.end;
    }
}
