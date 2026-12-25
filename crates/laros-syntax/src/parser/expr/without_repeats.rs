//! JavaScript's ways to drop the repeats of a list, through a set: `[...new Set(tags)]` and
//! `Array.from(new Set(tags))`. Laros has a method for it, `tags.distinct()` (API reference → 1.4
//! `List<T>`), so each is one error that says so, and not one for the `...`, one for `Array` and one
//! for `new`. A `Set` or an `Array` that the file declares or imports is its own, and none of these.

use laros_base::{TextRange, TextSize};
use laros_diagnostics::{Code, messages::S149};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::ahead::code_at;
use crate::parser::expr::args::parse_arg_list;
use crate::parser::expr::called_class::parse_uncalled_type_args;
use crate::parser::expr::code_to_write::{LEFT_OUT, write_whole_in_advice};
use crate::parser::expr::foreign_infix::write_instead;
use crate::parser::expr::made_with::{Given, Made, code_of, given_as, joined, only_spread};
use crate::parser::expr::own_names::is_name_of_file;
use crate::parser::expr::postfix::parse_postfix_chain;
use crate::parser::parts::end_of_unit;
use crate::parser::{CompletedMarker, Nest, Parser};

/// `new Set(tags)` where its items make a list.
#[derive(Debug)]
pub(in crate::parser) struct SetForList<'a> {
    /// The word `new`.
    pub(super) new: TextRange,
    /// What it's made with.
    made: Made<'a>,
    /// Where the `...` starts of the list that it's made from, when that holds nothing else.
    spread: Option<TextSize>,
}

/// The set that the `...` at the cursor spreads, if that's all it spreads.
pub(super) fn spread_set_at<'a>(p: &mut Parser<'a>) -> Option<SetForList<'a>> {
    let at = p.nth_offset(1);
    let set = set_at(p, at)?;
    matches!(
        code_at(p, set.made.end).kind,
        SyntaxKind::COMMA | SyntaxKind::R_BRACKET | SyntaxKind::R_PAREN
    )
    .then_some(set)
}

/// Whether JavaScript's `new Set` starts at byte `at`.
pub(super) fn starts_set_at(p: &mut Parser<'_>, at: usize) -> bool {
    let new = code_at(p, at);
    let class = code_at(p, new.end);
    let text = p.text();
    &text[new.start..new.end] == "new"
        && &text[class.start..class.end] == "Set"
        && !class.break_before
        && !is_name_of_file(p, "Set")
}

/// The `new Set(tags)` that starts at byte `at`.
fn set_at<'a>(p: &mut Parser<'a>, at: usize) -> Option<SetForList<'a>> {
    if !starts_set_at(p, at) {
        return None;
    }
    let new = code_at(p, at);
    let class = code_at(p, new.end);
    let made = Made::after_name(p, class.end)?;
    Some(SetForList {
        new: range_usize(new.start, new.end),
        spread: only_spread(p, &made),
        made,
    })
}

impl SetForList<'_> {
    /// The list of what the set holds, in Laros, once the set was read: `tags.distinct()`.
    pub(in crate::parser) fn in_laros(&self, p: &mut Parser<'_>) -> String {
        let Some(&list) = self.made.args.first() else {
            return "[]".to_owned();
        };
        match given_as(p, list) {
            Given::Items(items) if items.is_empty() => "[]".to_owned(),
            Given::Items(items) => format!("[{}].distinct()", joined(p, &items)),
            Given::Whole(Some(list)) if is_operand(p, list) => {
                format!("{}.distinct()", code_of(p, list))
            }
            Given::Whole(list) => {
                let list = list.map_or_else(|| LEFT_OUT.to_owned(), |list| code_of(p, list));
                format!("({list}).distinct()")
            }
        }
    }
}

/// Whether a `.` after `value` goes on with all of it, as after a name, a call and what's in
/// brackets.
pub(super) fn is_operand(p: &mut Parser<'_>, value: TextRange) -> bool {
    let mut at = usize::from(value.start());
    let mut is_behind_name = false;
    while at < usize::from(value.end()) {
        let token = code_at(p, at);
        let goes_on = matches!(
            token.kind,
            SyntaxKind::NAME
                | SyntaxKind::KW_SELF
                | SyntaxKind::DOT
                | SyntaxKind::STRING_CLOSE
                | SyntaxKind::L_PAREN
                | SyntaxKind::L_BRACKET
        );
        // Between two names stands a word of another language, `a and b`.
        let is_name = token.kind == SyntaxKind::NAME;
        if !goes_on || (is_name && is_behind_name) {
            return false;
        }
        is_behind_name = is_name;
        at = end_of_unit(p, token);
    }
    true
}

/// A list made of nothing but a set's items.
#[derive(Debug)]
pub(super) struct ListOfSet<'a> {
    set: SetForList<'a>,
    whole: TextRange,
}

/// The list at the cursor, if it's one made of nothing but a set's items.
pub(super) fn list_of_set_at<'a>(p: &mut Parser<'a>) -> Option<ListOfSet<'a>> {
    let (value, closes) = if p.at(SyntaxKind::L_BRACKET) {
        if p.nth(1) != SyntaxKind::PLACEHOLDER {
            return None;
        }
        (2, SyntaxKind::R_BRACKET)
    } else {
        let is_array_from = p.at(SyntaxKind::NAME)
            && p.current_text() == "Array"
            && p.nth(1) == SyntaxKind::DOT
            && p.nth_text(2) == "from"
            && p.nth(3) == SyntaxKind::L_PAREN
            && !p.nth_break_before(3);
        if !is_array_from || is_name_of_file(p, "Array") {
            return None;
        }
        (4, SyntaxKind::R_PAREN)
    };
    let start = p.nth_offset(0);
    let value = p.nth_offset(value);
    let set = set_at(p, value)?;
    let mut close = code_at(p, set.made.end);
    if close.kind == SyntaxKind::COMMA {
        close = code_at(p, close.end);
    }
    (close.kind == closes).then(|| ListOfSet {
        set,
        whole: range_usize(start, close.end),
    })
}

impl ListOfSet<'_> {
    /// Reads the list at the cursor. What stands before the set's `(` is an error node, so what's
    /// in the `( )` is all that names are looked up in.
    pub(super) fn parse(self, p: &mut Parser<'_>) -> CompletedMarker {
        let from = p.checkpoint();
        let list = if p.at(SyntaxKind::L_BRACKET) {
            parse_spread_set(p)
        } else {
            let m = p.start();
            p.bump(); // `Array`
            p.bump(); // `.`
            p.bump(); // `from`
            let call = m.complete(p, SyntaxKind::ERROR).precede(p);
            parse_arg_list(p);
            call.complete(p, SyntaxKind::CALL_EXPR)
        };
        let in_laros = self.set.in_laros(p);
        write_whole_in_advice(p, self.whole, self.whole, &in_laros);
        let message = S149 {
            word: p.quote(self.whole),
            fix: write_instead(&in_laros),
        };
        p.error_at(message, self.whole);
        p.make_part_of_error([self.set.new]);
        if let Some(dots) = self.set.spread {
            p.drop_as_said(from, Code::S068, dots);
        }
        list
    }
}

/// Reads `[...new Set(tags)]`, a list with one item.
fn parse_spread_set(p: &mut Parser<'_>) -> CompletedMarker {
    p.nested_node(Nest::Bracket, |p| {
        let list = p.start();
        p.bump(); // `[`
        let m = p.start();
        let dots = p.checkpoint();
        p.bump(); // `...`
        p.cover_since(dots);
        p.bump(); // `new`
        p.bump(); // `Set`
        let class = m.complete(p, SyntaxKind::ERROR);
        let class = parse_uncalled_type_args(p, class);
        parse_postfix_chain(p, class);
        p.eat(SyntaxKind::COMMA);
        p.expect_close();
        list.complete(p, SyntaxKind::LIST_EXPR)
    })
}
