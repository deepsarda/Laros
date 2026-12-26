//! The entries of a map that C# makes with `new` (`S149`): `new Dictionary<string, int> { ["a"] = 1 }`, or
//! with each entry in braces, `{ { "a", 1 }, { "b", 2 } }`. Laros writes the map out, `{ "a": 1, "b": 2 }`
//! (Language specification → Expressions → Literals).
//!
//! **How C# writes an entry is part of the one mistake** that [its `new`](super::new_list) is: the advice has
//! each entry as Laros writes it, so a `["a"] = 1` has no error of its own. A map written as anywhere else in
//! Laros, `new() { "a": 1 }`, is read as one.
//!
//! In a map with no `new`, the `=` of a `["a"] = 1` is the mistake (`S173`), and its quick fix takes the
//! `[ ]` out too: they'd make a list of the key. **`["a"]: 1` is right**, since a list may be a key.

use laros_base::TextRange;
use laros_diagnostics::messages::S173;

use crate::SyntaxKind;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::expr::record_map::parse_map_entry;
use crate::parser::expr::{expect_expr_after, parse_expr};
use crate::parser::parts::end_of_part;
use crate::parser::{CompletedMarker, Nest, Parser};

/// How C# writes an entry of a map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EntryForm {
    /// `["a"] = 1`, with this sign behind the key: a `:` in JavaScript.
    Indexed(SyntaxKind),
    /// `{ "a", 1 }`.
    Pair,
}

/// How the entry that `first` starts is written, if as in C#.
fn form_at(p: &mut Parser<'_>, first: Ahead) -> Option<EntryForm> {
    if !matches!(first.kind, SyntaxKind::L_BRACKET | SyntaxKind::L_BRACE) {
        return None;
    }
    let key = end_of_part(p, first.end);
    let is_spread = code_at(p, first.end).kind == SyntaxKind::PLACEHOLDER;
    if key.last == first.end || is_spread {
        return None;
    }
    if first.kind == SyntaxKind::L_BRACKET {
        let sign = code_at(p, key.next.end);
        let is_whole = key.next.kind == SyntaxKind::R_BRACKET
            && matches!(sign.kind, SyntaxKind::EQ | SyntaxKind::COLON);
        return is_whole.then_some(EntryForm::Indexed(sign.kind));
    }
    let value = end_of_part(p, key.next.end);
    let is_whole = key.next.kind == SyntaxKind::COMMA
        && value.next.kind == SyntaxKind::R_BRACE
        && value.last > key.next.end;
    is_whole.then_some(EntryForm::Pair)
}

/// Whether the braces that `open` opens hold the entries of a map: written as in C#, or any others where
/// it's told that a map is made, `is_told`. On the next line those tell nothing: `{ a = 1 }` is a block.
pub(super) fn holds_entries(p: &mut Parser<'_>, open: Ahead, is_told: bool) -> bool {
    let first = code_at(p, open.end);
    form_at(p, first).is_some() || (is_told && !open.break_before)
}

/// Whether the first entry in the braces at the cursor is written as in C#.
pub(super) fn at_entries_of_csharp(p: &mut Parser<'_>) -> bool {
    let first = p.nth_offset(1);
    let first = code_at(p, first);
    form_at(p, first).is_some()
}

/// Reads the entry at the cursor, and returns whether there was one. Behind one of C#'s, any other way to write
/// one is read as in any map, with its own mistakes.
pub(super) fn parse_entry(p: &mut Parser<'_>) -> bool {
    let start = p.current_token_start();
    let first = code_at(p, start);
    let Some(form) = form_at(p, first) else {
        parse_map_entry(p);
        return p.current_token_start() > start;
    };
    let entry = p.start();
    match form {
        EntryForm::Indexed(_) => {
            parse_indexed(p);
        }
        EntryForm::Pair => {
            let _ = p.nested(Nest::Map, |p| {
                let key = parse_key(p);
                parse_value(p, key);
                let value = p.last_token_range();
                p.expect_close();
                if let (Some(value), Some(close)) = (value, p.last_token_range()) {
                    p.write_in_advice(TextRange::new(value.end(), close.end()), "");
                }
            });
        }
    }
    entry.complete(p, SyntaxKind::MAP_ENTRY);
    true
}

/// Reads the `["a"] = 1` at the cursor, an entry of a map with no `new`, and returns whether one stands
/// there.
pub(super) fn parse_indexed_entry(p: &mut Parser<'_>) -> bool {
    if !p.at(SyntaxKind::L_BRACKET) {
        return false;
    }
    let first = p.current_token_start();
    let first = code_at(p, first);
    if form_at(p, first) != Some(EntryForm::Indexed(SyntaxKind::EQ)) {
        return false;
    }
    let entry = p.start();
    if let Some([open, close, sign]) = parse_indexed(p) {
        let changes = [(open, ""), (close, ""), (sign, ":")];
        let changes = changes.map(|(at, text)| (at, text.to_owned()));
        p.error_with_changes(S173::Key {}, sign, changes);
    }
    entry.complete(p, SyntaxKind::MAP_ENTRY);
    true
}

/// Reads the `["a"] = 1` at the cursor into the entry open around it, and gives its `[`, `]` and `=`. `None`
/// where a part of it is missing.
fn parse_indexed(p: &mut Parser<'_>) -> Option<[TextRange; 3]> {
    let open = p.current_range();
    let key = p.nested(Nest::Bracket, |p| {
        let key = parse_key(p);
        p.expect_close();
        key
    });
    let key = key.ok().flatten();
    let close = p.last_token_range()?;
    let sign = p.current_range();
    let value = parse_value(p, key);
    key.and(value).map(|_| [open, close, sign])
}

/// Reads the bracket at the cursor and the key behind it, and gives where that stands.
fn parse_key(p: &mut Parser<'_>) -> Option<TextRange> {
    let open = p.current_range();
    p.bump();
    let key = p.current_range();
    p.write_in_advice(TextRange::new(open.start(), key.start()), "");
    parse_expr(p)?.span(p)
}

/// Reads the `=` or the `,` at the cursor and the value behind it. Laros has a `:` there, straight behind the
/// `key`.
fn parse_value(p: &mut Parser<'_>, key: Option<TextRange>) -> Option<CompletedMarker> {
    let sign = p.current_text();
    if !matches!(sign, "=" | ":" | ",") {
        return None;
    }
    let at = p.current_range();
    p.bump_remap(Some(SyntaxKind::COLON));
    let value = p.current_range();
    if let Some(key) = key {
        let between = TextRange::new(key.end(), value.start());
        p.write_form_in_advice(between, at, ": ");
    }
    expect_expr_after(p, sign)
}
