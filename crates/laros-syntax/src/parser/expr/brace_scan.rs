//! What braces hold by their first item, read ahead where the grammar's own lookahead can't tell.
//!
//! **Whether the braces that stand where a value goes in a header's parentheses hold a map's
//! entries**, or are the header's body (Compiler → 10. The front end → The parser → Recovery,
//! rule 1).
//!
//! In `if (f({ Color.Red: 1 })) { … }` they hold entries. In `if (f( { save() }` they're the
//! body, which its two missing `)` leave where an argument goes. A key may be any value, so the
//! first item is read to its end, however long it is, and a `:` after it makes it a key. **The
//! reading errs towards entries**, since code that is right has nothing else there.
//!
//! **Whether an `if` that starts braces is a map's first key**, as in `{ if (a) 1 else 2: 1 }`: at a
//! statement's start an `if` is always a statement, whose branches are blocks (Compiler → 10. The
//! front end → The parser → Where the grammar alone can't choose). Python's `if a:` above its block
//! is none, though a `:` follows it: a key's `if` has an `else`.
//!
//! It writes no events, and reads no text twice, however the braces nest: a scan decides every
//! brace it meets in the first item it reads, and what it found is kept.

use std::collections::BTreeMap;

use crate::SyntaxKind;
use crate::lexer::Mode;
use crate::parser::ahead::{CodeTokens, token_at};
use crate::parser::tag_starts::TagStarts;
use crate::parser::{CodeFrom, Parser};

/// What braces hold, by where each `{` stands that a scan read.
#[derive(Debug, Default)]
pub(in crate::parser) struct BraceScans(BTreeMap<CodeFrom, Held>);

/// What braces hold, as far as their first item tells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Held {
    /// Entries: a `:` follows the first item, which is a key.
    Key,
    /// Entries, most likely.
    Entries,
    /// Statements.
    Statements,
}

/// What the scan is inside.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    /// The first item of the braces at byte `open`. It's `whole` as long as no line starts in it
    /// that goes on with nothing: from there on, it's another statement's text.
    FirstItem {
        open: usize,
        whole: bool,
        angles: Angles,
        /// It starts with an `if`, and no `else` was read since.
        lacks_else: bool,
    },
    /// Code up to the bracket that closes it: the rest of the braces after their first item too.
    Code(SyntaxKind),
}

/// The `<`s in the first item of braces that may open type arguments: as long as they may, a `,`
/// between them is no end of the item. What follows the last `>` tells (Language specification →
/// Markup → Modes → Where a tag can start, rule 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Angles {
    /// How many are open.
    open: usize,
    /// Whether a `,` was read since the first of them.
    holds_comma: bool,
    /// Whether they're in a type after `is`, where `<` always opens type arguments.
    after_is: bool,
}

impl Angles {
    /// Goes on past a token of `kind`, after one of kind `before`. Returns what the token tells of
    /// the braces when it's the one after the last `>`, with a `,` before that.
    fn read(&mut self, kind: SyntaxKind, before: SyntaxKind) -> Option<Held> {
        let mut told = None;
        if self.open == 0 {
            let closed = std::mem::take(&mut self.holds_comma);
            told = match kind {
                _ if !closed || self.after_is => None,
                // `{ get<A, B>(1): 2 }`: a call's, and the item goes on.
                SyntaxKind::L_PAREN => None,
                // `{ Map<A, B> names = … }`: a declaration's.
                SyntaxKind::NAME => Some(Held::Statements),
                // They were less-than and greater-than.
                _ => Some(Held::Entries),
            };
            let in_type = matches!(kind, SyntaxKind::NAME | SyntaxKind::DOT | SyntaxKind::LT);
            self.after_is = kind == SyntaxKind::KW_IS || (self.after_is && in_type);
        }
        match kind {
            SyntaxKind::LT if before == SyntaxKind::NAME => self.open += 1,
            SyntaxKind::GT => self.open = self.open.saturating_sub(1),
            SyntaxKind::COMMA => self.holds_comma = self.open > 0,
            _ => {}
        }
        told
    }
}

/// Whether the braces at the cursor, which aren't empty, hold entries.
pub(super) fn hold_entries(p: &mut Parser<'_>) -> bool {
    let open = p.current_token_start();
    hold_entries_at(p, open)
}

/// [`hold_entries`] for the braces at byte `open`, at the cursor or ahead of it.
pub(super) fn hold_entries_at(p: &mut Parser<'_>, open: usize) -> bool {
    held_at(p, open) != Held::Statements
}

/// Whether the braces at the cursor, which aren't empty, start with a map's first key.
pub(super) fn start_with_key(p: &mut Parser<'_>) -> bool {
    let open = p.current_token_start();
    held_at(p, open) == Held::Key
}

/// Whether the braces at the cursor start with an `if` that is a map's first key.
pub(super) fn start_with_if_as_key(p: &mut Parser<'_>) -> bool {
    p.nth(1) == SyntaxKind::KW_IF && start_with_key(p)
}

fn held_at(p: &mut Parser<'_>, open: usize) -> Held {
    let braces = p.code_from(open);
    if !p.brace_scans.0.contains_key(&braces) {
        scan(p, open);
    }
    p.brace_scans
        .0
        .get(&braces)
        .copied()
        .unwrap_or(Held::Entries)
}

/// Reads the first item of the braces at `open`.
fn scan(p: &mut Parser<'_>, open: usize) {
    let first_item = |open| Part::FirstItem {
        open,
        whole: true,
        angles: Angles::default(),
        lacks_else: false,
    };
    let mut parts = vec![first_item(open)];
    let mut code = CodeTokens::from(open + 1);
    let mut tags = TagStarts::after(SyntaxKind::L_BRACE);
    while let Some(part) = parts.last_mut() {
        let token = code.next(p);
        let kind = token.kind;
        let after = tags.last();
        let starts_tag = kind == SyntaxKind::LT && tags.starts_tag(p, code.at);
        tags.pass(CodeTokens::last_kind(kind));

        if let Part::FirstItem {
            open,
            whole,
            angles,
            lacks_else,
        } = part
        {
            *whole &= !token.starts_another(after);
            *lacks_else = if *lacks_else {
                kind != SyntaxKind::KW_ELSE
            } else {
                kind == SyntaxKind::KW_IF && after == SyntaxKind::L_BRACE
            };
            let decided = match angles.read(kind, after) {
                None if angles.holds_comma && kind == SyntaxKind::COMMA => None,
                None => decided_by(p, kind, after, code.at),
                told => told,
            };
            if let Some(held) = decided {
                let held = match held {
                    // The `<` before that `,` is never closed, so it was less-than.
                    _ if angles.holds_comma => Held::Entries,
                    Held::Key if !*whole => Held::Entries,
                    Held::Key if *lacks_else && ends_line(p, code.at) => Held::Statements,
                    held => held,
                };
                let braces = p.code_from(*open);
                p.brace_scans.0.insert(braces, held);
                parts.pop();
                if parts.is_empty() {
                    return;
                }
                if kind != SyntaxKind::R_BRACE {
                    parts.push(Part::Code(SyntaxKind::R_BRACE));
                }
                continue;
            }
        }
        match kind {
            SyntaxKind::DOLLAR_L_BRACE => parts.push(Part::Code(SyntaxKind::R_BRACE)),
            SyntaxKind::L_PAREN => parts.push(Part::Code(SyntaxKind::R_PAREN)),
            SyntaxKind::L_BRACKET => parts.push(Part::Code(SyntaxKind::R_BRACKET)),
            SyntaxKind::L_BRACE | SyntaxKind::AT_BRACE => parts.push(first_item(token.start)),
            // An element's content isn't code, so nothing after its tag tells.
            _ if starts_tag => return keep(p, &parts, Held::Entries),
            // The braces aren't whole: the text ends, or something around them closes first.
            SyntaxKind::EOF => return keep(p, &parts, Held::Statements),
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::R_BRACE => {
                if *part != Part::Code(kind) {
                    return keep(p, &parts, Held::Statements);
                }
                parts.pop();
            }
            _ => {}
        }
    }
}

/// Whether a line ends at byte `at`, after the `:` of an `if` with no `else`: a key that is an `if`
/// has one, so it's Python's, above its block.
fn ends_line(p: &Parser<'_>, at: usize) -> bool {
    token_at(p, Mode::Code, at).break_before
}

/// What a token of `kind`, in the first item of braces and in no bracket of the item's own,
/// tells of the braces, if anything. `before` is the kind of the one before it, and `at` where it
/// ends.
fn decided_by(p: &Parser<'_>, kind: SyntaxKind, before: SyntaxKind, at: usize) -> Option<Held> {
    let first = before == SyntaxKind::L_BRACE;
    match kind {
        // `{ x := 1 }` assigns, in Go and Python, as `{ x = 1 }` does.
        SyntaxKind::COLON if before == SyntaxKind::NAME && p.text()[at..].starts_with('=') => None,
        SyntaxKind::COLON => Some(Held::Key),
        // JavaScript's `{ a, b }`: no statement is followed by a `,`.
        SyntaxKind::COMMA => Some(Held::Entries),
        SyntaxKind::SEMI => Some(Held::Statements),
        // `f({ a })` is closed where an argument is, and `f( { a() }` isn't.
        SyntaxKind::R_BRACE => {
            let closed_as_a_value = matches!(
                token_at(p, Mode::Code, at).kind,
                SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::COMMA
            );
            Some(if closed_as_a_value {
                Held::Entries
            } else {
                Held::Statements
            })
        }
        // A word that only a statement starts with, or a tag: markup is no key, since `==`
        // compares none (Language specification → Types → Collections).
        SyntaxKind::KW_RETURN
        | SyntaxKind::KW_FOR
        | SyntaxKind::KW_WHILE
        | SyntaxKind::KW_BREAK
        | SyntaxKind::KW_CONTINUE
        | SyntaxKind::KW_MUT
        | SyntaxKind::LT
            if first =>
        {
            Some(Held::Statements)
        }
        _ => None,
    }
}

/// Keeps `held` of all the braces whose first item the scan is inside.
fn keep(p: &mut Parser<'_>, parts: &[Part], held: Held) {
    for part in parts {
        if let Part::FirstItem { open, .. } = part {
            let braces = p.code_from(*open);
            p.brace_scans.0.insert(braces, held);
        }
    }
}
