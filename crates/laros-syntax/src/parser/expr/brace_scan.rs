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
//! front end → The parser → Where the grammar alone can't choose).
//!
//! It writes no events, and reads no text twice, however the braces nest: a scan decides every
//! brace it meets in the first item it reads, and what it found is kept.

use std::collections::BTreeMap;

use crate::SyntaxKind;
use crate::lexer::Mode;
use crate::parser::Parser;
use crate::parser::ahead::{CodeTokens, starts_tag, token_at};

/// What braces hold, by the byte offset of each `{` a scan read.
#[derive(Debug, Default)]
pub(in crate::parser) struct BraceScans(BTreeMap<usize, Held>);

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
    FirstItem { open: usize, whole: bool },
    /// Code up to the bracket that closes it: the rest of the braces after their first item too.
    Code(SyntaxKind),
}

/// Whether the braces at the cursor, which aren't empty, hold entries.
pub(super) fn hold_entries(p: &mut Parser<'_>) -> bool {
    held_at_cursor(p) != Held::Statements
}

/// Whether the braces at the cursor, which aren't empty, start with a map's first key.
pub(super) fn start_with_key(p: &mut Parser<'_>) -> bool {
    held_at_cursor(p) == Held::Key
}

/// Whether the braces at the cursor start with an `if` that is a map's first key.
pub(super) fn start_with_if_as_key(p: &mut Parser<'_>) -> bool {
    p.nth(1) == SyntaxKind::KW_IF && start_with_key(p)
}

fn held_at_cursor(p: &mut Parser<'_>) -> Held {
    let open = p.current_token_start();
    if !p.brace_scans.0.contains_key(&open) {
        scan(p, open);
    }
    p.brace_scans.0.get(&open).copied().unwrap_or(Held::Entries)
}

/// Reads the first item of the braces at `open`.
fn scan(p: &mut Parser<'_>, open: usize) {
    let first_item = |open| Part::FirstItem { open, whole: true };
    let mut parts = vec![first_item(open)];
    let mut code = CodeTokens::from(open + 1);
    let mut before = SyntaxKind::L_BRACE;
    while let Some(part) = parts.last_mut() {
        let token = code.next(p);
        let kind = token.kind;
        let after = std::mem::replace(&mut before, CodeTokens::last_kind(kind));

        if let Part::FirstItem { open, whole } = part {
            *whole &= !token.starts_another(after);
            if let Some(held) = decided_by(p, kind, after, code.at) {
                let held = match held {
                    Held::Key if !*whole => Held::Entries,
                    held => held,
                };
                p.brace_scans.0.insert(*open, held);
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
            SyntaxKind::LT if starts_tag(p, after, code.at) => {
                return keep(p, &parts, Held::Entries);
            }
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

/// What a token of `kind`, in the first item of braces and in no bracket of the item's own,
/// tells of the braces, if anything. `before` is the kind of the one before it, and `at` where it
/// ends.
fn decided_by(p: &Parser<'_>, kind: SyntaxKind, before: SyntaxKind, at: usize) -> Option<Held> {
    let first = before == SyntaxKind::L_BRACE;
    match kind {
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
            p.brace_scans.0.insert(*open, held);
        }
    }
}
