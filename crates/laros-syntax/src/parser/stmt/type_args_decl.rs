//! A declaration that starts with a type's name and `<`, `List<string> names = []`, and a
//! comparison written where only that can stand.

use laros_base::TextRange;
use laros_diagnostics::messages::S073;

use crate::SyntaxKind;
use crate::parser::ahead::code_at;
use crate::parser::foreign::type_at;
use crate::parser::stmt::decl::{ValueSite, parse_stmt_value, parse_value_decl_inner};
use crate::parser::type_scan::TypeNames;
use crate::parser::{Missing, Nest, Parser, decls};

/// A statement that starts with an uppercase name and `<`, which always opens type
/// arguments there (Language specification → Markup → Modes → Where a tag can start; Compiler → 10.
/// The front end → The parser → Where the grammar alone can't choose). When an argument can't be a
/// type, as `task.priority` in `High < task.priority`, there's one error at that argument. A name and
/// its value after the list still are a declaration's. Any other line is a comparison whose value
/// nothing uses, and its rest is in an error node.
pub(super) fn parse_upper_type_args_stmt(p: &mut Parser<'_>) {
    let m = p.start();
    let kind = parse_upper_type_args_decl_inner(p, ValueSite::Body);
    m.complete(p, kind);
}

/// [`parse_upper_type_args_stmt`]'s contents, for a caller that opens the declaration's node, in a
/// body or at a file's top level. It returns that node's kind, as [`parse_value_decl_inner`] does.
#[must_use]
pub(crate) fn parse_upper_type_args_decl_inner(p: &mut Parser<'_>, site: ValueSite) -> SyntaxKind {
    if !has_non_type_arg(p) {
        return parse_value_decl_inner(p, site);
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
    SyntaxKind::VALUE_DECL
}

/// Whether `Upper<…>` at the cursor is a value's type, whatever it names one as:
/// `List<order> d = []`. The name it declares and the `=` tell, or a type's name in another
/// language: `List<int> d`.
fn is_type_of_value(p: &mut Parser<'_>) -> bool {
    let Some(ty) = type_at(p, 0, TypeNames::Any).filter(|ty| !ty.is_refused()) else {
        return false;
    };
    let name = ty.end;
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
    is_name && (has_value || ty.in_laros(p).changed)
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

/// Whether the lookahead at `i` starts with a type's name: a keyword type, or a name whose last part is
/// uppercase. Either may have others in front of it, as in C++'s `std::string`, whose `::` is the mistake.
fn names_a_type(p: &mut Parser<'_>, mut i: usize) -> bool {
    while p.nth(i) == SyntaxKind::NAME && p.nth(i + 1) == SyntaxKind::DOT {
        i += 2;
    }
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
        Some(range) => p.error_at(
            S073 {
                found: p.quote(range),
                name: p.quote(type_name),
            },
            range,
        ),
        // Nothing stands where the lookahead saw the argument: the list's `>` is missing.
        None => p.error_expected_here(Missing::Sign(">")),
    }
    err.complete_unless_empty(p, SyntaxKind::ERROR);
    p.eat(SyntaxKind::GT);
}
