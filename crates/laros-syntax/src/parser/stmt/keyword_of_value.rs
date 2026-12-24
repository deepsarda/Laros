//! A keyword spelled wrong where a value starts, as in `number n = iff (a) { 1 } else { 2 }`, and
//! another language's `switch` there (Language specification → Statements → Statements of other
//! languages).
//!
//! As [where a statement starts](super::misspelled), it's a misspelling only when what follows it is
//! the keyword's: parentheses and a block, or the branches of an `if` without braces. It's one error
//! at the word, which is then read as the keyword. **A name that the file declares or imports is the
//! person's own**: a block after a call of it has the error of any such call.

use crate::SyntaxKind;
use crate::parser::expr::{is_name_of_file, parse_match_expr, parse_match_with_foreign_arms};
use crate::parser::stmt::misspelled::{
    Follow, follows, is_apart_from_next, is_before_arm, may_misspell, nearest, read_as,
};
use crate::parser::stmt::{borrowed, misplaced, parens};
use crate::parser::{CompletedMarker, Parser};

/// The keywords that a value starts with, and what follows each.
const KEYWORDS: [(&str, Follow); 5] = [
    ("if", Follow::Header),
    ("match", Follow::MatchHeader),
    ("every", Follow::Header),
    ("after", Follow::Header),
    ("everyFrame", Follow::FrameHeader),
];

/// Reads the word at the cursor, where a value starts, as the keyword it misspells, with its one
/// error, if only that keyword has what follows it.
pub(crate) fn read_misspelled_keyword_of_value(p: &mut Parser<'_>) {
    let Some(written) = word_before_parens(p) else {
        return;
    };
    // Nearly every other word stops here, before the text after it is read.
    let all = KEYWORDS.map(|(keyword, _)| keyword);
    if !may_misspell(written) || nearest(written, all).is_none() {
        return;
    }
    let has_block = !is_header_before_body(p);
    let mut possible = Vec::new();
    for (keyword, follow) in KEYWORDS {
        if (has_block && follows(p, keyword, follow)) || (keyword == "if" && is_before_branches(p))
        {
            possible.push(keyword);
        }
    }
    if let Some(keyword) = nearest(written, possible)
        && !is_name_of_file(p, written)
    {
        read_as(p, keyword);
    }
}

/// Parses another language's `switch` at the cursor, where a value starts, or a misspelling of it, as
/// the `match` it's meant to be. The error at the word is the one: arms that aren't Laros's, like
/// `case 1: b`, are part of it.
pub(crate) fn parse_switch_of_value(p: &mut Parser<'_>) -> Option<CompletedMarker> {
    let written = word_before_parens(p)?;
    let is_switch = written == "switch" || nearest(written, ["switch"]).is_some();
    if !is_switch
        || is_header_before_body(p)
        || !parens::parens_then_brace(p, 1)
        || is_name_of_file(p, written)
    {
        return None;
    }
    borrowed::report_switch(p)?;
    let has_laros_arms = is_before_arm(p);
    p.read_word_as(0, "match");
    Some(if has_laros_arms {
        parse_match_expr(p)
    } else {
        parse_match_with_foreign_arms(p)
    })
}

/// The name at the cursor, when a `(` follows it on its line.
fn word_before_parens<'a>(p: &mut Parser<'a>) -> Option<&'a str> {
    let is_before = p.at(SyntaxKind::NAME)
        && p.nth(1) == SyntaxKind::L_PAREN
        && !p.nth_break_before(1)
        && is_apart_from_next(p, 0);
    is_before.then(|| p.current_text())
}

/// Whether the cursor stands in a statement's header, where a `{` after a call is that statement's.
fn is_header_before_body(p: &Parser<'_>) -> bool {
    p.in_bare_header() || p.in_header_brackets()
}

/// Whether the branches of an `if` stand behind the parentheses after the word at the cursor, without
/// braces: `iff (a) b else c`. A call may go on with what starts one, so the `else` tells.
fn is_before_branches(p: &mut Parser<'_>) -> bool {
    /// In tokens, a string being one.
    const LONGEST_BRANCH: usize = 32;
    let Some((_, mut tokens)) = parens::close_of(p, 1) else {
        return false;
    };
    let mut open = 0_usize;
    // The `if`s in the branch, each of which has an `else` of its own.
    let mut inner_ifs = 0_usize;
    for read in 0..LONGEST_BRANCH {
        let token = tokens.next(p);
        let starts_branch = misplaced::starts_value(token.kind)
            || matches!(
                token.kind,
                SyntaxKind::STRING_CLOSE
                    | SyntaxKind::L_PAREN
                    | SyntaxKind::L_BRACKET
                    | SyntaxKind::MINUS
                    | SyntaxKind::LT
                    | SyntaxKind::KW_IF
                    | SyntaxKind::KW_MATCH
            );
        if read == 0 && (token.break_before || !starts_branch) {
            return false;
        }
        match token.kind {
            SyntaxKind::KW_ELSE if open == 0 && inner_ifs == 0 => return true,
            SyntaxKind::KW_ELSE if open == 0 => inner_ifs -= 1,
            _ if open == 0 && token.break_before => return false,
            SyntaxKind::KW_IF if open == 0 => inner_ifs += 1,
            SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET | SyntaxKind::L_BRACE => open += 1,
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::R_BRACE if open > 0 => {
                open -= 1;
            }
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::R_BRACE | SyntaxKind::EOF => {
                return false;
            }
            SyntaxKind::COMMA | SyntaxKind::SEMI if open == 0 => return false,
            _ => {}
        }
    }
    false
}
