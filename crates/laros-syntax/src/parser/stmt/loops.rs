//! `for (Type item of list; key item.id) { … }`, whose header `@for` in markup shares.
//!
//! **Laros's own header is read first**, also where its item has no type or is taken apart: its list and
//! its key are read then. Any other one is a single mistake with a fixed text, which a few signs pick
//! ([`parse_other_header`]). Nothing here knows the grammar of another language's loops, or writes what
//! stands in one anew.

use laros_base::TextRange;
use laros_diagnostics::{
    Message,
    messages::{S108, S195},
};

use crate::SyntaxKind;
use crate::parser::foreign::{TypeNames, is_declaring_word, type_at};
use crate::parser::stmt::bodies::{Bodies, BodyOf};
use crate::parser::stmt::parens::close_of;
use crate::parser::stmt::past_parens::skip_rest_of_header;
use crate::parser::stmt::{StmtList, borrowed, control};
use crate::parser::{Checkpoint, HeaderEnd, Missing, Parser, decls, expr};

/// The word that starts a loop.
#[derive(Debug, Clone, Copy)]
pub(crate) struct LoopWord {
    pub(crate) at: TextRange,
    /// Whether the loop shows tags: it needs a `key` then, and the examples have one.
    pub(crate) shows_tags: bool,
    /// Whether an error at the word, like the one of a `foreach`, says it all: the header adds none.
    pub(crate) is_said: bool,
}

/// `for (Type item of list; key item.id) { … }`, in code that produces no markup.
pub(crate) fn parse_for_stmt(p: &mut Parser<'_>) {
    parse_for_stmt_in(p, StmtList::Code);
}

/// `for (Type item of list; key item.id) { … }`, whose body holds statements of `list`.
pub(super) fn parse_for_stmt_in(p: &mut Parser<'_>, list: StmtList) {
    let m = p.start();
    let mut bodies = Bodies::of_statement_here(p, list);
    control::eat_stray_at(p);
    let word = LoopWord {
        at: p.current_range(),
        shows_tags: list == StmtList::UiBody,
        is_said: !p.at(SyntaxKind::KW_FOR),
    };
    if word.is_said {
        borrowed::refuse_word(p);
    } else {
        p.bump();
    }
    let from = p.checkpoint();
    let header = parse_for_header(p, word);
    in_loop_from(p, from, |p| bodies.parse_after(p, header, BodyOf::For));
    m.complete(p, SyntaxKind::FOR_STMT);
}

/// Runs `read`, which reads the body of the loop whose header was read since `from`, as what stands in
/// that loop.
pub(crate) fn in_loop_from(
    p: &mut Parser<'_>,
    from: Checkpoint,
    read: impl FnOnce(&mut Parser<'_>),
) {
    let header = p.span_since(from).or_else(|| p.last_token_range());
    let ctx = p.ctx().in_loop(header);
    p.with_ctx(ctx, read);
}

/// `(Type item of list; key item.id)` after `word`.
pub(crate) fn parse_for_header(p: &mut Parser<'_>, word: LoopWord) -> HeaderEnd {
    match Item::at_cursor(p, word) {
        Some(item) => parse_own_header(p, word, item),
        None => parse_other_header(p, word),
    }
}

/// How the item starts in a header that's read as Laros's own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Item {
    /// Its type, however that's written, and its name, and then the `of`, or an `in` or a `:` in its
    /// place.
    Typed,
    /// Its name alone, or a `let`, `const` or `var` and its name.
    WithoutType,
    /// `[key, value]`, `{ id, title }` or `(item, i)`, also after such a word.
    TakenApart,
}

impl Item {
    fn at_cursor(p: &mut Parser<'_>, word: LoopWord) -> Option<Self> {
        if !p.at(SyntaxKind::L_PAREN) {
            return None;
        }
        let has_word = is_declaring_word(p, 1);
        if !has_word && let Some(ty) = type_at(p, 1, TypeNames::Any) {
            let (name, sign) = (p.nth(ty.end), ty.end + 1);
            let is_name = name == SyntaxKind::NAME || name.is_reserved_keyword();
            let is_wrong_sign =
                p.nth_is_contextual_kw(sign, "in") || p.nth(sign) == SyntaxKind::COLON;
            let has_sign =
                p.nth_is_contextual_kw(sign, "of") || (is_wrong_sign && !word.shows_tags);
            if is_name && has_sign {
                return Some(Self::Typed);
            }
        }
        let first = 1 + usize::from(has_word);
        match p.nth(first) {
            SyntaxKind::L_BRACKET | SyntaxKind::L_BRACE | SyntaxKind::L_PAREN => {
                Some(Self::TakenApart)
            }
            SyntaxKind::NAME if !word.shows_tags && p.nth_is_contextual_kw(first + 1, "of") => {
                Some(Self::WithoutType)
            }
            _ => None,
        }
    }

    /// Reads the item, with the error for what it lacks.
    fn parse(self, p: &mut Parser<'_>, word: LoopWord) {
        if self == Self::Typed {
            let _ = decls::parse_type_of_value(p);
            decls::parse_name_def(p);
            return;
        }
        let err = p.start();
        let first = p.current_range();
        let has_word = is_declaring_word(p, 0);
        if has_word {
            p.bump();
        }
        if self == Self::TakenApart {
            let (open, from) = (p.current(), p.checkpoint());
            p.skip_construct();
            let parts = p.span_since(from).unwrap_or(first);
            let message = word.taken_apart(p, open);
            word.report(p, message, parts);
        } else if has_word {
            let written = &p.text()[first];
            word.report(p, S195::ItemWithConst { word: written }, first);
        } else {
            word.report(p, S195::ItemWithoutAType {}, first);
        }
        err.complete_unless_empty(p, SyntaxKind::ERROR);
        if self == Self::WithoutType {
            decls::parse_name_def(p);
        }
    }
}

impl LoopWord {
    /// Reports what's wrong at `at`, in the header after the word.
    fn report(self, p: &mut Parser<'_>, message: impl Into<Message>, at: TextRange) {
        if self.is_said {
            p.cover(at);
        } else {
            p.error_over(message, at);
        }
    }

    /// The word and its header, which ends at the cursor.
    fn with_header(self, p: &Parser<'_>) -> TextRange {
        p.last_token_range()
            .map_or(self.at, |last| self.at.cover(last))
    }

    /// The text for an item taken apart in brackets that start with `open`.
    fn taken_apart(self, p: &Parser<'_>, open: SyntaxKind) -> Message {
        let word = &p.text()[self.at];
        match (open == SyntaxKind::L_BRACE, self.shows_tags) {
            (true, true) => S108::LoopWithBracesInPageText { word }.into(),
            (true, false) => S108::LoopWithBraces {}.into(),
            (false, true) => S108::LoopWithSquareBracketsInPageText { word }.into(),
            (false, false) => S108::LoopWithSquareBrackets {}.into(),
        }
    }

    /// The text for a header that isn't Laros's own.
    fn other_header(self, p: &Parser<'_>, counts: bool) -> Message {
        let word = &p.text()[self.at];
        match (counts, self.shows_tags) {
            (true, true) => S195::CounterInPageText { word }.into(),
            (true, false) => S195::Counter {}.into(),
            (false, true) => S195::InPageText { word }.into(),
            (false, false) => S195::In {}.into(),
        }
    }
}

/// Reads a header that starts with `item` in its parentheses. Where one that shows tags has no right
/// `key` but something else, and where only its `of` is another word, the whole header is the mistake.
fn parse_own_header(p: &mut Parser<'_>, word: LoopWord, item: Item) -> HeaderEnd {
    let mut wrong_of = None;
    let mut has_wrong_key = false;
    let end = p.paren_header(|p| {
        item.parse(p, word);
        if !p.eat_contextual_kw("of") {
            if !p.at_contextual_kw("in") && !p.at(SyntaxKind::COLON) {
                p.error_expected(Missing::Word("of"));
                return;
            }
            let gap = if p.blank_before_current() { "" } else { " " };
            wrong_of = Some((p.current_range(), format!("{gap}of")));
            let err = p.start();
            p.bump();
            err.complete(p, SyntaxKind::ERROR);
        }
        expr::expect_expr_after(p, "of");
        // `key: x` and `key=x` aren't Laros's own.
        let has_sign = matches!(p.nth(2), SyntaxKind::COLON | SyntaxKind::EQ);
        if p.at(SyntaxKind::SEMI) && p.nth_is_contextual_kw(1, "key") && !has_sign {
            let key = p.start();
            p.bump(); // `;`
            p.bump(); // `key`
            expr::expect_expr_after(p, "key");
            key.complete(p, SyntaxKind::FOR_KEY);
        } else if word.shows_tags {
            let from = p.checkpoint();
            skip_rest_of_header(p);
            has_wrong_key = p.consumed_since(from);
        }
    });
    let whole = word.with_header(p);
    if has_wrong_key {
        let message = word.other_header(p, false);
        word.report(p, message, whole);
    } else if let (Item::Typed, Some((sign, of)), false) = (item, wrong_of, word.is_said) {
        p.error_with_wider_fix(S195::In {}, whole, sign, of);
    }
    end
}

/// Reads a header that isn't Laros's own, up to the `)` of its parentheses or to the block, as one
/// mistake. A `;` before any `of` or `in` says that the loop counts, and so does a header of a test alone,
/// or of nothing. The item's name is declared where the header has one name alone; with more of them, no
/// name in the block is looked for.
fn parse_other_header(p: &mut Parser<'_>, word: LoopWord) -> HeaderEnd {
    let has_parens = p.at(SyntaxKind::L_PAREN);
    // Those never closed end at their line's end.
    let mut in_parens = close_of(p, 0).is_some();
    let (mut counts, mut has_list, mut has_colon) = (false, false, false);
    let mut may_declare = true;
    let mut end = HeaderEnd::Broken;
    let mut skipped = p.start();
    if has_parens {
        p.bump();
    }
    while !at_end_of_other_header(p, in_parens, has_list) {
        if may_declare && at_name_of_item(p) {
            skipped.complete_unless_empty(p, SyntaxKind::ERROR);
            decls::parse_name_def(p);
            skipped = p.start();
            may_declare = false;
            continue;
        }
        let is_close = in_parens && p.at(SyntaxKind::R_PAREN);
        match p.current() {
            SyntaxKind::SEMI => counts |= !has_list,
            SyntaxKind::COMMA => may_declare = false,
            SyntaxKind::COLON => has_colon = true,
            _ => has_list |= at_word_before_list(p, 0),
        }
        p.skip_construct();
        if is_close {
            in_parens = false;
            // Python and Swift write parentheses around the item alone.
            if !at_word_before_list(p, 0) {
                end = HeaderEnd::Closed;
                break;
            }
        }
    }
    skipped.complete_unless_empty(p, SyntaxKind::ERROR);
    let whole = word.with_header(p);
    let counts = counts || !(has_parens || has_list || has_colon);
    let message = word.other_header(p, counts);
    word.report(p, message, whole);
    end
}

/// Whether a header that isn't Laros's own ends at the cursor. One in parentheses ends at their `)`, which
/// is known to stand there, and any other one at the block or at its line's end.
fn at_end_of_other_header(p: &mut Parser<'_>, in_parens: bool, has_list: bool) -> bool {
    match p.current() {
        SyntaxKind::EOF => true,
        _ if in_parens => false,
        SyntaxKind::L_BRACE => true,
        SyntaxKind::COLON if has_list => true, // Python's, before the block
        _ => p.current_break_before() || p.at_enclosing_close_bracket(),
    }
}

/// Whether the item's name stands at the cursor: before the word or the sign that its list follows, or
/// before the one value that a counter starts with.
fn at_name_of_item(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::NAME)
        && (at_word_before_list(p, 1)
            || p.nth(1) == SyntaxKind::COLON
            || (p.nth(1) == SyntaxKind::EQ && p.nth(3) == SyntaxKind::SEMI))
}

/// Whether an `of` or an `in` stands at lookahead token `n`.
fn at_word_before_list(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth_is_contextual_kw(n, "of") || p.nth_is_contextual_kw(n, "in")
}
