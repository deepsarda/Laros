//! Two of JavaScript's imports in one, `import dayjs, { isDayjs } from "dayjs"` and
//! `import dayjs, * as all from "dayjs"`, where Laros has an import for each (Language specification
//! → Modules → Imports, rule 2).
//!
//! It's one error over the names. They're read as those of any import are, so each is declared.

use laros_base::TextRange;
use laros_diagnostics::messages::S181;
use laros_diagnostics::words::{self, Place};

use crate::SyntaxKind;
use crate::lexer::{holds_hole, range_usize};
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::decls::foreign_words::{at_type_word, is_type_word};
use crate::parser::decls::imports::{parse_default_import, parse_import_list, parse_whole_module};
use crate::parser::foreign::list_to_write;

/// Whether what two imports name starts at lookahead token `n`: a name, and after a `,` a list in
/// braces or a `* as name`.
pub(super) fn two_imports_at(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth(n) == SyntaxKind::NAME
        && p.nth(n + 1) == SyntaxKind::COMMA
        && matches!(p.nth(n + 2), SyntaxKind::L_BRACE | SyntaxKind::STAR)
}

/// [`two_imports_at`] the cursor, or after the `type` there, which TypeScript may write first.
pub(super) fn at_two_imports(p: &mut Parser<'_>) -> bool {
    two_imports_at(p, 0) || (at_type_word(p) && two_imports_at(p, 1))
}

/// Reads what the two imports at the cursor name, up to their `from`, with their one error. Returns
/// whether that `from` ended a list left open.
pub(super) fn parse_two_imports(p: &mut Parser<'_>) -> bool {
    let from = p.checkpoint();
    let start = p.nth_offset(0);
    if !two_imports_at(p, 0) {
        bump_in_error(p); // `type`
    }
    let two = TwoImports::at_cursor(p, start);
    parse_default_import(p);
    bump_in_error(p); // the `,`
    let left_open = if p.at(SyntaxKind::L_BRACE) {
        parse_import_list(p)
    } else {
        // In a list too: an import has one name of its own, or a list of them.
        let list = p.start();
        parse_whole_module(p);
        list.complete(p, SyntaxKind::IMPORT_LIST);
        false
    };
    if let Some(names) = p.span_since(from) {
        two.report(p, names);
    }
    left_open
}

fn bump_in_error(p: &mut Parser<'_>) {
    let err = p.start();
    p.bump();
    err.complete(p, SyntaxKind::ERROR);
}

/// What to write for two imports in one, told ahead.
#[derive(Debug)]
struct TwoImports {
    /// The two, as the message writes them.
    written: [String; 2],
    /// What `laros fix` writes after the `import`, in place of the names and the path. `None` where
    /// the code doesn't tell all of it.
    replacement: Option<String>,
    /// The path, which the message writes as Laros does, so there's no error for its quotes.
    path: Option<TextRange>,
    /// Whether the import's own error says that nobody needs the package, as with `react`.
    is_unneeded: bool,
    /// Each `type` before a name in the braces, which the message leaves out.
    type_words: Vec<TextRange>,
}

impl TwoImports {
    /// The ones whose first name is at the cursor. What they name starts at byte `start`, before a
    /// `type`.
    fn at_cursor(p: &mut Parser<'_>, start: usize) -> Self {
        let name = p.nth_offset(0);
        let name = code_at(p, name);
        let comma = code_at(p, name.end);
        let open = code_at(p, comma.end);
        let second = if open.kind == SyntaxKind::STAR {
            Second::whole_module(p, open)
        } else {
            Second::listed(p, open)
        };
        let first = text_of(p, name);
        let path = second.end.and_then(|end| path_at(p, end));
        let shown = path.map_or("…", |path| path.inside);
        Self {
            written: [
                format!("import {first} from \"{shown}\""),
                format!("import {} from \"{shown}\"", second.shown),
            ],
            replacement: path.and_then(|path| {
                let names_alone = path.is_alone
                    && is_blank(p, name.end, comma.start)
                    && is_blank(p, comma.end, open.start)
                    && (start == name.start || is_blank_after_word(p, start, name.start));
                let rest = second.without_type_words(p, open.start)?;
                let line_break = line_break_of(p.text());
                names_alone.then(|| {
                    format!("{first} from \"{shown}\"{line_break}import {rest} from \"{shown}\"")
                })
            }),
            path: path.map(|path| path.range),
            is_unneeded: words::row(shown, Place::Package).is_some(),
            type_words: second.type_words,
        }
    }

    fn report(self, p: &mut Parser<'_>, names: TextRange) {
        let [first, second] = self.written;
        let message = S181 { first, second };
        match self.replacement.zip(self.path) {
            // Only the path is marked, since the import's own error is about that too, and is the one shown.
            _ if self.is_unneeded => p.error_at(message, self.path.unwrap_or(names)),
            Some((replacement, path)) => {
                p.error_with_wider_fix(message, names, names.cover(path), replacement);
            }
            None => p.error_at(message, names),
        }
        if let Some(path) = self.path {
            p.cover(path);
        }
        p.make_part_of_error(self.type_words);
    }
}

/// What the second of the two imports names.
#[derive(Debug)]
struct Second {
    /// As the message writes it, on one line.
    shown: String,
    /// The byte it ends at, unless something else is wrong with it.
    end: Option<usize>,
    /// Each `type` before a name in it.
    type_words: Vec<TextRange>,
}

impl Second {
    /// `* as name`, at its `star`.
    fn whole_module(p: &Parser<'_>, star: Ahead) -> Self {
        let word = code_at(p, star.end);
        let name = code_at(p, word.end);
        let is_whole = is_as(p, word) && name.kind == SyntaxKind::NAME;
        Self {
            shown: format!("* as {}", if is_whole { text_of(p, name) } else { "…" }),
            end: is_whole.then_some(name.end),
            type_words: Vec::new(),
        }
    }

    /// The names in the braces that `open` opens.
    fn listed(p: &Parser<'_>, open: Ahead) -> Self {
        let mut type_words = Vec::new();
        let mut names = Vec::new();
        let end = read_names(p, open, &mut names, &mut type_words);
        let shown = match end {
            Some(_) => format!("{{ {} }}", list_to_write(&names, ", ")),
            None => "{ … }".to_owned(),
        };
        Self {
            shown,
            end,
            type_words,
        }
    }

    /// Its text from byte `start` on, as it's written but for each `type`. `None` where a comment
    /// follows one, or where something else is wrong with it.
    fn without_type_words(&self, p: &Parser<'_>, start: usize) -> Option<String> {
        let mut text = String::new();
        let mut at = start;
        for word in &self.type_words {
            text.push_str(&p.text()[at..usize::from(word.start())]);
            at = code_at(p, word.end().into()).start;
            if !is_blank(p, word.end().into(), at) {
                return None;
            }
        }
        text.push_str(&p.text()[at..self.end?]);
        Some(text)
    }
}

/// Reads the names in the braces that `open` opens into `names`, each with its `as`, and the `type`
/// before one into `type_words`. Returns the byte after the `}`, or `None` where something else than
/// such names stands before it.
fn read_names(
    p: &Parser<'_>,
    open: Ahead,
    names: &mut Vec<String>,
    type_words: &mut Vec<TextRange>,
) -> Option<usize> {
    let mut before = open; // the `{`, or a `,`
    loop {
        let mut name = code_at(p, before.end);
        if name.kind == SyntaxKind::R_BRACE && !names.is_empty() {
            return Some(name.end);
        }
        let mut next = code_at(p, name.end);
        if name.kind == SyntaxKind::NAME
            && is_type_word(text_of(p, name))
            && next.kind == SyntaxKind::NAME
            && !next.break_before
            && !is_as(p, next)
        {
            type_words.push(range_usize(name.start, name.end));
            name = next;
            next = code_at(p, name.end);
        }
        let mut written = text_of(p, name).to_owned();
        match name.kind {
            _ if is_as(p, next) => {
                let own = code_at(p, next.end);
                if own.kind != SyntaxKind::NAME {
                    return None;
                }
                written = format!("{written} as {}", text_of(p, own));
                next = code_at(p, own.end);
            }
            SyntaxKind::NAME => {}
            _ => return None, // a string has an `as` after it
        }
        if !matches!(name.kind, SyntaxKind::NAME | SyntaxKind::STRING_CLOSE) {
            return None;
        }
        names.push(written);
        match next.kind {
            SyntaxKind::COMMA => before = next,
            SyntaxKind::R_BRACE => return Some(next.end),
            _ => return None,
        }
    }
}

/// An import's path.
#[derive(Debug, Clone, Copy)]
struct Path<'a> {
    /// Its text, without the quotes.
    inside: &'a str,
    range: TextRange,
    /// Whether nothing but the `from` stands between the names and it.
    is_alone: bool,
}

/// The path after the `from` that follows byte `at`, where it's plain text.
fn path_at<'a>(p: &Parser<'a>, at: usize) -> Option<Path<'a>> {
    let word = code_at(p, at);
    let path = code_at(p, word.end);
    let is_path = word.kind == SyntaxKind::NAME
        && text_of(p, word) == "from"
        && path.kind == SyntaxKind::STRING_CLOSE;
    let written = is_path.then(|| text_of(p, path))?;
    let inside = written.get(1..written.len().checked_sub(1)?)?;
    let is_plain =
        !inside.is_empty() && !inside.contains(['"', '\\', '`', '\n']) && !holds_hole(inside);
    is_plain.then(|| Path {
        inside,
        range: range_usize(path.start, path.end),
        is_alone: is_blank(p, at, word.start) && is_blank(p, word.end, path.start),
    })
}

fn is_as(p: &Parser<'_>, token: Ahead) -> bool {
    token.kind == SyntaxKind::NAME && text_of(p, token) == "as"
}

fn text_of<'a>(p: &Parser<'a>, token: Ahead) -> &'a str {
    &p.text()[token.start..token.end]
}

/// Whether nothing but blanks stands from byte `from` to byte `to`.
fn is_blank(p: &Parser<'_>, from: usize, to: usize) -> bool {
    p.text()[from..to].trim().is_empty()
}

/// [`is_blank`], after the word at byte `word`.
fn is_blank_after_word(p: &Parser<'_>, word: usize, to: usize) -> bool {
    is_blank(p, code_at(p, word).end, to)
}

/// How the file ends its lines, by its first.
fn line_break_of(text: &str) -> &'static str {
    match text.find('\n') {
        Some(at) if text[..at].ends_with('\r') => "\r\n",
        _ => "\n",
    }
}
