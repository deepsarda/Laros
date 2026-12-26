//! A function written as in another language, with no `function` or with another word for it:
//! `number g() { … }`, `void save() { … }`, `public static int f() { … }`, `fn f() { … }`.
//!
//! What stands before its type and its name is an error node, with one error. From there on it's
//! read as any other function.

use laros_diagnostics::{
    messages::S196,
    nearest_name,
    words::{self, Place},
};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::Parser;
use crate::parser::decls::{self, Header};
use crate::parser::foreign::{
    Form, TypeAt, is_foreign_function_word, tokens_range, type_in_code_at,
};
use crate::parser::stmt::{borrowed, misspelled, parens};

/// How many words before the type are read as the function's, like `public static`.
const MOST_WORDS: usize = 4;

/// A function told ahead, by lookahead tokens.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ForeignFunction {
    /// Its return type, unless none stands before its name.
    returns: Option<TypeAt>,
    name: usize,
    /// The word of it that stands for `function`.
    word: Option<usize>,
    /// The `<` of its type parameters, where Java and Kotlin have them: `fun <T> first(list:
    /// List<T>)`.
    types: Option<usize>,
}

/// The function at the cursor that's written as in another language: words that say nothing in
/// Laros, a return type, a name and a `(`, all on one line. After a word for `function`, the type may be
/// missing.
///
/// This is for where only functions stand, as in an `impl`. A line of text can look the same.
fn foreign_function_at(p: &mut Parser<'_>) -> Option<ForeignFunction> {
    let mut at = 0;
    let mut word = None;
    let mut types = None;
    for _ in 0..=MOST_WORDS {
        if let Some(ty) = return_type_at(p, at) {
            return Some(ForeignFunction {
                returns: Some(ty),
                name: ty.end,
                word,
                types,
            });
        }
        let is_function = is_word_for_function(p, at);
        if !(is_function || is_word(p, at)) {
            return None;
        }
        word = word.or(is_function.then_some(at));
        at += 1;
        if types.is_none()
            && let Some(after) = after_type_params(p, at)
        {
            types = Some(at);
            at = after;
        }
        if p.nth_break_before(at) {
            return None;
        }
        let name = if is_function && is_name_after_word(p, at) {
            Some(at)
        } else if is_function {
            close_of_receiver(p, at).map(|close| close + 1)
        } else {
            None
        };
        if let Some(name) = name {
            return Some(ForeignFunction {
                returns: None,
                name,
                word,
                types,
            });
        }
    }
    None
}

/// The function at the cursor in an `interface` or an `impl`, where only functions stand. So a name and its
/// parentheses are enough to tell, as TypeScript writes a method: `greet(): string`.
pub(crate) fn member_at(p: &mut Parser<'_>) -> Option<ForeignFunction> {
    foreign_function_at(p).or_else(|| {
        open_after_name(p, 0)?;
        Some(ForeignFunction::with_nothing_before())
    })
}

impl ForeignFunction {
    /// One that starts with its name.
    const fn with_nothing_before() -> Self {
        Self {
            returns: None,
            name: 0,
            word: None,
            types: None,
        }
    }
}

/// [`foreign_function_at`] where statements stand. Nothing in Laros has a type and a name before a
/// `(`, so one of the language's own types is enough to tell. After a word, `pick a number from (1
/// to 9)` may be a line of text, so there the `(` is written right after the name. With any other
/// type, the parentheses have a body after them. So they have with neither a word nor a type, and
/// they hold a parameter: `load(string id) { … }`.
pub(super) fn at_statement(p: &mut Parser<'_>) -> Option<ForeignFunction> {
    if at_name_and_parameter(p) {
        return Some(ForeignFunction::with_nothing_before());
    }
    let function = foreign_function_at(p)?;
    if function.word.is_some() {
        return Some(function);
    }
    let open = open_after_name(p, function.name)?;
    let of_language = function.returns.is_some_and(|ty| {
        is_of_language(p, ty) && (ty.start == 0 || p.nth_is_contiguous_with_prev(open))
    });
    (of_language || has_body(p, open)).then_some(function)
}

/// Whether a function with nothing before its name stands at the cursor: one parameter at least, with
/// its type, and a block after the parentheses. A keyword or another language's may have both too.
fn at_name_and_parameter(p: &mut Parser<'_>) -> bool {
    if !is_word(p, 0) || open_after_name(p, 0) != Some(1) {
        return false;
    }
    let name = p.current_text();
    !misspelled::is_keyword(name)
        && borrowed::borrowed_stmt(name).is_none()
        && parens::parens_then_brace(p, 1)
        && misspelled::holds_parameter(p)
}

/// The type at lookahead token `n`, written either way, when a name and a `(` follow it on its
/// line.
fn return_type_at(p: &mut Parser<'_>, n: usize) -> Option<TypeAt> {
    let ty =
        type_in_code_at(p, n).filter(|ty| ty.is_in_one_statement(p) && !ty.may_start_a_value(p))?;
    // In `Function f()` and `fun <T> f()`, it's the word.
    let is_word = ty.end == n + 1
        || (p.nth(n + 1) == SyntaxKind::LT
            && p.nth_text(n).starts_with(|c: char| c.is_ascii_lowercase()));
    let is_type = !(is_word && is_word_for_function(p, n));
    (is_type && !p.nth_break_before(ty.end) && open_after_name(p, ty.end).is_some()).then_some(ty)
}

/// The `(` after the function's name that lookahead token `n` is, on its line. Type parameters may
/// stand between them.
fn open_after_name(p: &mut Parser<'_>, n: usize) -> Option<usize> {
    if p.nth(n) != SyntaxKind::NAME {
        return None;
    }
    let open = after_type_params(p, n + 1).unwrap_or(n + 1);
    (p.nth(open) == SyntaxKind::L_PAREN && !p.nth_break_before(open)).then_some(open)
}

/// The token after the type parameters that open at lookahead token `n`, on its line. The first one
/// starts uppercase, as no tag of HTML does.
fn after_type_params(p: &mut Parser<'_>, n: usize) -> Option<usize> {
    let is_one = p.nth(n) == SyntaxKind::LT
        && !p.nth_break_before(n)
        && p.nth(n + 1) == SyntaxKind::NAME
        && (p.nth_text(n + 1) == "reified"
            || p.nth_text(n + 1)
                .starts_with(|c: char| c.is_ascii_uppercase()));
    if !is_one {
        return None;
    }
    let open = p.nth_offset(n);
    let end = decls::end_of_type_params(p, open)?;
    let mut after = n + 1;
    while p.nth_offset(after) < end {
        after += 1;
    }
    Some(after)
}

/// Whether lookahead token `n`, after a word for `function`, is its name. Type parameters may follow
/// it. Kotlin's `fun` starts a line of text too, like `fun things (to do)`, so there the `(` is
/// written right after the name.
fn is_name_after_word(p: &mut Parser<'_>, n: usize) -> bool {
    if p.nth(n) != SyntaxKind::NAME {
        return false;
    }
    let name = p.nth_range(n);
    decls::opens_params_after(p, name)
        && (p.nth_text(n - 1) != "fun" || p.nth_is_contiguous_with_prev(n + 1))
}

/// The `)` after what Go's method is called on, whose `(` is lookahead token `n`, with a type before
/// it and the method's name after it: `func (c *Cart) total(`.
fn close_of_receiver(p: &mut Parser<'_>, n: usize) -> Option<usize> {
    let close = parens::close_of_parens(p, n)?;
    let is_receiver = p.nth(close - 1) == SyntaxKind::NAME
        && !p.nth_break_before(close + 1)
        && open_after_name(p, close + 1).is_some();
    is_receiver.then_some(close)
}

/// Whether lookahead token `n` is a lowercase name that's none of the words before a value's type.
fn is_word(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth(n) == SyntaxKind::NAME
        && !matches!(p.nth_text(n), "url" | "local" | "derived" | "source")
        && p.nth_text(n)
            .starts_with(|c: char| c.is_ascii_lowercase() || c == '_')
}

/// Whether lookahead token `n` is another language's word for `function`, or most likely `function`
/// spelled wrong. A name that starts uppercase is a type, unless only its case is wrong.
fn is_word_for_function(p: &mut Parser<'_>, n: usize) -> bool {
    if p.nth(n) != SyntaxKind::NAME {
        return false;
    }
    let text = p.nth_text(n);
    is_foreign_function_word(text)
        || text.eq_ignore_ascii_case("function")
        || (text.starts_with(|c: char| c.is_ascii_lowercase())
            && nearest_name(text, ["function"]).is_some())
}

/// Whether `ty` starts with a type of the language's own, or is written as another language writes
/// one, so no line of text starts with it.
fn is_of_language(p: &mut Parser<'_>, ty: TypeAt) -> bool {
    matches!(ty.form, Form::TypeScript | Form::Void)
        || ty.is_foreign_word(p)
        || matches!(
            p.nth(ty.start),
            SyntaxKind::KW_STRING
                | SyntaxKind::KW_NUMBER
                | SyntaxKind::KW_BOOLEAN
                | SyntaxKind::KW_NEVER
        )
}

/// Whether a `{` or a `=>` follows the parentheses at lookahead token `open`.
fn has_body(p: &mut Parser<'_>, open: usize) -> bool {
    parens::next_after(p, open).is_some_and(|after| {
        after.kind == SyntaxKind::L_BRACE
            || (after.kind == SyntaxKind::FAT_ARROW && !after.break_before)
    })
}

/// Reads the `function` at the cursor into the node open around it.
pub(super) fn parse_foreign_function(p: &mut Parser<'_>, function: ForeignFunction) {
    let header = parse_start(p, function);
    decls::parse_function_after(p, header);
}

/// Takes what stands at the cursor before the type and the name of `function`, with its error, and returns
/// the header that starts there. The row of `fn` and the like says how all of a header is written, so what
/// else is wrong in it is said no more.
pub(crate) fn parse_start(p: &mut Parser<'_>, function: ForeignFunction) -> Header {
    let ForeignFunction {
        returns,
        name,
        word,
        types,
    } = function;
    let first = p.current_range();
    let rest = returns.map_or(name, |ty| ty.start);
    let rest_at = p.nth_offset(rest);
    let row = word.filter(|&n| words::row(p.nth_text(n), Place::Declaration).is_some());
    if let Some(n) = row {
        let (word, at) = (p.nth_text(n), p.nth_range(n));
        p.error_of_word(word, Place::Declaration, at);
    } else {
        let whole = tokens_range(p, 0, name + 1);
        let before = range_usize(first.start().into(), rest_at);
        match types {
            None => {
                let change = (before, "function ".to_owned());
                p.error_with_changes(S196::FunctionWithoutItsWord {}, whole, [change]);
            }
            Some(_) => p.error_at(S196::FunctionWithoutItsWord {}, whole),
        }
    }
    if let Some(open) = types {
        let open = p.nth_offset(open);
        decls::skip_to(p, open);
        decls::parse_type_params_before_name(p);
    }
    decls::skip_to(p, rest_at);
    Header::without_function(first, row.is_some())
}
