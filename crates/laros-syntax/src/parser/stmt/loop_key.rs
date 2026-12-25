//! The key of a loop, `; key item.id` in the header of a `for` (Language specification → Statements),
//! and what other languages write in its place.

use laros_diagnostics::{MessageLine, NoteId, messages::S020};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::expr::write_instead;
use crate::parser::loop_text::Tokens;
use crate::parser::stmt::ends_line;
use crate::parser::stmt::misspelled::starts_value_after_word;
use crate::parser::stmt::parens::close_of;
use crate::parser::{Parser, expected_found, expr, note, token};

/// Whether the key of a loop stands at the cursor, after its list: from its `;`, or without one, from
/// a `,` in its place, also before Angular's `track`, or the `key` alone, with a value after it.
pub(super) fn at_key(p: &mut Parser<'_>) -> bool {
    if p.at(SyntaxKind::SEMI) {
        return true;
    }
    let word = usize::from(p.at(SyntaxKind::COMMA));
    if word == 1 && p.nth_text(1) == "track" {
        return other_word_for_key(p, 1).is_some();
    }
    p.nth_is_contextual_kw(word, "key")
        && !p.nth_break_before(word + 1)
        && (matches!(p.nth(word + 1), SyntaxKind::EQ | SyntaxKind::COLON)
            || starts_value_after_word(p, word + 1))
}

/// `; key item.id`, from its `;`, or from what [stands without it](at_key). Another word in the place
/// of `key`, like Angular's `track`, is an error that writes `key`, with the `;` where a `,` stands. A
/// `=` or a `:` after it is an error as well.
pub(super) fn parse_key(p: &mut Parser<'_>) {
    let key = p.start();
    let comma = p.at(SyntaxKind::COMMA) && p.nth_text(1) == "track";
    if !comma && !p.eat(SyntaxKind::SEMI) {
        if p.at(SyntaxKind::COMMA) {
            let found = p.found();
            let S020 {
                expected, found, ..
            } = expected_found(token(";"), found, true);
            p.error_bump(S020 {
                expected,
                found,
                fix: write_instead(";"),
            });
        } else {
            p.error_expected_here(token(";"));
        }
    }
    let is_own = p.at_contextual_kw("key");
    if is_own {
        p.bump();
    } else if let Some(word) = other_word_for_key(p, usize::from(comma)) {
        let err = p.start();
        let (missing, semi) = if comma { (";", "; ") } else { ("key", "") };
        let S020 {
            expected, found, ..
        } = expected_found(token(missing), p.found(), true);
        let end = match word {
            OtherWord::Alone { end } | OtherWord::WithParens { end, .. } => end,
        };
        let laros = match word {
            OtherWord::Alone { .. } => format!("{semi}key"),
            OtherWord::WithParens { key, .. } => format!("{semi}key {key}"),
        };
        let range = range_usize(p.current_token_start(), end);
        p.error_at(
            S020 {
                expected,
                found,
                fix: write_instead(&laros),
            },
            range,
        );
        if comma {
            p.bump();
        }
        p.bump(); // the word
        if at_sign_before_key(p) {
            p.bump();
        }
        err.complete(p, SyntaxKind::ERROR);
    } else {
        p.error_expected_here(token("key"));
        key.complete(p, SyntaxKind::FOR_KEY);
        return;
    }
    if is_own && at_sign_before_key(p) {
        let found = p.found();
        p.error_bump(expected_found(note(NoteId::AValue), found, true));
    }
    expr::expect_expr_after(p, "key");
    key.complete(p, SyntaxKind::FOR_KEY);
}

/// Another word than `key` before the value that's the key, and what its error takes in.
enum OtherWord {
    /// The word, up to its `end`: `track todo.id`.
    Alone { end: usize },
    /// Angular's `track(todo.id)`, up to its `)` at `end`. With `key` in place of the word alone, its
    /// parentheses would look like those of a call.
    WithParens { end: usize, key: String },
}

/// The other word than `key` at lookahead token `n`, if one stands there with the key after it.
fn other_word_for_key(p: &mut Parser<'_>, n: usize) -> Option<OtherWord> {
    let is_track = p.nth_text(n) == "track";
    // In the header's parentheses, a new line ends nothing.
    let goes_on = !p.nth_break_before(n + 1) || (is_track && !p.in_bare_header());
    if p.nth(n) != SyntaxKind::NAME || !goes_on {
        return None;
    }
    if is_track && p.nth(n + 1) == SyntaxKind::L_PAREN {
        return track_with_parens(p, n);
    }
    // A `:` as in Vue. The `track` of `track.id` is the item.
    let has_sign = matches!(p.nth(n + 1), SyntaxKind::COLON | SyntaxKind::EQ);
    let is_before_key = (is_track && has_sign) || starts_value_after_word(p, n + 1);
    is_before_key.then(|| OtherWord::Alone {
        end: p.nth_range(n).end().into(),
    })
}

/// Angular's `track` at lookahead token `n`, with parentheses after it that hold one value. With none
/// in them, or several, they are a call's, whose `track` is a function: that one lacks its `key`.
fn track_with_parens(p: &mut Parser<'_>, n: usize) -> Option<OtherWord> {
    let alone = OtherWord::Alone {
        end: p.nth_range(n).end().into(),
    };
    if starts_value_after_word(p, n + 1) {
        return Some(alone); // a lambda
    }
    let (close, mut after) = close_of(p, n + 1)?;
    let open = p.nth_range(n + 1);
    let pieces = p.pieces_in(open.end().into()..close.start);
    let held = Tokens::of(&pieces);
    if held.is_empty() || held.find(&[",", ":"]).is_some() {
        return None;
    }
    // In `track (a) + b`, they are part of the key.
    let is_all = matches!(
        after.next(p).kind,
        SyntaxKind::R_PAREN | SyntaxKind::SEMI | SyntaxKind::L_BRACE
    );
    let key = held.written();
    let is_shown = key.len() < MessageLine::Fix.most_chars() - "key ".len();
    if is_all && is_shown && p.kind_of_inserted(&key).is_some() {
        return Some(OtherWord::WithParens {
            end: close.end,
            key,
        });
    }
    Some(alone)
}

/// Whether a `=` or a `:` stands at the cursor, as after the `key` of a tag, with a value after it.
fn at_sign_before_key(p: &mut Parser<'_>) -> bool {
    matches!(p.current(), SyntaxKind::EQ | SyntaxKind::COLON) && !ends_line(p, 1)
}
