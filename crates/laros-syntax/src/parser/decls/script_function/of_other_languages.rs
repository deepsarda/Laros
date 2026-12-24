//! What a function takes and returns that's written as in Rust, Go, Swift or Python, where its
//! result type stands after its parameters in another way than in TypeScript, or not at all.
//!
//! ```text
//! fn size(a: number) -> number { … }
//! func size(a int) int { … }
//! ```

use laros_base::TextRange;

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::decls::script_function::ahead::declared_at;
use crate::parser::decls::script_function::params::Params;
use crate::parser::decls::script_function::returned::promised;
use crate::parser::decls::script_function::type_params::{
    after_type_params, type_params_at, where_clause_after,
};
use crate::parser::decls::script_function::{UNTOLD, signature_of};
use crate::parser::parts::{end_of_brackets, end_of_unit, type_of_field};

/// Whether the parameters of the function called `name` open after it, on its line. Type parameters
/// may stand before them.
pub(crate) fn opens_params_after(p: &mut Parser<'_>, name: TextRange) -> bool {
    let open = after_type_params(p, name).1;
    open.kind == SyntaxKind::L_PAREN && !open.break_before
}

/// What the function called `name` takes, as Laros writes it: `<T>(T a, number b)`, with a `where`
/// for the bounds of its type parameters. In Java and Kotlin those open before the name, at byte
/// `types`. Where the parentheses are never closed, nothing stands in them.
pub(crate) fn params_in_other_language(
    p: &mut Parser<'_>,
    name: TextRange,
    types: Option<usize>,
) -> String {
    let (mut type_params, open) = after_type_params(p, name);
    let close = (open.kind == SyntaxKind::L_PAREN)
        .then(|| end_of_brackets(p, open.start))
        .flatten();
    let Some(close) = close else {
        return "()".to_owned();
    };
    if let Some(types) = types {
        let open = code_at(p, types);
        let read = type_params_at(p, open);
        type_params = read.map(|(params, _)| params).unwrap_or_default();
    }
    if let Some(clause) = where_clause_after(p, close, name) {
        type_params.take_bounds(clause);
    }
    type_params.leave_traits_out();
    let params = Params::of_other_language(p, open);
    let (names, clause) = (type_params.names(), type_params.clause());
    format!("{names}({}){clause}", params.text())
}

/// Where the `where` ends that stands after the parameters of the function called `name`, if it's
/// one of another language.
pub(crate) fn end_of_where(p: &mut Parser<'_>, name: TextRange) -> Option<usize> {
    let open = after_type_params(p, name).1;
    if open.kind != SyntaxKind::L_PAREN {
        return None;
    }
    let close = end_of_brackets(p, open.start)?;
    Some(where_clause_after(p, close, name)?.end)
}

/// The most tokens and brackets of a result type that are read.
const MOST_UNITS: usize = 16;

/// The type to write for what the function called `name` returns: the one that's written after its
/// parameters, or the one that its body shows. Where neither tells it, it's a `…`. So it is with a
/// body as in Python, after a `:`, which isn't read.
pub(crate) fn returned_in_other_language(p: &mut Parser<'_>, name: TextRange) -> String {
    let ty = match declared_at(p, name) {
        Some(function) if function.body.is_some() => {
            // A type stands on the line of its `:`, and Python's body below it.
            let is_python = function
                .returns
                .is_some_and(|after| code_at(p, after.start().into()).break_before);
            (!is_python).then(|| signature_of(p, &function).returned)
        }
        Some(function) if function.returns.is_none() => type_after_params(p, function.header_end),
        _ => None,
    };
    ty.filter(|ty| may_be_in_laros(ty))
        .unwrap_or_else(|| UNTOLD.to_owned())
}

/// The type at byte `at`, after a function's parameters: `-> number`, or `number` alone.
fn type_after_params(p: &mut Parser<'_>, at: usize) -> Option<String> {
    let after = code_at(p, at);
    let first = after_arrow(p, after).unwrap_or(after);
    let mut token = first;
    let mut last = first.start;
    while !token.break_before
        && &p.text()[token.start..token.end] != "where"
        && !matches!(
            token.kind,
            SyntaxKind::L_BRACE
                | SyntaxKind::COLON
                | SyntaxKind::SEMI
                | SyntaxKind::R_PAREN
                | SyntaxKind::R_BRACE
                | SyntaxKind::R_BRACKET
                | SyntaxKind::EOF
        )
    {
        last = end_of_unit(p, token);
        token = code_at(p, last);
    }
    match &p.text()[first.start..last] {
        "()" | "None" | "Unit" | "Void" | "void" => Some("void".to_owned()),
        written => type_of_another(p, promised(written).unwrap_or(written), ""),
    }
}

/// The token after the `->` that starts with `token`, if it starts one.
fn after_arrow(p: &Parser<'_>, token: Ahead) -> Option<Ahead> {
    let head = code_at(p, token.end);
    let is_arrow =
        token.kind == SyntaxKind::MINUS && head.kind == SyntaxKind::GT && head.start == token.end;
    is_arrow.then(|| code_at(p, head.end))
}

/// The type `written` as in another language for what's called `name`, in Laros: `&str` and Go's
/// `*Row` are the type itself, `[]Row` and `[Row]` a list, and `Option<Row>` is `Row?`. `None` where
/// that isn't told.
pub(super) fn type_of_another<'a>(p: &Parser<'a>, written: &'a str, name: &str) -> Option<String> {
    let mut rest = written.trim();
    let mut lists = 0;
    loop {
        let inside = if let Some(item) = rest.strip_prefix("[]") {
            lists += 1;
            item
        } else if let Some(item) = in_brackets(rest) {
            lists += 1;
            item
        } else if let Some(target) = rest.strip_prefix('&') {
            target.strip_prefix("mut ").unwrap_or(target)
        } else if let Some(target) = rest.strip_prefix('*') {
            target
        } else {
            break;
        };
        rest = inside.trim();
    }
    if rest.is_empty() || (lists > 0 && rest.contains(['[', ']', ':', ';', ','])) {
        return None;
    }
    let or_null = rest
        .strip_prefix("Option<")
        .or_else(|| rest.strip_prefix("Optional<"))
        .and_then(|ty| ty.strip_suffix('>'));
    let (ty, may_be_null) = type_of_field(p, or_null.unwrap_or(rest), name)?;
    let ty = if or_null.is_some() { may_be_null } else { ty };
    may_be_in_laros(&ty).then(|| format!("{}{ty}{}", "List<".repeat(lists), ">".repeat(lists)))
}

/// What stands in the brackets that are all of `written`: Swift's `[Row]`.
fn in_brackets(written: &str) -> Option<&str> {
    written.strip_prefix('[')?.strip_suffix(']')
}

/// Whether `ty` may be a type in Laros. A word in lowercase that's none of its own types is another
/// language's, like `error`, or no type, like the `throws` of Swift. `Self` stands only in an
/// `interface`, as an `impl` names the type, `Option` takes the place of a `?`, and there's no type
/// of every error.
fn may_be_in_laros(ty: &str) -> bool {
    let is_word = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '.');
    let mut words = ty.split(|c| !is_word(c)).filter(|word| !word.is_empty());
    words.all(|word| {
        let is_other_language = word.starts_with(|c: char| c.is_ascii_lowercase())
            && !word.contains('.')
            && !matches!(word, "string" | "number" | "boolean" | "void");
        !is_other_language && !matches!(word, "Error" | "Option" | "Optional" | "Self")
    })
}

/// Where the function ends that starts with `word`, what another language has for `function`, if its
/// body is closed. It may have no name, as in Go: `func(n int) int { … }`. A call of what's named
/// so, `fn(a)`, has no body after it.
pub(super) fn end_of_other_function(p: &mut Parser<'_>, word: Ahead) -> Option<usize> {
    let mut open = code_at(p, word.end);
    if open.kind == SyntaxKind::NAME {
        open = code_at(p, open.end);
    }
    if open.kind != SyntaxKind::L_PAREN {
        return None;
    }
    let close = end_of_brackets(p, open.start)?;
    let mut token = code_at(p, close);
    let has_arrow = after_arrow(p, token).is_some();
    for _ in 0..MOST_UNITS {
        if token.kind == SyntaxKind::L_BRACE {
            return end_of_brackets(p, token.start);
        }
        let is_of_type = has_arrow || may_be_of_type_in_go(token.kind);
        if token.break_before || !is_of_type {
            return None;
        }
        let end = end_of_unit(p, token);
        token = code_at(p, end);
    }
    None
}

/// Whether a token of `kind` may be one of a result type in Go: `[]string`, `*lib.Todo` and
/// `(int, error)`.
const fn may_be_of_type_in_go(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::NAME
            | SyntaxKind::KW_STRING
            | SyntaxKind::KW_NUMBER
            | SyntaxKind::KW_BOOLEAN
            | SyntaxKind::DOT
            | SyntaxKind::STAR
            | SyntaxKind::L_PAREN
            | SyntaxKind::L_BRACKET
    )
}
