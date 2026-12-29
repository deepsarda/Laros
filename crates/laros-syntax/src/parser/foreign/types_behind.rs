//! A type behind the name it's for, `title: string` as in TypeScript or `title string` as in Go, and a
//! name with no type at all.
//!
//! **Every place where a type and a name can stand reports them here**, each with a fixed sentence. The
//! quick fix swaps the two and writes nothing else. Where several stand in the same parentheses,
//! [`join_type_errors`] makes one error of them, and [`join_type_errors_of_function`] one of a function's
//! whole header.

use laros_base::TextRange;
use laros_diagnostics::{
    Diagnostic, Message,
    messages::{S103, S104, S172},
    words,
};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::name_case::right_name;
use crate::parser::cursor::ErrorId;
use crate::parser::foreign::names::laros_name_of;
use crate::parser::foreign::pair::Takes;
use crate::parser::foreign::type_at::{Form, TypeAt};
use crate::parser::parts::end_of_brackets;
use crate::parser::stmt::is_type_of_file;
use crate::parser::{Checkpoint, Parser};

/// Reports that the name at `name` has no type, in a place that `takes` some types. One of the
/// environment's variables may be called as the server calls it, `API_KEY`, and is told its name in Laros
/// too.
pub(crate) fn report_no_type(p: &mut Parser<'_>, name: TextRange, takes: Takes) {
    let quoted = p.quote(name);
    let written = &p.text()[name];
    let message = match (takes, right_name(written, false)) {
        (Takes::AnyType, _) => S103::VariableOrParameter { name: quoted }.into(),
        (Takes::TextForm, None) => S103::Variable { name: quoted }.into(),
        (Takes::TextForm, Some(ours)) => {
            let is_secret = ["KEY", "PASSWORD", "SECRET", "TOKEN"]
                .iter()
                .any(|word| written.contains(word));
            let masked = if is_secret { "@masked " } else { "" };
            let line = format!("{masked}string {ours}");
            Message::from(S103::ServerName {
                name: quoted,
                ours,
                line,
            })
        }
    };
    p.error_at(message, name);
}

/// Reports the type `ty`, which stands behind the name at `name`, or behind the `?` after that. One made of
/// fields, or joined by a `|`, would be wrong in front of the name too, so the error is about that.
pub(super) fn report_type_behind(
    p: &mut Parser<'_>,
    name: TextRange,
    ty: TypeAt,
    is_optional: bool,
) {
    let start = p.nth_offset(ty.start);
    if p.nth(ty.start) == SyntaxKind::L_BRACE
        && let Some(end) = end_of_brackets(p, start)
    {
        p.error_at(S172 {}, range_usize(start, end));
        return;
    }
    let joins = (ty.start..ty.end).find(|&n| {
        p.nth(n) == SyntaxKind::PIPE
            && p.nth(n + 1) != SyntaxKind::KW_NULL
            && !p.nth_is_contextual_kw(n + 1, "undefined")
    });
    if let Some(sign) = joins {
        let sign = p.nth_range(sign);
        p.error_of_word("|", words::Place::BehindType, sign);
        return;
    }
    let written = ty.range(p);
    let whole = name.cover(written);
    let is_one_name = (ty.start + 1..ty.end).all(|n| p.nth(n) == SyntaxKind::QUESTION);
    let right = type_to_swap(p, ty, is_optional).map(|ty| format!("{ty} {}", &p.text()[name]));
    let message = match &right {
        Some(right) if is_one_name => Message::from(S104::Variable { right }),
        _ => S104::VariableWithALongerType {}.into(),
    };
    // A comment between the two would be lost.
    let between = &p.text()[TextRange::new(name.end(), written.start())];
    match right.filter(|_| !between.contains(['<', '/'])) {
        Some(right) => p.error_with_fix(message, whole, right),
        None => p.error_at(message, whole),
    }
}

/// Reports the type `ty` of what the function called `name` gives back, which stands behind its
/// parentheses, after the `sign`: a `:` or a `->`. The cursor stands at that.
pub(crate) fn report_return_type_behind(
    p: &mut Parser<'_>,
    name: TextRange,
    sign: TextRange,
    ty: TypeAt,
) {
    let behind = sign.cover(ty.range(p));
    let Some(ty) = type_to_swap(p, ty, false) else {
        p.error_at(S104::Function {}, behind);
        return;
    };
    let before = p.last_token_range().map_or(sign.start(), TextRange::end);
    let changes = [
        (TextRange::empty(name.start()), format!("{ty} ")),
        (TextRange::new(before, behind.end()), String::new()),
    ];
    p.error_with_changes(S104::Function {}, behind, changes);
}

/// The type `ty` as it's written in front of a name, where it's one in Laros too, or a word that Laros has
/// another for, like `int`.
fn type_to_swap(p: &mut Parser<'_>, ty: TypeAt, is_optional: bool) -> Option<String> {
    if ty.form == Form::Void {
        return Some("void".to_owned());
    }
    let written = ty.range(p);
    let mut text = if ty.is_word_for_type(p) {
        laros_name_of(p.nth_text(ty.start))?.to_owned() + &"?".repeat(ty.end - ty.start - 1)
    } else {
        if ty.form != Form::Laros || (ty.start..ty.end).any(|n| at_foreign_type(p, n)) {
            return None;
        }
        p.text()[written].to_owned()
    };
    if is_optional && text.starts_with('(') {
        text = format!("({text})?"); // the `?` of `() => string?` is its result's
    } else if is_optional && !text.ends_with('?') {
        text.push('?');
    }
    Some(text)
}

/// Whether lookahead token `n`, in a type, starts one that Laros has another for, like `Array`.
fn at_foreign_type(p: &mut Parser<'_>, n: usize) -> bool {
    let is_first = p.nth(n) == SyntaxKind::NAME && (n == 0 || p.nth(n - 1) != SyntaxKind::DOT);
    is_first && {
        let word = p.nth_range(n);
        let word = &p.text()[word];
        words::row(word, words::Place::Type).is_some() && !is_type_of_file(p, word)
    }
}

/// Makes one error of all types that stand behind their names since `from`, in one pair of parentheses or
/// on one line, and one of all names with no type.
pub(crate) fn join_type_errors(p: &mut Parser<'_>, from: Checkpoint) {
    let behind = p.errors_since(from, is_type_behind);
    p.join_errors(&behind);
    join_names_with_no_type(p, from);
}

fn is_type_behind(error: &Diagnostic) -> bool {
    [
        S104::Function,
        S104::Variable,
        S104::VariableWithALongerType,
    ]
    .iter()
    .any(|message| error.message.is(message))
}

fn is_name_with_no_type(error: &Diagnostic) -> bool {
    error.message.is(&S103::VariableOrParameter)
}

fn join_names_with_no_type(p: &mut Parser<'_>, from: Checkpoint) {
    let errors = p.errors_since(from, is_name_with_no_type);
    let [first, between @ .., last] = errors.as_slice() else {
        return;
    };
    let name = |error: &ErrorId| p.range_of(*error);
    let quoted = |error: &ErrorId| format!("`{}`", &p.text()[name(error)]);
    let mut names = quoted(first);
    for error in between {
        names += ", ";
        names += &quoted(error);
    }
    names += " and ";
    names += &quoted(last);
    let whole = name(first).cover(name(last));
    let first_name = p.quote(name(first));
    p.join_errors(&errors);
    let message = S103::Several {
        names,
        first: first_name,
    };
    p.replace_error(errors[0], message, whole);
}

/// Where the type of what a function gives back stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReturnType {
    InFront,
    Behind,
    Nowhere,
}

/// Makes one error of what's wrong with the types in the header of the function called `name`, read since
/// `from` up to the cursor, whose own type stands where `returned` says. Gives back whether it still has to
/// be said that this one is missing: what the error says depends on the body.
pub(crate) fn join_type_errors_of_function(
    p: &mut Parser<'_>,
    from: Checkpoint,
    name: TextRange,
    returned: ReturnType,
) -> bool {
    let is_missing = returned == ReturnType::Nowhere;
    let behind = p.errors_since(from, is_type_behind);
    if let Some(&first) = behind.first() {
        p.join_errors(&behind);
        if is_missing || behind.len() > 1 {
            p.reword_error(first, S104::Function {});
        }
    }
    let bare = p.errors_since(from, is_name_with_no_type);
    let Some(&first) = bare.first().filter(|_| is_missing && behind.is_empty()) else {
        join_names_with_no_type(p, from);
        return is_missing && behind.is_empty();
    };
    p.join_errors(&bare);
    let end = p.last_token_range().map_or(name.end(), TextRange::end);
    let whole = TextRange::new(name.start(), end);
    let name = p.quote(name);
    p.replace_error(first, S103::FunctionAndParameters { name }, whole);
    false
}

/// Reports that the function called `name` doesn't say what it gives back. `gives_a_value` is whether a
/// `return` in its body has a value, or `None` where it has no body.
pub(crate) fn report_no_return_type(
    p: &mut Parser<'_>,
    name: TextRange,
    gives_a_value: Option<bool>,
) {
    let quoted = p.quote(name);
    match gives_a_value {
        None => p.error_at(S103::Function { name: quoted }, name),
        Some(true) => p.error_at(S103::FunctionWithAValue { name: quoted }, name),
        Some(false) => {
            let change = (TextRange::empty(name.start()), "void ".to_owned());
            p.error_with_changes(S103::FunctionWithNothing { name: quoted }, name, [change]);
        }
    }
}
