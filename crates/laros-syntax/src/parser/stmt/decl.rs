//! Local declarations: values (with their modifiers), `ref`, `mount`, `effect`, and a
//! test's `mock`.

use laros_base::{Name, TextRange};
use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::parser::ahead::code_at;
use crate::parser::stmt::foreign_decl::at_foreign_declaration;
use crate::parser::stmt::misplaced::refuse_parens;
use crate::parser::stmt::{
    at_declared_type, contextual_stmt_at, foreign_type, parse_block, void_value,
};
use crate::parser::type_scan::TypeNames;
use crate::parser::{Nest, Parser, decls, expected_found, expr, note, token};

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
    parse_value_decl_inner(p, ValueSite::Body);
    m.complete(p, SyntaxKind::VALUE_DECL);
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
    let Some(name) = foreign_type::end_of_type(p, 0) else {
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

/// [`at_misnamed_constant`]'s declaration, with one error at its name. The name is declared as it's
/// written, so what uses it still finds it.
pub(super) fn parse_misnamed_constant(p: &mut Parser<'_>) {
    if let Some(name) = foreign_type::end_of_type(p, 0)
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

/// A body's value modifier, when one stands here; `true` when it's `url mut`.
fn parse_value_modifier(p: &mut Parser<'_>) -> bool {
    if p.at_contextual_kw("url") && p.nth(1) == SyntaxKind::KW_MUT {
        p.bump_remap(Some(SyntaxKind::URL_KW));
        p.bump(); // `mut`
        return true;
    }
    if p.at_contextual_kw("local") && p.nth(1) == SyntaxKind::KW_MUT {
        p.bump_remap(Some(SyntaxKind::LOCAL_KW));
        p.bump(); // `mut`
    } else if p.at(SyntaxKind::KW_MUT) {
        p.bump();
    } else if p.at_contextual_kw("derived") {
        p.bump_remap(Some(SyntaxKind::DERIVED_KW));
    } else if p.at_contextual_kw("source") {
        p.bump_remap(Some(SyntaxKind::SOURCE_KW));
    }
    false
}

/// A value declaration's contents after its attributes: modifiers, type, name and value.
/// Each modifier word is written as its own token kind, so later stages read kinds, not
/// text. Only a body's declaration reads a modifier.
pub(crate) fn parse_value_decl_inner(p: &mut Parser<'_>, site: ValueSite) {
    let decl_start = p.checkpoint();
    let is_url_mut = site == ValueSite::Body && parse_value_modifier(p);

    let type_start = p.checkpoint();
    let ty = decls::parse_type_node(p);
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
        return;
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
    if p.at(SyntaxKind::EQ) && has_name {
        p.bump();
        parse_stmt_value(p, "=");
        return;
    }
    let Some(name) = name else {
        // The name's own error is the one: the rest of the line is part of it.
        p.recover_rest_of_statement();
        return;
    };
    // Only a `url` field with a nullable type may stop after its name: it's `null`
    // when the URL doesn't hold it (Language specification → Declarations → Values).
    let nullable = ty.is_some_and(|ty| ty.kind(p) == SyntaxKind::NULLABLE_TYPE);
    if !(is_url_mut && nullable) {
        let example = type_span.and_then(|ty| starting_value_example(&p.text()[ty], nullable));
        let decl = p.span_since(decl_start);
        let name = Arg::Name(Name::new(name));
        match (example, decl) {
            (Some(value), Some(decl)) if !p.text()[decl].contains(['\n', '\r']) => {
                let decl = type_span
                    .and_then(|ty| {
                        foreign_type::with_type_in_laros(&p.text()[decl], ty - decl.start())
                    })
                    .map_or_else(|| p.quote(decl), |decl| Arg::Text(decl.into()));
                p.error_at(
                    Code::S032,
                    name_range,
                    [name, decl, Arg::Text(value.into())],
                );
            }
            _ => p.error_at(Code::S085, name_range, [name]),
        }
        if site == ValueSite::Body {
            // The `= value` belongs right there, so what the line goes on with is part of it.
            p.recover_rest_of_statement();
        }
    }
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

/// How many fields a target is read ahead through.
const MOST_FIELDS: usize = 8;

/// Whether an assignment to a name, or to a field of one, stands at the cursor.
pub(crate) fn at_assignment(p: &mut Parser<'_>) -> bool {
    let mut n = 0;
    while p.nth(n) == SyntaxKind::NAME && n <= 2 * MOST_FIELDS {
        n += 1;
        if p.nth(n) != SyntaxKind::DOT {
            return expr::at_assign_op(p, n);
        }
        n += 1;
    }
    false
}

/// A starting value of the written type, for the fix of a declaration that has none
/// (Language specification → Declarations → Values), where one is obvious.
pub(super) fn starting_value_example(ty: &str, nullable: bool) -> Option<&'static str> {
    if nullable {
        return Some("null");
    }
    match ty.trim() {
        "number" => Some("0"),
        "string" => Some("\"\""),
        "boolean" => Some("false"),
        ty if ty.starts_with("List<") => Some("[]"),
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
    let from = p.checkpoint();
    void_value::parse_type_or_void(p);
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
    p.bump(); // `effect`
    refuse_parens(p, "{");
    parse_block(p);
    parse_cleanup_clause(p);
    m.complete(p, SyntaxKind::EFFECT_DECL);
}

fn parse_cleanup_clause(p: &mut Parser<'_>) {
    if p.at_contextual_kw("cleanup") && p.nth(1) == SyntaxKind::L_BRACE {
        let cm = p.start();
        p.bump();
        parse_block(p);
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

/// A statement that starts with an uppercase name and `<`, which always opens type
/// arguments there (Language specification → Markup → Modes → Where a tag can start; Compiler → 10.
/// The front end → The parser → Where the grammar alone can't choose). When an argument can't be a
/// type, as `task.priority` in `High < task.priority`, there's one error at that argument. A name and
/// its value after the list still are a declaration's. Any other line is a comparison whose value
/// nothing uses, and its rest is in an error node.
pub(super) fn parse_upper_type_args_stmt(p: &mut Parser<'_>) {
    let m = p.start();
    parse_upper_type_args_decl_inner(p, ValueSite::Body);
    m.complete(p, SyntaxKind::VALUE_DECL);
}

/// [`parse_upper_type_args_stmt`]'s contents, for a caller that opens the declaration's
/// node: a `VALUE_DECL`, in a body or at a file's top level.
pub(crate) fn parse_upper_type_args_decl_inner(p: &mut Parser<'_>, site: ValueSite) {
    if !has_non_type_arg(p) {
        parse_value_decl_inner(p, site);
        return;
    }
    // It names no type of a value, so it's in an error node: nothing is looked up as one.
    let err = p.start();
    let ty = p.start();
    let type_name = p.current_range();
    p.bump(); // the uppercase name
    let _ = p.nested(Nest::TypeArgs, |p| {
        let args = p.start();
        p.bump(); // `<`
        while type_arg_end(p, 0).is_some() {
            decls::parse_return_type(p);
            if !p.eat(SyntaxKind::COMMA) {
                break;
            }
        }
        report_non_type_arg(p, type_name);
        args.complete(p, SyntaxKind::TYPE_ARG_LIST);
    });
    ty.complete(p, SyntaxKind::NAME_TYPE);
    err.complete(p, SyntaxKind::ERROR);
    if p.at(SyntaxKind::NAME) && !p.current_break_before() && p.nth(1) == SyntaxKind::EQ {
        decls::parse_name_def(p);
        p.bump(); // `=`
        parse_stmt_value(p, "=");
    } else {
        p.recover_rest_of_statement();
    }
}

/// Whether `Upper<…>` at the cursor is a value's type, though it names one as Laros doesn't:
/// `List<int> d = []`. The name it declares and the `=` tell, or a type's name in another language.
fn is_type_of_value(p: &mut Parser<'_>) -> bool {
    let Some(name) = foreign_type::end_of_type(p, 0) else {
        return false;
    };
    if p.nth_break_before(name) {
        return false;
    }
    let has_value = p.nth(name + 1) == SyntaxKind::EQ;
    let is_name = match p.nth(name) {
        SyntaxKind::NAME => p
            .nth_text(name)
            .starts_with(|c: char| c.is_ascii_lowercase()),
        kind => has_value && kind.is_reserved_keyword(),
    };
    is_name && (has_value || foreign_type::names_foreign_type(p, name))
}

/// Whether the type arguments after `Upper <` hold an argument that can't be a type. A
/// list that only stops early (no `>`, nothing after `<`) is left to the type parser's
/// own error, and one that a string left open ends, as `List<"x> a`, to the string's.
fn has_non_type_arg(p: &mut Parser<'_>) -> bool {
    if is_type_of_value(p) {
        return false;
    }
    let mut i = 2; // past the name and `<`
    loop {
        if p.nth(i) == SyntaxKind::GT {
            return false;
        }
        match type_arg_end(p, i) {
            Some(next) if p.nth(next) == SyntaxKind::COMMA => i = next + 1,
            Some(_) => return false,
            // After `<` or `,` a line break never ends the statement, so the argument may
            // stand on the next line. A type name whose own arguments are left open is a
            // type still, and the type parser reports it.
            None => {
                return !names_a_type(p, i)
                    && !is_string_left_open(p, i)
                    && !matches!(
                        p.nth(i),
                        SyntaxKind::EOF
                            | SyntaxKind::SEMI
                            | SyntaxKind::COMMA
                            | SyntaxKind::R_BRACE
                            | SyntaxKind::R_PAREN
                            | SyntaxKind::R_BRACKET
                    );
            }
        }
    }
}

/// Whether the lookahead at `i` starts a string that isn't closed on its line.
fn is_string_left_open(p: &mut Parser<'_>, i: usize) -> bool {
    matches!(p.nth(i), SyntaxKind::STRING_OPEN | SyntaxKind::BAD_STRING) && {
        let quote = usize::from(p.nth_range(i).start());
        code_at(p, quote).kind == SyntaxKind::STRING_OPEN
    }
}

/// Whether the lookahead at `i` starts with a type's name: a keyword type, or a name
/// (dotted or not) whose last part is uppercase.
fn names_a_type(p: &mut Parser<'_>, mut i: usize) -> bool {
    if matches!(
        p.nth(i),
        SyntaxKind::KW_STRING
            | SyntaxKind::KW_NUMBER
            | SyntaxKind::KW_BOOLEAN
            | SyntaxKind::KW_NEVER
            | SyntaxKind::KW_SELF_TYPE
            | SyntaxKind::KW_VOID
    ) {
        return true;
    }
    while p.nth(i) == SyntaxKind::NAME
        && p.nth(i + 1) == SyntaxKind::DOT
        && p.nth(i + 2) == SyntaxKind::NAME
    {
        i += 2;
    }
    p.nth(i) == SyntaxKind::NAME
        && p.nth_text(i)
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_uppercase)
}

/// The lookahead index after a type argument starting at `i`, if one reads there.
fn type_arg_end(p: &mut Parser<'_>, i: usize) -> Option<usize> {
    if p.nth(i) == SyntaxKind::KW_VOID {
        Some(i + 1)
    } else {
        p.scan_type_lookahead(i)
    }
}

/// The argument that can't be a type: one error at it, as an error node up to the next
/// `,` or `>` on its line; a `>` after it still closes the list. Its first token may
/// start a line, after a `<` or a `,` at the end of the one before.
fn report_non_type_arg(p: &mut Parser<'_>, type_name: TextRange) {
    let err = p.start();
    p.skip_construct();
    while !(p.at(SyntaxKind::COMMA)
        || p.at(SyntaxKind::GT)
        || p.at(SyntaxKind::EOF)
        || p.at(SyntaxKind::SEMI)
        || p.at(SyntaxKind::R_BRACE)
        || p.current_break_before()
        || p.at_enclosing_close_bracket())
    {
        p.skip_construct();
    }
    match err.span(p) {
        Some(range) => p.error_at(Code::S073, range, [p.quote(range), p.quote(type_name)]),
        // Nothing stands where the lookahead saw the argument: the list's `>` is missing.
        None => p.error_expected_here(token(">")),
    }
    err.complete_unless_empty(p, SyntaxKind::ERROR);
    p.eat(SyntaxKind::GT);
}
