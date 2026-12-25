//! A `return` in a body that shows markup (Language specification → Components, pages and layouts → The
//! body, rule 8). The markup stands in the body, so the `return` is one error, and what stands after it
//! is read as a statement of the body, as it's meant to be.
//!
//! A body shows all of its markup, so what an early `return` skipped would show too once the word is
//! gone. Whether something stands below one is known only when it's read, and its error then gets the
//! advice that says where that goes. The same goes for the lines of an `after response` block.

use laros_base::TextRange;
use laros_diagnostics::{
    Arg, Code, Message, NoteId,
    messages::{S180, S184},
};

use crate::SyntaxKind;
use crate::parser::ahead::{code_at, end_on_line};
use crate::parser::cursor::{CodeOf, ErrorId, MarkupBody};
use crate::parser::loop_text::{InLaros, list_to_search};
use crate::parser::stmt::choice_in_words::{at_choice_to_return, shows_after};
use crate::parser::stmt::return_in_code::arent_last;
use crate::parser::stmt::returned_choice::if_instead;
use crate::parser::stmt::{
    StmtList, at_stmt_start, ends_line, parse_expr_or_assign_stmt, parse_stmt,
};
use crate::parser::{CompletedMarker, Nest, Parser, note};

/// What an [`EarlyReturn`] is in.
#[derive(Debug, Clone, Copy)]
pub(super) enum EarlyIn {
    /// The body of this: a component, a page or a layout.
    BodyOf(NoteId),
    /// An `after response` block. This says what to do with the word: remove it, or write braces in
    /// its place.
    AfterResponse(&'static str),
}

/// A refused `return` that skipped what stands below it.
#[derive(Debug, Clone, Copy)]
pub(in crate::parser) struct EarlyReturn {
    word: TextRange,
    error: ErrorId,
    stands_in: EarlyIn,
    /// Whether its error says only to remove it.
    is_plain: bool,
    /// How many constructs are open around it.
    depth: usize,
    /// What holds it, once that's read, if something may stand below it.
    held_by: Option<HeldBy>,
}

/// What holds a refused `return` that something may stand below.
#[derive(Debug, Clone, Copy)]
enum HeldBy {
    /// An `if`, whose `else` that belongs in.
    If,
    /// A `for`, or an arm of a `match`.
    Other,
}

impl EarlyReturn {
    /// The one at `word`, whose `error` was just recorded.
    pub(super) const fn after_response(
        p: &Parser<'_>,
        word: TextRange,
        error: ErrorId,
        what_to_do: &'static str,
    ) -> Self {
        Self {
            word,
            error,
            stands_in: EarlyIn::AfterResponse(what_to_do),
            is_plain: false,
            depth: p.nest.len(),
            held_by: None,
        }
    }

    /// What its error says once something stands below it, where that's more than it said.
    fn message_for_below(&self) -> Option<Message> {
        Some(match self.stands_in {
            EarlyIn::BodyOf(what) => {
                let advice = match self.held_by {
                    Some(HeldBy::If) => note(NoteId::PutWhatsBelowInAnElse),
                    Some(HeldBy::Other) => note(NoteId::PutWhatsBelowInItsBranch),
                    None if self.is_plain => remove_return(),
                    None => return None,
                };
                S180 {
                    whose: what,
                    fix: advice,
                }
                .into()
            }
            EarlyIn::AfterResponse(what_to_do) => {
                let advice = match self.held_by? {
                    HeldBy::If => NoteId::PutTheLinesBelowInAnElse,
                    HeldBy::Other => NoteId::PutTheLinesBelowInTheirBranch,
                };
                S184 {
                    fix: advice.with([what_to_do]),
                }
                .into()
            }
        })
    }
}

/// The refused `return`s of a list of statements, which skip what stands below them.
#[derive(Debug, Clone, Copy)]
pub(in crate::parser) struct ReturnsAbove {
    list: StmtList,
    /// Every statement of the list counts as something below: it's an `after response` block's.
    counts_all: bool,
    /// How many of the parser's [`early_returns`](Parser::early_returns) stand before the list.
    outside: usize,
    /// How many of its [`last_returns`](Parser::last_returns) do.
    last_outside: usize,
}

impl ReturnsAbove {
    /// Those of the `list` that starts at the cursor.
    pub(in crate::parser) fn in_list(p: &Parser<'_>, list: StmtList) -> Self {
        let ctx = p.ctx();
        Self {
            list,
            counts_all: ctx.is_after_response() && ctx.code_of() == CodeOf::Body,
            outside: p.early_returns.len(),
            last_outside: p.last_returns.len(),
        }
    }

    /// Reads the statement of the list at the cursor. If it shows something, or does something once the
    /// answer has gone, the `return`s above it get the advice for that.
    pub(in crate::parser) fn read_stmt(self, p: &mut Parser<'_>) {
        arent_last(p, self.last_outside);
        if self.list != StmtList::UiBody && !self.counts_all {
            parse_stmt(p, self.list);
            return;
        }
        let above = p.early_returns.len();
        let returns_nothing = p.at(SyntaxKind::KW_RETURN) && nothing_after(p).is_some();
        let Some(stmt) = p.node_of(|p| parse_stmt(p, self.list)) else {
            return;
        };
        let kind = stmt.kind(p);
        let depth = p.nest.len();
        for early in &mut p.early_returns[above..] {
            if early.depth > depth {
                early.held_by = Some(if kind == SyntaxKind::IF_STMT {
                    HeldBy::If
                } else {
                    HeldBy::Other
                });
            }
        }
        if returns_nothing || (!self.counts_all && shows_nothing(kind)) {
            return;
        }
        let above: Vec<_> = p.early_returns.drain(self.outside..above).collect();
        for early in above {
            if let Some(message) = early.message_for_below() {
                p.replace_error(early.error, message, early.word);
            }
        }
    }
}

/// Whether a statement of `kind` adds nothing to what the body shows.
const fn shows_nothing(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::VALUE_DECL
            | SyntaxKind::REF_DECL
            | SyntaxKind::MOUNT_DECL
            | SyntaxKind::EFFECT_DECL
            | SyntaxKind::FUNCTION_DECL
            | SyntaxKind::ASSIGN_STMT
            | SyntaxKind::AFTER_RESPONSE_STMT
            | SyntaxKind::HEAD_BLOCK
            | SyntaxKind::STYLE_BLOCK
    )
}

/// Reads what stands after a `return` that's skipped. Returns the statement.
pub(super) fn parse_returned(p: &mut Parser<'_>, list: StmtList) -> Option<CompletedMarker> {
    let at = p.current_token_start();
    let is_value = is_if_with_a_value(p, at) || at_choice_to_return(p);
    p.node_of(|p| {
        if is_value {
            parse_expr_or_assign_stmt(p, list);
        } else {
            parse_stmt(p, list);
        }
    })
}

/// Reads the `return` at the cursor, among the statements of a `list` that shows markup, and what stands
/// after it, as the statement it's meant to be.
pub(super) fn parse_return_of_markup(p: &mut Parser<'_>, list: StmtList) {
    let (word, before) = (p.current_range(), p.checkpoint());
    let lacks_braces = is_body_without_braces(p);
    report_return(p);
    let error = p.error_since(before, Code::S180, word);
    let shows_nothing = nothing_after(p);
    if !skip_return(p, shows_nothing) {
        return;
    }
    let Some((value, error)) = parse_returned(p, list).zip(error) else {
        return;
    };
    let Some(instead) = if_instead(p, value, error) else {
        return;
    };
    p.make_part_of_error(instead.parts);
    let ctx = p.ctx();
    let Some(MarkupBody::Of(what)) = ctx.markup_body() else {
        return;
    };
    let early = p.early_returns.last_mut();
    let early = early.filter(|early| early.error == error);
    let advice = match instead.written {
        // It's a `return null`, which skips nothing that would show.
        None => {
            if early.is_some() {
                p.early_returns.pop();
            }
            note(NoteId::PutTheMarkupInAnIf)
        }
        // A loop shows more than its first item, whatever the `if` is.
        Some(_) if ctx.loop_header().is_some() => return,
        Some(written) => {
            if let Some(early) = early {
                early.is_plain = false;
            }
            write_the_if(&written, lacks_braces)
        }
    };
    p.replace_error(
        error,
        S180 {
            whose: what,
            fix: advice,
        },
        word,
    );
}

/// The advice to write the `if` that shows the same, in braces where the `return` lacks them.
fn write_the_if(written: &InLaros, lacks_braces: bool) -> Arg {
    let line = if lacks_braces {
        format!("{{ {} }}", written.code)
    } else {
        written.code.clone()
    };
    written.with_texts(&line, NoteId::WriteTheIf, NoteId::WriteTheIfOrInAText)
}

/// Takes the `return` at the cursor in an error node, with the tokens after it that show `nothing`.
/// Returns whether a statement follows them.
pub(super) fn skip_return(p: &mut Parser<'_>, nothing: Option<usize>) -> bool {
    let err = p.start();
    p.bump(); // `return`
    for _ in 0..nothing.unwrap_or(0) {
        p.bump();
    }
    // `return return a` is the same slip.
    while p.at(SyntaxKind::KW_RETURN) && !p.current_break_before() {
        p.bump();
    }
    err.complete(p, SyntaxKind::ERROR);
    nothing.is_none() && at_stmt_start(p)
}

/// Reports the `return` at the cursor, or the word that's read as one.
pub(super) fn report_return(p: &mut Parser<'_>) {
    let word = p.current_range();
    let is_said = p.is_misspelled(word) || p.said_at_cursor();
    let Some(MarkupBody::Of(what)) = p.ctx().markup_body().filter(|_| !is_said) else {
        report_said_return(p);
        return;
    };
    if nothing_after(p).is_some() {
        let advice = note(NoteId::PutTheMarkupInAnIf);
        p.error_at(
            S180 {
                whose: what,
                fix: advice,
            },
            word,
        );
        return;
    }
    let more = if let Some(header) = p.ctx().loop_header() {
        Some(find_the_item(p, header))
    } else if is_body_without_braces(p) {
        Some(note(NoteId::RemoveReturnAndAddBraces))
    } else {
        advice_for_choice(p).map(note)
    };
    let is_plain = more.is_none();
    let message = S180 {
        whose: what,
        fix: more.unwrap_or_else(remove_return),
    };
    let before = p.checkpoint();
    // In the markup's own blocks, what else shows isn't a statement.
    let is_in_element = !p.open_elements.is_empty();
    if is_plain && !is_in_element && at_markup(p, 1) {
        p.error_with_fix(message, word, "");
    } else {
        p.error_at(message, word);
    }
    let error = p.error_since(before, Code::S180, word);
    if let Some(error) = error.filter(|_| !is_in_element) {
        p.early_returns.push(EarlyReturn {
            word,
            error,
            stands_in: EarlyIn::BodyOf(what),
            is_plain,
            depth: p.nest.len(),
            held_by: None,
        });
    }
}

/// Reports the `return` at the cursor for which another error stands: one about the same word, or the
/// one over the header of a component written as in React.
pub(super) fn report_said_return(p: &mut Parser<'_>) {
    let what = match p.ctx().markup_body() {
        Some(MarkupBody::Of(what)) => what,
        Some(MarkupBody::AsInReact) | None => NoteId::AComponent,
    };
    let from = p.checkpoint();
    p.error_here(S180 {
        whose: what,
        fix: remove_return(),
    });
    p.repeat_errors_since(from);
}

pub(super) fn remove_return() -> Arg {
    Arg::Note(NoteId::RemoveIt, [Arg::Text("return".into())].into())
}

/// The advice for a `return` in the loop whose `header` that is: React shows the first item that gets
/// there, and without the word every item shows.
fn find_the_item(p: &mut Parser<'_>, header: TextRange) -> Arg {
    let list = list_to_search(p, header.into());
    let list = list.unwrap_or_else(|| "items".to_owned());
    Arg::Note(
        NoteId::RemoveReturnOrFindTheItem,
        [Arg::Text(list.into())].into(),
    )
}

/// The advice for a `return` at the cursor whose value chooses what to show, as in React: `a && <p>…`,
/// `a ? <p>… : <p>…` and `if (a) <p>… else <p>…`. In a body, a block does that. Once the value is
/// read, [`if_instead`] writes the whole `if` for the last two, and for a test in the words of another
/// language.
fn advice_for_choice(p: &mut Parser<'_>) -> Option<NoteId> {
    if at_markup(p, 1) {
        return None;
    }
    let start = usize::from(p.current_range().end());
    if is_if_with_a_value(p, start) {
        return Some(NoteId::RemoveReturnAndAddBraces);
    }
    if shows_after(p, start, &[SyntaxKind::AMP_AMP]) {
        Some(NoteId::PutTheMarkupInAnIf)
    } else if shows_after(
        p,
        start,
        &[SyntaxKind::QUESTION, SyntaxKind::QUESTION_QUESTION],
    ) {
        Some(NoteId::RemoveReturnAndAddBraces)
    } else {
        None
    }
}

/// Whether an `if` stands at byte `at` whose header has a value after it in place of a block.
fn is_if_with_a_value(p: &mut Parser<'_>, at: usize) -> bool {
    let word = code_at(p, at);
    let open = code_at(p, word.end);
    if word.kind != SyntaxKind::KW_IF || open.kind != SyntaxKind::L_PAREN {
        return false;
    }
    let end = end_on_line(p, open.end);
    let close = code_at(p, end);
    close.kind == SyntaxKind::R_PAREN && code_at(p, close.end).kind != SyntaxKind::L_BRACE
}

/// How many tokens after the `return` at the cursor say that it shows nothing: none are needed,
/// `null` is one, and `(null)` is three. `None` where something to show follows it.
pub(super) fn nothing_after(p: &mut Parser<'_>) -> Option<usize> {
    if ends_return(p, 1) {
        return Some(0);
    }
    let in_parens = p.nth(1) == SyntaxKind::L_PAREN;
    let word = if in_parens { 2 } else { 1 };
    let is_nothing =
        p.nth(word) == SyntaxKind::KW_NULL || matches!(p.nth_text(word), "undefined" | "false");
    let last = if in_parens { 3 } else { 1 };
    let is_closed = !in_parens || p.nth(last) == SyntaxKind::R_PAREN;
    (is_nothing && is_closed && ends_return(p, last + 1)).then_some(last)
}

/// Whether a `return` ends before lookahead token `n`.
pub(super) fn ends_return(p: &mut Parser<'_>, n: usize) -> bool {
    ends_line(p, n) || matches!(p.nth(n), SyntaxKind::KW_ELSE | SyntaxKind::COMMA)
}

/// Whether the statement at the cursor starts the body of an `if` or a `for` that lacks its `{`.
pub(super) fn is_body_without_braces(p: &mut Parser<'_>) -> bool {
    let word = p.current_range();
    p.nest
        .last()
        .is_some_and(|open| open.nest == Nest::Block && open.at == word)
}

/// Whether a tag, or one in parentheses, stands at lookahead token `n`.
pub(super) fn at_markup(p: &mut Parser<'_>, n: usize) -> bool {
    p.is_tag_start(n) || (p.nth(n) == SyntaxKind::L_PAREN && p.is_tag_start(n + 1))
}
