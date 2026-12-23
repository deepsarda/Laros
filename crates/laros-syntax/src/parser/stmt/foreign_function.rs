//! A function written as in another language, with no `function` or with another word for it:
//! `number g() { … }`, `void save() { … }`, `public static int f() { … }`, `fn f() { … }`. A
//! `function` spelled wrong, like `funtion void f() { … }`, reads the same way.
//!
//! It's one error, which says to write `function` with the type and the name written here. The
//! rest is skipped with it, and its name is declared.

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, NoteId, nearest_name};

use crate::SyntaxKind;
use crate::parser::foreign::{
    Form, TypeAt, report_word, report_word_as, tokens_range, told_by_body, type_in_code_at,
    written_in,
};
use crate::parser::stmt::{self, borrowed, foreign_decl, misplaced, misspelled};
use crate::parser::{Parser, decls, note, quoted};

/// How many words before the type are read as the function's, like `public static`.
const MOST_WORDS: usize = 4;

/// A function told ahead, by lookahead tokens.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ForeignFunction {
    start: usize,
    /// Its return type, unless none stands before its name.
    returns: Option<TypeAt>,
    name: usize,
    /// One of its words stands for `function`.
    has_word: bool,
}

/// The function at lookahead token `n` that's written as in another language: words that say
/// nothing in Laros, a return type, a name and a `(`, all on one line. After a word for `function`,
/// the type may be missing.
///
/// This is for where only functions stand, as in an `impl`. A line of text can look the same.
pub(crate) fn foreign_function_at(p: &mut Parser<'_>, n: usize) -> Option<ForeignFunction> {
    let mut at = n;
    let mut has_word = false;
    let returns = loop {
        if let Some(ty) = return_type_at(p, at) {
            break Some(ty);
        }
        let is_function = is_word_for_function(p, at);
        if at == n + MOST_WORDS || !(is_function || is_word(p, at)) {
            return None;
        }
        has_word |= is_function;
        at += 1;
        if p.nth_break_before(at) {
            return None;
        }
        if is_function && is_name_before_params(p, at) {
            break None;
        }
    };
    Some(ForeignFunction {
        start: n,
        returns,
        name: returns.map_or(at, |ty| ty.end),
        has_word,
    })
}

/// [`foreign_function_at`] where statements stand. Nothing in Laros has a type and a name before a
/// `(`, so one of the language's own types is enough to tell. After a word, `pick a number from (1
/// to 9)` may be a line of text, so there the `(` is written right after the name. With any other
/// type, the parentheses have a body after them. So they have with neither a word nor a type, and
/// they hold a parameter: `load(string id) { … }`.
pub(super) fn at_statement(p: &mut Parser<'_>) -> Option<ForeignFunction> {
    if at_name_and_parameter(p) {
        return Some(ForeignFunction {
            start: 0,
            returns: None,
            name: 0,
            has_word: false,
        });
    }
    let function = stmt::foreign_function_at(p, 0)?;
    let open = function.name + 1;
    let of_language = function.returns.is_some_and(|ty| {
        is_of_language(p, ty) && (ty.start == 0 || p.nth_is_contiguous_with_prev(open))
    });
    (function.has_word || of_language || has_body(p, open)).then_some(function)
}

/// Whether a function with nothing before its name stands at the cursor: one parameter at least, with
/// its type, and a block after the parentheses. A keyword or another language's may have both too.
fn at_name_and_parameter(p: &mut Parser<'_>) -> bool {
    if !is_word(p, 0) || !is_name_before_params(p, 0) {
        return false;
    }
    let name = p.current_text();
    !misspelled::is_keyword(name)
        && !borrowed::is_borrowed_word(name)
        && borrowed::parens_then_brace(p, 1)
        && misspelled::holds_parameter(p)
}

/// The type at lookahead token `n`, written either way, when a name and a `(` follow it on its
/// line.
fn return_type_at(p: &mut Parser<'_>, n: usize) -> Option<TypeAt> {
    let ty =
        type_in_code_at(p, n).filter(|ty| ty.is_in_one_statement(p) && !ty.may_start_a_value(p))?;
    // In `Function f()`, it's the word.
    let is_type = !(ty.end == n + 1 && is_word_for_function(p, n));
    (is_type && !p.nth_break_before(ty.end) && is_name_before_params(p, ty.end)).then_some(ty)
}

fn is_name_before_params(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth(n) == SyntaxKind::NAME
        && p.nth(n + 1) == SyntaxKind::L_PAREN
        && !p.nth_break_before(n + 1)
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
    matches!(text, "fn" | "func" | "def")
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
    borrowed::close_of_parens(p, open).is_some_and(|close| {
        let after = p.nth(close + 1);
        after == SyntaxKind::L_BRACE
            || (after == SyntaxKind::FAT_ARROW && !p.nth_break_before(close + 1))
    })
}

/// Reads the `function` at the cursor into the node open around it, through its body if it has one,
/// with its one error: at its words, or at its type and its name. The error's example writes
/// `rest` after the name: `() { … }`, or `()` where a function has no body.
pub(crate) fn parse_foreign_function(p: &mut Parser<'_>, function: ForeignFunction, rest: &str) {
    let ForeignFunction {
        start,
        returns,
        name,
        has_word,
    } = function;
    let returned = match returns {
        None if has_word => "number".to_owned(),
        None => "void".to_owned(),
        Some(ty) if ty.form == Form::Void => "void".to_owned(),
        Some(ty) => {
            let laros = ty.in_laros_leaving_any_out(p);
            told_by_body(p, ty, laros, name).text
        }
    };
    let named = foreign_decl::name_or(p, name, "name");
    let example = format!("function {returned} {named}{rest}");
    let type_start = returns.map_or(name, |ty| ty.start);
    if type_start > start {
        if !is_function_cut_in_two(p, start, type_start) {
            let words = tokens_range(p, start, type_start);
            report_word(p, words, NoteId::AFunction, example);
        }
    } else {
        let head = tokens_range(p, start, name + 1);
        let written = Arg::Text(format!("{}(…)", &p.text()[head]).into());
        report_word_as(p, head, written, NoteId::AFunction, example);
    }
    let is_joined = returns.is_some_and(|ty| ty.is_joined(p));
    let from = p.checkpoint();
    for _ in start..name {
        p.bump();
    }
    if is_joined {
        p.cover_since(from); // the `&` of `Foo & Bar`
    }
    decls::parse_name_def(p);
    skip_rest(p);
}

/// Reads a method at the cursor as TypeScript writes one, `greet(): string`, if one stands there, where
/// only functions do, which are `expected`, and returns whether one did. Its one error writes it as
/// Laros does, with `body` after it, where it has one.
pub(crate) fn parse_method(p: &mut Parser<'_>, expected: NoteId, body: &str) -> bool {
    if !is_name_before_params(p, 0) {
        return false;
    }
    let name = p.current_range();
    let has_type =
        borrowed::close_of_parens(p, 1).is_some_and(|close| p.nth(close + 1) == SyntaxKind::COLON);
    let returns = if has_type {
        decls::returned_type(p, name)
    } else {
        "void".to_owned()
    };
    let params = if p.nth(2) == SyntaxKind::R_PAREN {
        "()"
    } else {
        "(…)"
    };
    let right = format!("function {returns} {}{params}{body}", p.current_text());
    let found = quoted(p.quote(name));
    let fix = written_in(NoteId::WriteType, right);
    p.error_at(Code::S020, name, [note(expected), found, fix]);
    decls::parse_name_def(p);
    skip_rest(p);
    true
}

/// Whether lookahead tokens `start` to `end` are a `function` with characters in it that can't stand
/// in code, like a zero-width space, which cut it into names: each has an error of its own, and
/// that's the one. With a blank or a comment between them, they're names side by side.
fn is_function_cut_in_two(p: &mut Parser<'_>, start: usize, end: usize) -> bool {
    let mut word = String::new();
    for n in start..end {
        if n > start {
            let between = TextRange::new(p.nth_range(n - 1).end(), p.nth_range(n).start());
            if p.text()[between].contains([' ', '\t', '<', '/']) {
                return false;
            }
        }
        word.push_str(p.nth_text(n));
    }
    end - start > 1 && word == "function"
}

/// Skips the rest of the function, from the `(` after its name: its parameters, what stands between
/// them and its body, and the body, which may start the next line. With no body, it ends where any
/// declaration does.
fn skip_rest(p: &mut Parser<'_>) {
    misplaced::skip_brackets(p);
    let ctx = p.ctx().quiet();
    if p.with_ctx(ctx, Parser::eat_swallowed_block) {
        return; // `f("x) => {`
    }
    while !p.at(SyntaxKind::L_BRACE) {
        // With no body, the next function may start on this line: an `interface` holds signatures.
        if p.at(SyntaxKind::KW_FUNCTION) || misplaced::at_declaration_end(p) {
            return;
        }
        p.skip_construct();
    }
    misplaced::skip_brackets(p);
    while p.at(SyntaxKind::L_BRACE) && !p.current_break_before() {
        // The braces before these are a type: `f(): { id: string } { … }`.
        misplaced::skip_brackets(p);
    }
}
