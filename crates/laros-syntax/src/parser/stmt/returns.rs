//! A `return` where none can stand (`S180`): in a body that shows markup, and in an `if`, a `match` or a loop
//! of it (Language specification → Components, pages and layouts → The body, rule 8), or in an `after
//! response` block (Statements → after response, on a server, rule 3). It's one error, and what stands after
//! it is read as the statement it's meant to be.
//!
//! A body shows all of its markup, so what an early `return` skipped would show too once the word is
//! gone. Whether something stands below one is known only when it's read, and the error is replaced then.

use laros_base::TextRange;
use laros_diagnostics::{Code, Message, NoteId, messages::S180};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::cursor::{CodeOf, ErrorId};
use crate::parser::parts::end_of_brackets;
use crate::parser::stmt::{StmtList, at_stmt_start, ends_line, parse_stmt};
use crate::parser::tag_starts::TagStarts;
use crate::parser::{Nest, Parser};

/// A refused `return` with something to show, in no loop.
#[derive(Debug, Clone, Copy)]
pub(in crate::parser) struct EarlyReturn {
    word: TextRange,
    error: ErrorId,
    /// "component", "page" or "layout".
    kind: &'static str,
    /// How many constructs are open around it.
    depth: usize,
}

impl EarlyReturn {
    /// Whether what starts at byte `at` is all that the `return` shows. The quick fix leaves that alone, so
    /// it needn't be a value.
    pub(in crate::parser) fn shows(self, p: &Parser<'_>, at: usize) -> bool {
        let between = p.text().get(self.word.end().into()..at);
        between.is_some_and(|between| matches!(between.trim(), "" | "("))
    }
}

/// The refused `return`s of a list of statements, which skip what stands below them.
#[derive(Debug, Clone, Copy)]
pub(in crate::parser) struct ReturnsAbove {
    list: StmtList,
    /// How many of the parser's [`early_returns`](Parser::early_returns) stand before the list.
    outside: usize,
}

impl ReturnsAbove {
    /// Those of the `list` that starts at the cursor.
    pub(in crate::parser) fn in_list(p: &Parser<'_>, list: StmtList) -> Self {
        Self {
            list,
            outside: p.early_returns.len(),
        }
    }

    /// Reads the statement of the list at the cursor. If it shows something, the errors of the `return`s in
    /// the statements above it say where that goes.
    pub(in crate::parser) fn read_stmt(self, p: &mut Parser<'_>) {
        let above = p.early_returns.len();
        let returns_nothing = p.at(SyntaxKind::KW_RETURN) && nothing_after(p).is_some();
        let stmt = p.node_of(|p| parse_stmt(p, self.list));
        let shows = stmt.is_some_and(|stmt| !shows_nothing(stmt.kind(p)));
        if self.list != StmtList::UiBody || returns_nothing || !shows {
            return;
        }
        let depth = p.nest.len();
        let above: Vec<_> = p.early_returns.drain(self.outside..above).collect();
        for early in above.into_iter().filter(|early| early.depth > depth) {
            p.replace_error(early.error, S180::Early { kind: early.kind }, early.word);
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

/// Runs `read`, which reads an `if` or a `match` that is a value.
pub(in crate::parser) fn in_value<R>(
    p: &mut Parser<'_>,
    read: impl FnOnce(&mut Parser<'_>) -> R,
) -> R {
    let ctx = p.ctx().in_value();
    p.with_ctx(ctx, read)
}

/// Whether no statement of the `list` at the cursor can be a `return`.
pub(super) fn is_refused_in(p: &Parser<'_>, list: StmtList) -> bool {
    let ctx = p.ctx();
    match list {
        StmtList::UiBody => ctx.markup_body().is_some(),
        StmtList::Code => match ctx.code_of() {
            CodeOf::Function => false,
            CodeOf::Body => ctx.is_after_response(),
            CodeOf::While | CodeOf::Value => true,
        },
        StmtList::Insertion => false, // `validate` refuses it
    }
}

/// Whether a `return` stands at the cursor where no statement of the `list` can be one.
pub(super) fn at_refused_return(p: &mut Parser<'_>, list: StmtList) -> bool {
    p.at(SyntaxKind::KW_RETURN) && is_refused_in(p, list)
}

/// Reads the `return` at the cursor, if it can't be a statement of the `list`, and what stands after it,
/// as the statement it's meant to be.
pub(super) fn parse_refused_return(p: &mut Parser<'_>, list: StmtList) -> bool {
    if !at_refused_return(p, list) {
        return false;
    }
    let word = p.current_range();
    let lacks_braces = is_body_without_braces(p);
    let error = report_return(p);
    let nothing = nothing_after(p);
    skip_return(p, nothing.unwrap_or(0));
    if nothing.is_some() || !at_stmt_start(p) {
        return true;
    }
    let value = p.current_range();
    let close = if p.at(SyntaxKind::L_PAREN) {
        end_of_brackets(p, value.start().into())
    } else {
        None
    };
    parse_stmt(p, list);
    let (Some(error), Some(last)) = (error, p.last_token_range()) else {
        return true;
    };
    let mut changes = vec![(
        p.with_blanks_behind(word),
        if lacks_braces { "{ " } else { "" }.to_owned(),
    )];
    let mut end = last.end();
    // `return (<p/>)`: all of it stands in the parentheses.
    if close == Some(usize::from(end)) {
        let semi = p.at(SyntaxKind::SEMI).then(|| p.current_range());
        let close = semi.map_or(last, |semi| last.cover(semi));
        changes.extend([value, close].map(|paren| (paren, String::new())));
        // The `}` comes behind what that takes out: two changes of one quick fix can't overlap.
        end = close.end();
    }
    if lacks_braces {
        changes.push((TextRange::empty(end), " }".to_owned()));
    }
    p.give_edit(error, changes);
    true
}

/// Takes the refused `return` at the cursor out of the way of the value after it, in a branch or an arm
/// without braces of an `if` or a `match` that is a value: `if (a) return "b" else "c"`.
pub(in crate::parser) fn skip_return_before_value(p: &mut Parser<'_>) {
    if at_refused_return(p, StmtList::Code) && !p.ctx().is_after_response() && !ends_return(p, 1) {
        let word = p.current_range();
        if let Some(error) = report_return(p) {
            p.give_edit(error, [(p.with_blanks_behind(word), String::new())]);
        }
        skip_return(p, 0);
    }
}

/// Takes the `return` at the cursor in an error node, with the `more` tokens after it that show nothing.
fn skip_return(p: &mut Parser<'_>, more: usize) {
    let err = p.start();
    for _ in 0..=more {
        p.bump();
    }
    // `return return a` is the same slip.
    while p.at(SyntaxKind::KW_RETURN) && !p.current_break_before() {
        p.bump();
    }
    err.complete(p, SyntaxKind::ERROR);
}

/// Reports the `return` at the cursor, or the word that's read as one. Gives back its error where taking out
/// the word says the same.
pub(super) fn report_return(p: &mut Parser<'_>) -> Option<ErrorId> {
    let (word, from) = (p.current_range(), p.checkpoint());
    let shows_nothing = nothing_after(p).is_some();
    let ctx = p.ctx();
    let kind = match ctx.markup_body() {
        Some(NoteId::APage) => "page",
        Some(NoteId::ALayout) => "layout",
        _ => "component",
    };
    // Another error about the same word stands for it.
    let is_said = p.is_misspelled(word) || p.said_at_cursor();
    let is_in_loop = ctx.loop_header().is_some() || ctx.code_of() == CodeOf::While;
    let mut choice = None;
    let (message, can_go): (Message, bool) = if ctx.is_after_response() {
        if shows_nothing {
            (S180::AfterResponseEarly {}.into(), false)
        } else {
            (S180::AfterResponse {}.into(), true)
        }
    } else if shows_nothing {
        (S180::Nothing { kind }.into(), false)
    } else {
        let sign = choice_behind(p);
        choice = sign.map(|sign| range_usize(sign.start, sign.end));
        match sign.map(|sign| sign.kind) {
            Some(SyntaxKind::QUESTION) => (S180::Choice { kind }.into(), false),
            Some(_) => (S180::Nothing { kind }.into(), false),
            None => (S180::Last { kind }.into(), !is_in_loop),
        }
    };
    p.error_at(message, word);
    p.make_part_of_error(choice);
    if is_said {
        p.repeat_errors_since(from);
        return None;
    }
    let error = p.error_since(from, Code::S180, word).filter(|_| can_go)?;
    // In the markup's own blocks, what else shows isn't a statement, and a value shows nothing by itself.
    let is_value = ctx.code_of() == CodeOf::Value;
    if ctx.markup_body().is_some() && !is_value && p.open_elements.is_empty() {
        p.early_returns.push(EarlyReturn {
            word,
            error,
            kind,
            depth: p.nest.len(),
        });
    }
    Some(error)
}

/// The sign by which the value behind the `return` at the cursor shows one thing or another, as in React:
/// the `?` of `open ? a : b`, or the `&&` in front of markup. It stands in no brackets but those around the
/// whole value.
fn choice_behind(p: &mut Parser<'_>) -> Option<Ahead> {
    let mut tags = TagStarts::after(SyntaxKind::KW_RETURN);
    let mut around = 0_usize;
    let word = p.current_range();
    let mut token = code_at(p, word.end().into());
    while token.kind == SyntaxKind::L_PAREN {
        around += 1;
        tags.pass(token.kind);
        token = code_at(p, token.end);
    }
    loop {
        let next = code_at(p, token.end);
        match token.kind {
            SyntaxKind::QUESTION if p.text()[..token.start].ends_with([' ', '\n']) => {
                return Some(token);
            }
            SyntaxKind::AMP_AMP if matches!(next.kind, SyntaxKind::LT | SyntaxKind::L_PAREN) => {
                let first = if next.kind == SyntaxKind::L_PAREN {
                    code_at(p, next.end)
                } else {
                    next
                };
                if first.kind == SyntaxKind::LT {
                    return Some(token);
                }
            }
            SyntaxKind::R_PAREN if around > 0 => around -= 1,
            SyntaxKind::L_BRACE
            | SyntaxKind::AT_BRACE
            | SyntaxKind::R_BRACE
            | SyntaxKind::R_PAREN
            | SyntaxKind::R_BRACKET
            | SyntaxKind::SEMI
            | SyntaxKind::KW_RETURN
            | SyntaxKind::EOF => return None,
            _ => {}
        }
        let end = p.pass_unit(token, &mut tags);
        token = code_at(p, end);
        if around == 0 && token.starts_another(tags.last()) {
            return None;
        }
    }
}

/// How many tokens after the `return` at the cursor say that it shows nothing: none are needed,
/// `null` is one, and `(null)` is three. `None` where something to show follows it.
fn nothing_after(p: &mut Parser<'_>) -> Option<usize> {
    if ends_return(p, 1) {
        return Some(0);
    }
    let in_parens = usize::from(p.nth(1) == SyntaxKind::L_PAREN);
    let is_nothing = p.nth(1 + in_parens) == SyntaxKind::KW_NULL
        || matches!(p.nth_text(1 + in_parens), "undefined" | "false");
    let last = 1 + 2 * in_parens;
    (is_nothing && ends_return(p, last + 1)).then_some(last)
}

/// Whether a `return` ends before lookahead token `n`.
fn ends_return(p: &mut Parser<'_>, n: usize) -> bool {
    ends_line(p, n) || matches!(p.nth(n), SyntaxKind::KW_ELSE | SyntaxKind::COMMA)
}

/// Whether the statement at the cursor starts the body of an `if` or a `for` that lacks its `{`.
fn is_body_without_braces(p: &mut Parser<'_>) -> bool {
    let word = p.current_range();
    p.nest
        .last()
        .is_some_and(|open| open.nest == Nest::Block && open.at == word)
}
