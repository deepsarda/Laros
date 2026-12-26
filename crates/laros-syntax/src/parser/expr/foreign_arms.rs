//! An arm of a `match` as a `switch` writes it: `case Paid: "x"` and `default: "x"`.
//!
//! **Each is one error**, since an arm of Laros is a pattern, a `=>` and a value (Language specification →
//! Patterns → Grammar). It's an arm in the tree all the same, so the names in it are known, and what a
//! `switch` needs besides is no other mistake: a second label, the `break` at the end, or statements with
//! no braces around them.
//!
//! `case` and `default` are names in Laros, and `default => 1` binds one. So what stands after the word
//! tells.

use laros_diagnostics::words::Place;

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::expr::arm_patterns::{read_labels, starts_pattern};
use crate::parser::expr::arms::{arm_starts_at, parse_rest_of_arm};
use crate::parser::expr::record_map::parse_value_or_block;
use crate::parser::stmt::{self, StmtList};

/// Whether a `case` or a `default` that starts an arm of another language stands at lookahead token `n`.
pub(super) fn word_at(p: &mut Parser<'_>, n: usize) -> bool {
    if p.nth(n) != SyntaxKind::NAME || p.nth_break_before(n + 1) {
        return false;
    }
    match p.nth_text(n) {
        "default" => matches!(p.nth(n + 1), SyntaxKind::COLON | SyntaxKind::MINUS),
        "case" => starts_pattern(p.nth(n + 1)),
        _ => false,
    }
}

/// Reads the arm at the cursor, which starts with [`case` or `default`](word_at). Its blocks hold
/// statements of `list`.
pub(super) fn parse_arm_from_word(p: &mut Parser<'_>, list: StmtList) {
    let arm = p.start();
    let before = p.checkpoint();
    let word = p.current_range();
    p.error_of_word(&p.text()[word], Place::Arm, word);
    read_labels(p);
    if p.at(SyntaxKind::COLON) {
        p.bump_remap(Some(SyntaxKind::FAT_ARROW));
        read_body(p, list);
    } else {
        parse_rest_of_arm(p, before, true, list);
    }
    arm.complete(p, SyntaxKind::MATCH_ARM);
}

/// Reads what stands after a label's `:`, on its line and the lines below, up to the next arm. The tree has
/// a block for it, as Laros needs one there.
fn read_body(p: &mut Parser<'_>, list: StmtList) {
    let has_braces = p.at(SyntaxKind::L_BRACE);
    if has_braces {
        parse_value_or_block(p, list);
    }
    let rest = p.start();
    let mut after_statement = has_braces;
    while !at_end(p, after_statement) {
        let before = p.checkpoint();
        if p.at(SyntaxKind::KW_BREAK) {
            // A `switch` goes on with the next arm without it, and a `match` never does.
            let word = p.start();
            p.bump();
            word.complete(p, SyntaxKind::ERROR);
        } else if !p.eat(SyntaxKind::SEMI) {
            stmt::parse_stmt(p, list);
        }
        after_statement = true;
        if !p.consumed_since(before) {
            break;
        }
        if !p.current_break_before() && !p.at(SyntaxKind::SEMI) && !at_end(p, true) {
            p.recover_rest_of_statement();
        }
    }
    let kind = if has_braces {
        SyntaxKind::ERROR
    } else {
        SyntaxKind::BLOCK
    };
    rest.complete_unless_empty(p, kind);
}

/// Whether nothing more of an arm's body stands at the cursor. On the line of the arm's sign, before
/// anything of the body, another arm can't start.
fn at_end(p: &mut Parser<'_>, after_statement: bool) -> bool {
    let closes = matches!(
        p.current(),
        SyntaxKind::EOF
            | SyntaxKind::R_BRACE
            | SyntaxKind::R_PAREN
            | SyntaxKind::R_BRACKET
            | SyntaxKind::COMMA
    );
    closes
        || p.at_any_closing_tag()
        || ((after_statement || p.current_break_before()) && (arm_starts_at(p, 0) || word_at(p, 0)))
}
