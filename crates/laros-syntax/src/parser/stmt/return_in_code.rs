//! A `return` in code that has none: that of a body which shows markup, in the block of a `while` or in
//! those of an `if` or a `match` that is a value (Language specification → Components, pages and layouts
//! → The body, rule 8), and an `after response` block (Statements → after response, on a server, rule 3).
//! It's one error, and what stands after it is read as the statement it's meant to be. One among
//! statements that show markup is read by [`returns`](crate::parser::stmt::returns).

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::parser::cursor::{CodeOf, ErrorId, MarkupBody};
use crate::parser::expr::{directly_in_arms, write_instead};
use crate::parser::stmt::StmtList;
use crate::parser::stmt::returns::{
    self, EarlyReturn, at_markup, ends_return, is_body_without_braces, nothing_after,
    parse_returned, remove_return, skip_return,
};
use crate::parser::{Parser, note};

/// Where a `return` stands that can't be a statement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum StandsIn {
    /// Statements that show markup.
    Markup,
    /// The block of a `while`, or of a `for` in an `after response` block.
    Loop,
    /// An `if` or a `match` that is a value.
    Value,
    /// An `after response` block, or a branch in it.
    AfterResponse,
}

/// A refused `return` that stands last in the block of a value, as far as it's read: the value is right
/// once the word is gone. Its error says so, and `laros fix` takes the word out.
#[derive(Debug, Clone, Copy)]
pub(in crate::parser) struct LastReturn {
    word: TextRange,
    error: ErrorId,
    /// Whose body it's in, or `None` in an `after response` block.
    body_of: Option<NoteId>,
}

/// Runs `read`, which reads an `if` or a `match` that is a value.
pub(in crate::parser) fn in_value<R>(
    p: &mut Parser<'_>,
    read: impl FnOnce(&mut Parser<'_>) -> R,
) -> R {
    let ctx = p.ctx().in_value();
    let last_outside = p.last_returns.len();
    let result = p.with_ctx(ctx, read);
    p.last_returns.truncate(last_outside);
    result
}

/// Says of the [`last_returns`](Parser::last_returns) from `from` on that something follows them after
/// all, or that nothing stands in the other case: the value has to be chosen on the block's last line.
pub(in crate::parser) fn arent_last(p: &mut Parser<'_>, from: usize) {
    while p.last_returns.len() > from
        && let Some(last) = p.last_returns.pop()
    {
        let args = args_for(last.body_of, note(NoteId::TheLastLineIsTheValue));
        p.widen_error(last.error, last.word, args);
    }
}

/// What the error for a `return` says: whose body it's in, unless it's an `after response` block, and
/// the advice.
fn args_for(body_of: Option<NoteId>, advice: Arg) -> Vec<Arg> {
    body_of.map(note).into_iter().chain([advice]).collect()
}

/// Whether a `return` stands at the cursor where no statement of the `list` can be one.
pub(super) fn at_refused_return(p: &mut Parser<'_>, list: StmtList) -> bool {
    p.at(SyntaxKind::KW_RETURN) && refused_in(p, list).is_some()
}

/// What the `list` stands in, if no statement of it can be a `return`.
pub(super) fn refused_in(p: &Parser<'_>, list: StmtList) -> Option<StandsIn> {
    let ctx = p.ctx();
    match list {
        StmtList::UiBody => ctx.markup_body().map(|_| StandsIn::Markup),
        StmtList::Code => match ctx.code_of() {
            CodeOf::Function => None,
            CodeOf::Body if !ctx.is_after_response() => None,
            CodeOf::Body if ctx.loop_header().is_none() => Some(StandsIn::AfterResponse),
            CodeOf::Body | CodeOf::While => Some(StandsIn::Loop),
            CodeOf::Value => Some(StandsIn::Value),
        },
        StmtList::Insertion => None, // `validate` refuses it
    }
}

/// Reads the `return` at the cursor, if it can't be a statement of the `list`, and what stands after it,
/// as the statement it's meant to be.
pub(super) fn parse_refused_return(p: &mut Parser<'_>, list: StmtList) -> bool {
    let refused = refused_in(p, list).filter(|_| p.at(SyntaxKind::KW_RETURN));
    let Some(stands_in) = refused else {
        return false;
    };
    if stands_in == StandsIn::Markup {
        returns::parse_return_of_markup(p, list);
        return true;
    }
    report_return(p, stands_in);
    let nothing = nothing_after(p).filter(|&tokens| {
        // `null` is a value like any other in a block that has one.
        tokens == 0 || stands_in != StandsIn::Value
    });
    if skip_return(p, nothing) {
        parse_returned(p, list);
    }
    true
}

/// Takes the refused `return` at the cursor out of the way of the value after it, in a branch or an arm
/// without braces of an `if` or a `match` that is a value: `if (a) return "b" else "c"`.
pub(in crate::parser) fn skip_return_before_value(p: &mut Parser<'_>) {
    let is_refused = p.at(SyntaxKind::KW_RETURN)
        && refused_in(p, StmtList::Code) == Some(StandsIn::Value)
        && !ends_return(p, 1);
    if is_refused {
        report_return(p, StandsIn::Value);
        skip_return(p, Some(0));
    }
}

/// Reports the `return` at the cursor, or the word that's read as one, unless another error stands
/// for it.
pub(super) fn report_return(p: &mut Parser<'_>, stands_in: StandsIn) {
    if stands_in == StandsIn::Markup {
        returns::report_return(p);
        return;
    }
    let word = p.current_range();
    if p.is_misspelled(word) || p.said_at_cursor() {
        p.find_at_token(word);
        return;
    }
    let ctx = p.ctx();
    let body_of = match ctx.markup_body() {
        _ if ctx.is_after_response() => None,
        Some(MarkupBody::Of(what)) => Some(what),
        Some(MarkupBody::AsInReact) | None => {
            p.find_at_token(word);
            return;
        }
    };
    match stands_in {
        StandsIn::Value => report_in_value(p, body_of),
        StandsIn::AfterResponse => report_after_response(p),
        StandsIn::Loop | StandsIn::Markup => {
            let shows = body_of.is_some() && at_markup(p, 1) && !ends_return(p, 1);
            let advice = leave_the_loop(p, shows);
            p.error_at(code_for(body_of), word, args_for(body_of, advice));
        }
    }
}

const fn code_for(body_of: Option<NoteId>) -> Code {
    if body_of.is_some() {
        Code::S180
    } else {
        Code::S184
    }
}

/// Reports the `return` at the cursor, in a block of a value. As the last thing there, the value
/// stands without it.
fn report_in_value(p: &mut Parser<'_>, body_of: Option<NoteId>) {
    let (word, before) = (p.current_range(), p.checkpoint());
    let code = code_for(body_of);
    // Without its braces, an `if` has no value.
    if ends_return(p, 1) || is_body_without_braces(p) {
        let advice = note(NoteId::TheLastLineIsTheValue);
        p.error_at(code, word, args_for(body_of, advice));
        return;
    }
    let args = args_for(body_of, remove_return());
    if body_of.is_some() {
        p.error_with_fix(code, word, args, "");
    } else {
        p.error_at(code, word, args);
    }
    if let Some(error) = p.error_since(before, code, word) {
        p.last_returns.push(LastReturn {
            word,
            error,
            body_of,
        });
    }
}

/// Reports the `return` at the cursor, in an `after response` block and in no loop of it.
fn report_after_response(p: &mut Parser<'_>) {
    let (word, before) = (p.current_range(), p.checkpoint());
    let returns_nothing = nothing_after(p).is_some();
    let lacks_braces = is_body_without_braces(p) || (returns_nothing && directly_in_arms(p));
    let (advice, what_to_do) = match (lacks_braces, returns_nothing) {
        (false, _) => (remove_return(), "Remove `return`"),
        (true, true) => (write_instead("{}"), "Write `{}` instead"),
        (true, false) => (write_instead("{ … }"), "Write `{ … }` instead"),
    };
    p.error_at(Code::S184, word, [advice]);
    if let Some(error) = p.error_since(before, Code::S184, word) {
        let early = EarlyReturn::after_response(p, word, error, what_to_do);
        p.early_returns.push(early);
    }
}

/// The advice to write a `break` for the `return` at the cursor, whose value `shows` or not.
fn leave_the_loop(p: &mut Parser<'_>, shows: bool) -> Arg {
    let advice = if shows {
        NoteId::LeaveTheLoopAndShowBelow
    } else {
        NoteId::LeaveTheLoop
    };
    let has_braces = !is_body_without_braces(p) && !directly_in_arms(p);
    let written = if has_braces { "break" } else { "{ break }" };
    Arg::Note(advice, [Arg::Text(written.into())].into())
}
