//! The `->` of C++ and PHP before a member's name, `user->name`, and PHP's `?->`. Laros reads a member with
//! a `.` or a `?.` (Language specification → Lexical structure → Operators and punctuation), so it's read as
//! that one. Each has its row in the table of words.
//!
//! **The same two characters are the arrow of a lambda** in Java and Kotlin. A blank beside them tells one
//! from the other, `x -> x * 2`, and where there's none, [what follows does](reads_member).
//!
//! PHP and C++ call the object of a method `this`. What that is in Laros depends on where it stands: `self`
//! in an `impl`, and elsewhere nothing, since a value has its own name. The name's own error says which
//! (`F008`), so the one here is of the arrow alone.

use laros_diagnostics::enough_to_show;
use laros_diagnostics::words::Place;

use crate::SyntaxKind;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::expr::foreign_infix::starts_right_side;
use crate::parser::expr::postfix::parse_member_name;
use crate::parser::tag_starts::TagStarts;
use crate::parser::{CompletedMarker, Parser};

/// Whether an arrow at the cursor reads a member of `value`, with nothing beside it: `user->name`. So does
/// one that ends its line, whose member is still to be written.
pub(super) fn at_arrow_member(p: &mut Parser<'_>, value: CompletedMarker) -> bool {
    let is_optional = p.at(SyntaxKind::QUESTION);
    let arrow = usize::from(is_optional);
    let touches = |p: &mut Parser<'_>, n: usize, kind| {
        p.nth(n) == kind && (n == 0 || p.nth_is_contiguous_with_prev(n))
    };
    // Scala pairs a key with its value, `"a"->b`.
    let may_have_members = matches!(
        value.kind(p),
        SyntaxKind::PATH_EXPR
            | SyntaxKind::SELF_EXPR
            | SyntaxKind::FIELD_EXPR
            | SyntaxKind::INDEX_EXPR
            | SyntaxKind::CALL_EXPR
            | SyntaxKind::PAREN_EXPR
            | SyntaxKind::TRY_EXPR
    );
    touches(p, arrow, SyntaxKind::MINUS)
        && touches(p, arrow + 1, SyntaxKind::GT)
        && may_have_members
        && !p.blank_before_current()
        && at_member_or_end(p, arrow + 2)
}

/// Whether a member's name stands at lookahead token `n`, straight behind an arrow, or nothing that a
/// value starts with.
fn at_member_or_end(p: &mut Parser<'_>, n: usize) -> bool {
    let kind = p.nth(n);
    let is_name = is_member_name(kind) && p.nth_is_contiguous_with_prev(n);
    is_name || p.nth_break_before(n) || !(is_member_name(kind) || starts_right_side(kind))
}

const fn is_member_name(kind: SyntaxKind) -> bool {
    matches!(kind, SyntaxKind::NAME | SyntaxKind::TAGGED_STRING_NAME) || kind.is_reserved_keyword()
}

/// Reads the [arrow](at_arrow_member) at the cursor, behind `value`, and the member's name.
pub(super) fn parse_arrow_member(p: &mut Parser<'_>, value: CompletedMarker) -> CompletedMarker {
    let member = value.precede(p);
    let before = p.checkpoint();
    let (kind, word, laros) = if p.at(SyntaxKind::QUESTION) {
        (SyntaxKind::QUESTION_DOT, "?->", "?.")
    } else {
        (SyntaxKind::DOT, "->", ".")
    };
    p.bump_joined(kind, word.len()); // each of its characters is a token
    if let Some(arrow) = p.span_since(before) {
        p.error_of_word(word, Place::Between, arrow);
        p.write_in_advice(arrow, laros);
    }
    parse_member_name(p);
    member.complete(p, SyntaxKind::FIELD_EXPR)
}

/// Whether the arrow behind the name at lookahead token `n`, which it touches, reads a member of it, and
/// isn't a lambda's after its one parameter.
///
/// **What touches it on its other side tells**. A value that's no name, as in `x->1`, or a block is a
/// lambda's body. So is a name that's the parameter's again, straight there, as in `x->x * 2`, or in the
/// brackets behind it, as in `t->save(t)`: a lambda is made to use what it's given.
pub(super) fn reads_member(p: &mut Parser<'_>, n: usize) -> bool {
    let body = n + 3;
    if p.nth(n) == SyntaxKind::UNDERSCORE {
        return false;
    }
    if p.nth_break_before(body) {
        // In brackets, `x->` may have its body below.
        return !(p.in_list_or_parens() && starts_right_side(p.nth(body)));
    }
    if !p.nth_is_contiguous_with_prev(body) {
        return false;
    }
    match p.nth(body) {
        // What PHP and C++ may call a member too.
        SyntaxKind::KW_MATCH
        | SyntaxKind::KW_STRING
        | SyntaxKind::KW_NUMBER
        | SyntaxKind::KW_BOOLEAN
        | SyntaxKind::KW_FUNCTION => true,
        SyntaxKind::NAME => {
            let param = p.nth_text(n);
            param == "this" || (p.nth_text(body) != param && !passes_on(p, body, param))
        }
        kind => !starts_right_side(kind),
    }
}

/// Whether the call that starts with the name at lookahead token `n` has `param` in its brackets, alone or
/// with a member read by a `.`: `save(t)` and `list.add(t.id)`. With an arrow behind it there too, `a->c`,
/// both read members.
///
/// The brackets are read as far as a message shows code, so an arrow before each of thousands of calls,
/// each in the brackets of the one before, costs no more than that.
fn passes_on(p: &mut Parser<'_>, n: usize, param: &str) -> bool {
    let mut open = n + 1;
    while p.nth(open) == SyntaxKind::DOT && p.nth(open + 1) == SyntaxKind::NAME {
        open += 2;
    }
    if p.nth(open) != SyntaxKind::L_PAREN || !p.nth_is_contiguous_with_prev(open) {
        return false;
    }
    let start = p.nth_offset(open);
    let text = p.text();
    let shown = start + enough_to_show(&text[start..]).len();
    let mut depth = 0_usize;
    let mut is_used = false;
    let mut before = SyntaxKind::EOF;
    let mut tags = TagStarts::after(SyntaxKind::NAME);
    let mut token = code_at(p, start);
    while token.start < shown && token.kind != SyntaxKind::EOF {
        // What stands in an element is no code.
        if let Some(end) = p.end_of_element_within(shown, token, &tags) {
            token.kind = SyntaxKind::SLASH_GT;
            token.end = end;
        }
        match token.kind {
            SyntaxKind::L_PAREN => depth += 1,
            SyntaxKind::R_PAREN if depth == 1 => break,
            SyntaxKind::R_PAREN => depth -= 1,
            SyntaxKind::NAME => {
                let is_member = matches!(before, SyntaxKind::DOT | SyntaxKind::QUESTION_DOT);
                if &text[token.start..token.end] == param && !is_member {
                    if is_before_arrow(p, token) {
                        return false;
                    }
                    is_used = true;
                }
            }
            _ => {}
        }
        before = token.kind;
        tags.pass(token.kind);
        token = code_at(p, token.end);
    }
    is_used
}

/// Whether an arrow touches `token`, straight behind it.
fn is_before_arrow(p: &Parser<'_>, token: Ahead) -> bool {
    p.text()[token.end..].starts_with("->")
}
