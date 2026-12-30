//! The arms of a `match` whose `{` is missing. That's one mistake however many arms there are, and
//! its error stands where the `{` goes, so the arms are still read as the `match`'s, up to the `}` they
//! were written with. The bodies of an `if` and of a loop are [read so too](crate::parser::stmt).

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::expr::arm_commas::ArmCommas;
use crate::parser::expr::arms::{directly_in_arms, is_arm_and_no_statement, parse_match_arm};
use crate::parser::expr::foreign_arms::word_at;
use crate::parser::lines::LineItems;
use crate::parser::stmt::StmtList;

/// Reads the arms at the cursor, straight after a `match`'s header, if one starts there. Their blocks
/// hold statements of `list`.
///
/// Where the `match` is itself an arm's, the arm on the line below may be the next one of those
/// around it. There, only a line indented further than the header's holds one of its own.
pub(super) fn parse_unopened_arms(p: &mut Parser<'_>, list: StmtList) {
    let Some(header) = p.last_token_range() else {
        return;
    };
    let in_an_arm = directly_in_arms(p);
    let goes_on = |p: &mut Parser<'_>| {
        let may_be_own = !in_an_arm || !p.current_break_before() || p.at_deeper_line(header);
        may_be_own && (word_at(p, 0) || is_arm_and_no_statement(p, 0))
    };
    if !goes_on(p) {
        return;
    }
    p.read_unopened(|p| {
        p.arm_lists.push(p.nest.len());
        let mut lines = LineItems::of_cases();
        let mut commas = ArmCommas::default();
        loop {
            let before = p.checkpoint();
            let item = lines.start(p);
            parse_match_arm(p, list);
            lines.finish(p, item);
            if p.at(SyntaxKind::COMMA) {
                commas.take(p);
                lines.separated();
            }
            if !p.consumed_since(before) || !goes_on(p) {
                break;
            }
        }
        p.arm_lists.pop();
        commas.report(p);
    });
}
