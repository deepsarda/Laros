//! Type expressions and type argument lists.

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::decls::dispatch;
use crate::parser::decls::foreign_types::{Suffix, SuffixedType, names_in_laros, suffix_at};
use crate::parser::decls::lists::skip_extra_commas;
use crate::parser::decls::strings::skip_string_left_open;
use crate::parser::{Checkpoint, CompletedMarker, Nest, Parser, note, token};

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

/// A type where one is declared, returning its node, or `None` where no type could start. No
/// value follows it, so a `??` after it is a second `?`, and a `[]` or a `| null` is TypeScript's.
pub(crate) fn parse_type_node(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    let (ty, _) = parse_reported_type(p)?;
    Some(ty)
}

/// [`parse_type_either_way`], with the error for a type written as TypeScript writes it.
pub(super) fn parse_reported_type(p: &mut Parser<'_>) -> Option<(CompletedMarker, Option<String>)> {
    let from = p.checkpoint();
    let (ty, laros) = parse_type_either_way(p)?;
    if let (Some(laros), Some(written)) = (&laros, p.span_since(from))
        && !p.found_mistake_since(from)
    {
        p.error_at(
            Code::S152,
            written,
            [p.quote(written), Arg::Text(laros.as_str().into())],
        );
    }
    Some((ty, laros))
}

/// A type that's part of another mistake, whose error writes it out as it's meant: how Laros writes
/// it, where it's written another way.
pub(super) fn parse_type_in_a_mistake(p: &mut Parser<'_>) -> Option<String> {
    let from = p.checkpoint();
    match parse_type_either_way(p)? {
        (ty, None) => refuse_foreign_names(p, ty, from).1,
        (_, laros) => laros,
    }
}

/// A type where one is declared, with how Laros writes it when it's written as TypeScript writes
/// it, `string[]` or `string | null`. That's for the caller to report, since it may be part of
/// another mistake.
fn parse_type_either_way(p: &mut Parser<'_>) -> Option<(CompletedMarker, Option<String>)> {
    let from = p.checkpoint();
    let ty = laros_base::maybe_grow(|| parse_type_inner(p))?;
    if at_question(p) {
        let ty = refuse_second_question(p, ty, from);
        if !at_typescript_suffix(p) {
            return Some(refuse_foreign_names(p, ty, from));
        }
        return Some(parse_suffixes(p, ty, from));
    }
    if !at_typescript_suffix(p) {
        return Some((ty, None));
    }
    Some(parse_suffixes(p, ty, from))
}

fn at_typescript_suffix(p: &mut Parser<'_>) -> bool {
    matches!(suffix_at(p, 0), Some(Suffix::List | Suffix::OrNull))
}

/// Takes the suffixes TypeScript writes after the type `ty`, which starts at `from`. Both are one
/// error node, so nothing is looked up in a type that isn't the one meant.
fn parse_suffixes(
    p: &mut Parser<'_>,
    ty: CompletedMarker,
    from: Checkpoint,
) -> (CompletedMarker, Option<String>) {
    let mut laros = SuffixedType::of(p.span_since(from).map_or("", |base| &p.text()[base]));
    let err = ty.precede(p);
    while let Some(suffix) = suffix_at(p, 0) {
        laros.push(suffix);
        for _ in 0..suffix.token_count() {
            p.bump();
        }
    }
    (err.complete(p, SyntaxKind::ERROR), Some(laros.into_text()))
}

/// The type `ty`, which starts at `from`, beside an error that writes it out as it's meant. With
/// another language's name in it, like `int`, that error writes Laros's, so the name is part of the
/// same mistake: the type is an error node, given with how Laros writes it.
fn refuse_foreign_names(
    p: &mut Parser<'_>,
    ty: CompletedMarker,
    from: Checkpoint,
) -> (CompletedMarker, Option<String>) {
    let written = p.span_since(from).map(|range| &p.text()[range]);
    let Some(laros) = written.and_then(names_in_laros) else {
        return (ty, None);
    };
    let err = ty.precede(p);
    (err.complete(p, SyntaxKind::ERROR), Some(laros))
}

/// Whether a `?` stands after a type, on its line.
fn at_question(p: &mut Parser<'_>) -> bool {
    matches!(
        p.current(),
        SyntaxKind::QUESTION | SyntaxKind::QUESTION_QUESTION
    ) && !p.current_break_before()
}

/// Takes each `?` at the cursor after the one a type may have, in an error node with one error.
/// The type, which starts at `from`, is still one that allows `null`.
fn refuse_second_question(
    p: &mut Parser<'_>,
    ty: CompletedMarker,
    from: Checkpoint,
) -> CompletedMarker {
    let written = p.span_since(from);
    let nullable = ty.kind(p) == SyntaxKind::NULLABLE_TYPE;
    let wrap = (!nullable).then(|| ty.precede(p));
    let extra = p.checkpoint();
    let err = p.start();
    while at_question(p) {
        p.bump();
    }
    err.complete(p, SyntaxKind::ERROR);
    if let (Some(ty), Some(whole), Some(extra)) = (written, p.span_since(from), p.span_since(extra))
    {
        let base = p.text()[ty].trim_end_matches(['?', ' ']);
        let base = match names_in_laros(base) {
            Some(laros) => Arg::Text(laros.into()),
            None => {
                let start = usize::from(ty.start());
                p.quote(range_usize(start, start + base.len()))
            }
        };
        p.error_at(Code::S105, extra, [p.quote(whole), base]);
    }
    match wrap {
        Some(wrap) => wrap.complete(p, SyntaxKind::NULLABLE_TYPE),
        None => ty,
    }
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
    let base = match p.current() {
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
    };

    if p.at(SyntaxKind::QUESTION) {
        let wrap = base.precede(p);
        p.bump();
        return Some(wrap.complete(p, SyntaxKind::NULLABLE_TYPE));
    }
    Some(base)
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
            parse_return_type(p);
            if !p.eat(SyntaxKind::COMMA) {
                break;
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
        } else if !skip_string_left_open(p) {
            p.error_expected(token(">"));
        }
        m.complete(p, SyntaxKind::TYPE_ARG_LIST);
    });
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
