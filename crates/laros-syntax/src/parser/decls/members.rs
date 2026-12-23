//! The functions of an `interface` and of an `impl`, one per line.

use laros_diagnostics::NoteId;

use crate::SyntaxKind;
use crate::parser::decls::body::Body;
use crate::parser::decls::foreign_words::refuse_async_before_function;
use crate::parser::decls::function::parse_signature;
use crate::parser::decls::lists::Lines;
use crate::parser::decls::refused::bump_through_names;
use crate::parser::decls::strings::skip_string_left_open;
use crate::parser::decls::{interface, parse_attributes, parse_function_decl_body};
use crate::parser::{Parser, note, stmt};

/// The functions between the braces of an `interface` (`list` is [`Body::Signatures`]) or an
/// `impl`, each with its attributes. One written as in another language, `number g() { … }`, is an
/// error node whose error says how to write it, and its name is declared. So is a method as
/// TypeScript writes it, `greet(): string`. An interface's fields have one error, at the first. Any
/// other line that holds no function is one error, at its first token, and one error node to the
/// line's end: a block on it is skipped whole, so its `}` never closes the members' block
/// (Recovery, rules 1 to 3).
pub(super) fn parse_functions(p: &mut Parser<'_>, list: Body) {
    let signatures = matches!(list, Body::Signatures(_));
    let mut said_fields = false;
    let expected = if signatures {
        NoteId::AFunctionSignature
    } else {
        NoteId::AFunction
    };
    let mut lines = Lines::of(expected);
    while !p.at(SyntaxKind::R_BRACE) && !p.at(SyntaxKind::EOF) {
        if lines.between_items(p, NoteId::AnotherFunction) {
            continue;
        }
        let item = lines.start(p);
        let member = p.start();
        let attributes = parse_attributes(p);
        stmt::read_misspelled_keyword(p, stmt::KeywordPlace::Function);
        refuse_async_before_function(p);
        if p.at(SyntaxKind::KW_FUNCTION) {
            if signatures {
                parse_signature(p, attributes);
            } else {
                parse_function_decl_body(p);
            }
            member.complete(p, SyntaxKind::FUNCTION_DECL);
            lines.finish(p, item, NoteId::AnotherFunction);
            continue;
        }
        // A signature has no body to write.
        let is_function = if let Some(function) = stmt::foreign_function_at(p, 0) {
            let rest = if signatures { "()" } else { "() { … }" };
            stmt::parse_foreign_function(p, function, rest);
            true
        } else {
            stmt::parse_method(p, expected, if signatures { "" } else { " { … }" })
        };
        if is_function {
            member.complete(p, SyntaxKind::ERROR);
            lines.finish(p, item, NoteId::AnotherFunction);
            continue;
        }
        lines.skipped();
        if let Body::Signatures(name) = list
            && interface::parse_field_among_functions(p, name, said_fields)
        {
            said_fields = true;
            member.complete(p, SyntaxKind::ERROR);
            continue;
        }
        if p.at(SyntaxKind::EOF) || p.at_enclosing_close_bracket() {
            p.error_expected_here(note(expected));
            member.complete_unless_empty(p, SyntaxKind::ERROR);
            break;
        }
        if !skip_string_left_open(p) {
            p.error_expected(note(expected));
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
