//! A declaration's header, and what's read as its body when the `{` after it is missing
//! (Compiler → 10. The front end → The parser → Recovery).
//!
//! A `{` left out is one mistake, however long the body is, so the body is still read as one:
//!
//! - **After words the header can't take**, `record A extends B { … }`: the words are one error
//!   node with one error, and the body is the braces after them.
//! - **After a `=>` or a `=`**, as C#, Dart and Kotlin write a function's: `=> a + b`. It's
//!   [one value](value_as_body).
//! - **On the header's line**, when what follows looks like the body's first item, as in
//!   `color a: "#fff" }`. Where the braces would stand is a guess there, so what the body lacks
//!   is the same slip, and isn't reported again.
//! - **On the lines below**, when they're indented further than the header's. The header then
//!   counts as an opening left unclosed, so the second parse ends the body where the indentation
//!   does (rule 4), or at the `}` it was written with. A string left open on the first of them is
//!   the header's, since it swallowed the header's end.
//!
//! Otherwise the declaration has no body, and the next line starts another item.

use laros_base::TextRange;
use laros_diagnostics::Code;

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::ahead::code_at;
use crate::parser::decls::body::Body;
use crate::parser::decls::dispatch;
use crate::parser::decls::heritage::end_of_heritage;
use crate::parser::decls::script_function::{returned_type, skip_to};
use crate::parser::decls::strings::{skip_string_left_open, string_left_open_at};
use crate::parser::decls::value_as_body;
use crate::parser::{MAX_NESTING_DEPTH, Nest, Parser, expected_found, quoted, stmt, token};

/// A declaration's header, from its first word to its body.
#[derive(Debug)]
pub(super) struct Header {
    /// The word that starts it, `function` or `record`: its line's indentation is what the
    /// body's is measured against.
    word: TextRange,
    /// Its parts broke off: its `(` is missing or never closed, or a part of it stopped at a
    /// token it can't use. A `{` missing after that is the same mistake (Recovery, rule 3).
    broken: bool,
}

/// What a declaration with no `{` after its header lacks.
#[derive(Debug, Clone, Copy)]
pub(super) enum Lacks {
    /// The `{` of its body.
    Brace,
    /// The body of the function named there: the error stands at its name.
    FunctionBody(TextRange),
}

impl Header {
    /// The header that starts at the cursor's word, which it consumes.
    pub(super) fn start(p: &mut Parser<'_>) -> Self {
        let word = p.current_range();
        p.bump();
        Self {
            word,
            broken: false,
        }
    }

    /// Records whether a part of the header ended as it should.
    pub(super) fn part(&mut self, whole: bool) {
        self.broken |= !whole;
    }

    /// Reads the declaration's body: the braces at the cursor, or, without its `{`, one error
    /// and what stands where the body goes.
    pub(super) fn body(self, p: &mut Parser<'_>, body: Body, lacks: Lacks) {
        skip_extra_closes(p);
        let swallowed = pass_string_left_open(p);
        if p.at(SyntaxKind::L_BRACE) {
            body.in_braces(p);
            return;
        }
        p.leave_broken_string();
        if body.is_of_a_type()
            && let Some(end) = end_of_heritage_over_lines(p)
        {
            let said = self.broken || swallowed || p.said_at_cursor();
            refuse_heritage(p, end, said);
            body.in_braces(p);
            return;
        }
        let on_line = !p.current_break_before() && !p.at(SyntaxKind::EOF);
        // A string left open on the next line, like `"x) {`, holds what the header lacks.
        let holds_it = !on_line && self.next_line_is_body(p) && string_left_open_at(p, 0);
        let said = self.broken || swallowed || holds_it || p.said_at_cursor();
        if !said && body.gives_a_value() && value_as_body::at_arrow(p) {
            let returns = body == Body::Code && !self.returns_nothing(p, lacks);
            value_as_body::parse_value_as_body(p, body, returns);
            return;
        }
        let starts_on_line = on_line && body.starts_at_cursor(p);
        if starts_on_line || !on_line || at_junk_end(p) {
            if !said {
                report_missing(p, lacks, starts_on_line);
            }
        } else {
            // The `{` may stand below a string left open, too.
            let found = skip_words_before(p, SyntaxKind::L_BRACE, "{", said);
            pass_string_left_open(p);
            if found || p.at(SyntaxKind::L_BRACE) {
                body.in_braces(p);
                return;
            }
            p.leave_broken_string();
        }
        // One swallowed what ended the header, like the `){` of `"){`, so it's no line of the body,
        // which can only stand below it.
        if !starts_on_line && self.next_line_is_body(p) && skip_string_left_open(p) {
            p.leave_broken_string();
        }
        if starts_on_line || self.next_line_is_body(p) {
            self.open_body(p, body, starts_on_line);
        } else if self.at_lone_close(p) {
            // The close of the body that isn't there.
            let err = p.start();
            p.bump();
            err.complete(p, SyntaxKind::ERROR);
        }
    }

    /// Whether the function that `lacks` a body gives no value: it returns `void` or `never`, or,
    /// with no type written, its body shows none.
    fn returns_nothing(&self, p: &mut Parser<'_>, lacks: Lacks) -> bool {
        let Lacks::FunctionBody(name) = lacks else {
            return false;
        };
        let before_name = range_usize(self.word.end().into(), name.start().into());
        match p.text()[before_name].split_whitespace().last() {
            Some(returned) => matches!(returned, "void" | "never"),
            None => returned_type(p, name) == "void",
        }
    }

    /// Whether the cursor starts a line indented further than the header's, which isn't another
    /// declaration of the file.
    fn next_line_is_body(&self, p: &mut Parser<'_>) -> bool {
        p.current_break_before()
            && !p.at(SyntaxKind::EOF)
            && !p.at(SyntaxKind::R_BRACE)
            && indent_at_cursor(p) > line_indent(p, self.word)
            && !(p.nth(1) == SyntaxKind::NAME && dispatch::decl_word_at(p, 0).is_some())
    }

    /// Reads the body that starts at the cursor with no `{`, and the `}` that closes it if one
    /// does. `on_line` when it starts on the header's line: the missing `{`, or what broke the
    /// header off before it, was reported there, and stands for all the body lacks.
    fn open_body(&self, p: &mut Parser<'_>, body: Body, on_line: bool) {
        let word = usize::from(self.word.start());
        if p.nest.len() >= MAX_NESTING_DEPTH {
            // The first parse gets here in a long file, since there each body without its `{`
            // holds the ones below it.
            p.note_unclosed(word);
            return;
        }
        let depth = p.nest.len();
        let mut open = p.open_entry(body.nest(), self.word);
        if p.indent_recovery.is_some() && open.suspect_indent.is_none() {
            // The first parse read this header as a part of the body above it, so it isn't
            // among the suspects it found. It is one all the same.
            let indent = Some(line_indent(p, self.word));
            open.suspect_indent = indent;
            open.deepest_suspect = open.deepest_suspect.max(indent);
            p.open_suspects += 1;
        }
        p.nest.push(open);
        p.note_unclosed(word);
        // A declaration of several names is wrong with the `{` too.
        let holds_values = body.gives_a_value() || matches!(body, Body::Test | Body::Store);
        let is_said = on_line && !(holds_values && stmt::declares_several(p));
        let ctx = if is_said { p.ctx().quiet() } else { p.ctx() };
        p.with_ctx(ctx, |p| {
            laros_base::maybe_grow(|| {
                body.without_brace(p, |p| {
                    p.at(SyntaxKind::R_BRACE) && self.at_own_close(p, depth)
                });
            });
        });
        while p.nest.len() > depth {
            if let Some(open) = p.nest.pop() {
                p.close_entry(open);
            }
        }
    }

    /// Whether the cursor stands at a `}` alone at the header's own indentation that closes the
    /// body a header without one was to have.
    fn at_lone_close(&self, p: &mut Parser<'_>) -> bool {
        p.at(SyntaxKind::R_BRACE)
            && p.current_break_before()
            && indent_at_cursor(p) == line_indent(p, self.word)
            && self.at_own_close(p, p.nest.len())
    }

    /// Whether the `}` at the cursor closes this header's body, whose `{` is missing, or the
    /// braces around the declaration, the first `depth` openings. One that stands further in than
    /// the line of the braces around it is the body's. Otherwise the closes are counted: with one
    /// to spare, or with more of the list after them, the first is the body's.
    fn at_own_close(&self, p: &mut Parser<'_>, depth: usize) -> bool {
        let braces = p.nest[..depth]
            .iter()
            .filter(|open| matches!(open.nest, Nest::Block | Nest::Map | Nest::Fields));
        let (around, count) = (braces.clone().next_back().copied(), braces.count());
        let Some(around) = around else {
            return true;
        };
        if p.current_break_before() && indent_at_cursor(p) > line_indent(p, around.at) {
            return true;
        }
        let mut closes = 1;
        while closes <= count && p.raw_token(closes).0 == SyntaxKind::R_BRACE {
            closes += 1;
        }
        closes > count || !dispatch::ends_or_starts_item(p, closes)
    }
}

/// Whether a string left open ended the header's line, as in `test "adds {`. It holds the `{` in
/// it, so its error is the one, and the body still stands on the lines below (Recovery, rule 3).
/// With no body there, the `{` is the string's text and nothing more, and the cursor passes it.
fn pass_string_left_open(p: &mut Parser<'_>) -> bool {
    let ended = p.at_broken_string_end();
    if p.at_swallowed_brace() && dispatch::ends_or_starts_item(p, 1) {
        p.bump();
    }
    ended
}

/// Reports what a declaration lacks at the cursor, where its body goes. `inline` when the body's
/// first item stands there, on the header's line: then only its `{` is missing.
fn report_missing(p: &mut Parser<'_>, lacks: Lacks, inline: bool) {
    match lacks {
        Lacks::FunctionBody(name) if !inline => {
            p.error_at(Code::S100, name, [p.quote(name)]);
        }
        Lacks::Brace | Lacks::FunctionBody(_) => p.error_expected(token("{")),
    }
}

/// Takes the words between a header and `next`, written `text`, that belong to neither, up to
/// it, which may start the next line, or the line's end, as one error node. Returns whether `next`
/// stands at the cursor then.
///
/// `next` is missing where this is called, so there's one error whatever stands there: over the
/// words, or at the cursor with none before it, as in `union A;`. The header's own error, if it's
/// `said`, is that one. So is the one of a string left open, which ends the words with its line.
#[must_use]
pub(super) fn skip_words_before(
    p: &mut Parser<'_>,
    next: SyntaxKind,
    text: &str,
    said: bool,
) -> bool {
    let from = p.checkpoint();
    let err = p.start();
    while !(p.at(next)
        || at_junk_end(p)
        || (p.current_break_before() && p.consumed_since(from))
        || string_left_open_at(p, 0))
    {
        p.skip_construct();
    }
    let words = p.span_since(from);
    err.complete_unless_empty(p, SyntaxKind::ERROR);
    if !said {
        if let Some(words) = words {
            let found = quoted(p.quote(words));
            p.error_at(Code::S020, words, expected_found(token(text), found, true));
        } else if !p.at(next) && !string_left_open_at(p, 0) {
            p.error_expected(token(text));
        }
    }
    skip_string_left_open(p);
    p.at(next)
}

/// Where what other languages write after a type's header ends, from the cursor on, when some of it
/// stands below the header's line and a `{` follows it: `: Base⏎ where T : class⏎ {`. On that line
/// alone it's like any other words.
fn end_of_heritage_over_lines(p: &mut Parser<'_>) -> Option<usize> {
    let at = p.nth_offset(0);
    let end = end_of_heritage(p, at)?;
    let is_over_lines = p.current_break_before() || p.text()[at..end].contains('\n');
    (is_over_lines && code_at(p, end).kind == SyntaxKind::L_BRACE).then_some(end)
}

/// Takes what stands before byte `end`, after a header that can't have it, as one error node with
/// one error, unless the header's own is `said`.
fn refuse_heritage(p: &mut Parser<'_>, end: usize, said: bool) {
    let words = range_usize(p.nth_offset(0), end);
    skip_to(p, end);
    if !said {
        let found = quoted(p.quote(words));
        p.error_at(Code::S020, words, expected_found(token("{"), found, true));
    }
}

/// Whether the text a header can't use ends at the cursor: at its item's end, or at a keyword
/// that starts another declaration.
fn at_junk_end(p: &mut Parser<'_>) -> bool {
    matches!(
        p.current(),
        SyntaxKind::EOF
            | SyntaxKind::SEMI
            | SyntaxKind::R_BRACE
            | SyntaxKind::AT
            | SyntaxKind::KW_FUNCTION
            | SyntaxKind::KW_IMPORT
            | SyntaxKind::KW_EXPORT
            | SyntaxKind::KW_EXPOSE
    ) || p.at_enclosing_close_bracket()
}

/// Skips each `)` or `]` after a header's brackets that closes nothing: an extra close is one
/// error of its own, and the text after it is read as if it weren't there (Recovery, rule 2).
pub(super) fn skip_extra_closes(p: &mut Parser<'_>) {
    let at_extra = |p: &mut Parser<'_>| {
        matches!(p.current(), SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET)
            && !p.current_break_before()
            && p.at_stray_close().is_some()
    };
    if !at_extra(p) || p.said_at_cursor() {
        return;
    }
    let err = p.start();
    p.report_stray_close();
    while at_extra(p) {
        p.bump();
    }
    err.complete(p, SyntaxKind::ERROR);
}

/// The width of the indentation of the cursor's line.
fn indent_at_cursor(p: &mut Parser<'_>) -> usize {
    let at = p.current_range();
    line_indent(p, at)
}

/// The width of the indentation of the line `at` starts on: each space and each tab counts one
/// (Recovery, rule 4).
fn line_indent(p: &Parser<'_>, at: TextRange) -> usize {
    p.line_indent_width(at.start().into())
}
