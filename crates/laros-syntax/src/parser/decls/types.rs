//! Type expressions and type argument lists.

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::ahead::code_at;
use crate::parser::decls::dispatch;
use crate::parser::decls::lists::skip_extra_commas;
use crate::parser::decls::script_function::skip_to;
use crate::parser::decls::strings::skip_string_left_open;
use crate::parser::expr::at_ternary_after_type;
use crate::parser::foreign::{self, Form, TypeAt, parse_refused_type, refused_in_laros, type_at};
use crate::parser::type_scan::TypeNames;
use crate::parser::{Checkpoint, CompletedMarker, Nest, Parser, either, note, token};

/// A function's return type, or a type argument: `void`, or a type that's declared.
pub(crate) fn parse_return_type(p: &mut Parser<'_>) {
    if p.at(SyntaxKind::KW_VOID) {
        let m = p.start();
        p.bump();
        m.complete(p, SyntaxKind::NAME_TYPE);
    } else {
        let _ = parse_type_node(p);
    }
}

/// A type where a value may follow it, as after `is`: a `??` there is the operator's. A string
/// left open where it goes is read, with its own error.
pub(crate) fn parse_type(p: &mut Parser<'_>) {
    let _ = laros_base::maybe_grow(|| parse_type_inner(p));
}

/// The type that a value is tested for, after `is`. The `?` after it may be JavaScript's, as in
/// `x is Admin ? a : b`, and is left alone then.
pub(crate) fn parse_tested_type(p: &mut Parser<'_>) {
    let base = laros_base::maybe_grow(|| parse_type_without_null(p));
    if let Some(base) = base
        && !at_ternary_after_type(p)
    {
        let _ = parse_null_after(p, base);
    }
}

/// A type where one is declared, returning its node, or `None` where no type could start. No
/// value follows it, so a `??` after it is a second `?`, and a `[]` or a `| null` is TypeScript's.
pub(crate) fn parse_type_node(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    parse_declared_type(p, None).map(|ty| ty.node)
}

/// A declaration's type that was read.
pub(crate) struct DeclaredType {
    pub(crate) node: CompletedMarker,
    /// How Laros writes it, where all of it is one error for how another language writes types.
    pub(crate) laros: Option<String>,
}

/// [`parse_type_node`] for the type of a name after it, with the `words` that the declaration keeps
/// before both, like `mut `: a type written as in another language has one error, which may write
/// out all of the declaration.
pub(crate) fn parse_type_before_name(p: &mut Parser<'_>, words: &str) -> Option<DeclaredType> {
    parse_declared_type(p, Some(words))
}

fn parse_declared_type(p: &mut Parser<'_>, words: Option<&str>) -> Option<DeclaredType> {
    if let Some(ty) = type_at(p, 0, TypeNames::Foreign)
        && ty.form == Form::TypeScript
        && let Some(ty) = mistake_in(p, ty)
    {
        let (node, laros) = parse_refused_type(p, ty, words);
        return Some(DeclaredType {
            node,
            laros: Some(laros.text),
        });
    }
    let from = p.checkpoint();
    let node = laros_base::maybe_grow(|| parse_type_inner(p))?;
    if at_question(p) {
        return Some(refuse_second_question(p, node, from));
    }
    Some(DeclaredType { node, laros: None })
}

/// The part of `ty`, a type written as in TypeScript, that is one mistake. In a union's member a `|`
/// outside its brackets is the union's, so the type ends before it: `union Lazy = type () => string |
/// Loaded`. `None` when what stands before that one is no mistake here.
fn mistake_in(p: &mut Parser<'_>, ty: TypeAt) -> Option<TypeAt> {
    if !p.in_union_member() {
        return Some(ty);
    }
    let mut depth = 0usize;
    let mut is_typescript = false;
    for n in ty.start..ty.end {
        match p.nth(n) {
            SyntaxKind::PIPE if depth == 0 => {
                return is_typescript.then_some(TypeAt { end: n, ..ty });
            }
            SyntaxKind::REFUSED_BIT_AND => is_typescript |= depth == 0,
            SyntaxKind::L_BRACE | SyntaxKind::L_BRACKET => {
                is_typescript |= depth == 0;
                depth += 1;
            }
            SyntaxKind::L_PAREN | SyntaxKind::LT => depth += 1,
            SyntaxKind::R_PAREN | SyntaxKind::GT | SyntaxKind::R_BRACE | SyntaxKind::R_BRACKET => {
                depth = depth.saturating_sub(1)
            }
            _ => {}
        }
    }
    Some(ty)
}

/// The type of a declaration that never returns nothing, or the `void` in its place, with its error:
/// a value's type is never `void` (Language specification → Types → Writing types, rule 4). The name
/// is declared all the same, so whatever uses it below gives nothing more.
pub(crate) fn parse_type_of_value(p: &mut Parser<'_>, words: &str) -> Option<DeclaredType> {
    if let Some(void) = foreign::void_before_name_at(p, 0) {
        foreign::parse_void_before_name(p, void);
        return None;
    }
    parse_type_before_name(p, words)
}

/// Whether a `?` stands after a type, on its line.
fn at_question(p: &mut Parser<'_>) -> bool {
    matches!(
        p.current(),
        SyntaxKind::QUESTION | SyntaxKind::QUESTION_QUESTION
    ) && !p.current_break_before()
}

/// Takes each `?` at the cursor after the one a type may have, in an error node with one error.
/// The type, which starts at `from`, is still one that allows `null`. With another language's name
/// in it, like `int`, the error writes Laros's, so the name is part of the same mistake: then the
/// whole type is an error node, where nothing is looked up.
fn refuse_second_question(
    p: &mut Parser<'_>,
    ty: CompletedMarker,
    from: Checkpoint,
) -> DeclaredType {
    let written = p.span_since(from);
    let nullable = ty.kind(p) == SyntaxKind::NULLABLE_TYPE;
    let wrap = (!nullable).then(|| ty.precede(p));
    let extra = p.checkpoint();
    let err = p.start();
    while at_question(p) {
        p.bump();
    }
    err.complete(p, SyntaxKind::ERROR);
    let mut is_foreign = false;
    if let (Some(ty), Some(whole), Some(extra)) = (written, p.span_since(from), p.span_since(extra))
    {
        let base = if let Some(base) = refused_in_laros(p, ty, whole) {
            is_foreign = true;
            Arg::Text(base.into())
        } else {
            let base = p.text()[ty].trim_end_matches(['?', ' ']);
            let start = usize::from(ty.start());
            p.quote(range_usize(start, start + base.len()))
        };
        p.error_at(Code::S105, extra, [p.quote(whole), base]);
    }
    let mut node = match wrap {
        Some(wrap) => wrap.complete(p, SyntaxKind::NULLABLE_TYPE),
        None => ty,
    };
    if is_foreign {
        let err = node.precede(p);
        node = err.complete(p, SyntaxKind::ERROR);
    }
    DeclaredType { node, laros: None }
}

/// Returns `true` if the current token can start a type.
pub(crate) fn at_type_start(p: &mut Parser<'_>) -> bool {
    matches!(
        p.current(),
        SyntaxKind::KW_STRING
            | SyntaxKind::KW_NUMBER
            | SyntaxKind::KW_BOOLEAN
            | SyntaxKind::KW_NEVER
            | SyntaxKind::KW_SELF_TYPE
            | SyntaxKind::NAME
            | SyntaxKind::L_PAREN
    )
}

fn parse_type_inner(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    let base = parse_type_without_null(p)?;
    Some(parse_null_after(p, base))
}

/// The `?` after the type `base`, if one stands there: with it the value may be `null`.
fn parse_null_after(p: &mut Parser<'_>, base: CompletedMarker) -> CompletedMarker {
    if !p.at(SyntaxKind::QUESTION) {
        return base;
    }
    let wrap = base.precede(p);
    p.bump();
    wrap.complete(p, SyntaxKind::NULLABLE_TYPE)
}

/// A type up to the `?` after it.
fn parse_type_without_null(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    Some(match p.current() {
        SyntaxKind::KW_STRING
        | SyntaxKind::KW_NUMBER
        | SyntaxKind::KW_BOOLEAN
        | SyntaxKind::KW_NEVER
        | SyntaxKind::KW_SELF_TYPE => {
            let m = p.start();
            p.bump();
            m.complete(p, SyntaxKind::NAME_TYPE)
        }
        SyntaxKind::NAME => {
            let m = p.start();
            let start = p.checkpoint();
            bump_type_name(p);
            if p.at(SyntaxKind::LT) && !p.current_break_before() {
                parse_type_arg_list(p, Some(start));
            }
            m.complete(p, SyntaxKind::NAME_TYPE)
        }
        SyntaxKind::L_PAREN => parse_paren_or_function_type(p),
        // No node: the error stands at the token, and the list or statement around it
        // takes that token into its own error node.
        _ => {
            if !skip_string_left_open(p) {
                p.error_expected_here(note(NoteId::AType));
            }
            return None;
        }
    })
}

/// `Name` or `package.Name`, at its first name. After a `.` with no name, a declaration on the line
/// below stays whole.
fn bump_type_name(p: &mut Parser<'_>) {
    p.bump();
    while p.eat(SyntaxKind::DOT) {
        if p.at(SyntaxKind::NAME) && !(p.current_break_before() && dispatch::at_declaration(p)) {
            p.bump();
        } else {
            p.error_expected_here(note(NoteId::ATypeName));
            break;
        }
    }
}

/// What a declaration says of type arguments after a name that takes none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum NameAlone {
    /// `session S`, and a type of `requires` and `uses`: the grammar takes a type's name.
    TypeName,
    /// The type an `impl` is of or for: a method on every `Paged<T>` is a generic function.
    InAnImpl,
}

/// Reports a missing type where the declaration below starts, and returns whether it did.
pub(super) fn refuse_declaration_as_type(p: &mut Parser<'_>) -> bool {
    let missing = dispatch::at_declaration_for_type(p);
    if missing {
        p.error_expected_here(note(NoteId::AType));
    }
    missing
}

/// A type's name with no type arguments, as a `NAME_TYPE`. Ones written after it are one error
/// node with one error. Anything else that starts a type is read as one: what it names is for
/// name resolution.
pub(super) fn parse_type_name(p: &mut Parser<'_>, site: NameAlone) -> Option<CompletedMarker> {
    if refuse_declaration_as_type(p) {
        return None;
    }
    if !p.at(SyntaxKind::NAME) {
        return parse_type_node(p);
    }
    let from = p.checkpoint();
    let m = p.start();
    bump_type_name(p);
    let node = m.complete(p, SyntaxKind::NAME_TYPE);
    if !p.at(SyntaxKind::LT) || p.current_break_before() {
        return Some(node);
    }
    let name = p.span_since(from);
    let args = p.checkpoint();
    let err = p.start();
    parse_type_arg_list(p, Some(from));
    err.complete(p, SyntaxKind::ERROR);
    if let (Some(name), Some(range)) = (name, p.span_since(args))
        && !p.found_mistake_since(from)
    {
        match site {
            NameAlone::TypeName => {
                p.error_at(Code::S112, range, [p.quote(range), p.quote(name)]);
            }
            NameAlone::InAnImpl => p.error_at(
                Code::S114,
                range,
                [
                    note(NoteId::TheTypeInAnImpl),
                    note(NoteId::WriteAGenericFunction),
                ],
            ),
        }
    }
    Some(node)
}

/// `(T)` or `(T, U) => R`, starting at `(`. The brackets are the level of nesting, and `R` stands
/// after them, so `() => () => …` is as long as it's written.
fn parse_paren_or_function_type(p: &mut Parser<'_>) -> CompletedMarker {
    let m = p.start();
    let count = p.nested(Nest::Paren, |p| {
        p.bump(); // `(`
        let mut count = 0usize;
        while !p.at(SyntaxKind::R_PAREN) && !p.at(SyntaxKind::EOF) {
            if p.at(SyntaxKind::COMMA) {
                skip_extra_commas(p, NoteId::AType);
                continue;
            }
            let _ = parse_type_node(p);
            count += 1;
            if !p.eat(SyntaxKind::COMMA) {
                break;
            }
        }
        p.expect_close();
        count
    });
    if p.eat(SyntaxKind::FAT_ARROW) {
        parse_return_type(p);
        return m.complete(p, SyntaxKind::FUNCTION_TYPE);
    }
    match count {
        Ok(1) => m.complete(p, SyntaxKind::PAREN_TYPE),
        Ok(_) => {
            p.error_expected_here(token("=>"));
            m.complete(p, SyntaxKind::PAREN_TYPE)
        }
        Err(too_deep) => {
            m.abandon(p);
            too_deep
        }
    }
}

/// `<T, U>` of a type or a call, counted as one level of nesting. `type_start` is where the
/// type it belongs to starts, for the message about a `>` that's missing.
///
/// A line break where the `>` is missing ends the statement when the line-break rule says
/// so (Language specification → Lexical structure → Statements and line breaks): the `<` is
/// reported on its own line, and the next line isn't taken into the type.
pub(crate) fn parse_type_arg_list(p: &mut Parser<'_>, type_start: Option<Checkpoint>) {
    let _ = p.nested(Nest::TypeArgs, |p| {
        let m = p.start();
        let open = p.current_range();
        let before = p.checkpoint();
        p.bump(); // `<`
        if p.at(SyntaxKind::GT) {
            p.error_expected_here(note(NoteId::AType));
        }
        while !p.at(SyntaxKind::GT) && !p.at(SyntaxKind::EOF) {
            if p.at_enclosing_close_bracket() {
                break;
            }
            if p.at(SyntaxKind::COMMA) {
                skip_extra_commas(p, NoteId::AType);
                continue;
            }
            let arg = p.checkpoint();
            parse_return_type(p);
            if p.eat(SyntaxKind::COMMA) {
                continue;
            }
            // What's no type, or has no `,` before it, is one error, and the rest is still read.
            let Some(next) = end_of_wrong_arg(p) else {
                break;
            };
            if !p.found_mistake_since(arg) {
                p.error_expected(either(",", ">"));
            }
            if !(at_type_start(p) && p.consumed_since(arg)) {
                skip_to(p, next);
                if !p.eat(SyntaxKind::COMMA) {
                    break;
                }
            }
        }
        if p.eat(SyntaxKind::GT) {
            // `>` that closes type arguments can end a statement (Language specification → Lexical
            // structure → Statements and line breaks).
            p.last_token_can_end_stmt = true;
        } else if p.statement_ends_at_line_break(false) {
            // An argument that reported its own error, like an inner `<` left open on
            // the same line, is the one error.
            if !p.found_mistake_since(before) {
                report_open_type_args(p, open, type_start);
            }
        } else if p.at(SyntaxKind::EOF) || p.at_enclosing_close_bracket() {
            // The text, or a bracket around the type, ends before its `>`.
            if !p.found_mistake_since(before) {
                let opener = p.quote(open);
                let closer = note(NoteId::CloseTypeArguments);
                p.report_unclosed(open, Code::S021, [opener, closer]);
            }
        } else if !skip_string_left_open(p) && !p.found_mistake_since(before) {
            p.error_expected(either(",", ">"));
        }
        m.complete(p, SyntaxKind::TYPE_ARG_LIST);
    });
}

/// How many tokens are read ahead for the `>` of type arguments with a mistake in them.
const MOST_WRONG_ARGS: usize = 64;

/// The byte where the next type argument's `,` stands, or the list's `>`, when what's at the cursor
/// is neither, and that `>` follows on its line.
fn end_of_wrong_arg(p: &mut Parser<'_>) -> Option<usize> {
    let mut at = p.nth_offset(0);
    let (mut args, mut parens) = (0usize, 0usize);
    let mut end = None;
    for n in 0..MOST_WRONG_ARGS {
        let token = code_at(p, at);
        let is_outside = args == 0 && parens == 0;
        match token.kind {
            _ if token.break_before => return None,
            SyntaxKind::GT if is_outside => {
                return (n > 0).then(|| end.unwrap_or(token.start));
            }
            SyntaxKind::COMMA if is_outside => end = end.or(Some(token.start)),
            SyntaxKind::LT => args += 1,
            SyntaxKind::GT => args = args.checked_sub(1)?,
            SyntaxKind::L_PAREN => parens += 1,
            SyntaxKind::R_PAREN => parens = parens.checked_sub(1)?,
            SyntaxKind::EQ | SyntaxKind::SEMI | SyntaxKind::EOF => return None,
            SyntaxKind::L_BRACE | SyntaxKind::R_BRACE => return None,
            _ => {}
        }
        at = token.end;
    }
    None
}

/// The `<` of type arguments whose line ended before their `>`: never closed, as at the end of
/// the text, and the fix closes them on their line when they all stand on it.
fn report_open_type_args(p: &mut Parser<'_>, open: TextRange, type_start: Option<Checkpoint>) {
    let opener = p.quote(open);
    let written = type_start.and_then(|start| p.span_since(start));
    let closer = match written {
        Some(range) if !p.text()[range].contains(['\n', '\r']) => {
            Arg::Note(NoteId::CloseTypeArgumentsOnItsLine, [p.quote(range)].into())
        }
        _ => note(NoteId::CloseTypeArguments),
    };
    p.report_unclosed(open, Code::S021, [opener, closer]);
}
