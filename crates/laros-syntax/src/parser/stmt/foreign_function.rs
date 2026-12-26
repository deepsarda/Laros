//! A function written as in another language, with no `function` or with another word for it:
//! `number g() { … }`, `void save() { … }`, `public static int f() { … }`, `fn f() { … }`. A
//! `function` spelled wrong, like `funtion void f() { … }`, reads the same way.
//!
//! It's one error, which says to write `function` with the type and the name written here. The
//! rest is skipped with it, and its name is declared.

use laros_base::TextRange;
use laros_diagnostics::{
    Arg, NoteId,
    messages::{S020, S101},
    nearest_name,
};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::name_case::name_of_value;
use crate::parser::foreign::{
    Form, TypeAt, is_foreign_function_word, report_word, report_word_as, tokens_range,
    told_by_body, type_in_code_at, written_in,
};
use crate::parser::stmt::{self, borrowed, misplaced, misspelled, parens};
use crate::parser::{Parser, decls, quoted};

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
    /// The type that it's a method of, where Go names that: `func (c *Cart) total() int`.
    of_type: Option<usize>,
    /// The `<` of its type parameters, where Java and Kotlin have them: `fun <T> first(list:
    /// List<T>)`.
    types: Option<usize>,
}

/// The function at lookahead token `n` that's written as in another language: words that say
/// nothing in Laros, a return type, a name and a `(`, all on one line. After a word for `function`,
/// the type may be missing.
///
/// This is for where only functions stand, as in an `impl`. A line of text can look the same.
pub(crate) fn foreign_function_at(p: &mut Parser<'_>, n: usize) -> Option<ForeignFunction> {
    let mut at = n;
    let mut has_word = false;
    let mut types = None;
    let mut words = 0;
    let returns = loop {
        if let Some(ty) = return_type_at(p, at) {
            break Some(ty);
        }
        let is_function = is_word_for_function(p, at);
        if words == MOST_WORDS || !(is_function || is_word(p, at)) {
            return None;
        }
        has_word |= is_function;
        words += 1;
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
        if is_function && is_name_after_word(p, at) {
            break None;
        }
        if is_function && let Some(close) = close_of_receiver(p, at) {
            return Some(ForeignFunction {
                start: n,
                returns: None,
                name: close + 1,
                has_word,
                of_type: Some(close - 1),
                types,
            });
        }
    };
    Some(ForeignFunction {
        start: n,
        returns,
        name: returns.map_or(at, |ty| ty.end),
        has_word,
        of_type: None,
        types,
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
            of_type: None,
            types: None,
        });
    }
    let function = stmt::foreign_function_at(p, 0)?;
    if function.has_word {
        return Some(function);
    }
    let open = open_after_name(p, function.name)?;
    let of_language = function.returns.is_some_and(|ty| {
        is_of_language(p, ty) && (ty.start == 0 || p.nth_is_contiguous_with_prev(open))
    });
    (of_language || has_body(p, function.name, open)).then_some(function)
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

/// Whether a `{` or a `=>` follows the parentheses at lookahead token `open`, which come after the
/// name at token `name`. C# may have a `where T : Named` before it.
fn has_body(p: &mut Parser<'_>, name: usize, open: usize) -> bool {
    let name = p.nth_range(name);
    let is_right_after = parens::next_after(p, open).is_some_and(|after| {
        after.kind == SyntaxKind::L_BRACE
            || (after.kind == SyntaxKind::FAT_ARROW && !after.break_before)
    });
    is_right_after || decls::end_of_where(p, name).is_some()
}

/// Reads the `function` at the cursor into the node open around it, through its body if it has one,
/// with its one error: at its words, or at its type and its name. The error's example writes its
/// header in Laros, with `body` after it, where it has one.
pub(crate) fn parse_foreign_function(p: &mut Parser<'_>, function: ForeignFunction, body: &str) {
    let ForeignFunction {
        start,
        returns,
        name,
        of_type,
        types,
        ..
    } = function;
    let called = p.nth_range(name);
    let returned = match returns {
        None => decls::returned_in_other_language(p, called),
        Some(ty) if ty.form == Form::Void => "void".to_owned(),
        Some(ty) => {
            let laros = ty.in_laros_leaving_any_out(p);
            told_by_body(p, ty, laros, name).text
        }
    };
    let types_open = types.map(|open| p.nth_offset(open));
    let params = decls::params_in_other_language(p, called, types_open);
    let named = name_of_value(&p.text()[called]);
    let mut example = format!("function {returned} {named}{params}{body}");
    if let Some(ty) = of_type {
        example = format!("impl {} {{ {example} }}", p.nth_text(ty));
    }
    let type_start = returns.map_or(name, |ty| ty.start);
    if body.is_empty() && refuse_type_params(p, called, types_open) {
        // That's the one error.
    } else if type_start > start {
        if !is_function_cut_in_two(p, start, type_start) {
            let words = tokens_range(p, start, types.unwrap_or(type_start));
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
    skip_rest(p, called);
}

/// Reads a method at the cursor as TypeScript writes one, `greet(): string`, if one stands there, where
/// only functions do, which are `expected`, and returns whether one did. Its one error writes it as
/// Laros does, with `body` after it, where it has one.
pub(crate) fn parse_method(p: &mut Parser<'_>, expected: NoteId, body: &str) -> bool {
    if open_after_name(p, 0).is_none() {
        return false;
    }
    let name = p.current_range();
    if !(body.is_empty() && refuse_type_params(p, name, None)) {
        let right = decls::header_after_name(p, name) + body;
        let found = quoted(p.quote(name));
        let fix = written_in(NoteId::WriteType, right);
        p.error_at(
            S020::WithAdvice {
                expected,
                found,
                fix,
            },
            name,
        );
    }
    decls::parse_name_def(p);
    skip_rest(p, name);
    true
}

/// Reports the type parameters of the signature called `name`, which has none in Laros, however
/// it's written. They open at byte `open`, or after the name. Returns whether it has some.
fn refuse_type_params(p: &mut Parser<'_>, name: TextRange, open: Option<usize>) -> bool {
    let (start, end) = match open {
        Some(open) => (Some(open), decls::end_of_type_params(p, open)),
        None => {
            let (names, next) = decls::type_params_after(p, name);
            let after = usize::from(name.end());
            ((!names.is_empty()).then_some(after), Some(next.start))
        }
    };
    let (Some(start), Some(end)) = (start, end) else {
        return false;
    };
    let written = &p.text()[start..end];
    let start = end - written.trim_start().len();
    let end = start + written.trim().len();
    p.error_at(
        S101 {
            what: NoteId::TypeParameters,
        },
        range_usize(start, end),
    );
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

/// Skips the rest of the function called `name`, which stands before the cursor: its parameters,
/// what stands between them and its body, and the body, which may start the next line. With no
/// body, it ends where any declaration does.
fn skip_rest(p: &mut Parser<'_>, name: TextRange) {
    let end_of_where = decls::end_of_where(p, name);
    let open = decls::type_params_after(p, name).1.start;
    skip_to(p, open);
    misplaced::skip_brackets(p);
    if p.eat_swallowed_block() {
        return; // `f("x) => {`
    }
    if let Some(end) = end_of_where {
        skip_to(p, end); // Rust starts a line with it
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

/// Takes what stands before byte `at`.
fn skip_to(p: &mut Parser<'_>, at: usize) {
    while !p.at(SyntaxKind::EOF) && p.nth_offset(0) < at {
        p.bump_unit();
    }
}
