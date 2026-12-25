//! An arm of a `match` as another language writes it: `case Paid: "x"` and `default: "x"` of a
//! `switch`, `Paid -> "x"` and `else -> "x"` of Kotlin's `when`, and `Paid: "x"`.
//!
//! **Each is one error, which writes the arm in Laros**: `Paid => "x"`, or `_ => "x"` for what takes
//! any other value (Language specification → Patterns → Grammar). It's an arm in the tree all the
//! same, with its pattern and its value, so the names in it are known, and none of what a `switch`
//! needs besides is another mistake: a second label, the `break` at the end, or statements with no
//! braces around them.
//!
//! A pattern may have a [condition](super::arm_condition) behind it, whatever stands after that.
//!
//! `case` and `default` are names in Laros, and `default => 1` binds one. So what stands after the
//! word tells.

use laros_base::TextRange;
use laros_diagnostics::{
    Arg, NoteId,
    messages::{S020, S159},
};

use crate::SyntaxKind;
use crate::lexer::Mode;
use crate::lexer::refused::StepUse;
use crate::parser::ahead::{Ahead, code_at, token_at};
use crate::parser::expr::arm_condition::{Condition, end_of_condition};
use crate::parser::expr::arm_patterns::{Labels, at_another_pattern, starts_pattern};
use crate::parser::expr::arms::{
    arm_starts_at, directly_in_arms, is_in_pattern, parse_after_arrow, skip_to_arrow,
};
use crate::parser::expr::code_to_write::{LEFT_OUT, code_of, code_since, is_over_lines};
use crate::parser::expr::foreign_infix::write_instead;
use crate::parser::expr::if_expr::parse_arm_if;
use crate::parser::expr::record_map::parse_value_or_block;
use crate::parser::expr::steps::as_all_of;
use crate::parser::parts::end_of_brackets;
use crate::parser::stmt::{self, StmtList};
use crate::parser::{Checkpoint, CompletedMarker, Marker, Parser, quoted, token};

/// The word that an arm of another language starts with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ArmWord {
    /// `case`, before its pattern.
    Case,
    /// Kotlin's `is`, before a type.
    Is,
    /// `default`, for any other value.
    Default,
    /// `else`, the same in Kotlin.
    Else,
}

/// Which part of an arm no arm of Laros has.
#[derive(Debug, Clone, Copy)]
enum Wrong {
    Word(ArmWord, TextRange),
    /// The `:` or the `->` in place of the `=>`.
    Sign(TextRange),
    /// The first `,` between its patterns.
    Comma(TextRange),
    /// The `if` of a condition behind its pattern.
    Condition(TextRange),
}

/// The word of another language's arm at lookahead token `n`.
pub(super) fn word_at(p: &mut Parser<'_>, n: usize) -> Option<ArmWord> {
    match p.nth(n) {
        SyntaxKind::KW_ELSE
            if sign_stands_at(p, n + 1) || p.nth(n + 1) == SyntaxKind::FAT_ARROW =>
        {
            Some(ArmWord::Else)
        }
        // Below a value, `is Admin` may go on with it.
        SyntaxKind::KW_IS if !p.nth_break_before(n + 1) => {
            let pattern = p.nth_offset(n + 1);
            ends_with_sign(p, pattern, true).then_some(ArmWord::Is)
        }
        SyntaxKind::NAME => match p.nth_text(n) {
            "default" if sign_stands_at(p, n + 1) => Some(ArmWord::Default),
            "case" if starts_pattern(p.nth(n + 1)) && !p.nth_break_before(n + 1) => {
                Some(ArmWord::Case)
            }
            _ => None,
        },
        _ => None,
    }
}

/// Whether the `else` at the cursor starts the next arm, behind an `if` that the arm before it holds: an
/// arrow stands after it. One with a `:` may be that `if`'s, written as in Python.
pub(super) fn at_else_arm(p: &mut Parser<'_>) -> bool {
    directly_in_arms(p) && p.nth(1) != SyntaxKind::COLON && word_at(p, 0) == Some(ArmWord::Else)
}

/// Whether a `:` or a `->` stands at lookahead token `n`, on the line of the pattern before it.
pub(super) fn sign_stands_at(p: &mut Parser<'_>, n: usize) -> bool {
    if p.nth_break_before(n) {
        return false;
    }
    let after = match p.nth(n) {
        SyntaxKind::COLON => SyntaxKind::EQ,
        SyntaxKind::MINUS => SyntaxKind::GT,
        _ => return false,
    };
    let touches = p.nth(n + 1) == after && p.nth_is_contiguous_with_prev(n + 1);
    touches == (after == SyntaxKind::GT)
}

/// Whether an arm of another language starts at lookahead token `n`: one of its words, or a pattern
/// with a `:` or a `->` after it on its line.
pub(super) fn starts_at(p: &mut Parser<'_>, n: usize) -> bool {
    if word_at(p, n).is_some() {
        return true;
    }
    let start = p.nth_offset(n);
    ends_with_sign(p, start, false)
}

/// Whether the pattern that starts at byte `start` has a `:` or a `->` after it on its line, or after the
/// patterns that go on behind its `,`. A `=>` tells too where that's `allowed`.
fn ends_with_sign(p: &mut Parser<'_>, start: usize, allowed: bool) -> bool {
    let mut at = start;
    let mut after_comma = false;
    loop {
        let token = code_at(p, at);
        if token.break_before && at != start {
            return false;
        }
        at = match token.kind {
            SyntaxKind::FAT_ARROW => return allowed && at != start,
            _ if is_sign(p, token) => return at != start,
            SyntaxKind::KW_IF => return at != start && end_of_condition(p, token).is_some(),
            // A case's fields. No pattern starts with a `(`.
            SyntaxKind::L_PAREN if at != start => match end_of_brackets(p, token.start) {
                Some(end) => end,
                None => return false,
            },
            SyntaxKind::L_PAREN => return false,
            // Kotlin has its word before each of them: `is A, is B`.
            SyntaxKind::KW_IS if after_comma => token.end,
            SyntaxKind::COMMA if at != start => token.end,
            kind if is_in_pattern(kind) => token.end,
            _ => return false,
        };
        after_comma = token.kind == SyntaxKind::COMMA;
    }
}

/// Whether `token` is the `:` or the first of the `->` that stand for an arm's `=>`.
pub(super) fn is_sign(p: &Parser<'_>, token: Ahead) -> bool {
    let next = token_at(p, Mode::Code, token.end);
    let touches = |kind| next.kind == kind && next.start == token.end;
    match token.kind {
        SyntaxKind::COLON => !touches(SyntaxKind::EQ),
        SyntaxKind::MINUS => touches(SyntaxKind::GT),
        _ => false,
    }
}

/// Reads the arm at the cursor, which starts with `word`. Its blocks hold statements of `list`.
pub(super) fn parse_arm_from_word(p: &mut Parser<'_>, word: ArmWord, list: StmtList) {
    let arm = p.start();
    let before = p.checkpoint();
    let wrong = Wrong::Word(word, p.current_range());
    let labels = Labels::read_from_word(p, word);
    let condition = Condition::read(p);
    let body = Body::read_after_pattern(p, before, list);
    report(p, wrong, &labels, condition.as_ref(), &body);
    arm.complete(p, SyntaxKind::MATCH_ARM);
}

/// Whether something that no arm of Laros has stands at the cursor, straight after an arm's pattern: a
/// [condition](Condition), a [`:` or a `->`](sign_stands_at), or a [`,` before another
/// pattern](at_another_pattern).
pub(super) fn at_rest_of_foreign_arm(p: &mut Parser<'_>) -> bool {
    let start = p.current_token_start();
    let token = code_at(p, start);
    sign_stands_at(p, 0) || at_another_pattern(p) || end_of_condition(p, token).is_some()
}

/// Reads the rest of the arm that began at `arm`, from [what stands after its first
/// pattern](at_rest_of_foreign_arm). `several` is for the node of all its patterns. One that broke is
/// the arm's one mistake.
pub(super) fn parse_after_pattern(
    p: &mut Parser<'_>,
    several: Marker,
    arm: Checkpoint,
    list: StmtList,
) {
    let (labels, comma) = Labels::read_after_first(p, several, arm);
    let broke = !labels.are_right && p.found_mistake_since(arm);
    let condition = Condition::read(p);
    let wrong = match (comma, &condition) {
        (Some(comma), _) => Wrong::Comma(comma),
        (None, Some(condition)) => Wrong::Condition(condition.word),
        (None, None) if p.at(SyntaxKind::COLON) => Wrong::Sign(p.current_range()),
        (None, None) => Wrong::Sign(p.current_range().cover(p.nth_range(1))),
    };
    let body = Body::read_after_pattern(p, arm, list);
    if !broke {
        report(p, wrong, &labels, condition.as_ref(), &body);
    }
}

/// Takes the [`:` or the `->`](sign_stands_at) at the cursor as the `=>` it stands for.
fn bump_sign(p: &mut Parser<'_>) {
    if p.at(SyntaxKind::COLON) {
        p.bump_remap(Some(SyntaxKind::FAT_ARROW));
    } else {
        p.bump_joined(SyntaxKind::FAT_ARROW, 2);
    }
}

/// What an arm holds, as Laros writes it: `None` where that can't be shown, or where there's nothing.
#[derive(Debug, Default)]
struct Body(Option<String>);

impl Body {
    /// Reads the arm that began at `arm`, from its `=>`, or the `:` or the `->` in place of that.
    fn read_after_pattern(p: &mut Parser<'_>, arm: Checkpoint, list: StmtList) -> Self {
        if sign_stands_at(p, 0) {
            bump_sign(p);
            Self::read(p, list)
        } else if skip_to_arrow(p, true) {
            let head = p.span_since(arm);
            Self::read_after_arrow(p, head, arm, list)
        } else {
            Self::default()
        }
    }

    /// Reads what stands after a `=>`, for an arm that began at `arm` and stands in `head` so far.
    fn read_after_arrow(
        p: &mut Parser<'_>,
        head: Option<TextRange>,
        arm: Checkpoint,
        list: StmtList,
    ) -> Self {
        let before = p.checkpoint();
        let rest = parse_after_arrow(p, head, arm, list);
        Self(rest.map_or_else(|| code_since(p, before), |rest| Some(rest.in_braces)))
    }

    /// Reads what stands after a `:` or a `->`, on its line and the lines below, up to the next arm. A
    /// value, a block, an `if` and a `for` are the arm's as they stand. Any other statement needs
    /// braces, and so do several, and the tree has a block for them.
    fn read(p: &mut Parser<'_>, list: StmtList) -> Self {
        let from = p.checkpoint();
        let block = p.start();
        let mut span: Option<TextRange> = None;
        let mut count = 0_usize;
        let mut alone = None;
        let mut is_broken_off = false;
        let mut is_cut = false;
        while !at_end(p, 0, count > 0 || is_broken_off) {
            let before = p.checkpoint();
            if p.at(SyntaxKind::KW_BREAK) {
                // A `switch` goes on with the next arm without it, and a `match` never does.
                let word = p.start();
                p.bump();
                word.complete(p, SyntaxKind::ERROR);
                is_broken_off = true;
            } else {
                alone = read_statement(p, list, count == 0);
                count += 1;
                let read = p.span_since(before);
                span = span.map_or(read, |all| read.map(|read| all.cover(read)).or(span));
            }
            if !p.consumed_since(before) {
                break;
            }
            if p.at(SyntaxKind::SEMI) {
                // The last one ends the arm.
                if at_end(p, 1, true) {
                    break;
                }
                p.bump();
            } else if !p.current_break_before() && !at_end(p, 0, true) {
                p.recover_rest_of_statement();
                is_cut = true;
            }
        }
        let alone = alone.filter(|_| count == 1);
        if let Some(node) = alone {
            if node.kind(p) == SyntaxKind::EXPR_STMT {
                as_all_of(p, span, StepUse::Arm);
                node.dissolve(p);
            }
            block.abandon(p);
        } else {
            block.complete_unless_empty(p, SyntaxKind::BLOCK);
        }

        let Some(span) = span else {
            return Self(is_broken_off.then(|| "{ }".to_owned()));
        };
        let code = code_of(p, span, from).filter(|_| !is_cut);
        Self(if alone.is_some() {
            code
        } else {
            let code = code.filter(|_| !is_over_lines(p, span));
            Some(format!("{{ {} }}", code.as_deref().unwrap_or(LEFT_OUT)))
        })
    }
}

/// Reads the statement at the cursor, and gives back its node when it's one that an arm holds without
/// braces around it. Only the arm's `first` can be a block or an `if` that is a value.
fn read_statement(p: &mut Parser<'_>, list: StmtList, first: bool) -> Option<CompletedMarker> {
    match p.current() {
        SyntaxKind::L_BRACE if first => return Some(parse_value_or_block(p, list)),
        SyntaxKind::KW_IF if first => return Some(parse_arm_if(p, list)),
        _ => {}
    }
    let node = p.node_of(|p| stmt::parse_stmt(p, list))?;
    matches!(
        node.kind(p),
        SyntaxKind::EXPR_STMT | SyntaxKind::FOR_STMT | SyntaxKind::IF_STMT
    )
    .then_some(node)
}

/// Whether nothing more of an arm's body stands at lookahead token `n`. On the line of the arm's sign,
/// before anything of the body, another arm can't start.
fn at_end(p: &mut Parser<'_>, n: usize, after_statement: bool) -> bool {
    let closes = matches!(
        p.nth(n),
        SyntaxKind::EOF
            | SyntaxKind::R_BRACE
            | SyntaxKind::R_PAREN
            | SyntaxKind::R_BRACKET
            | SyntaxKind::COMMA
            | SyntaxKind::SEMI
    );
    closes
        || (n == 0 && p.at_any_closing_tag())
        || ((after_statement || p.nth_break_before(n)) && (arm_starts_at(p, n) || starts_at(p, n)))
}

/// Reports what's `wrong` in an arm, and writes it in Laros.
fn report(
    p: &mut Parser<'_>,
    wrong: Wrong,
    labels: &Labels,
    condition: Option<&Condition>,
    body: &Body,
) {
    let body = match condition {
        Some(condition) => condition.as_body(),
        None => body.0.clone().unwrap_or_else(|| LEFT_OUT.to_owned()),
    };
    let arm = format!("{} => {body}", labels.in_laros());
    let advice = write_instead(&arm);
    match wrong {
        Wrong::Word(ArmWord::Case | ArmWord::Default, word) => {
            p.error_at(
                S159 {
                    word: p.quote(word),
                    fix: advice,
                },
                word,
            );
        }
        Wrong::Word(ArmWord::Is | ArmWord::Else, word) => {
            let message = S020 {
                expected: NoteId::APattern,
                found: quoted(p.quote(word)),
                fix: advice,
            };
            p.error_at(message, word);
        }
        Wrong::Condition(word) => {
            let advice = Arg::Note(
                NoteId::WriteTheIfAfterTheArrow,
                [Arg::Text(arm.into())].into(),
            );
            let message = S020 {
                expected: token("=>"),
                found: quoted(p.quote(word)),
                fix: advice,
            };
            p.error_at(message, word);
        }
        Wrong::Sign(found) | Wrong::Comma(found) => {
            let message = S020 {
                expected: token("=>"),
                found: quoted(p.quote(found)),
                fix: advice,
            };
            p.error_at(message, found);
        }
    }
}
