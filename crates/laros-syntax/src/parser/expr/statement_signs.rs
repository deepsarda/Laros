//! What shows that braces where a value goes hold statements, and not the entries of a map: a word that
//! only a statement starts with, an assignment, or a call with nothing after it. It's read ahead, up to
//! where the statement ends, so nothing is decided by a fixed number of tokens.

use laros_base::TextRange;

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::expr::brace_scan;
use crate::parser::parts::end_of_unit;
use crate::parser::tag_starts::TagStarts;
use crate::parser::{Nest, Parser, stmt};

/// What braces stand as whose statements may have been meant to run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Runs {
    /// A function, which an event's attribute or a call takes.
    AsFunction,
    /// A value, and nothing says of what kind.
    AsValue,
    /// Statements among those around the braces.
    InPlace,
}

/// What shows that braces hold statements, where an entry would have its `:`.
#[derive(Debug, Clone, Copy)]
pub(super) enum Sign {
    /// The `=` or the `+=` of an assignment.
    Assignment(TextRange),
    /// The `:=` of Go and Python, after its target.
    ColonEq { op: TextRange, target: TextRange },
    /// JavaScript's `++` or `--`, which assigns too.
    Step,
    /// What stands after a call.
    AfterCall(TextRange),
    /// The word that starts a statement which is no value: `if`, `return`, another language's `throw`,
    /// or the `match` whose value nothing takes.
    Word(TextRange),
}

/// What the braces at the cursor stand as.
pub(super) fn runs_at(p: &mut Parser<'_>) -> Runs {
    let before = p.text()[..p.current_token_start()].trim_end();
    let starts_statement =
        p.current_break_before() || before.is_empty() || before.ends_with(['{', '}', ';']);
    if p.in_statement() && starts_statement {
        Runs::InPlace
    } else if is_of_event(before) || is_argument(p, before) {
        Runs::AsFunction
    } else {
        Runs::AsValue
    }
}

/// Whether the text `before` a value ends with the `@{` of an event's attribute, `on:click=@{`, or
/// with that of a component's, `onPick=@{`.
fn is_of_event(before: &str) -> bool {
    let name = before
        .strip_suffix("@{")
        .and_then(|before| before.trim_end().strip_suffix('='))
        .map(str::trim_end)
        .and_then(|before| {
            let is_of_name =
                |c: char| c.is_ascii_alphanumeric() || matches!(c, ':' | '-' | '_' | '.');
            before.rsplit(|c| !is_of_name(c)).next()
        });
    name.and_then(|name| name.strip_prefix("on"))
        .is_some_and(|event| event.starts_with(|c: char| c == ':' || c.is_ascii_uppercase()))
}

/// Whether the value at the cursor, with the text `before` it, is all of an argument so far. The `(`
/// of a call touches what it calls.
fn is_argument(p: &Parser<'_>, before: &str) -> bool {
    let Some(open) = p.nest.last().filter(|open| open.nest == Nest::Paren) else {
        return false;
    };
    let called = &p.text()[..usize::from(open.at.start())];
    let is_call = called.ends_with(|c: char| c.is_ascii_alphanumeric() || "_)]>".contains(c))
        && !called.ends_with("=>");
    is_call && before.ends_with(['(', ',', ':'])
}

/// The word that starts the statement at `first`, a token in the braces at the cursor that starts an
/// item, if it's one that starts no value there. An `if` is a value where its first branch has no braces
/// and there's an `else`, and it may be [a map's key](brace_scan). With a `:` or a `,` behind it, the word
/// itself was meant as a name.
fn word_of_statement(p: &mut Parser<'_>, first: Ahead) -> Option<Sign> {
    let starts_one = match first.kind {
        SyntaxKind::KW_FOR
        | SyntaxKind::KW_WHILE
        | SyntaxKind::KW_RETURN
        | SyntaxKind::KW_BREAK
        | SyntaxKind::KW_CONTINUE => true,
        SyntaxKind::KW_IF => !brace_scan::start_with_if_as_key(p) && !is_value_of_if(p, first),
        SyntaxKind::NAME => starts_borrowed(p, first),
        _ => false,
    };
    let is_name = matches!(
        code_at(p, first.end).kind,
        SyntaxKind::COLON | SyntaxKind::COMMA
    );
    (starts_one && !is_name).then(|| Sign::Word(range_usize(first.start, first.end)))
}

/// Whether a statement that Laros has none of starts at the name `word`: a `throw` or a `delete` with its
/// value on its line, or another [such word](stmt::is_borrowed_word) with its block, after a header or
/// right away.
fn starts_borrowed(p: &mut Parser<'_>, word: Ahead) -> bool {
    let name = &p.text()[word.start..word.end];
    let takes_value = matches!(name, "throw" | "delete");
    if !takes_value && !stmt::is_borrowed_word(name) {
        return false;
    }
    let next = code_at(p, word.end);
    if next.break_before {
        return false;
    }
    if takes_value {
        return matches!(
            next.kind,
            SyntaxKind::NAME | SyntaxKind::STRING_CLOSE | SyntaxKind::STRING_OPEN
        );
    }
    let block = if next.kind == SyntaxKind::L_PAREN {
        let end = end_of_unit(p, next);
        code_at(p, end)
    } else {
        next
    };
    block.kind == SyntaxKind::L_BRACE && !block.break_before
}

/// Whether the `if` at `word` has an `else`, and no braces around what stands before that.
fn is_value_of_if(p: &mut Parser<'_>, word: Ahead) -> bool {
    let condition = code_at(p, word.end);
    let mut at = end_of_unit(p, condition);
    loop {
        let token = code_at(p, at);
        match token.kind {
            SyntaxKind::KW_ELSE => return true,
            SyntaxKind::L_BRACE
            | SyntaxKind::R_BRACE
            | SyntaxKind::R_PAREN
            | SyntaxKind::R_BRACKET
            | SyntaxKind::SEMI
            | SyntaxKind::EOF => return false,
            _ => at = end_of_unit(p, token),
        }
    }
}

/// What shows that the braces at the cursor, which stand as what `runs` says, hold statements. `first` is
/// the first token in them. Where a function is wanted, or the statement that they are, [their first
/// item](sign_of_item) tells. Elsewhere that may be a field or an entry with something missing, so only
/// what's never a part of one tells, wherever it stands.
pub(super) fn sign_of_statements(p: &mut Parser<'_>, first: Ahead, runs: Runs) -> Option<Sign> {
    let mut item = first;
    loop {
        let (sign, end) = sign_of_item(p, item)?;
        let is_statement_only = matches!(sign, Some(Sign::Step | Sign::Word(_)));
        match runs {
            Runs::AsFunction => return sign,
            // What it lacks is said of the statement in them.
            Runs::InPlace => return sign.filter(|_| !is_statement_only),
            Runs::AsValue if is_statement_only => return sign,
            Runs::AsValue => {}
        }
        item = if end.kind == SyntaxKind::SEMI {
            code_at(p, end.end)
        } else {
            end
        };
        if item.kind == SyntaxKind::R_BRACE {
            return None;
        }
    }
}

/// What the item that starts at `first`, in the braces at the cursor, shows of them, with the token that
/// ends it: it starts with [a word that only a statement does](word_of_statement), it assigns, or it's a
/// call or a `match` and nothing else. `None` for a field or an entry, one with something missing too:
/// after any item with no such word, a `,` makes it one, since no statement has one after it.
fn sign_of_item(p: &mut Parser<'_>, first: Ahead) -> Option<(Option<Sign>, Ahead)> {
    if let Some(word) = word_of_statement(p, first) {
        return Some((Some(word), first));
    }
    let may_start = matches!(
        first.kind,
        SyntaxKind::NAME
            | SyntaxKind::KW_AWAIT
            | SyntaxKind::KW_MATCH
            | SyntaxKind::REFUSED_PLUS_PLUS
            | SyntaxKind::REFUSED_MINUS_MINUS
            | SyntaxKind::KW_MUT
            | SyntaxKind::KW_STRING
            | SyntaxKind::KW_NUMBER
            | SyntaxKind::KW_BOOLEAN
    );
    if !may_start {
        return None;
    }
    let mut tags = TagStarts::after(SyntaxKind::L_BRACE);
    let mut assignment = None;
    let mut is_whole = false;
    let mut target_end = first.end;
    let mut token = first;
    loop {
        let range = range_usize(token.start, token.end);
        let before = tags.last();
        let ends = matches!(token.kind, SyntaxKind::R_BRACE | SyntaxKind::SEMI)
            || (token.start != first.start && token.starts_another(before));
        if ends {
            // In `{ a = }` the missing value is the mistake.
            let has_value = before.can_end_statement() || matches!(assignment, Some(Sign::Step));
            if assignment.is_some() && !has_value {
                return None;
            }
            let whole = if first.kind == SyntaxKind::KW_MATCH {
                Sign::Word(range_usize(first.start, first.end))
            } else {
                Sign::AfterCall(range)
            };
            return Some((assignment.or(is_whole.then_some(whole)), token));
        }
        match token.kind {
            SyntaxKind::EQ
            | SyntaxKind::PLUS_EQ
            | SyntaxKind::MINUS_EQ
            | SyntaxKind::STAR_EQ
            | SyntaxKind::SLASH_EQ
            | SyntaxKind::PERCENT_EQ => {
                assignment.get_or_insert(Sign::Assignment(range));
            }
            SyntaxKind::REFUSED_PLUS_PLUS | SyntaxKind::REFUSED_MINUS_MINUS => {
                assignment.get_or_insert(Sign::Step);
            }
            // A `:=`, or a conditional of JavaScript's that's what a variable is given.
            SyntaxKind::COLON if assignment.is_some() => {}
            SyntaxKind::COLON => {
                let equals = code_at(p, token.end);
                if equals.kind != SyntaxKind::EQ || equals.start != token.end {
                    return None;
                }
                assignment = Some(Sign::ColonEq {
                    op: range_usize(token.start, equals.end),
                    target: range_usize(first.start, target_end),
                });
            }
            SyntaxKind::COMMA
            | SyntaxKind::FAT_ARROW
            | SyntaxKind::R_PAREN
            | SyntaxKind::R_BRACKET
            | SyntaxKind::STRING_OPEN
            | SyntaxKind::EOF => return None,
            _ => {}
        }
        is_whole = match token.kind {
            SyntaxKind::L_PAREN => matches!(
                before,
                SyntaxKind::NAME | SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::GT
            ),
            // The arms, behind the header.
            SyntaxKind::L_BRACE => {
                first.kind == SyntaxKind::KW_MATCH && before == SyntaxKind::R_PAREN
            }
            // `save(a)?` passes its error up.
            SyntaxKind::QUESTION => is_whole,
            _ => false,
        };
        target_end = p.pass_unit(token, &mut tags);
        token = code_at(p, target_end);
    }
}
