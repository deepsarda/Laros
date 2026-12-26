//! An `if` used as a value, and one after an arm's `=>`, which is a statement or a value by what
//! its branches are (Compiler → 10. The front end → The parser → Where the grammar alone can't
//! choose).
//!
//! Both are read by the one loop of [`Chain::parse`], a chain of `else if`s included, so an `if`
//! reads the same in every place and its length never deepens the Rust stack.

use laros_base::TextRange;
use laros_diagnostics::{
    NoteId,
    messages::{S088, S094},
};

use crate::SyntaxKind;
use crate::parser::cursor::SwallowedElse;
use crate::parser::expr::foreign_arms::at_else_arm;
use crate::parser::expr::record_map::parse_value_or_block;
use crate::parser::expr::{
    ReadValue, expect_after, expect_in, parse_expr, parse_value_or_target, pratt,
};
use crate::parser::stmt::{
    Bodies, Branch, StmtList, Then, WithoutIf, at_else_if_of_value, eat_stray_at, eat_then,
    parse_if_header, read_misspelled_else, stray_at_keyword,
};
use crate::parser::{
    CompletedMarker, HeaderEnd, Marker, Parser, expected_found, quoted, stmt, token,
};

/// `if (cond) a else b`: an `IF_EXPR`. Its branches are values or blocks, and each `else` is an
/// `ELSE_BRANCH`, so no branch can take another's place. One with no `else` is reported by
/// `validate`.
pub(super) fn parse_if_expr(p: &mut Parser<'_>) -> CompletedMarker {
    let chain = stmt::in_value(p, |p| Chain::parse(p, StmtList::Code, parse_expr));
    chain.report_thens(p, Branch::Value);
    chain.first
}

/// An `if` after an arm's `=>`: an `IF_STMT`, the arm's statement, when every branch is a block,
/// an empty `{}` included, and an `IF_EXPR` when any is a value. With no `else` it's an
/// `IF_STMT`, so a branch that is a value lacks its braces.
///
/// The branches decide, so they're read first, as an `if` value's anywhere are. Looking ahead for
/// the `{` after the condition couldn't tell: the condition may be of any length and hold
/// strings, and the `{` may open a map. An `if` with an operator or a member after it is that one's
/// operand, which only a value can be, and so is one that an `else` before it holds.
///
/// A branch's block holds statements of `list`.
pub(super) fn parse_arm_if(p: &mut Parser<'_>, list: StmtList) -> CompletedMarker {
    // A branch that's an assignment without its braces is reported for those.
    let last_outside = p.last_returns.len();
    let chain = Chain::parse(p, list, parse_value_or_target);
    if !chain.has_else {
        stmt::arent_last(p, last_outside);
    }
    let whole = pratt::parse_rest_of_expr(p, chain.first);
    let is_operand = chain.goes_on || !whole.is(chain.first);
    if is_operand || (chain.has_else && chain.value_branch.is_some()) {
        chain.report_thens(p, Branch::Value);
        return whole;
    }
    chain.report_thens(p, Branch::Statement);
    if let Some(branch) = chain.value_branch
        && !chain.thens.iter().any(|then| then.stands_for_braces())
    {
        branch.report_in_a_statement(p, chain.last_if);
    }
    for part in chain.ifs {
        part.restate(p, SyntaxKind::IF_STMT);
    }
    for braces in chain.empty_braces {
        braces.restate(p, SyntaxKind::BLOCK);
    }
    whole
}

/// An `if` with the `else if`s that continue it, read as `IF_EXPR`s.
struct Chain {
    /// The `if` that holds the others.
    first: CompletedMarker,
    ifs: Vec<CompletedMarker>,
    /// The word of the last one.
    last_if: TextRange,
    /// The branches that are an empty `{}`, a map or a block by where they stand.
    empty_braces: Vec<CompletedMarker>,
    /// The first branch that isn't a block.
    value_branch: Option<ValueBranch>,
    /// The last `if` has an `else`.
    has_else: bool,
    /// More of a value stands behind one that an `else` holds, as in `else if (b) { c }.d()`.
    goes_on: bool,
    /// The `then`s of another language after its conditions.
    thens: Vec<Then>,
}

/// A branch that isn't a block.
#[derive(Debug, Clone, Copy)]
enum ValueBranch {
    /// A value with no braces around it: its first token, and where its `{` is missing.
    Bare(TextRange, TextRange),
    /// Braces that hold a map's entries, or fields by name.
    Entries,
    /// One that's missing or holds a mistake, which is reported.
    Broken,
}

impl ValueBranch {
    /// Reports the branch of a statement as an `if` outside an arm has it reported: a value where
    /// a block's `{` goes, and what's left of its line is part of that one error. A map's entries
    /// have their braces, so what the `last_if` lacks is its `else`. Where a one-line hole ends after
    /// the branch, the `else` may stand past it, and the hole has the error.
    fn report_in_a_statement(self, p: &mut Parser<'_>, last_if: TextRange) {
        if p.at_hole_end() {
            return;
        }
        match self {
            Self::Bare(first_token, place) => {
                let found = quoted(p.quote(first_token));
                p.error_at(expected_found(token("{"), found, false), place);
                p.recover_rest_of_statement();
            }
            Self::Entries => {
                p.error_at(
                    S094 {
                        fix: NoteId::LikeAnEmptyElse,
                    },
                    last_if,
                );
            }
            Self::Broken => {}
        }
    }
}

/// The branches of a chain, as they're read.
struct Branches {
    /// What the block of each holds.
    list: StmtList,
    /// Those that are an empty `{}`.
    empty_braces: Vec<CompletedMarker>,
    /// The first that isn't a block.
    value: Option<ValueBranch>,
}

impl Branches {
    /// Reads the branch at the cursor: its braces, or, where none stand, what `read_value` reads.
    fn read(&mut self, p: &mut Parser<'_>, read_value: impl FnOnce(&mut Parser<'_>)) {
        let (first_token, place) = (p.current_range(), p.place_of_missing());
        let before = p.checkpoint();
        let mut entries = false;
        if p.at(SyntaxKind::L_BRACE) {
            let braces = parse_value_or_block(p, self.list);
            match braces.kind(p) {
                SyntaxKind::EMPTY_BRACES_EXPR => return self.empty_braces.push(braces),
                SyntaxKind::BLOCK => return,
                _ => entries = true,
            }
        } else {
            read_value(p);
        }
        let found = match p.span_since(before) {
            Some(_) if p.clean_since(before) => {
                if entries {
                    ValueBranch::Entries
                } else {
                    ValueBranch::Bare(first_token, place)
                }
            }
            _ => ValueBranch::Broken,
        };
        self.value.get_or_insert(found);
    }
}

impl Chain {
    /// Reports the chain's `then`s, once it's known what its branches are.
    fn report_thens(&self, p: &mut Parser<'_>, branch: Branch) {
        for then in &self.thens {
            then.report(p, branch);
        }
    }

    /// Reads the chain at `if`, or at the `@` before it that code refuses. A branch's block holds
    /// statements of `list`, and `read` reads one that is a value. An `else if` may be another
    /// language's word (`elif`), and its one error stands for the rest of its header.
    fn parse(p: &mut Parser<'_>, list: StmtList, read: ReadValue) -> Self {
        let mut bodies = Bodies::of_statement_here(p, list);
        let mut branches = Branches {
            list,
            empty_braces: Vec::new(),
            value: None,
        };
        let mut last_if = p.current_range();
        let mut has_else = false;
        let mut thens = Vec::new();
        // Each `if` that an `else if` continues, with the `ELSE_BRANCH` that holds the next.
        let mut open: Vec<(Marker, Marker)> = Vec::new();
        // The word and the header of an `else if` are in the text of the string left open before
        // it.
        let mut header_swallowed = false;
        let last = loop {
            let if_m = p.start();
            let mut is_said = false;
            let header = if std::mem::take(&mut header_swallowed) {
                HeaderEnd::Closed
            } else {
                eat_stray_at(p);
                last_if = p.current_range();
                let is_own = p.at(SyntaxKind::KW_IF);
                // `f(if: 1)` has no header: the word is an argument's name.
                let has_header = p.nth(1) != SyntaxKind::COLON;
                let header = parse_if_header(p);
                is_said = has_header && (!is_own || header == HeaderEnd::Broken);
                if let Some(then) = eat_then(p, Branch::Value) {
                    thens.push(then);
                    // Even a header with no `)` ends there.
                    HeaderEnd::Closed
                } else {
                    header
                }
            };
            let is_pythons = bodies.parse_after_colon(p, is_said);
            if !is_pythons && header == HeaderEnd::Closed {
                let ctx = p.ctx().before_else(p.nest.len());
                p.with_ctx(ctx, |p| {
                    branches.read(p, |p| {
                        stmt::skip_return_before_value(p);
                        expect_in(p, S088 {}, read);
                    });
                });
            } else if !is_pythons {
                branches.read(p, |_| {});
            }
            if let Some(next) = p.at_swallowed_else() {
                let else_m = p.start();
                if next == SwallowedElse::If {
                    open.push((if_m, else_m));
                    header_swallowed = true;
                    continue;
                }
                has_else = true;
                branches.read(p, |_| {});
                else_m.complete(p, SyntaxKind::ELSE_BRANCH);
                break if_m;
            }
            if at_else_if_of_value(p) {
                open.push((if_m, p.start()));
                continue;
            }
            p.skip_extra_closes(|p, n| p.nth(n) == SyntaxKind::KW_ELSE);
            let is_else_said = read_misspelled_else(p, true);
            if !at_keyword(p, SyntaxKind::KW_ELSE) || at_else_arm(p) {
                break if_m;
            }
            let else_m = p.start();
            eat_stray_at(p);
            p.bump(); // `else`
            if at_keyword(p, SyntaxKind::KW_IF) {
                open.push((if_m, else_m));
                continue;
            }
            if let Some(without_if) = WithoutIf::in_value_at(p) {
                if !is_else_said {
                    without_if.report(p);
                }
                open.push((if_m, else_m));
                continue;
            }
            has_else = true;
            if !bodies.parse_after_colon(p, false) {
                branches.read(p, |p| {
                    stmt::skip_return_before_value(p);
                    expect_after(p, "else", read);
                });
            }
            else_m.complete(p, SyntaxKind::ELSE_BRANCH);
            break if_m;
        };

        let mut first = last.complete(p, SyntaxKind::IF_EXPR);
        let mut ifs = vec![first];
        let mut goes_on = false;
        for (if_m, else_m) in open.into_iter().rev() {
            // An `else` takes a whole value, so an operator after the last branch is part of it.
            let value = pratt::parse_rest_of_expr(p, first);
            goes_on |= !value.is(first);
            else_m.complete(p, SyntaxKind::ELSE_BRANCH);
            first = if_m.complete(p, SyntaxKind::IF_EXPR);
            ifs.push(first);
        }
        Self {
            first,
            ifs,
            last_if,
            empty_braces: branches.empty_braces,
            value_branch: branches.value,
            has_else,
            goes_on,
            thens,
        }
    }
}

/// Whether `keyword` stands at the cursor, or the `@` before it that code refuses (`S034`).
fn at_keyword(p: &mut Parser<'_>, keyword: SyntaxKind) -> bool {
    p.at(keyword) || stray_at_keyword(p) == Some(keyword)
}
