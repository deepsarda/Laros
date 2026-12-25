//! A loop's header as Python, Go, Rust, Swift and the like write it (Language specification →
//! Statements → Statements of other languages): with no parentheses, an `in` and no type, a
//! `:= range`, or numbers as `0..3` or `range(3)`. So is one with parentheses around its item alone,
//! one with a `:`, as Java and C++ write it, and one with its list first, as PHP and Svelte do. It's
//! one error over the header, which shows the whole line in Laros. The item is still declared, and the
//! list still read, where it's told ahead which they are.

use laros_base::TextRange;
use laros_diagnostics::{Arg, enough_to_show, messages::S159};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::ahead::{Ahead, code_at, end_on_line};
use crate::parser::expr;
use crate::parser::foreign::{Place, is_declaring_word, pair_at, type_in_code_at};
use crate::parser::loop_text::{DOTS, LoopStart, Tokens, advice_for, has_track, numbers_in_laros};
use crate::parser::markup::report_no_parens;
use crate::parser::parts;
use crate::parser::stmt::bare_for::{self, at_word_before_list};
use crate::parser::stmt::for_loop::{
    header_at, parens_with_one_mistake, parse_item, skip_rest_of_header,
};
use crate::parser::stmt::loop_key::{at_key, parse_key};
use crate::parser::stmt::parens::{TokensAhead, is_word};
use crate::parser::{HeaderEnd, Parser, decls};

/// The most words, like `let` and `mut`, that stand before a header's item, and the most names in the
/// path of its type.
const MOST_WORDS: usize = 3;

/// A header of another language, read ahead.
#[derive(Debug, Clone, Copy)]
pub(super) enum ForeignLoop {
    /// `todo in todos`, `(todo) in todos`, or `Todo todo : todos`.
    ItemFirst(ItemFirst),
    /// `(todos as todo)`, or `(ages as name => age)`. Without the parentheses, that's a header which
    /// [lacks them](super::bare_for).
    ListFirst,
}

/// A header with its item before its list.
#[derive(Debug, Clone, Copy)]
pub(super) struct ItemFirst {
    /// Its item is read as one of Laros, with its type.
    keeps_type: bool,
    /// The parentheses that it starts with stand around its item alone.
    has_item_in_parens: bool,
    /// The byte where the item's name starts.
    name: usize,
    /// The byte where the list starts, straight after the word before it.
    list: usize,
    /// The byte where the list ends.
    end: usize,
    /// It counts, so its list is no value of Laros's.
    counts: bool,
}

impl ForeignLoop {
    /// Whether the parentheses that it starts with stand around its item alone.
    const fn has_item_in_parens(self) -> bool {
        match self {
            Self::ItemFirst(found) => found.has_item_in_parens,
            Self::ListFirst => false,
        }
    }
}

/// The header of another language that starts at lookahead token `start`: at its `(`, or at its
/// first word. `None` for one that's written as Laros's own is, or with a slip that has an error of
/// its own.
pub(super) fn foreign_loop_at(p: &mut Parser<'_>, start: usize) -> Option<ForeignLoop> {
    let in_parens = p.nth(start) == SyntaxKind::L_PAREN;
    if !in_parens && p.nth_break_before(start) {
        return None;
    }
    let first = start + usize::from(in_parens);
    if in_parens && has_list_first(p, first) {
        return Some(ForeignLoop::ListFirst);
    }
    let mut first = past_words(p, first);
    // Go's `_, todo`, which leaves the index out.
    let skips_index =
        p.nth(first) == SyntaxKind::UNDERSCORE && p.nth(first + 1) == SyntaxKind::COMMA;
    if skips_index {
        first += 2;
    }
    let is_name_alone = (in_parens && p.nth(first + 1) == SyntaxKind::R_PAREN)
        || (is_before_list(p, first + 1) && !is_before_list(p, first + 2));
    let type_end = if is_name_alone {
        None
    } else {
        type_end_at(p, first)
    };
    let has_type = type_end.is_some();
    let name = type_end.unwrap_or(first);
    if !matches!(p.nth(name), SyntaxKind::NAME | SyntaxKind::UNDERSCORE) {
        return None;
    }

    let has_item_in_parens = in_parens
        && p.nth(name + 1) == SyntaxKind::R_PAREN
        && at_word_before_list(p, name + 2)
        && !p.nth_break_before(name + 2);
    let in_parens = in_parens && !has_item_in_parens; // the header's own
    let word = name + 1 + usize::from(has_item_in_parens);
    let by_range = parts::at_range(p, word);
    let last = if by_range { word + 2 } else { word };
    let list = usize::from(p.nth_range(last).end());
    let is_of = p.nth_is_contextual_kw(word, "of");
    let is_colon = p.nth(word) == SyntaxKind::COLON;
    // Angular's `todo of todos; track todo.id` has more than a type to write.
    let is_in_laros = has_type && first == start + 1;
    let is_angulars = in_parens && is_of && !is_in_laros && {
        let header = header_at(p, start);
        has_track(p, header)
    };
    let may_be_foreign = by_range
        || is_angulars
        || p.nth_is_contextual_kw(word, "in")
        || (is_of && (!in_parens || starts_with_dots(p, word + 1)))
        || (is_colon && in_parens && is_colon_of_list(p, first, word));
    if !may_be_foreign {
        return None;
    }
    let end = end_on_line(p, list);
    let pieces = p.pieces_in(list..end);
    let written = Tokens::of(&pieces);
    // After `of`, a `range` may be the person's own function.
    let counts = numbers_in_laros(p, written).is_some() && (!is_of || written.holds(&DOTS));
    // One with its `)` lacks the `(` alone.
    let has_close = is_of && has_type && code_at(p, end).kind == SyntaxKind::R_PAREN;
    let is_as_in_laros = !by_range && !is_colon && !counts && !is_angulars;
    let is_own = (in_parens || has_close) && is_as_in_laros && (has_type || is_of);
    // The advice has the type as Laros writes it, so one that may be Java's `String` isn't looked up.
    let keeps_type = !is_colon && type_in_code_at(p, first).is_some_and(|ty| ty.end == name);
    (!is_own).then(|| {
        ForeignLoop::ItemFirst(ItemFirst {
            keeps_type,
            has_item_in_parens,
            name: p.nth_range(name).start().into(),
            list,
            end,
            counts,
        })
    })
}

/// Whether the list of a header stands before its item, with an `as` between them: `(todos as todo)`.
/// The first token in its parentheses is lookahead token `first`. In Laros an `as` before the `of` is
/// the item's name.
pub(super) fn has_list_first(p: &mut Parser<'_>, first: usize) -> bool {
    /// In tokens.
    const LONGEST_LIST: usize = 24;
    let is_before_list = |p: &Parser<'_>, token: Ahead| {
        token.kind == SyntaxKind::COLON || is_word(p, token, "of") || is_word(p, token, "in")
    };
    let mut tokens = TokensAhead::from(first);
    let mut depth = 0usize;
    for read in 0..LONGEST_LIST {
        let token = tokens.next(p);
        match token.kind {
            SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET => depth += 1,
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET if depth > 0 => depth -= 1,
            // A map's or a lambda's, in the list.
            SyntaxKind::L_BRACE if depth > 0 => match parts::end_of_short_braces(p, token.start) {
                Some(end) => tokens.pass_braces(end),
                None => return false,
            },
            SyntaxKind::R_PAREN
            | SyntaxKind::R_BRACKET
            | SyntaxKind::L_BRACE
            | SyntaxKind::R_BRACE
            | SyntaxKind::STRING_OPEN
            | SyntaxKind::MULTILINE_STRING_OPEN
            | SyntaxKind::SEMI
            | SyntaxKind::EOF => return false,
            SyntaxKind::NAME if depth == 0 && read > 0 => {
                if is_word(p, token, "as") {
                    let next = tokens.next(p);
                    let has_item = !matches!(
                        next.kind,
                        SyntaxKind::R_PAREN | SyntaxKind::L_BRACE | SyntaxKind::EOF
                    );
                    return has_item && !is_before_list(p, next);
                }
                if is_before_list(p, token) {
                    return false;
                }
            }
            _ => {}
        }
    }
    false
}

/// The lookahead token after the words that other languages write before a loop's item, from token
/// `first` on: `let`, `mut`, Java's `final`, or C++'s `const auto&`.
fn past_words(p: &mut Parser<'_>, first: usize) -> usize {
    let mut item = first;
    for _ in 0..MOST_WORDS {
        let is_word = p.nth(item) == SyntaxKind::KW_MUT
            || is_declaring_word(p, item)
            || (matches!(p.nth_text(item), "final" | "auto") && !is_before_list(p, item + 1))
            || (item > first && matches!(p.nth_text(item), "&" | "&&"));
        if is_word {
            item += 1;
        }
    }
    item
}

/// The lookahead token after the type at token `first`, with what C++ writes around its name:
/// `std::string&`.
fn type_end_at(p: &mut Parser<'_>, first: usize) -> Option<usize> {
    let mut name = first;
    for _ in 0..MOST_WORDS {
        let is_path = p.nth(name) == SyntaxKind::NAME
            && p.nth(name + 1) == SyntaxKind::COLON
            && p.nth(name + 2) == SyntaxKind::COLON;
        if is_path {
            name += 3;
        }
    }
    let end = type_in_code_at(p, name)?.end;
    let has_mark = matches!(p.nth_text(end), "&" | "&&" | "*");
    Some(end + usize::from(has_mark))
}

/// Whether the `:` at lookahead token `colon` stands before the list, as in Java's `Todo todo :
/// todos`. It may also be a `:=`, or stand before the type of the item that starts at token `first`,
/// as TypeScript writes it.
fn is_colon_of_list(p: &mut Parser<'_>, first: usize, colon: usize) -> bool {
    if matches!(p.nth(colon + 1), SyntaxKind::EQ | SyntaxKind::COLON) {
        return false;
    }
    // `i: number = 0` counts.
    if type_in_code_at(p, colon + 1).is_some_and(|ty| p.nth(ty.end) == SyntaxKind::EQ) {
        return false;
    }
    pair_at(p, first, Place::Item).is_none_or(|pair| pair.is_in_order(p))
}

/// Whether the value at lookahead token `n` counts, as `0..3` or `a..b` does. The `.` of `0.` is the
/// number's.
fn starts_with_dots(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth_text(n).ends_with('.')
        || (p.nth(n + 1) == SyntaxKind::DOT && p.nth(n + 2) == SyntaxKind::DOT)
}

/// Whether what stands before a loop's list is lookahead token `n`.
fn is_before_list(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth(n) == SyntaxKind::COLON || at_word_before_list(p, n)
}

/// Parses the header at the cursor, which `found` was told of, with its one error.
pub(super) fn parse_foreign_loop(
    p: &mut Parser<'_>,
    start: LoopStart,
    found: ForeignLoop,
) -> HeaderEnd {
    let in_parens = p.at(SyntaxKind::L_PAREN) && !found.has_item_in_parens();
    parse_as_one_mistake(p, start, in_parens, |p| read_header(p, found))
}

/// Parses the header at the cursor with `read`, as one error over all of it, which writes the loop anew.
/// The parentheses that it starts with are its own if it's `in_parens`.
pub(super) fn parse_as_one_mistake(
    p: &mut Parser<'_>,
    start: LoopStart,
    in_parens: bool,
    read: impl FnOnce(&mut Parser<'_>),
) -> HeaderEnd {
    if in_parens {
        return parens_with_one_mistake(p, start, |p| {
            let (from, open) = (p.checkpoint(), p.last_token_range());
            read(p);
            if let Some(header) = p.span_since(from) {
                cover_between(p, open, header);
                let written = &p.text()[header];
                let shown = format!("{} ({})", start.word(), shown_header(written));
                report(p, start, header, shown);
            }
        });
    }
    let (from, word) = (p.checkpoint(), p.last_token_range());
    p.bare_header(read);
    if let Some(header) = p.span_since(from) {
        cover_between(p, word, header);
        let shown = format!("{} {}", start.word(), shown_header(&p.text()[header]));
        report(p, start, header, shown);
    }
    HeaderEnd::Broken
}

/// The error of a loop with this `header`, which is `shown` so.
fn report(p: &mut Parser<'_>, start: LoopStart, header: TextRange, shown: String) {
    let advice = advice_for(p, start, header.into());
    let advice = advice.unwrap_or_else(|| start.write(start.example()));
    report_header(p, start, header, shown, advice);
}

/// The one error of the loop that `start` starts, once its `header` is read: over the loop up to that
/// header's end, which is `shown` so, or at an `@for` whose parentheses it lacks.
pub(super) fn report_header(
    p: &mut Parser<'_>,
    start: LoopStart,
    header: TextRange,
    shown: String,
    advice: Arg,
) {
    p.cover(header);
    if start.is_said() {
        return;
    }
    if let Some(keyword) = start.lacks_parens() {
        report_no_parens(p, keyword, advice);
    } else {
        let close = p.at(SyntaxKind::R_PAREN).then(|| p.current_range());
        let whole = start.up_to(close.unwrap_or(header));
        p.error_at(
            S159 {
                word: shown,
                fix: advice,
            },
            whole,
        );
    }
}

/// Makes what stands between the token `before` a header and the `header` part of its error: the `$`
/// before the first name of PHP's `for ($i = 0; …)` is no token of code.
pub(super) fn cover_between(p: &mut Parser<'_>, before: Option<TextRange>, header: TextRange) {
    if let Some(before) = before {
        p.cover(TextRange::new(before.end(), header.start()));
    }
}

/// Makes each `$` before a name in the `header` after the token `before` part of its error, whose
/// advice has the names without it.
pub(super) fn cover_dollars(p: &mut Parser<'_>, before: Option<TextRange>, header: TextRange) {
    let start = before.map_or(header.start(), TextRange::end);
    let pieces = p.pieces_in(start.into()..header.end().into());
    for dollar in pieces.iter().filter(|piece| piece.text() == "$") {
        p.cover(range_usize(dollar.range().start, dollar.range().end));
    }
}

/// A `header` as its error quotes it.
pub(super) fn shown_header(header: &str) -> &str {
    if header.contains('\n') {
        "…"
    } else {
        enough_to_show(header)
    }
}

/// Reads the header's item and list, and a key where it has one.
fn read_header(p: &mut Parser<'_>, found: ForeignLoop) {
    let ForeignLoop::ItemFirst(found) = found else {
        // The `as` ends the list, as it does without the parentheses.
        let ctx = p.ctx().bare_header(p.nest.len());
        p.with_ctx(ctx, bare_for::parse_list_first);
        return;
    };
    if found.keeps_type {
        if found.has_item_in_parens {
            let open = p.start();
            p.bump(); // `(`
            open.complete(p, SyntaxKind::ERROR);
        }
        parse_item(p);
    } else {
        let words = p.start();
        while !p.at(SyntaxKind::EOF) && p.current_token_start() < found.name {
            p.bump();
        }
        words.complete_unless_empty(p, SyntaxKind::ERROR);
        if p.at(SyntaxKind::NAME) {
            decls::parse_name_def(p);
        }
    }
    // The word before the list, with a `)` of the item's own, and a `_` that names no item.
    if !p.eat_contextual_kw("of") {
        let word = p.start();
        while !p.at(SyntaxKind::EOF) && usize::from(p.current_range().start()) < found.list {
            p.bump();
        }
        word.complete_unless_empty(p, SyntaxKind::ERROR);
    }
    if p.in_bare_header() && p.current_break_before() {
        return; // the line below is another statement
    }
    if found.counts {
        skip_numbers(p, found.end);
    } else {
        expr::expect_expr_after(p, "of");
        if at_key(p) {
            parse_key(p);
        }
    }
    // Python's `:` stands for the block's `{`.
    if !p.at(SyntaxKind::COLON) {
        skip_rest_of_header(p);
    }
}

/// Skips the numbers that a loop counts through, up to byte `end`. The `<` of `0..<n` starts no tag.
fn skip_numbers(p: &mut Parser<'_>, end: usize) {
    let numbers = p.start();
    while !p.at(SyntaxKind::EOF) && p.current_token_start() < end {
        if p.at(SyntaxKind::LT) {
            p.bump();
        } else {
            p.skip_construct();
        }
    }
    numbers.complete_unless_empty(p, SyntaxKind::ERROR);
}
