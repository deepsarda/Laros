//! The patterns of a `match`'s arms (Language specification → Patterns → Pattern forms).

use laros_base::{TextRange, TextSize};
use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::parser::expr::strings::parse_string;
use crate::parser::foreign::type_in_code_at;
use crate::parser::{CompletedMarker, ListItemEnd, Nest, Parser, decls, note};

/// A pattern, or `A | B`. Returns `false` when no pattern can start at the cursor: then
/// its one error is reported there, with no node.
pub(super) fn parse_pattern(p: &mut Parser<'_>) -> bool {
    let mut read_to = p.offset();
    let Some(first) = parse_single_pattern(p, &mut read_to) else {
        p.error_in_place_of(note(NoteId::APattern));
        return false;
    };
    if p.at(SyntaxKind::PIPE) {
        let wrap = first.precede(p);
        while p.eat(SyntaxKind::PIPE) {
            if parse_single_pattern(p, &mut read_to).is_none() {
                p.error_expected_here(note(NoteId::APattern));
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
        let _ = decls::parse_type_of_value(p, "");
        decls::parse_name_def(p);
        return Some(m.complete(p, SyntaxKind::TYPED_PAT));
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
        SyntaxKind::NAME => {
            // Case (`Circle(r)`, `Pending`) vs Bind (`x`).
            let starts_upper = p
                .current_text()
                .as_bytes()
                .first()
                .is_some_and(u8::is_ascii_uppercase);
            if starts_upper || p.nth(1) == SyntaxKind::DOT {
                let m = p.start();
                p.bump();
                while p.eat(SyntaxKind::DOT) {
                    if p.nth(1) != SyntaxKind::DOT {
                        report_lowercase_case(p);
                    }
                    decls::parse_name_ref(p);
                }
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

/// Whether a type and the name it gives the value stand at the cursor: `User u`,
/// `Stripe.Checkout.Session s`, `(() => void) run`. After one of the language's own types nothing
/// else could.
///
/// Written as in another language, `string[] a`, the end of the pattern after the name tells, since
/// `A | B b` could be two patterns. `A | B` reads as one type of TypeScript's, so `B` is asked about
/// with `A`: up to the byte offset `read_to`, no pattern is such a binding.
fn at_typed_binding(p: &mut Parser<'_>, read_to: &mut usize) -> bool {
    let is_own = matches!(
        p.current(),
        SyntaxKind::KW_STRING | SyntaxKind::KW_NUMBER | SyntaxKind::KW_BOOLEAN
    );
    if is_own || (p.at(SyntaxKind::NAME) && p.is_type_then_value_ident()) {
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
        && matches!(
            p.nth(ty.end + 1),
            SyntaxKind::FAT_ARROW | SyntaxKind::COMMA | SyntaxKind::R_PAREN
        )
}

/// A string to compare with, which holds no `${ }`: one error at its first, unless the string has
/// one already (Language specification → Patterns → Pattern forms). When that one is the missing `}` of
/// the hole, closing it would only lead here.
fn parse_string_pattern(p: &mut Parser<'_>) -> CompletedMarker {
    let m = p.start();
    let before = p.checkpoint();
    let (_, first_hole) = parse_string(p);
    if let Some(hole) = first_hole {
        if !p.found_mistake_since(before) {
            p.error_at(Code::S143, hole, []);
        } else if !p.text()[hole].ends_with('}') {
            let sign = TextRange::at(hole.start(), TextSize::of("${"));
            if let Some(left_open) = p.error_since(before, Code::S021, sign) {
                p.replace_error(left_open, Code::S143, sign, []);
            }
        }
    }
    m.complete(p, SyntaxKind::LITERAL_PAT)
}

/// Reports the name at the cursor, a case's, when it starts lowercase: a case's name starts
/// uppercase, as a type's does (Language specification → Patterns → Grammar).
fn report_lowercase_case(p: &mut Parser<'_>) {
    let text = p.current_text();
    if !p.at(SyntaxKind::NAME) || text.starts_with(|c: char| c.is_ascii_uppercase()) {
        return;
    }
    let name = p.current_range();
    let word = text.trim_start_matches('_');
    let example = match word.chars().next() {
        Some(first) => format!(
            "{}{}",
            first.to_ascii_uppercase(),
            &word[first.len_utf8()..]
        ),
        None => "Circle".to_owned(),
    };
    p.error_at(Code::S142, name, [p.quote(name), Arg::Text(example.into())]);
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
            p.skip_extra_commas(NoteId::APattern);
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
        if p.at(SyntaxKind::FAT_ARROW) {
            p.report_unclosed(open, Code::S081, []);
        } else {
            let opener = p.quote(open);
            let closer = note(NoteId::CloseCaseFields);
            p.report_unclosed(open, Code::S021, [opener, closer]);
        }
    } else {
        p.note_unclosed(usize::from(open.start()));
    }
}
