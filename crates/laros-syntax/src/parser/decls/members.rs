//! The functions of an `interface` and of an `impl`, one per line.

use crate::SyntaxKind;
use crate::parser::decls::body::Body;
use crate::parser::decls::function::{parse_function_after, parse_signature};
use crate::parser::decls::header::Header;
use crate::parser::decls::lists::Lines;
use crate::parser::decls::refused::bump_through_names;
use crate::parser::decls::strings::skip_string_left_open;
use crate::parser::decls::words_before::refuse_words_in_front;
use crate::parser::decls::{interface, parse_attributes};
use crate::parser::{Missing, Parser, stmt};

/// The functions between the braces of an `interface` (`list` is [`Body::Signatures`]) or an
/// `impl`, each with its attributes. One written as in another language, `number g() { … }`, or as
/// TypeScript writes a method, `greet(): string`, has the error for its missing `function`, and is read as
/// any other. An interface's fields have one error, at the first. Any other line that holds no function is one error, at its first token, and one error node to the
/// line's end: a block on it is skipped whole, so its `}` never closes the members' block
/// (Recovery, rules 1 to 3).
pub(super) fn parse_functions(p: &mut Parser<'_>, list: Body) {
    let signatures = list == Body::Signatures;
    let mut said_fields = false;
    let mut lines = Lines::default();
    while !p.at(SyntaxKind::R_BRACE) && !p.at(SyntaxKind::EOF) {
        if lines.between_items(p) {
            continue;
        }
        let item = lines.start(p);
        let member = p.start();
        let attributes = parse_attributes(p);
        stmt::read_misspelled_keyword(p, stmt::KeywordPlace::Function);
        refuse_words_in_front(p);
        let header = if p.at(SyntaxKind::KW_FUNCTION) {
            Some(Header::start(p))
        } else {
            stmt::member_at(p).map(|function| stmt::parse_start(p, function))
        };
        if let Some(header) = header {
            if signatures {
                parse_signature(p, header, attributes);
            } else {
                parse_function_after(p, header);
            }
            member.complete(p, SyntaxKind::FUNCTION_DECL);
            lines.finish(p, item);
            continue;
        }
        lines.skipped();
        if signatures && interface::parse_field_among_functions(p, said_fields) {
            said_fields = true;
            member.complete(p, SyntaxKind::ERROR);
            continue;
        }
        if p.at(SyntaxKind::EOF) || p.at_enclosing_close_bracket() {
            p.error_missing_expected(Missing::Word("function"));
            member.complete_unless_empty(p, SyntaxKind::ERROR);
            break;
        }
        if !skip_string_left_open(p) {
            p.error_leftover_here();
            let from = p.checkpoint();
            bump_through_names(p);
            if !p.consumed_since(from) {
                p.skip_construct();
            }
        }
        p.skip_rest_of_line();
        member.complete(p, SyntaxKind::ERROR);
    }
}
