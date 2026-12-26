//! Type expressions and type argument lists.

use laros_base::{TextRange, TextSize};
use laros_diagnostics::{
    NoteId,
    messages::{S021, S112, S114, S148, S152, S172},
    words,
};

use crate::SyntaxKind;
use crate::parser::ahead::code_at;
use crate::parser::decls::dispatch;
use crate::parser::decls::script_function::skip_to;
use crate::parser::decls::strings::skip_string_left_open;
use crate::parser::expr::{at_ternary, eat_arrow};
use crate::parser::foreign::{self, tokens_range};
use crate::parser::parts::end_of_brackets;
use crate::parser::{Checkpoint, CompletedMarker, Missing, Nest, Parser};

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
        && !at_ternary(p)
    {
        let _ = parse_null_after(p, base);
    }
}

/// A type where one is declared, returning its node, or `None` where no type could start. What another
/// language writes behind it, like `[]`, is part of it, with [one error](refuse_signs_behind).
pub(crate) fn parse_type_node(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    let from = p.checkpoint();
    let ty = if at_fields(p) {
        refuse_fields(p)
    } else if at_joined_value(p) {
        let value = p.start();
        p.skip_construct();
        value.complete(p, SyntaxKind::ERROR)
    } else {
        laros_base::maybe_grow(|| parse_type_inner(p))?
    };
    let ty = if at_question(p) {
        refuse_second_question(p, ty)
    } else {
        ty
    };
    Some(refuse_signs_behind(p, ty, from))
}

/// The type of a declaration that never returns nothing, or the `void` in its place, with its error:
/// a value's type is never `void` (Language specification → Types → Writing types, rule 4). The name
/// is declared all the same, so whatever uses it below gives nothing more.
pub(crate) fn parse_type_of_value(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    if let Some(void) = foreign::void_before_name_at(p, 0) {
        foreign::parse_void_before_name(p, void);
        return None;
    }
    parse_type_node(p)
}

/// Whether a `?` stands after a type, on its line.
pub(super) fn at_question(p: &mut Parser<'_>) -> bool {
    matches!(
        p.current(),
        SyntaxKind::QUESTION | SyntaxKind::QUESTION_QUESTION
    ) && !p.current_break_before()
}

/// Takes each `?` at the cursor after the one a type may have, in an error node with one error.
/// The type, which starts at `from`, is still one that allows `null`.
fn refuse_second_question(p: &mut Parser<'_>, ty: CompletedMarker) -> CompletedMarker {
    let nullable = ty.kind(p) == SyntaxKind::NULLABLE_TYPE;
    let wrap = (!nullable).then(|| ty.precede(p));
    let extra = p.checkpoint();
    let err = p.start();
    while at_question(p) {
        p.bump();
    }
    err.complete(p, SyntaxKind::ERROR);
    if let Some(extra) = p.span_since(extra) {
        // In `string??`, the first one is right.
        let (right, right_len) = if nullable { ("", 0) } else { ("?", 1) };
        let too_many = TextRange::new(extra.start() + TextSize::new(right_len), extra.end());
        p.error_with_wider_fix(S148 { close: "?" }, too_many, extra, right);
    }
    match wrap {
        Some(wrap) => wrap.complete(p, SyntaxKind::NULLABLE_TYPE),
        None => ty,
    }
}

/// Whether the braces at the cursor stand where a type goes, `{ name: string } user`: a body has nothing of
/// a type or a list behind it on its line.
pub(super) fn at_fields(p: &mut Parser<'_>) -> bool {
    if !p.at(SyntaxKind::L_BRACE) {
        return false;
    }
    let open = p.nth_offset(0);
    let Some(end) = end_of_brackets(p, open) else {
        return false;
    };
    let next = code_at(p, end);
    !next.break_before
        && matches!(
            next.kind,
            SyntaxKind::NAME
                | SyntaxKind::GT
                | SyntaxKind::COMMA
                | SyntaxKind::QUESTION
                | SyntaxKind::PIPE
                | SyntaxKind::L_BRACKET
        )
}

/// Takes the fields at the cursor, which stand where a type goes, as an error node with their error.
fn refuse_fields(p: &mut Parser<'_>) -> CompletedMarker {
    let from = p.checkpoint();
    let fields = p.start();
    p.skip_construct();
    if let Some(range) = p.span_since(from)
        && !p.found_mistake_since(from)
    {
        p.error_at(S172 {}, range);
    }
    fields.complete(p, SyntaxKind::ERROR)
}

/// Whether a value stands at the cursor that a `|` joins to a type, as in TypeScript's `"a" | "b"`.
fn at_joined_value(p: &mut Parser<'_>) -> bool {
    at_value_for_type(p) && {
        let value = p.nth_offset(0);
        let end = code_at(p, value).end;
        code_at(p, end).kind == SyntaxKind::PIPE
    }
}

/// Whether a value stands at the cursor that TypeScript has a type for.
fn at_value_for_type(p: &mut Parser<'_>) -> bool {
    matches!(
        p.current(),
        SyntaxKind::STRING_OPEN | SyntaxKind::NUMBER | SyntaxKind::KW_NULL
    )
}

/// What stands at the cursor that another language writes behind a type, on the type's line: a sign of the
/// table of words.
fn sign_behind_type(p: &mut Parser<'_>) -> Option<&'static str> {
    if p.current_break_before() {
        return None;
    }
    match (p.current(), p.nth(1)) {
        (SyntaxKind::L_BRACKET, SyntaxKind::R_BRACKET) => Some("[]"),
        (SyntaxKind::PIPE, _) if p.in_union_member() => None,
        (SyntaxKind::PIPE, SyntaxKind::KW_NULL) => Some("| null"),
        (SyntaxKind::PIPE, _) if p.nth_is_contextual_kw(1, "undefined") => Some("| undefined"),
        (SyntaxKind::PIPE, _) => Some("|"),
        _ => None,
    }
}

/// Takes every [sign](sign_behind_type) behind the type `ty`, which starts at `from`, with one error at the
/// first. The quick fix changes only the signs: `List<` in front and `>` behind for a `[]`, and a `?` for a
/// `| null`. The type is an error node then, so nothing more is said about it.
fn refuse_signs_behind(
    p: &mut Parser<'_>,
    ty: CompletedMarker,
    from: Checkpoint,
) -> CompletedMarker {
    let (Some(first), Some(written)) = (sign_behind_type(p), p.span_since(from)) else {
        return ty;
    };
    let at = tokens_range(p, 0, if first == "|" { 1 } else { 2 });
    let is_right_before = !p.found_mistake_since(from);
    // A sign behind `() => void` is about what the function gives back.
    let mut may_fix = ty.kind(p) != SyntaxKind::FUNCTION_TYPE;
    let mut nullable = ty.kind(p) == SyntaxKind::NULLABLE_TYPE;
    let whole = ty.precede(p);
    let (mut in_front, mut behind) = (String::new(), String::new());
    while let Some(sign) = sign_behind_type(p) {
        p.bump();
        if sign == "|" {
            may_fix = false;
            if at_type_start(p) {
                let _ = laros_base::maybe_grow(|| parse_type_inner(p));
            } else if at_value_for_type(p) || at_fields(p) {
                p.skip_construct();
            }
            continue;
        }
        p.bump();
        let is_list = sign == "[]";
        if is_list {
            in_front.push_str("List<");
            behind.push('>');
            nullable = false;
        }
        if !nullable && (!is_list || p.eat(SyntaxKind::QUESTION)) {
            behind.push('?');
            nullable = true;
        }
    }
    let whole = whole.complete(p, SyntaxKind::ERROR);
    if !is_right_before {
        return whole;
    }
    let end = p.last_token_range().map_or(at.end(), TextRange::end);
    if may_fix {
        let in_front =
            (!in_front.is_empty()).then(|| (TextRange::empty(written.start()), in_front));
        let behind = (TextRange::new(written.end(), end), behind);
        let changes = in_front.into_iter().chain([behind]);
        p.error_of_word_with_changes(first, words::Place::BehindType, at, changes);
    } else {
        p.error_of_word(first, words::Place::BehindType, at);
    }
    whole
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
            bump_type_name(p);
            if p.at(SyntaxKind::LT) && !p.current_break_before() {
                parse_type_arg_list(p);
            }
            m.complete(p, SyntaxKind::NAME_TYPE)
        }
        SyntaxKind::L_PAREN => parse_paren_or_function_type(p),
        // No node: the error stands at the token, and the list or statement around it
        // takes that token into its own error node.
        _ => {
            if !skip_string_left_open(p) {
                p.error_expected_here(Missing::After(NoteId::MissingType));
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
            p.error_nothing_after_dot();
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
        p.error_expected_here(Missing::After(NoteId::MissingType));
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
    refuse_type_args(p, from, site);
    Some(node)
}

/// Takes the type arguments at the cursor, behind the name that starts at `from`, as one error node with one
/// error.
pub(super) fn refuse_type_args(p: &mut Parser<'_>, from: Checkpoint, site: NameAlone) {
    let args = p.checkpoint();
    let err = p.start();
    parse_type_arg_list(p);
    err.complete(p, SyntaxKind::ERROR);
    if let Some(range) = p.span_since(args)
        && !p.found_mistake_since(from)
    {
        match site {
            NameAlone::TypeName => p.error_with_fix(S112 {}, range, ""),
            NameAlone::InAnImpl => p.error_at(S114::Impl {}, range),
        }
    }
}

/// `(T)` or `(T, U) => R`, starting at `(`. The brackets are the level of nesting, and `R` stands
/// after them, so `() => () => …` is as long as it's written. Names beside the types have one error, and
/// its quick fix takes out all of them.
fn parse_paren_or_function_type(p: &mut Parser<'_>) -> CompletedMarker {
    let m = p.start();
    let mut names = Vec::new();
    let count = p.nested(Nest::Paren, |p| {
        p.bump(); // `(`
        let mut count = 0usize;
        while !p.at(SyntaxKind::R_PAREN) && !p.at(SyntaxKind::EOF) {
            if p.at(SyntaxKind::COMMA) {
                p.skip_extra_commas();
                continue;
            }
            names.extend(skip_name_before_type(p));
            let _ = parse_type_node(p);
            names.extend(skip_name_behind_type(p));
            count += 1;
            if !p.eat(SyntaxKind::COMMA) {
                break;
            }
        }
        p.expect_close();
        count
    });
    if let Some(&(first, _)) = names.first() {
        let removed = names.into_iter().map(|(_, all)| (all, String::new()));
        p.error_with_changes(S152::FunctionType {}, first, removed);
    }
    if eat_arrow(p) {
        parse_return_type(p);
        return m.complete(p, SyntaxKind::FUNCTION_TYPE);
    }
    match count {
        Ok(1) => m.complete(p, SyntaxKind::PAREN_TYPE),
        Ok(_) => {
            p.error_expected_here(Missing::ArrowOfType);
            m.complete(p, SyntaxKind::PAREN_TYPE)
        }
        Err(too_deep) => {
            m.abandon(p);
            too_deep
        }
    }
}

/// Takes the `text:` or `text?:` at the cursor, which TypeScript writes in front of a type in a function's
/// type, as an error node. Gives back where the name is, and all that goes with it.
fn skip_name_before_type(p: &mut Parser<'_>) -> Option<(TextRange, TextRange)> {
    let colon = 1 + usize::from(p.nth(1) == SyntaxKind::QUESTION);
    if !p.at(SyntaxKind::NAME) || p.nth(colon) != SyntaxKind::COLON {
        return None;
    }
    let name = p.current_range();
    let err = p.start();
    for _ in 0..=colon {
        p.bump();
    }
    err.complete(p, SyntaxKind::ERROR);
    let ty = p.current_range();
    Some((name, TextRange::new(name.start(), ty.start())))
}

/// Takes the name at the cursor, which stands behind a type in a function's type, like
/// [`skip_name_before_type`].
fn skip_name_behind_type(p: &mut Parser<'_>) -> Option<(TextRange, TextRange)> {
    if !p.at(SyntaxKind::NAME) || p.current_break_before() {
        return None;
    }
    let name = p.current_range();
    let before = p.last_token_range()?;
    let err = p.start();
    p.bump();
    err.complete(p, SyntaxKind::ERROR);
    Some((name, TextRange::new(before.end(), name.end())))
}

/// `<T, U>` of a type or a call, counted as one level of nesting.
///
/// A line break where the `>` is missing ends the statement when the line-break rule says
/// so (Language specification → Lexical structure → Statements and line breaks): the `<` is
/// reported on its own line, and the next line isn't taken into the type.
pub(crate) fn parse_type_arg_list(p: &mut Parser<'_>) {
    let _ = p.nested(Nest::TypeArgs, |p| {
        let m = p.start();
        let open = p.current_range();
        let before = p.checkpoint();
        p.bump(); // `<`
        if p.at(SyntaxKind::GT) {
            p.error_expected_here(Missing::After(NoteId::MissingType));
        }
        while !p.at(SyntaxKind::GT) && !p.at(SyntaxKind::EOF) {
            if p.at_enclosing_close_bracket() {
                break;
            }
            if p.at(SyntaxKind::COMMA) {
                p.skip_extra_commas();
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
                p.error_expected(Missing::Comma);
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
        } else if p.statement_ends_at_line_break(false)
            || p.at(SyntaxKind::EOF)
            || p.at_enclosing_close_bracket()
        {
            // The line, the text or a bracket around the type ends before its `>`. An argument
            // that reported its own error, like an inner `<` left open on the same line, is the
            // one error.
            if !p.found_mistake_since(before) {
                p.report_unclosed(S021::Types {}, open);
            }
        } else if !skip_string_left_open(p)
            && !p.found_mistake_since(before)
            && !p.report_stray_close()
        {
            // `List<number f()`: what follows is no type of the list's.
            p.error_at(S021::Types {}, open);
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
