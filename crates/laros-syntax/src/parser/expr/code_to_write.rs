//! Code that was read, as the advice for a mistake around it writes it: on one line, and right. What
//! an error tells to write must have no error of its own once it stands there (Compiler → 12.
//! Diagnostics → How a message's text is put together).
//!
//! **Three things in it aren't copied as they stand.** A comment never reaches a message (the same
//! section, rule 1), and nor does what the mistake around it has too much, as the `( )` of C#'s
//! `new Todo() { … }`. What another language writes some other way is Laros's in the advice already: a
//! string in other quotes, an `and`, and [a whole test](write_form_in_advice) like `a not in list`.

use laros_base::{TextRange, TextSize};
use laros_diagnostics::{Arg, Diagnostic, NoteId, enough_to_show};

use crate::SyntaxKind;
use crate::lexer::{Mode, starts_tag_in_code};
use crate::parser::cursor::NotCopied;
use crate::parser::parts::on_one_line;
use crate::parser::{Checkpoint, CompletedMarker, Parser};

/// Stands for a part that no advice can show, or that nothing is known of.
pub(crate) const LEFT_OUT: &str = "…";

/// The most characters of one part that advice puts together with others, as both sides of `a == b`.
pub(super) const LONGEST_PART: usize = 60;

/// The code in `span`, which was read last, as a part of what an error tells to write. A `…` stands for
/// one that's long, that has no form on one line, or that has a mistake with an error of its own, as
/// `a +` has with nothing after its `+`.
pub(super) fn part_in(p: &Parser<'_>, span: TextRange) -> String {
    let text = &p.text()[span];
    let may_show = enough_to_show(text).len() == text.len();
    let code = may_show.then(|| whole_in(p, span)).flatten();
    let code = code.filter(|code| code.chars().count() <= LONGEST_PART);
    code.unwrap_or_else(|| LEFT_OUT.to_owned())
}

/// [`part_in`] where nothing else of the code stands beside it: a message ends where it's long. `None` where
/// a `…` stands for all of it.
pub(super) fn whole_in(p: &Parser<'_>, span: TextRange) -> Option<String> {
    // An error at a name is about what's missing before it, as the `{` in `if (c) i++`.
    let is_right =
        is_path(&p.text()[span]) || !(p.has_mistake_in_advice(span) || p.breaks_off_at(span.end()));
    is_right.then(|| on_its_line(p, span)).flatten()
}

/// Whether `code` is a name, or a path of fields.
pub(super) fn is_path(code: &str) -> bool {
    code.starts_with(|c: char| c.is_alphabetic() || c == '_')
        && code
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '_' | '.'))
}

/// The code between byte `start` and byte `end` as [`part_in`] shows it, without the blanks around it.
pub(super) fn part_between(p: &Parser<'_>, start: TextSize, end: TextSize) -> String {
    let text = &p.text()[TextRange::new(start, end)];
    let code = text.trim();
    let start = start + TextSize::of(text) - TextSize::of(text.trim_start());
    part_in(p, TextRange::at(start, TextSize::of(code)))
}

/// The code read since `before`. `None` where there's none, or where it has a mistake that it would
/// still have in the advice.
pub(super) fn code_since(p: &Parser<'_>, before: Checkpoint) -> Option<String> {
    code_of(p, p.span_since(before)?, before)
}

/// The code in `span`, a part of what was read since `before`. `None` where it has no form on one line,
/// or where anything read since then has a mistake.
pub(super) fn code_of(p: &Parser<'_>, span: TextRange, before: Checkpoint) -> Option<String> {
    without_mistakes(p, span, p.told_since(before))
}

/// [`code_of`] for `unit`, a token, or a pair of brackets with what they hold: whatever is wrong in it is
/// told of text in it. So a mistake beside it doesn't count.
pub(super) fn code_of_unit(p: &Parser<'_>, unit: TextRange, before: Checkpoint) -> Option<String> {
    let inside = |at: TextRange| at.start() < unit.end() && at.end() > unit.start();
    let told = p.told_since(before).filter(|&(at, _)| inside(at));
    without_mistakes(p, unit, told)
}

/// How many mistakes in code are looked through for one that its advice would have too. No message shows
/// code that has more, and the ones that thousands of brackets hold would be counted for each pair.
const MISTAKES_LOOKED_AT: usize = 300;

/// The code in `span`, which has `mistakes`: `None` where the advice would have one too.
fn without_mistakes<'a>(
    p: &Parser<'_>,
    span: TextRange,
    mut mistakes: impl Iterator<Item = (TextRange, &'a Diagnostic)>,
) -> Option<String> {
    let written = p.not_copied_in(span);
    let has_form = |at: TextRange| written.iter().any(|part| part.is_about(at));
    let is_right = mistakes
        .by_ref()
        .take(MISTAKES_LOOKED_AT)
        .all(|(at, error)| has_form(at) || NotCopied::token(error).is_some());
    if is_right && mistakes.next().is_none() {
        on_its_line(p, span)
    } else {
        None
    }
}

/// The code in `span`, which was read, as the advice for a mistake beside it quotes it. A mistake in it
/// that Laros has no other form for stays there as it's written, and has an error of its own.
pub(in crate::parser) fn quote_code(p: &Parser<'_>, span: TextRange) -> Arg {
    if p.not_copied_in(span).is_empty() {
        p.quote(span)
    } else {
        Arg::Text(code_in(p, span).into())
    }
}

/// [`quote_code`] as a part of more code.
pub(super) fn code_in(p: &Parser<'_>, span: TextRange) -> String {
    on_any_lines(&rewritten(p, span))
}

/// Has all advice that shows the code around `whole`, which was read, show what `in_laros` gives for it:
/// another language's test, which Laros writes in another order. Where it gives nothing, a `…` stands for
/// the `operator` in it.
///
/// So one does in a test that's longer than what a message shows, whose form nobody would see. In a chain
/// of thousands, `a in b in c`, each would hold the form of the one before.
pub(super) fn write_form_in_advice(
    p: &mut Parser<'_>,
    whole: TextRange,
    operator: TextRange,
    in_laros: impl FnOnce(&Parser<'_>) -> Option<String>,
) {
    let text = &p.text()[whole];
    let is_shown = enough_to_show(text).len() == text.len();
    match is_shown.then(|| in_laros(p)).flatten() {
        Some(laros) => p.write_form_in_advice(whole, operator, &laros),
        None => p.write_in_advice(operator, LEFT_OUT),
    }
}

/// Has all other advice show `laros` for the code at `whole`, whose one error is about `mark`. Where that's
/// longer than a message shows, nothing shows all of it.
pub(super) fn write_whole_in_advice(
    p: &mut Parser<'_>,
    whole: TextRange,
    mark: TextRange,
    laros: &str,
) {
    let text = &p.text()[whole];
    if enough_to_show(text).len() == text.len() {
        p.write_form_in_advice(whole, mark, laros);
    }
}

/// The code in `span` as it's written, or its form where it goes on over lines, `f( … )`. `None` where
/// it has none.
pub(super) fn on_its_line(p: &Parser<'_>, span: TextRange) -> Option<String> {
    shown_on_its_line(&rewritten(p, span))
}

/// The number or the string at `span`, one token, as Laros writes it. It may stand ahead of the cursor.
pub(in crate::parser) fn literal_in_laros(p: &Parser<'_>, span: TextRange) -> Option<String> {
    let lexed = p.lex_text(Mode::Code, span.start().into(), Some(span.end().into()));
    let mended: Option<Vec<NotCopied>> = lexed.errors.iter().map(NotCopied::token).collect();
    let instead = mended?.pop().and_then(|token| token.instead);
    Some(instead.unwrap_or_else(|| p.text()[span].to_owned()))
}

/// [`on_its_line`] of code that isn't in the file like this.
pub(in crate::parser) fn shown_on_its_line(code: &str) -> Option<String> {
    let shown = enough_to_show(code);
    if !shown.contains('\n') {
        return Some(shown.to_owned());
    }
    let code = on_one_line(shown);
    (!code.contains('\n') && !opens_in_text(shown)).then_some(code)
}

/// Whether the first bracket of `code` stands in a string, or in an element, as in
/// `<p title="@{a}">`. Nothing there may stand for what it holds, and the string or the element
/// would be left open.
fn opens_in_text(code: &str) -> bool {
    let before = code
        .find(['{', '[', '('])
        .map_or(code, |open| &code[..open]);
    let is_word = |c: char| c.is_alphanumeric() || matches!(c, '_' | ')' | ']');
    let opened = before.match_indices('<').filter(|&(at, _)| {
        // A `<` straight behind a value or a type opens type arguments.
        !before[..at].ends_with(is_word) && starts_tag_in_code(code, at)
    });
    let closed = before.matches("</").count() + before.matches("/>").count();
    let is_in_string = before.replace("\\\"", "").matches('"').count() % 2 == 1;
    is_in_string || opened.count() > closed
}

/// [`shown_on_its_line`], with the lines joined that `code` still has.
pub(super) fn on_any_lines(code: &str) -> String {
    let shown = enough_to_show(code);
    let shown = if opens_in_text(shown) {
        shown.to_owned()
    } else {
        on_one_line(shown)
    };
    let lines: Vec<&str> = shown.lines().map(str::trim).collect();
    lines.join(" ")
}

/// `value` as the advice [quotes](quote_code) it where something goes on with it, like a `.has(…)` behind
/// it: in parentheses, unless it's a single operand. Behind `a ?? b` the `.has(…)` would be of `b` alone.
pub(in crate::parser) fn quote_operand(p: &Parser<'_>, value: CompletedMarker) -> Option<Arg> {
    Some(quote_operand_at(p, value.span(p)?, value.kind(p)))
}

/// [`quote_operand`] of the value of `kind` at `span`.
pub(super) fn quote_operand_at(p: &Parser<'_>, span: TextRange, kind: SyntaxKind) -> Arg {
    let quoted = quote_code(p, span);
    if is_operand(kind) {
        quoted
    } else {
        Arg::Note(NoteId::InParentheses, [quoted].into())
    }
}

/// [`quote_operand_at`] as a part of more code.
pub(super) fn operand_in(p: &Parser<'_>, span: TextRange, kind: SyntaxKind) -> String {
    let code = code_in(p, span);
    if is_operand(kind) {
        code
    } else {
        format!("({code})")
    }
}

/// Whether a `.` behind a node of `kind` goes on with all of it. Behind the `?` of a `TRY_EXPR` it
/// would make a `?.`.
pub(in crate::parser) const fn is_operand(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::PATH_EXPR
            | SyntaxKind::SELF_EXPR
            | SyntaxKind::FIELD_EXPR
            | SyntaxKind::INDEX_EXPR
            | SyntaxKind::CALL_EXPR
            | SyntaxKind::PAREN_EXPR
            | SyntaxKind::LITERAL_EXPR
            | SyntaxKind::NULL_EXPR
            | SyntaxKind::NOTHING_EXPR
            | SyntaxKind::NOT_FOUND_EXPR
            | SyntaxKind::STRING_EXPR
            | SyntaxKind::TAGGED_STRING_EXPR
            | SyntaxKind::LIST_EXPR
            | SyntaxKind::MAP_EXPR
            | SyntaxKind::RECORD_EXPR
            | SyntaxKind::BRACES_EXPR
            | SyntaxKind::EMPTY_BRACES_EXPR
    )
}

/// Whether a value of `kind` needs parentheses for a `!` before it to be of all of it: one with an
/// operator or a word between two values, and an `if … else`, where nobody would see how far the `!`
/// goes. A call, a `( … )` or another `!` needs none: `!done()`.
pub(in crate::parser) const fn needs_parens_behind_not(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::BIN_EXPR
            | SyntaxKind::IS_EXPR
            | SyntaxKind::RATE_EXPR
            | SyntaxKind::IF_EXPR
            | SyntaxKind::LAMBDA_EXPR
    )
}

/// Whether the code in `span` goes on over lines, as far as a message may show it.
pub(super) fn is_over_lines(p: &Parser<'_>, span: TextRange) -> bool {
    enough_to_show(&p.text()[span]).contains('\n')
}

/// The code in `span`, which was read, as far as a message shows it, with what advice [doesn't
/// copy](NotCopied) left out or as Laros writes it.
fn rewritten(p: &Parser<'_>, span: TextRange) -> String {
    let text = p.text();
    let mut code = Written::default();
    let mut at = span.start();
    for part in p.not_copied_in(span) {
        // One in another part goes with that.
        if part.at.start() < at || part.at.end() > span.end() {
            continue;
        }
        code.push(&text[TextRange::new(at, part.at.start())]);
        if code.is_cut {
            break;
        }
        match &part.instead {
            Some(string) => code.push(string),
            None => code.leave_part_out(),
        }
        at = part.at.end();
    }
    code.push(&text[TextRange::new(at, span.end())]);
    if code.after_gap {
        code.text.truncate(code.text.trim_end_matches(BLANKS).len());
    }
    code.text
}

/// Code put together part by part, as far as a message shows it.
#[derive(Debug, Default)]
struct Written {
    text: String,
    /// What stood where it ends was left out.
    after_gap: bool,
    /// It has all that a message shows already.
    is_cut: bool,
}

impl Written {
    fn push(&mut self, part: &str) {
        if self.is_cut || part.is_empty() {
            return;
        }
        let shown = enough_to_show(part);
        let mut next = shown;
        if self.after_gap {
            next = shown.trim_start_matches(BLANKS);
            if next.is_empty() {
                self.text.push(' ');
                return;
            }
            self.after_gap = false;
            self.close_gap(next, next.len() < shown.len());
        }
        self.text.push_str(next);
        self.is_cut =
            shown.len() < part.len() || enough_to_show(&self.text).len() < self.text.len();
    }

    /// Goes on without the comment, or any other part, that stands here in the code.
    const fn leave_part_out(&mut self) {
        self.after_gap = true;
    }

    /// Leaves one blank between what's here and `next` where a part was left out, if one stood beside it,
    /// as `is_blank` says of the side of `next`, and none beside a bracket or before a comma.
    fn close_gap(&mut self, next: &str, is_blank: bool) {
        let end = self.text.trim_end_matches(BLANKS).len();
        let is_blank = is_blank || end < self.text.len();
        self.text.truncate(end);
        let is_word = |c: char| c.is_alphanumeric() || c == '_';
        let joins_words = self.text.ends_with(is_word) && next.starts_with(is_word);
        let is_tight = self.text.is_empty()
            || self.text.ends_with(['(', '['])
            || next.starts_with([')', ']', ',', ';', '.']);
        if joins_words || (is_blank && !is_tight) {
            self.text.push(' ');
        }
    }
}

/// The blanks inside a line.
const BLANKS: [char; 2] = [' ', '\t'];
