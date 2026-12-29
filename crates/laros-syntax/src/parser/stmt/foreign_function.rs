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
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::decls::{self, Header};
use crate::parser::foreign::{
    Form, TypeAt, is_foreign_function_word, tokens_range, type_in_code_at,
};
use crate::parser::parts::end_of_brackets;
use crate::parser::stmt::{ValueSite, borrowed, misspelled, parse_foreign_declaration};

/// A function told ahead, by lookahead tokens.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ForeignFunction {
    /// Its return type, unless none stands before its name.
    returns: Option<TypeAt>,
    name: usize,
    /// The word of it that stands for `function`.
    word: Option<usize>,
}

/// The function at the cursor that's written as in another language: words in front like `public
/// static`, a return type, a name and a `(`, all on one line. After a word for `function`, the type may be
/// missing, and the `(` stands right behind the name then: `fun things (to do)` may be a line of text.
///
/// This is for where only functions stand, as in an `impl`. A line of text can look the same.
fn foreign_function_at(p: &mut Parser<'_>) -> Option<ForeignFunction> {
    let first = decls::count_words(p, 0);
    let word = is_word_for_function(p, first).then_some(first);
    let at = first + usize::from(word.is_some());
    if at > 0 && p.nth_break_before(at) {
        return None;
    }
    let returns = return_type_at(p, at);
    let name = returns.map_or(at, |ty| ty.end);
    let is_one = returns.is_some()
        || (word.is_some() && open_after_name(p, at).is_some_and(|open| is_right_behind(p, open)));
    is_one.then_some(ForeignFunction {
        returns,
        name,
        word,
    })
}

/// The function at the cursor in an `interface` or an `impl`, where only functions stand. So a name and its
/// parentheses are enough to tell, as TypeScript writes a method: `greet(): string`.
pub(crate) fn member_at(p: &mut Parser<'_>) -> Option<ForeignFunction> {
    foreign_function_at(p).or_else(|| {
        let name = decls::count_words(p, 0);
        open_after_name(p, name).map(|_| ForeignFunction {
            returns: None,
            name,
            word: None,
        })
    })
}

/// [`member_at`] with a body behind it, as a class holds its methods.
pub(crate) fn method_at(p: &mut Parser<'_>) -> Option<ForeignFunction> {
    let method = member_at(p)?;
    let name = p.nth_range(method.name);
    let is_one = decls::declared_at(p, name).is_some()
        || decls::params_after(p, name).is_some_and(|open| has_body(p, open));
    is_one.then_some(method)
}

/// [`parse_foreign_declaration`] in a file or a store, where the method of a class is a function too: `reset() {
/// … }`. A call can stand there as well, so the `{` has to follow on its line, and `after(3s) { … }` stays a
/// statement.
pub(crate) fn parse_foreign_item(p: &mut Parser<'_>, site: ValueSite) -> Option<SyntaxKind> {
    let kind = parse_foreign_declaration(p, site);
    if kind.is_some() || misspelled::is_keyword(p.current_text()) || borrowed::at_borrowed_stmt(p) {
        return kind;
    }
    let method = member_at(p)?;
    let name = p.nth_range(method.name);
    decls::declared_at(p, name).filter(|function| !function.body.break_before)?;
    parse_foreign_function(p, method);
    Some(SyntaxKind::FUNCTION_DECL)
}

/// [`foreign_function_at`] where statements stand. Nothing in Laros has a type and a name before a
/// `(`, so one of the language's own types is enough to tell. With any other type, the parentheses have a
/// body after them.
pub(super) fn at_statement(p: &mut Parser<'_>) -> Option<ForeignFunction> {
    let function = foreign_function_at(p)?;
    let Some(ty) = function.returns.filter(|_| function.word.is_none()) else {
        return Some(function);
    };
    let open = open_after_name(p, function.name)?;
    let is_told = is_of_language(p, ty) && (ty.start == 0 || is_right_behind(p, open));
    (is_told || has_body(p, open)).then_some(function)
}

/// The type at lookahead token `n`, written either way, when a name and a `(` follow it on its
/// line.
fn return_type_at(p: &mut Parser<'_>, n: usize) -> Option<TypeAt> {
    type_in_code_at(p, n).filter(|ty| {
        ty.is_in_one_statement(p)
            && !ty.may_start_a_value(p)
            && !p.nth_break_before(ty.end)
            && open_after_name(p, ty.end).is_some()
    })
}

/// The `(` after the function's name that lookahead token `n` is, on its line.
fn open_after_name(p: &mut Parser<'_>, n: usize) -> Option<Ahead> {
    if p.nth(n) != SyntaxKind::NAME {
        return None;
    }
    let name = p.nth_range(n);
    decls::params_after(p, name)
}

/// Whether no space stands before `token`.
fn is_right_behind(p: &Parser<'_>, token: Ahead) -> bool {
    !p.text()[..token.start].ends_with(char::is_whitespace)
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
        || p.nth(ty.start).is_builtin_type()
        || p.nth(ty.start) == SyntaxKind::KW_NEVER
}

/// Whether a `{` or a `=>` follows the parentheses that open with `open`.
fn has_body(p: &mut Parser<'_>, open: Ahead) -> bool {
    end_of_brackets(p, open.start).is_some_and(|end| {
        matches!(
            code_at(p, end).kind,
            SyntaxKind::L_BRACE | SyntaxKind::FAT_ARROW
        )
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
        let change = (before, "function ".to_owned());
        p.error_with_changes(S196::FunctionWithoutItsWord {}, whole, [change]);
    }
    decls::skip_to(p, rest_at);
    Header::without_function(first, row.is_some())
}
