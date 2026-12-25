//! Statements below an arm that aren't in its braces, or behind its `;`:
//!
//! ```text
//! Paid => save()
//!   close()
//! ```
//!
//! **An arm without braces ends at its line's end** (Language specification → Patterns → Arms, rule 3),
//! and a `match` holds nothing but arms. So what follows is the next arm, or it was meant to be this
//! one's: a call, an assignment, or a word that only a statement starts with is no pattern. That's one
//! mistake, however many statements there are, and its error writes all of them in the arm's braces.
//!
//! **What may be a pattern is one**, `Sent` and `Sent(by)` included, since its `=>` may still be to come.

use laros_base::TextRange;
use laros_diagnostics::{
    NoteId,
    messages::{S020, S147},
};

use crate::SyntaxKind;
use crate::parser::expr::arms::{arm_starts_at, directly_in_arms};
use crate::parser::expr::assign_ops::at_assign_op;
use crate::parser::expr::code_to_write::{LEFT_OUT, code_since, on_its_line};
use crate::parser::expr::foreign_arms;
use crate::parser::expr::foreign_infix::write_instead;
use crate::parser::foreign::at_colon_eq;
use crate::parser::lines::first_line_of;
use crate::parser::stmt::{self, StmtList};
use crate::parser::{Checkpoint, Parser, quoted};

/// The statements read behind an arm, which its braces should hold.
#[derive(Debug)]
pub(super) struct RestOfArm {
    /// The first line of them.
    first: TextRange,
    /// All that the arm holds, in braces.
    pub(super) in_braces: String,
    /// The arm has braces already.
    has_braces: bool,
}

impl RestOfArm {
    /// Reads the statements at the cursor as one error node, if any stand there that belong to the arm
    /// whose value or block was read since `held`.
    pub(super) fn read(p: &mut Parser<'_>, held: Checkpoint, list: StmtList) -> Option<Self> {
        if !at_statement_behind(p, list) {
            return None;
        }
        let text = p.span_since(held).map(|held| &p.text()[held]);
        let has_braces = text.is_some_and(|text| text.starts_with('{'));
        let mut statements = Vec::new();
        let code = code_since(p, held).unwrap_or_else(|| LEFT_OUT.to_owned());
        if has_braces {
            let inside = code
                .strip_prefix('{')
                .and_then(|code| code.strip_suffix('}'));
            let inside = inside.unwrap_or(LEFT_OUT).trim();
            statements.extend((!inside.is_empty()).then(|| inside.to_owned()));
        } else {
            statements.push(code);
        }

        let rest = p.start();
        let mut first = None;
        while at_statement_behind(p, list) {
            p.eat(SyntaxKind::SEMI);
            let before = p.checkpoint();
            stmt::parse_stmt(p, list);
            let Some(read) = p.span_since(before) else {
                break;
            };
            first.get_or_insert(first_line_of(p.text(), read));
            statements.push(code_since(p, before).unwrap_or_else(|| LEFT_OUT.to_owned()));
            if !p.current_break_before() && !p.at(SyntaxKind::SEMI) {
                p.recover_rest_of_statement();
            }
        }
        rest.complete(p, SyntaxKind::ERROR);
        Some(Self {
            first: first?,
            in_braces: format!("{{ {} }}", statements.join("; ")),
            has_braces,
        })
    }

    /// Reports the statements behind the arm whose pattern and `=>` stand in `head`.
    pub(super) fn report(&self, p: &mut Parser<'_>, head: Option<TextRange>) {
        let head = head.and_then(|head| on_its_line(p, head));
        let arm = match head {
            Some(head) => format!("{head} {}", self.in_braces),
            None => format!("{LEFT_OUT} => {}", self.in_braces),
        };
        let found = p.quote(self.first);
        let advice = write_instead(&arm);
        if self.has_braces {
            p.error_at(
                S020 {
                    expected: NoteId::APattern,
                    found: quoted(found),
                    fix: advice,
                },
                self.first,
            );
        } else {
            p.error_at(S147 { found, fix: advice }, self.first);
        }
    }
}

/// Whether a statement stands at the cursor that can only belong to the arm read last: on a line below
/// it, or behind its `;`.
///
/// Where the `{` of the arms is missing, what follows them may be the statement after the `match`. Where
/// their `}` is, the text of the arms [ends](crate::parser::indent) at the first line below them that's
/// indented as the `match` is, so a line may stand further left than its arm and still be the arm's.
fn at_statement_behind(p: &mut Parser<'_>, list: StmtList) -> bool {
    let n = usize::from(p.at(SyntaxKind::SEMI));
    let in_open_braces = directly_in_arms(p)
        && p.nest
            .last()
            .is_some_and(|open| p.text()[open.at].starts_with('{'));
    if !in_open_braces || !(n == 1 || p.current_break_before()) {
        return false;
    }
    let shows_markup = n == 0 && list == StmtList::UiBody && p.at_tag_start();
    (shows_markup || starts_statement(p, n))
        && !arm_starts_at(p, n)
        && !foreign_arms::starts_at(p, n)
}

/// Whether a statement stands at lookahead token `n` that starts like no pattern.
fn starts_statement(p: &mut Parser<'_>, n: usize) -> bool {
    if matches!(
        p.nth(n),
        SyntaxKind::KW_IF
            | SyntaxKind::KW_FOR
            | SyntaxKind::KW_WHILE
            | SyntaxKind::KW_MATCH
            | SyntaxKind::KW_RETURN
            | SyntaxKind::KW_BREAK
            | SyntaxKind::KW_CONTINUE
            | SyntaxKind::KW_MUT
            | SyntaxKind::KW_AWAIT
    ) {
        return true;
    }
    if let Some(name) = p.scan_type_lookahead(n)
        && p.nth(name) == SyntaxKind::NAME
        && !p.nth_break_before(name)
        && p.nth(name + 1) == SyntaxKind::EQ
    {
        return true;
    }
    starts_call_or_assignment(p, n)
}

/// Whether a path of names stands at lookahead token `n` that's called, has an index, or is assigned to.
/// One that ends in a case's name is a pattern: `Sent(by)`, or `Sent = 1` with a `=` for its `=>`.
fn starts_call_or_assignment(p: &mut Parser<'_>, n: usize) -> bool {
    let mut at = n;
    while p.nth(at) == SyntaxKind::NAME {
        let is_case = p.nth_text(at).starts_with(|c: char| c.is_ascii_uppercase());
        at += 1;
        if p.nth_break_before(at) {
            return false;
        }
        match p.nth(at) {
            SyntaxKind::DOT | SyntaxKind::QUESTION_DOT => at += 1,
            SyntaxKind::L_PAREN => return !is_case,
            SyntaxKind::L_BRACKET
            | SyntaxKind::REFUSED_PLUS_PLUS
            | SyntaxKind::REFUSED_MINUS_MINUS => return true,
            _ => return !is_case && (at_assign_op(p, at) || at_colon_eq(p, at)),
        }
    }
    false
}
