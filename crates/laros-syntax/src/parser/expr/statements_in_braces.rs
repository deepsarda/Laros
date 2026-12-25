//! Statements in braces where a value goes: `on:click=@{{ open = true }}`, `list.each({ save() })`, and
//! `{ n = 1 }` as a statement. The braces there are a map's, so nothing in them can run. **A `:` in
//! place of the `=` would take the assignment away without a word**, so that's no advice there.
//!
//! What was meant depends on where the braces stand. An event's attribute and an argument want a
//! function, whose body is that block: `() => { open = true }` (Language specification → Expressions
//! → Lambdas). An argument may be a package's object too, so where that function can't be written out, as
//! the value has a mistake of its own, the advice has both. A statement needs no braces around it
//! (Language specification → Statements → Grammar).
//! Anywhere else, `x = { a = 1 }` may mean a field. No field starts with an `if` or a `return` or has a
//! `count++` for its value, so braces with one of those are a function's there too.

use laros_base::TextRange;
use laros_diagnostics::{
    Arg, Code, Diagnostic, NoteId, enough_to_show,
    messages::{S020, S173},
};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::expr::code_to_write::{code_of, is_over_lines, on_its_line, shown_on_its_line};
use crate::parser::expr::foreign_infix::write_instead;
use crate::parser::expr::statement_signs::{Runs, Sign, runs_at, sign_of_statements};
use crate::parser::parts::{end_of_unit, type_to_write};
use crate::parser::{Checkpoint, CompletedMarker, Parser, note, quoted, stmt, token};

/// Reads the braces at the cursor, if they hold statements: as a block, with one error. In the tree
/// it's a lambda's body where a value goes, so what it does is known, and else it stands in an error
/// node.
pub(super) fn parse_statements_in_braces(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    if !p.at(SyntaxKind::L_BRACE) {
        return None;
    }
    let runs = runs_at(p);
    let start = usize::from(p.current_range().end());
    let first = code_at(p, start);
    let sign = sign_of_statements(p, first, runs)?;
    let from = p.checkpoint();
    let whole = p.start();
    let ctx = p.ctx().outside_condition().outside_statement();
    p.with_ctx(ctx, stmt::parse_block);
    let braces = p.span_since(from);
    let lost = braces
        .filter(|_| runs != Runs::InPlace)
        .and_then(|braces| without_its_loop(p, braces, from));
    if let Some(lost) = lost {
        report_without_its_loop(p, lost, from);
    } else if let Some(braces) = braces
        && (runs == Runs::InPlace || !amend_own_error(p, sign, first, braces, from))
    {
        report(p, sign, runs, braces, from);
    }
    // In a lambda, that `break` would be one more error.
    let kind = if runs == Runs::InPlace || lost.is_some() {
        SyntaxKind::ERROR
    } else {
        SyntaxKind::LAMBDA_EXPR
    };
    Some(whole.complete(p, kind))
}

/// The first `break` or `continue` in `braces`, read since `from`, with no loop around it there. The
/// loops around the braces are none of its: a lambda's edge cuts them off (Language specification →
/// Statements → break and continue).
///
/// `None` too where the statements have mistakes, which are to be put right first. So the braces inside
/// others, which have the same mistake, aren't read again for the ones around them.
fn without_its_loop(p: &mut Parser<'_>, braces: TextRange, from: Checkpoint) -> Option<TextRange> {
    let mut end = usize::from(braces.end());
    if has_only(p, from, Code::S055) {
        // The one error of the braces inside stands for these too, so what's read again has an end.
        end = usize::from(braces.start()) + enough_to_show(&p.text()[braces]).len();
    } else if p.found_mistake_since(from) && !has_only(p, from, Code::S006) {
        return None;
    }
    let mut at = usize::from(braces.start());
    let mut before = SyntaxKind::L_BRACE;
    while at < end {
        let token = code_at(p, at);
        at = match token.kind {
            SyntaxKind::EOF => break,
            SyntaxKind::KW_BREAK | SyntaxKind::KW_CONTINUE if before != SyntaxKind::DOT => {
                return Some(range_usize(token.start, token.end));
            }
            SyntaxKind::KW_FOR | SyntaxKind::KW_WHILE if before != SyntaxKind::DOT => {
                let header = code_at(p, token.end);
                let after = end_of_unit(p, header);
                let body = code_at(p, after);
                if body.kind == SyntaxKind::L_BRACE {
                    end_of_unit(p, body)
                } else {
                    after
                }
            }
            _ => token.end,
        };
        before = token.kind;
    }
    None
}

/// Reports the `break` or the `continue` at `lost`, in statements read since `from`. The lambda that
/// they want would cut it off from its loop, so it's what has to change first. A `++` among them has its
/// error already.
fn report_without_its_loop(p: &mut Parser<'_>, lost: TextRange, from: Checkpoint) {
    if has_only(p, from, Code::S055) {
        return;
    }
    let word = p.quote(lost);
    let advice = Arg::Note(NoteId::ReturnOrMoveIntoTheLoop, [word.clone()].into());
    p.error_at(
        S020 {
            expected: NoteId::AMapEntry,
            found: quoted(word),
            fix: advice,
        },
        lost,
    );
}

/// Writes the lambda in the error that the statements in `braces`, read since `from`, have already,
/// if it's one whose own advice is right only in a lambda: JavaScript's `++`, and another language's
/// statement at the `sign` of them. `first` is the first token in the braces. Returns whether that's the
/// one error they need. In `{ n = i++ }` it isn't: the `++` stands in a value, which no lambda makes right.
fn amend_own_error(
    p: &mut Parser<'_>,
    sign: Sign,
    first: Ahead,
    braces: TextRange,
    from: Checkpoint,
) -> bool {
    let assigns = matches!(sign, Sign::Assignment { .. } | Sign::ColonEq { .. });
    match p.first_mistake_since(from) {
        Some((own, Code::S055)) => {
            let is_right = p.told_since(from).all(|(_, error)| is_step_alone(error));
            let block = is_right.then(|| on_its_line(p, braces)).flatten();
            if block.is_none() && assigns {
                return false;
            }
            let advice = write_instead(&lambda(block.as_deref()));
            p.amend_advice(own, |_| Some(advice));
            true
        }
        Some((_, Code::S159)) => {
            if let Sign::Word(word) = sign
                && let Some(own) = p.error_since(from, Code::S159, word)
            {
                let before = usize::from(word.start()) != first.start;
                let after = has_another_after(p, word);
                p.amend_advice(own, |error| {
                    let Arg::Note(
                        note @ (NoteId::WriteInstead | NoteId::WriteInsteadOrInAText),
                        args,
                    ) = error.message.word("fix")?
                    else {
                        return None;
                    };
                    let [Arg::Text(statement), in_a_text @ ..] = &args[..] else {
                        return None;
                    };
                    let before = if before { "…; " } else { "" };
                    let after = if after { "; …" } else { "" };
                    let block = format!("{{ {before}{statement}{after} }}");
                    let mut args = vec![Arg::Text(lambda(Some(&block)).into())];
                    args.extend_from_slice(in_a_text);
                    Some(Arg::Note(*note, args.into()))
                });
            }
            !assigns
        }
        _ => false,
    }
}

/// Whether `error` is that of a `++` which is a statement, so that it has a form in a block.
fn is_step_alone(error: &Diagnostic) -> bool {
    let is_statement = matches!(
        error.message.word("fix"),
        Some(Arg::Note(NoteId::WriteTheCode, _))
    );
    error.code() == Code::S055 && is_statement
}

/// Whether what was read since `from` has mistakes of `code` and no other.
fn has_only(p: &Parser<'_>, from: Checkpoint, code: Code) -> bool {
    let mut codes = p.mistakes_since(from).peekable();
    codes.peek().is_some() && codes.all(|found| found == code)
}

/// The lambda whose body is `block`, or one that no message can show.
fn lambda(block: Option<&str>) -> String {
    format!("() => {}", block.unwrap_or("{ … }"))
}

/// Whether another statement stands after the one that starts at `word`, in the same braces.
fn has_another_after(p: &mut Parser<'_>, word: TextRange) -> bool {
    let mut token = code_at(p, word.start().into());
    let mut before = SyntaxKind::L_BRACE;
    loop {
        match token.kind {
            SyntaxKind::R_BRACE | SyntaxKind::EOF => return false,
            SyntaxKind::SEMI => {
                return code_at(p, token.end).kind != SyntaxKind::R_BRACE;
            }
            _ if token.starts_another(before) => return true,
            _ => {}
        }
        let end = end_of_unit(p, token);
        before = if end == token.end {
            token.kind
        } else {
            SyntaxKind::R_PAREN // of the brackets it opens
        };
        token = code_at(p, end);
    }
}

/// Reports the statements in `braces`, read since `from`, at the `sign` of them, and writes them as
/// what `runs` says.
fn report(p: &mut Parser<'_>, sign: Sign, runs: Runs, braces: TextRange, from: Checkpoint) {
    let in_place = runs == Runs::InPlace;
    let shown = if in_place { inside(p, braces) } else { braces };
    let code = match sign {
        Sign::ColonEq { op, target } => {
            let value = code_at(p, op.end().into());
            let ty = type_to_write(p, value).text;
            // The statement itself has an error for the `:=`.
            let is_right = p.codes_since(from.errors()).eq([Code::S149]);
            is_right
                .then(|| with_equals(p, shown, op, target, &ty))
                .flatten()
        }
        _ => code_of(p, shown, from),
    };
    let code = if in_place {
        // Over lines, only the first statement would show.
        code.filter(|_| !is_over_lines(p, shown))
    } else {
        Some(lambda(code.as_deref()))
    };
    let no_value = || {
        let fix = code.as_deref().map_or_else(
            || note(NoteId::WriteWithoutTheBraces),
            |code| NoteId::WriteTheCode.with([code]),
        );
        S173::InsideAValue { fix }
    };
    match sign {
        Sign::Assignment { op, name } => {
            let has_own_mistake = p.found_mistake_since(from) && !has_only(p, from, Code::S006);
            let field = name.filter(|_| {
                let is_one = !is_over_lines(p, inside(p, braces));
                runs == Runs::AsArgument && has_own_mistake && is_one
            });
            let mut message = no_value();
            if let Some(name) = field.filter(|&name| !has_another_after(p, name)) {
                let fix = NoteId::AssignInALambdaOrWriteAField.with([p.quote(name)]);
                message = S173::InsideAValue { fix };
            }
            p.error_at(message, op);
        }
        Sign::ColonEq { op, .. } => {
            // The statement's own error is right only where that may stand. This one takes its place,
            // with no edit.
            if let Some(own) = p.error_since(from, Code::S149, op) {
                p.replace_error(own, no_value(), op);
            }
        }
        // Its error is the operator's own.
        Sign::Step => {}
        Sign::AfterCall { .. } | Sign::Word(_) => {
            let (expected, found, place) = match sign {
                Sign::AfterCall { end, next } => (token(":"), next, range_usize(end, end)),
                Sign::Word(word) => {
                    // One that's wrong as a statement too says so first. Wrong quotes the advice writes
                    // right.
                    if p.found_mistake_since(from) && !has_only(p, from, Code::S006) {
                        return;
                    }
                    (note(NoteId::AMapEntry), word, word)
                }
                _ => return,
            };
            let write = code
                .as_deref()
                .map_or_else(|| note(NoteId::WriteWithoutTheBraces), write_instead);
            let quoted = quoted(p.quote(found));
            p.error_said_at(
                S020 {
                    expected,
                    found: quoted,
                    fix: write,
                },
                found,
                place,
            );
        }
    }
}

/// What stands inside `braces`, with no blanks around it.
fn inside(p: &Parser<'_>, braces: TextRange) -> TextRange {
    let text = &p.text()[braces];
    let after_open = text.strip_prefix('{').unwrap_or(text).trim_start();
    let start = usize::from(braces.end()) - after_open.len();
    let held = after_open.strip_suffix('}').unwrap_or(after_open);
    range_usize(start, start + held.trim_end().len())
}

/// The code in `span` with a `=` for the `:=` at `op`, on one line. After a name that declares it, so
/// its type `ty` goes before the `target`.
fn with_equals(
    p: &Parser<'_>,
    span: TextRange,
    op: TextRange,
    target: TextRange,
    ty: &str,
) -> Option<String> {
    let text = |start, end| &p.text()[TextRange::new(start, end)];
    let declared = match text(target.start(), target.end()) {
        name if name.contains(char::is_whitespace) => return None, // `mut n := 2`
        member if member.contains(['.', '[']) => String::new(),
        _ => format!("{ty} "),
    };
    let before = enough_to_show(text(span.start(), target.start()));
    let target = enough_to_show(text(target.start(), op.start()));
    let after = enough_to_show(text(op.end(), span.end()));
    shown_on_its_line(&format!("{before}{declared}{target}={after}"))
}
