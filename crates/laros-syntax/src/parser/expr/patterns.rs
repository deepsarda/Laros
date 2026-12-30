//! The patterns of a `match`'s arms (Language specification → Patterns → Pattern forms).

use laros_diagnostics::{
    Edit, NoteId,
    messages::{S013, S021, S065, S200},
};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::name_case::{needs_uppercase, starts_uppercase};
use crate::parser::expr::strings::parse_string_of_pattern;
use crate::parser::foreign::{last_of_name, type_in_code_at};
use crate::parser::parts::end_of_brackets;
use crate::parser::{Checkpoint, CompletedMarker, ListItemEnd, Missing, Nest, Parser, decls};

/// A pattern, or `A | B`. Returns `false` when no pattern can start at the cursor: then
/// its one error is reported there, with no node.
pub(super) fn parse_pattern(p: &mut Parser<'_>) -> bool {
    let mut read_to = p.offset();
    let Some(first) = parse_single_pattern(p, &mut read_to) else {
        if !report_list(p) {
            p.error_leftover_here();
        }
        return false;
    };
    if p.at(SyntaxKind::PIPE) {
        let wrap = first.precede(p);
        while p.eat(SyntaxKind::PIPE) {
            if parse_single_pattern(p, &mut read_to).is_none() {
                p.error_expected_here(Missing::After(NoteId::MissingCase));
            }
        }
        wrap.complete(p, SyntaxKind::OR_PAT);
    }
    true
}

/// One pattern of those before and after a `|`. For `read_to`, see [`at_typed_binding`].
fn parse_single_pattern(p: &mut Parser<'_>, read_to: &mut usize) -> Option<CompletedMarker> {
    if at_typed_binding(p, read_to) {
        let m = p.start();
        let _ = decls::parse_type_of_value(p);
        decls::parse_name_def(p);
        return Some(m.complete(p, SyntaxKind::TYPED_PAT));
    }
    if let Some(pattern) = parse_type_without_a_name(p) {
        return Some(pattern);
    }
    let pattern = match p.current() {
        SyntaxKind::UNDERSCORE => {
            let m = p.start();
            p.bump();
            m.complete(p, SyntaxKind::WILDCARD_PAT)
        }
        SyntaxKind::KW_NULL => {
            let m = p.start();
            p.bump();
            m.complete(p, SyntaxKind::NULL_PAT)
        }
        SyntaxKind::KW_TRUE
        | SyntaxKind::KW_FALSE
        | SyntaxKind::NUMBER
        | SyntaxKind::DURATION_LIT
        | SyntaxKind::SIZE_LIT
        | SyntaxKind::PERCENT_LIT => {
            let m = p.start();
            p.bump();
            m.complete(p, SyntaxKind::LITERAL_PAT)
        }
        SyntaxKind::MINUS if p.nth(1) == SyntaxKind::NUMBER => {
            let m = p.start();
            p.bump();
            p.bump();
            m.complete(p, SyntaxKind::LITERAL_PAT)
        }
        SyntaxKind::STRING_OPEN | SyntaxKind::MULTILINE_STRING_OPEN | SyntaxKind::BAD_STRING => {
            parse_string_pattern(p)
        }
        SyntaxKind::NAME
        | SyntaxKind::KW_STRING
        | SyntaxKind::KW_NUMBER
        | SyntaxKind::KW_BOOLEAN => {
            // Case (`Circle(r)`, `Pending`, `number`) vs Bind (`x`).
            let is_case = !p.at(SyntaxKind::NAME) || starts_uppercase(p.current_text());
            if is_case || p.nth(1) == SyntaxKind::DOT {
                let case = p.checkpoint();
                let m = p.start();
                p.bump_remap(Some(SyntaxKind::NAME));
                while p.eat(SyntaxKind::DOT) {
                    if p.nth(1) != SyntaxKind::DOT {
                        report_lowercase_case(p);
                    }
                    decls::parse_name_ref(p);
                }
                parse_underscore_behind(p, case);
                parse_case_fields(p);
                m.complete(p, SyntaxKind::CASE_PAT)
            } else if p.nth(1) == SyntaxKind::L_PAREN && !p.nth_break_before(1) {
                // Fields follow a case's name and no other, so `circle(r)` means `Circle(r)`.
                let m = p.start();
                report_lowercase_case(p);
                p.bump();
                parse_case_fields(p);
                m.complete(p, SyntaxKind::CASE_PAT)
            } else {
                let m = p.start();
                p.bump();
                m.complete(p, SyntaxKind::BIND_PAT)
            }
        }
        _ => return None,
    };
    Some(pattern)
}

/// Reports the list at the cursor, which no pattern looks into (Language specification → Patterns → Pattern
/// forms). Tells whether a whole one stands there.
fn report_list(p: &mut Parser<'_>) -> bool {
    let start = p.current_token_start();
    if !p.at(SyntaxKind::L_BRACKET) {
        return false;
    }
    let Some(end) = end_of_brackets(p, start) else {
        return false;
    };
    p.error_at(S200::ListAsACase {}, range_usize(start, end));
    true
}

/// Whether a type and the name it gives the value stand at the cursor: `User u`,
/// `Stripe.Checkout.Session s`, `(() => void) run`. One of the language's own types is one too, unless
/// it's a case: `number`, or `number(_)`.
///
/// Written as in another language, `string[] a`, the end of the pattern after the name tells, since
/// `A | B b` could be two patterns. `A | B` reads as one type of TypeScript's, so `B` is asked about
/// with `A`: up to the byte offset `read_to`, no pattern is such a binding.
fn at_typed_binding(p: &mut Parser<'_>, read_to: &mut usize) -> bool {
    if p.current().is_builtin_type() {
        let next = p.nth(1);
        let is_a_case = ends_a_pattern(next)
            || matches!(
                next,
                SyntaxKind::PIPE
                    | SyntaxKind::L_PAREN
                    | SyntaxKind::UNDERSCORE
                    | SyntaxKind::R_BRACE
                    | SyntaxKind::EOF
            );
        return !is_a_case && (!p.nth_break_before(1) || p.in_list_or_parens());
    }
    if p.at(SyntaxKind::NAME) && p.is_type_then_value_ident() {
        return true;
    }
    if p.offset() < *read_to {
        return false;
    }
    let Some(ty) = type_in_code_at(p, 0) else {
        return false;
    };
    *read_to = p.nth_offset(ty.end);
    // In a case's parentheses no line break ends anything, so the name may stand on the line below.
    p.nth(ty.end) == SyntaxKind::NAME
        && (!p.nth_break_before(ty.end) || p.in_list_or_parens())
        && ends_a_pattern(p.nth(ty.end + 1))
}

/// Reads `List<string>`, if it stands at the cursor and [no name follows](at_typed_binding), and says that `List` alone
/// would do. Its `<` touches the name: in `Done <Card>Saved</Card>` the arrow is what's missing.
fn parse_type_without_a_name(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    let last = last_of_name(p, 0);
    let is_one = p.at(SyntaxKind::NAME)
        && p.nth(last + 1) == SyntaxKind::LT
        && p.nth_is_contiguous_with_prev(last + 1)
        && p.scan_type_lookahead(0).is_some();
    if !is_one {
        return None;
    }
    let case = p.current_range().cover(p.nth_range(last));
    let m = p.start();
    decls::parse_type(p);
    let ty = p.quote(case.cover(p.place_of_missing()));
    let case = p.quote(case);
    p.error_missing_here(S065::NameBehindAType { ty, case });
    Some(m.complete(p, SyntaxKind::TYPED_PAT))
}

/// Whether the `next` token stands behind a whole pattern.
const fn ends_a_pattern(next: SyntaxKind) -> bool {
    matches!(
        next,
        SyntaxKind::FAT_ARROW | SyntaxKind::COMMA | SyntaxKind::R_PAREN
    )
}

/// A string to compare with, which holds no `@{ }` (Language specification → Patterns → Pattern forms).
fn parse_string_pattern(p: &mut Parser<'_>) -> CompletedMarker {
    let m = p.start();
    parse_string_of_pattern(p);
    m.complete(p, SyntaxKind::LITERAL_PAT)
}

/// Reports the name at the cursor, a case's, when it starts lowercase: a case's name starts
/// uppercase, as a type's does (Language specification → Patterns → Grammar).
fn report_lowercase_case(p: &mut Parser<'_>) {
    let text = p.current_text();
    if !p.at(SyntaxKind::NAME) || starts_uppercase(text) {
        return;
    }
    let range = p.current_range();
    p.error_at(needs_uppercase(NoteId::ACase, text), range);
}

/// Reads the `_` of `User _`, as C# writes it, and says that `User` is enough. The case's name was read since `case`.
fn parse_underscore_behind(p: &mut Parser<'_>, case: Checkpoint) {
    if !p.at(SyntaxKind::UNDERSCORE) || p.current_break_before() {
        return;
    }
    let Some(name) = p.span_since(case) else {
        return;
    };
    let underscore = p.current_range();
    let message = S013::BehindACase {
        case: p.quote(name),
    };
    let with_blanks = p.with_blanks_before(underscore);
    p.error_with_wider_fix(message, underscore, with_blanks, "");
    let any = p.start();
    p.bump();
    any.complete(p, SyntaxKind::WILDCARD_PAT);
}

/// The fields after a case's name, if its `(` stands there.
fn parse_case_fields(p: &mut Parser<'_>) {
    if p.at(SyntaxKind::L_PAREN) && !p.statement_ends_at_line_break(false) {
        let _ = p.nested(Nest::Paren, parse_case_field_list);
    }
}

/// `( pattern, … )` of a case pattern, starting at `(`. One that the `=>`, the `}` or the
/// end of the file reaches before its `)` is closed there, with one error at its `(`
/// (Compiler → 10. The front end → Bodies: `Failed(   =>  raise`).
fn parse_case_field_list(p: &mut Parser<'_>) {
    let open = p.current_range();
    let before = p.checkpoint();
    p.bump(); // `(`
    let mut end = ListItemEnd::End;
    while !p.at(SyntaxKind::R_PAREN)
        && !p.at(SyntaxKind::FAT_ARROW)
        && !p.at(SyntaxKind::R_BRACE)
        && !p.at(SyntaxKind::EOF)
        && !p.at_enclosing_close_bracket()
    {
        if p.at(SyntaxKind::COMMA) {
            p.skip_extra_commas();
            continue;
        }
        let item = p.checkpoint();
        let _ = parse_pattern(p);
        end = p.finish_list_item(item, SyntaxKind::R_PAREN);
        if end != ListItemEnd::Next {
            break;
        }
    }
    if p.eat(SyntaxKind::R_PAREN) {
        return;
    }
    if end == ListItemEnd::Broken {
        p.note_unclosed(usize::from(open.start()));
        return;
    }
    if !p.found_mistake_since(before) {
        let gap = p.anchor(p.place_of_missing());
        let message = S021::Bracket {
            open: p.quote(open),
            close: ")",
        };
        p.report_unclosed(message, open);
        if p.at(SyntaxKind::FAT_ARROW) {
            p.fix_last_error(Edit::safe_replace(gap, ")"));
        }
    } else {
        p.note_unclosed(usize::from(open.start()));
    }
}
