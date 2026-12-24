//! Local declarations: values (with their modifiers), `ref`, `mount`, `effect`, and a
//! test's `mock`.

use laros_base::{Name, TextRange};
use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::parser::ahead::code_at;
use crate::parser::foreign::{Place, at_colon_eq, in_laros, pair_at, parse_pair, type_in_code_at};
use crate::parser::parts::end_of_brackets;
use crate::parser::stmt::contextual::at_declared_type;
use crate::parser::stmt::foreign_decl::at_foreign_declaration;
use crate::parser::stmt::misplaced::{
    at_callback, parse_body_of_callback, refuse_callback, refuse_parens,
};
use crate::parser::stmt::several::First;
use crate::parser::stmt::{contextual_stmt_at, parse_block};
use crate::parser::type_scan::TypeNames;
use crate::parser::{Parser, decls, expected_found, expr, note};

/// Where a value declaration stands. In a body it may take a modifier; a file's top level
/// holds only constants, so a modifier word there is no declaration's (Language
/// specification → Declarations, the table of value forms and where each is allowed).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ValueSite {
    Body,
    File,
}

/// Whether a value modifier starts here: `mut`, `url mut`, `local mut`, or `derived` or
/// `source` before a type on its line.
pub(crate) fn at_value_modifier(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::KW_MUT)
        || (!p.nth_break_before(1)
            && (((p.at_contextual_kw("url") || p.at_contextual_kw("local"))
                && p.nth(1) == SyntaxKind::KW_MUT)
                || ((p.at_contextual_kw("derived") || p.at_contextual_kw("source"))
                    && at_declared_type(p, 1))))
}

pub(super) fn parse_value_decl(p: &mut Parser<'_>) {
    let m = p.start();
    let kind = parse_value_decl_inner(p, ValueSite::Body);
    m.complete(p, kind);
}

/// Whether one of the language's own types stands at the cursor with an `=` after it, where a name
/// goes between: `string = ""`.
pub(super) fn at_type_with_no_name(p: &mut Parser<'_>) -> bool {
    matches!(
        p.current(),
        SyntaxKind::KW_STRING | SyntaxKind::KW_NUMBER | SyntaxKind::KW_BOOLEAN
    ) && p
        .scan_type_lookahead(0)
        .is_some_and(|end| p.nth(end) == SyntaxKind::EQ && !p.nth_break_before(end))
}

/// A constant at the cursor whose name is none a constant has, though its type and the line say it
/// declares one: `number Count = 1`, `List<string> Names = xs`, `number _ = 1`. A type of the
/// language's own says so with no `=` too, since nothing else starts like that.
pub(super) fn at_misnamed_constant(p: &mut Parser<'_>) -> bool {
    let of_language = matches!(
        p.current(),
        SyntaxKind::KW_STRING | SyntaxKind::KW_NUMBER | SyntaxKind::KW_BOOLEAN
    );
    let Some(name) = name_after_type(p) else {
        return false;
    };
    if p.nth_break_before(name) || !(of_language || p.nth(name + 1) == SyntaxKind::EQ) {
        return false;
    }
    let text = p.nth_text(name);
    match p.nth(name) {
        // One that starts lowercase is a constant's.
        SyntaxKind::NAME => !text.starts_with(|c: char| c.is_ascii_lowercase()),
        SyntaxKind::UNDERSCORE | SyntaxKind::STRING_OPEN | SyntaxKind::BAD_STRING => true,
        SyntaxKind::EOF => false,
        _ => text.starts_with(|c: char| c.is_ascii_digit()),
    }
}

/// Where the name goes after the type at the cursor, unless only another language writes it.
fn name_after_type(p: &mut Parser<'_>) -> Option<usize> {
    type_in_code_at(p, 0)
        .filter(|ty| !ty.is_refused())
        .map(|ty| ty.end)
}

/// [`at_misnamed_constant`]'s declaration, with one error at its name. The name is declared as it's
/// written, so what uses it still finds it.
pub(super) fn parse_misnamed_constant(p: &mut Parser<'_>) {
    if let Some(name) = name_after_type(p)
        && p.nth(name) == SyntaxKind::NAME
    {
        let has_value = p.nth(name + 1) == SyntaxKind::EQ;
        let name = p.nth_range(name);
        if !p.text()[name].starts_with(|c: char| c.is_ascii_uppercase()) {
            parse_value_decl(p); // the lexer reports a letter no name has
            return;
        }
        decls::report_uppercase_constant(p, name);
        if !has_value {
            // Its name is the one mistake, said above: that it has no value shows once the name is
            // right.
            let ctx = p.ctx().quiet();
            p.with_ctx(ctx, parse_value_decl);
            return;
        }
    }
    parse_value_decl(p);
}

/// Takes a body's value modifier, when one stands here, and returns its words, with a space after
/// them.
fn parse_value_modifier(p: &mut Parser<'_>) -> &'static str {
    if p.at_contextual_kw("url") && p.nth(1) == SyntaxKind::KW_MUT {
        p.bump_remap(Some(SyntaxKind::URL_KW));
        p.bump(); // `mut`
        URL_MUT
    } else if p.at_contextual_kw("local") && p.nth(1) == SyntaxKind::KW_MUT {
        p.bump_remap(Some(SyntaxKind::LOCAL_KW));
        p.bump(); // `mut`
        "local mut "
    } else if p.eat(SyntaxKind::KW_MUT) {
        "mut "
    } else if p.nth(1) == SyntaxKind::DOT {
        "" // the module of the type, `source.Charge`
    } else if p.at_contextual_kw("derived") {
        p.bump_remap(Some(SyntaxKind::DERIVED_KW));
        "derived "
    } else if p.at_contextual_kw("source") {
        p.bump_remap(Some(SyntaxKind::SOURCE_KW));
        "source "
    } else {
        ""
    }
}

const URL_MUT: &str = "url mut ";

/// Reads a value's declaration after its attributes into the node open around it, and returns that
/// node's kind: a `VALUE_DECL`, or an error node around one for each name where it has several, as
/// in Java.
#[must_use]
pub(crate) fn parse_value_decl_inner(p: &mut Parser<'_>, site: ValueSite) -> SyntaxKind {
    let from = p.checkpoint();
    let decl = p.start();
    match parse_value_of(p, site) {
        Some(first) if first.has_others(p) => {
            decl.complete(p, SyntaxKind::VALUE_DECL);
            first.parse_others(p, from);
            SyntaxKind::ERROR
        }
        _ => {
            decl.abandon(p);
            SyntaxKind::VALUE_DECL
        }
    }
}

/// A value's modifiers, type, name and value. Each modifier word is written as its own token kind,
/// so later stages read kinds, not text. Only a body's declaration reads a modifier. It returns
/// what was read, unless its type or its name isn't there, or it has no value and that's said.
fn parse_value_of(p: &mut Parser<'_>, site: ValueSite) -> Option<First> {
    let before = p.last_token_range();
    let decl_start = p.checkpoint();
    let words = match site {
        ValueSite::Body => parse_value_modifier(p),
        ValueSite::File => "",
    };

    let type_start = p.checkpoint();
    let ty = decls::parse_type_of_value(p, words);
    // One with a mistake of its own has that error alone, whatever follows the name.
    let is_wrong = p.found_mistake_since(type_start);
    let type_span = p.span_since(type_start);
    skip_type_args_below(p);
    if p.statement_ends_at_line_break(false) {
        // The line ended the declaration before its name (Language specification → Lexical
        // structure → Statements and line breaks), so the next line is a statement of its own.
        // The type is the anchor. A type that found a mistake of its own, like a `<` left
        // open, needs no second error, and neither does a type that isn't there: its own
        // error is the one.
        if let Some(type_span) = type_span
            && !p.found_mistake_since(type_start)
        {
            p.error_at(Code::S074, type_span, [p.quote(type_span)]);
        }
        return None;
    }
    let name_range = p.current_range();
    // A keyword in the name's place is reported as one, and its value still reads; its
    // error stands for the declaration, whose fix couldn't name it.
    let keyword_name = p.at_keyword_as_name();
    let name = p.at(SyntaxKind::NAME).then(|| p.current_text());
    let before_name = p.checkpoint();
    decls::parse_name_def(p);
    // So does the value after what's no name, like `_`.
    let has_name = name.is_some() || keyword_name || p.consumed_since(before_name);
    let first = match (&ty, type_span) {
        (Some(ty), Some(written_ty)) if name.is_some() => Some(First {
            before,
            words,
            ty: ty.node,
            written_ty,
            name: name_range,
        }),
        _ => None,
    };
    if p.at(SyntaxKind::EQ) && has_name {
        p.bump();
        let value = p.start();
        parse_stmt_value(p, "=");
        if first.is_some_and(|first| first.has_foreign_value(p)) {
            value.complete_unless_empty(p, SyntaxKind::ERROR); // nothing is looked up in it
        } else {
            value.abandon(p);
        }
        return first;
    }
    let Some(name) = name else {
        // The name's own error is the one: the rest of the line is part of it.
        p.recover_rest_of_statement();
        return None;
    };
    if first.is_some_and(|first| first.has_others(p)) {
        return first; // their one error gives each a value
    }
    // Only a `url` field with a nullable type may stop after its name: it's `null`
    // when the URL doesn't hold it (Language specification → Declarations → Values).
    let nullable = ty.is_some_and(|ty| ty.node.kind(p) == SyntaxKind::NULLABLE_TYPE);
    if !(is_wrong || (words == URL_MUT && nullable)) {
        let laros = type_span.map(|ty| in_laros(p, ty));
        let example = laros
            .as_ref()
            .and_then(|ty| starting_value_example(&ty.text, nullable));
        let decl = p.span_since(decl_start);
        let written = name;
        let name = Arg::Name(Name::new(name));
        match (example, decl) {
            (Some(value), Some(decl)) if !p.text()[decl].contains(['\n', '\r']) => {
                let decl = match laros {
                    Some(ty) if ty.changed => {
                        Arg::Text(format!("{words}{} {written}", ty.text).into())
                    }
                    _ => p.quote(decl),
                };
                p.error_at(
                    Code::S032,
                    name_range,
                    [name, decl, Arg::Text(value.into())],
                );
            }
            _ => p.error_at(Code::S085, name_range, [name]),
        }
    }
    let more_is_part = match site {
        ValueSite::Body => !(words == URL_MUT && nullable),
        // Another item may stand there, and none starts with the `,` of `number a, b`.
        ValueSite::File => p.at(SyntaxKind::COMMA),
    };
    if more_is_part {
        // The `= value` belongs right there, so what the line goes on with is part of it.
        p.recover_rest_of_statement();
    }
    None
}

/// The type arguments at the cursor, on the line below their type's name, as one error at their `<`:
/// they open on the name's line (Language specification → Lexical structure → Statements and line
/// breaks, rule 2). The name after them is still the declaration's.
fn skip_type_args_below(p: &mut Parser<'_>) {
    if !p.current_break_before() || p.scan_type_args_lookahead(0, TypeNames::Laros).is_none() {
        return;
    }
    p.error_expected(note(NoteId::AName));
    let err = p.start();
    decls::parse_type_arg_list(p, None);
    err.complete(p, SyntaxKind::ERROR);
}

/// The value of a statement after its `=`, `after`. One that stops at its line's end has its error
/// there when the next line is a statement of its own: that line isn't its value (Compiler → 10.
/// The front end → The parser → Recovery, rule 3).
pub(super) fn parse_stmt_value(p: &mut Parser<'_>, after: &str) {
    if !expr::missing_value_at_line_end(p, after) {
        expr::expect_stmt_value_after(p, after);
    }
}

/// Whether a declaration or a statement starts at the cursor that no value starts like.
pub(crate) fn starts_statement_only(p: &mut Parser<'_>) -> bool {
    let kind = p.current();
    matches!(
        kind,
        SyntaxKind::KW_FOR
            | SyntaxKind::KW_WHILE
            | SyntaxKind::KW_RETURN
            | SyntaxKind::KW_BREAK
            | SyntaxKind::KW_CONTINUE
            | SyntaxKind::KW_MUT
            | SyntaxKind::KW_IMPORT
            | SyntaxKind::KW_EXPORT
            | SyntaxKind::KW_EXPOSE
    ) || (kind == SyntaxKind::KW_FUNCTION && p.nth(1) != SyntaxKind::L_PAREN)
        || (kind == SyntaxKind::AT && p.nth(1) == SyntaxKind::NAME)
        || p.is_type_then_value_ident()
        || contextual_stmt_at(p).is_some()
        || at_foreign_declaration(p)
        || at_assignment(p)
}

/// How many fields and items a target is read ahead through.
const MOST_PARTS: usize = 8;

/// Whether an assignment to a name, or to a field or an item of one, stands at the cursor.
pub(crate) fn at_assignment(p: &mut Parser<'_>) -> bool {
    let mut n = 0;
    while p.nth(n) == SyntaxKind::NAME && n <= 2 * MOST_PARTS {
        n += 1;
        match p.nth(n) {
            SyntaxKind::DOT => n += 1,
            SyntaxKind::L_BRACKET if !p.nth_break_before(n) => {
                let open = p.nth_offset(n);
                return is_item_assigned(p, open);
            }
            _ => return expr::at_assign_op(p, n) || at_colon_eq(p, n),
        }
    }
    false
}

/// Whether the item whose `[` stands at byte `open`, or a field or an item of that, is assigned to.
/// What the brackets hold is read once, however they nest.
fn is_item_assigned(p: &mut Parser<'_>, open: usize) -> bool {
    let mut part = code_at(p, open);
    for _ in 0..MOST_PARTS {
        let end = match part.kind {
            SyntaxKind::L_BRACKET if !part.break_before || part.start == open => {
                end_of_brackets(p, part.start)
            }
            SyntaxKind::DOT => {
                let field = code_at(p, part.end);
                (field.kind == SyntaxKind::NAME).then_some(field.end)
            }
            SyntaxKind::EQ
            | SyntaxKind::PLUS_EQ
            | SyntaxKind::MINUS_EQ
            | SyntaxKind::STAR_EQ
            | SyntaxKind::SLASH_EQ
            | SyntaxKind::PERCENT_EQ
            | SyntaxKind::REFUSED_ASSIGN => return true,
            // The lexer gives these in parts.
            _ => {
                let after = &p.text()[part.start..];
                let operators = [":=", "<<=", ">>=", ">>>="];
                return operators.iter().any(|operator| after.starts_with(operator));
            }
        };
        let Some(end) = end else {
            return false;
        };
        part = code_at(p, end);
    }
    false
}

/// The empty value of the type written `ty`, for the fix of a declaration that has none (Language
/// specification → Declarations → Values). Only some types have one.
pub(crate) fn starting_value_example(ty: &str, nullable: bool) -> Option<&'static str> {
    if nullable {
        return Some("null");
    }
    match ty.trim() {
        "number" => Some("0"),
        "string" => Some("\"\""),
        "boolean" => Some("false"),
        ty if ty.starts_with("List<") => Some("[]"),
        ty if ty.starts_with("Map<") => Some("{}"),
        // A set has no literal.
        ty if ty.starts_with("Set<") => Some("Set()"),
        _ => None,
    }
}

pub(super) fn parse_ref_decl(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump(); // `ref`
    parse_type_and_name(p);
    m.complete(p, SyntaxKind::REF_DECL);
}

pub(super) fn parse_mount_decl(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump(); // `mount`
    if parse_type_and_name(p) {
        if p.expect(SyntaxKind::EQ, "=") {
            parse_stmt_value(p, "=");
        }
        parse_cleanup_clause(p);
    }
    m.complete(p, SyntaxKind::MOUNT_DECL);
}

/// The type of a `ref` or a `mount`, and its name. The line may end between the two, and then so
/// does the declaration: it returns `false`, and the next line is a statement of its own (Language
/// specification → Lexical structure → Statements and line breaks).
fn parse_type_and_name(p: &mut Parser<'_>) -> bool {
    if let Some(pair) = pair_at(p, 0, Place::AfterWord)
        && !pair.is_in_order(p)
    {
        parse_pair(p, pair);
        return true;
    }
    let from = p.checkpoint();
    let _ = decls::parse_type_of_value(p, "");
    if !p.statement_ends_at_line_break(false) {
        decls::parse_name_def(p);
        return true;
    }
    if !p.found_mistake_since(from)
        && let Some(ty) = p.span_since(from)
    {
        let missing = expected_found(note(NoteId::AName), note(NoteId::ALineBreak), false);
        p.error_at(Code::S020, TextRange::empty(ty.end()), missing);
    }
    false
}

pub(super) fn parse_effect_decl(p: &mut Parser<'_>) {
    let m = p.start();
    let word = p.current_range();
    p.bump(); // `effect`
    let has_block = if at_callback(p, 0) {
        refuse_callback(p, word, "effect");
        parse_body_of_callback(p)
    } else {
        refuse_parens(p, "{");
        parse_block(p);
        true
    };
    parse_cleanup_clause(p);
    let kind = if has_block {
        SyntaxKind::EFFECT_DECL
    } else {
        SyntaxKind::ERROR
    };
    m.complete(p, kind);
}

/// The `cleanup { … }` at the cursor, after what it cleans up, if one stands there.
pub(super) fn parse_cleanup_clause(p: &mut Parser<'_>) {
    if !p.at_contextual_kw("cleanup") {
        return;
    }
    if p.nth(1) == SyntaxKind::L_BRACE || at_callback(p, 1) {
        let cm = p.start();
        let word = p.current_range();
        p.bump();
        refuse_callback(p, word, "cleanup");
        parse_body_of_callback(p);
        cm.complete(p, SyntaxKind::CLEANUP_CLAUSE);
    }
}

/// `mock target.member => value`, inside a test.
pub(super) fn parse_mock_stmt(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump(); // `mock`
    if !p.at(SyntaxKind::NAME) || p.current_break_before() {
        // With no target, the rest of the line is one error node: `value` stays the
        // second expression only when a target stands first.
        p.error_here(Code::S076, []);
        p.recover_rest_of_statement();
        m.complete(p, SyntaxKind::MOCK_STMT);
        return;
    }
    // The target is a value the test names, `f` or `db.file.f`: a path, then a field for each
    // `.`, as the same names are anywhere a value goes.
    let mut target = expr::parse_path_expr(p);
    while p.at(SyntaxKind::DOT) {
        target = expr::parse_field_suffix(p, target);
    }
    // It replaces the function whatever its arguments, so it's named and never called.
    let called = p.at(SyntaxKind::L_PAREN) && !p.current_break_before();
    refuse_parens(p, "=>");
    let arrow = if called {
        p.eat(SyntaxKind::FAT_ARROW)
    } else {
        p.expect(SyntaxKind::FAT_ARROW, "=>")
    };
    if arrow {
        expr::expect_stmt_value_after(p, "=>");
    }
    m.complete(p, SyntaxKind::MOCK_STMT);
}
