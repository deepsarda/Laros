//! A keyword spelled wrong where it starts a statement or a declaration: `retrun a`, `whlie (a) {
//! … }`, `recrod Todo { … }` (Language specification → Statements → Statements of other
//! languages).
//!
//! Any other word is a name, and a person's own may be a letter away from a keyword. So one is a
//! misspelling only where no name can stand: what follows it on its line goes on from none, and is
//! what follows the keyword. It's one error at the word, which is then read as the keyword, so
//! what the statement holds has only the mistakes of its own.

use laros_diagnostics::words::{self, Place, ReadAs};
use laros_diagnostics::{messages::S189, nearest_name};

use crate::SyntaxKind;
use crate::lexer::ELSE_IFS;
use crate::parser::closes::continues_value;
use crate::parser::foreign::{laros_name_of, type_in_code_at};
use crate::parser::stmt::block_below::{
    has_block, holds_no_argument, is_alone_above_block, is_before_arms,
};
use crate::parser::stmt::parens::{self, parens_before_block};
use crate::parser::stmt::{StmtList, borrowed, ends_line, junk, return_in_code};
use crate::parser::{Parser, expr};

/// Where a misspelled keyword may stand, which says what keywords it can be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum KeywordPlace {
    /// At the start of a statement in such a list.
    Statement(StmtList),
    /// At the start of a declaration of a file or a store.
    Declaration,
    /// Where only functions stand.
    Function,
}

/// What stands behind a keyword where it starts its statement or its declaration. No name has any of it
/// there, so Laros's own grammar has failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Shape {
    /// A value on its line: `return a`.
    Value,
    /// Parentheses and a block: `while (a) { … }`.
    Header,
    /// A block: `effect { … }`, and `after response { … }`. For an `else`, an `if` too.
    Block,
    /// What a declaration names: `record Todo { … }`, `mut Todo t = …`, `import { a } from "…"`. A
    /// `function` with no type is told by [`foreign_function_at`], whose one error says both.
    ///
    /// [`foreign_function_at`]: crate::parser::stmt::foreign_function_at
    Declaration,
}

/// The keywords that something follows, and what. One that stands alone, like `break`, reads as a
/// name, so only name lookup can tell a misspelling of it.
const KEYWORDS: [(&str, Shape); 48] = [
    ("return", Shape::Value),
    ("raise", Shape::Value),
    ("await", Shape::Value),
    ("assert", Shape::Value),
    ("provide", Shape::Value),
    ("mock", Shape::Value),
    ("if", Shape::Header),
    ("while", Shape::Header),
    ("match", Shape::Header),
    ("for", Shape::Header),
    ("every", Shape::Header),
    ("after", Shape::Header),
    ("everyFrame", Shape::Header),
    ("after", Shape::Block),
    ("else", Shape::Block),
    ("effect", Shape::Block),
    ("head", Shape::Block),
    ("style", Shape::Block),
    ("config", Shape::Block),
    ("tokens", Shape::Block),
    ("messages", Shape::Block),
    ("mut", Shape::Declaration),
    ("derived", Shape::Declaration),
    ("source", Shape::Declaration),
    ("mount", Shape::Declaration),
    ("url", Shape::Declaration),
    ("local", Shape::Declaration),
    ("ref", Shape::Declaration),
    ("function", Shape::Declaration),
    ("import", Shape::Declaration),
    ("export", Shape::Declaration),
    ("expose", Shape::Declaration),
    ("component", Shape::Declaration),
    ("page", Shape::Declaration),
    ("layout", Shape::Declaration),
    ("newtype", Shape::Declaration),
    ("record", Shape::Declaration),
    ("interface", Shape::Declaration),
    ("store", Shape::Declaration),
    ("theme", Shape::Declaration),
    ("union", Shape::Declaration),
    ("impl", Shape::Declaration),
    ("collection", Shape::Declaration),
    ("session", Shape::Declaration),
    ("tag", Shape::Declaration),
    ("cookie", Shape::Declaration),
    ("metric", Shape::Declaration),
    ("test", Shape::Declaration),
];

/// Reads the word at the cursor as the keyword it misspells, with its one error, if it stands at
/// `place` where only that keyword can.
pub(crate) fn read_misspelled_keyword(p: &mut Parser<'_>, place: KeywordPlace) {
    if !p.at(SyntaxKind::NAME) || p.nth_break_before(1) || !is_apart_from_next(p, 0) {
        return;
    }
    if goes_on_as_a_name(p) {
        return;
    }
    let written = p.current_text();
    // Nearly every other word stops here, before the text after it is read for each keyword.
    if nearest(written, KEYWORDS.iter().map(|&(keyword, _)| keyword)).is_none()
        || !may_misspell(written)
        || laros_name_of(written).is_some()
    {
        return;
    }
    let may_be_text = place == KeywordPlace::Statement(StmtList::UiBody) && junk::at_text_line(p);
    let mut possible = Vec::new();
    for (keyword, shape) in KEYWORDS {
        if stands_at(p, keyword, place)
            && nearest(written, [keyword]).is_some()
            && has_behind(p, keyword, shape)
            && !(may_be_text
                && (shape == Shape::Value || (shape == Shape::Declaration && ends_line(p, 2))))
        {
            possible.push(keyword);
        }
    }
    let Some(keyword) = nearest(written, possible) else {
        return;
    };
    if keyword == "return"
        && let KeywordPlace::Statement(list) = place
        && let Some(stands_in) = return_in_code::refused_in(p, list)
    {
        // Spelled right, it would be the next error.
        return_in_code::report_return(p, stands_in);
        p.read_word_as(0, keyword);
    } else {
        read_as(p, keyword);
    }
}

/// Whether what stands behind the word at the cursor goes on from a name, so Laros can read the line:
/// `a.b`, `a = b`, `a(b)`, `a * b`. No keyword has any of it there.
fn goes_on_as_a_name(p: &mut Parser<'_>) -> bool {
    match p.nth(1) {
        SyntaxKind::L_PAREN => {
            let is_lambda =
                parens::after_parens(p, 1).is_some_and(|after| after.kind == SyntaxKind::FAT_ARROW);
            !is_lambda && !has_block(p, 0)
        }
        SyntaxKind::STAR => !at_star_of_module(p, 1),
        // It may start a tag.
        SyntaxKind::LT => false,
        kind => continues_value(kind, false),
    }
}

/// Whether the `*` at lookahead token `n` stands for all that a module has, `* as a` or `* from "…"`.
/// `a * as` and `a * from"…"` multiply.
fn at_star_of_module(p: &mut Parser<'_>, n: usize) -> bool {
    let behind = n + 2;
    !p.nth_break_before(behind)
        && match p.nth(behind) {
            SyntaxKind::NAME => p.nth_is_contextual_kw(n + 1, "as"),
            SyntaxKind::STRING_OPEN => p.nth_is_contextual_kw(n + 1, "from"),
            _ => false,
        }
}

/// Reads the word at the cursor, after the block of an `if` or the value of one, as the `else` it
/// misspells, with its one error, or the word after an `@` there. Before parentheses and a block it's
/// meant for an `else if`, which that error writes: returns whether it does.
pub(crate) fn read_misspelled_else(p: &mut Parser<'_>, after_value: bool) -> bool {
    let has_at = p.at(SyntaxKind::AT) && p.nth_is_contiguous_with_prev(1);
    let n = usize::from(has_at);
    let is_before_next = if p.nth_break_before(n + 1) {
        is_alone_above_block(p, n)
    } else {
        is_apart_from_next(p, n)
    };
    if p.nth(n) != SyntaxKind::NAME || !is_before_next {
        return false;
    }
    let is_else = misspells_else(p.nth_text(n));
    // One with no `@` is told as another language's word is.
    if !is_else && !(has_at && misspells_else_if(p.nth_text(n))) {
        return false;
    }
    let next = p.nth(n + 1);
    if next == SyntaxKind::L_PAREN && (!after_value || parens::parens_then_brace(p, n + 1)) {
        let after = p.nth_range(n).end();
        let condition = parens_before_block(p, after.into());
        // On a line of its own, `esle(b)` may be a call above a map.
        let is_header = !p.current_break_before() || has_block(p, n);
        if condition.is_some() && is_header {
            report_misspelled(p, has_at, "else if");
            p.read_word_as(n, "else");
            return true;
        }
    }
    let goes_on = matches!(next, SyntaxKind::L_BRACE | SyntaxKind::KW_IF)
        || (after_value
            && (starts_value_after_word(p, n + 1)
                || (next == SyntaxKind::L_PAREN && !p.current_break_before())));
    if is_else && goes_on {
        read_as_keyword(p, has_at, "else");
    }
    false
}

/// Whether `written` is a misspelling of `else`.
fn misspells_else(written: &str) -> bool {
    may_misspell(written) && nearest(written, ["else"]).is_some()
}

/// Whether `written` is a misspelling of another language's `else if` in one word: `elseIf`.
fn misspells_else_if(written: &str) -> bool {
    may_misspell(written) && nearest(written, ELSE_IFS).is_some()
}

/// Reads the word at the cursor as the contextual `keyword` that must stand there, if it's one of
/// its misspellings, with its one error.
pub(crate) fn read_misspelled_word(p: &mut Parser<'_>, keyword: &'static str) {
    if p.at(SyntaxKind::NAME) && nearest(p.current_text(), [keyword]).is_some() {
        read_as(p, keyword);
    }
}

/// Reads the `@iff (a) { … }` at the cursor, among statements, as the `if` it misspells, or a `@fro`
/// or a `@mtach` as theirs. Code takes no `@` before the keyword, so its one error writes none.
pub(super) fn read_misspelled_at_keyword(p: &mut Parser<'_>) {
    if !p.at(SyntaxKind::AT)
        || p.nth(1) != SyntaxKind::NAME
        || !p.nth_is_contiguous_with_prev(1)
        || !has_block(p, 1)
    {
        return;
    }
    let written = p.nth_text(1);
    // A `@catch` in code, or one misspelled, is no `match`.
    let meant = nearest(written, ["if", "for", "match", "catch"]);
    let is_other = written.len() == 1 || written == "catch" || meant == Some("catch");
    let Some(keyword) = meant.filter(|_| !is_other) else {
        return;
    };
    read_as_keyword(p, true, keyword);
}

/// Reads the word at the cursor as the `keyword` it misspells, with its one error.
pub(super) fn read_as(p: &mut Parser<'_>, keyword: &'static str) {
    read_as_keyword(p, false, keyword);
}

/// Reads the word at the cursor as `keyword`, or, where it `has_at`, the word after the `@` there.
/// The keyword takes no `@`, so the one error is about both.
fn read_as_keyword(p: &mut Parser<'_>, has_at: bool, keyword: &'static str) {
    report_misspelled(p, has_at, keyword);
    p.read_word_as(usize::from(has_at), keyword);
}

/// Reports the word at the cursor, or the one after the `@` there with that, as a misspelling of `near`. It
/// may be the name of something that's missing, so the quick fix that writes `near` isn't safe.
fn report_misspelled(p: &mut Parser<'_>, has_at: bool, near: &str) {
    let whole = p.current_range().cover(p.nth_range(usize::from(has_at)));
    let message = S189 {
        found: p.quote(whole),
        near,
    };
    p.error_with_unsafe_fix(message, whole, whole, near);
}

/// Whether `written` can be a misspelling at all: not a keyword itself, nor a word of another
/// language that's no misspelling, though it's a letter away from one of Laros's.
pub(super) fn may_misspell(written: &str) -> bool {
    written.len() > 1
        && written != "def"
        && borrowed::borrowed_stmt(written).is_none()
        && !is_keyword(written)
}

/// Whether `word` is a keyword that something follows.
pub(super) fn is_keyword(word: &str) -> bool {
    KEYWORDS.iter().any(|&(keyword, _)| keyword == word)
}

/// The one of `keywords` that `written` is a misspelling of. A name that starts uppercase is a
/// type, unless only its case is wrong.
pub(super) fn nearest(
    written: &str,
    keywords: impl IntoIterator<Item = &'static str>,
) -> Option<&'static str> {
    if written.starts_with(|c: char| c.is_ascii_uppercase()) {
        return keywords
            .into_iter()
            .find(|keyword| keyword.eq_ignore_ascii_case(written));
    }
    nearest_name(written, keywords)
}

/// Whether `keyword` can start what stands at `place`.
fn stands_at(p: &Parser<'_>, keyword: &str, place: KeywordPlace) -> bool {
    match place {
        KeywordPlace::Function => keyword == "function",
        // It holds constants, then a value.
        KeywordPlace::Statement(StmtList::Insertion) => matches!(keyword, "if" | "match"),
        // Two words may be anything here, so they're no slip in a declaration of a file's.
        KeywordPlace::Statement(_) => match keyword {
            "assert" | "provide" | "mock" => p.test_stmts(),
            "session" | "tag" | "cookie" | "metric" => false,
            _ => true,
        },
        KeywordPlace::Declaration => !matches!(keyword, "assert" | "provide" | "mock"),
    }
}

/// Whether only blanks and comments stand between the word at lookahead token `n` and the next token. A
/// character that no code holds, like a zero-width space, cuts a word in two, and has its own error.
pub(super) fn is_apart_from_next(p: &mut Parser<'_>, n: usize) -> bool {
    let between = p.nth_range(n).end()..p.nth_range(n + 1).start();
    let between = &p.text()[usize::from(between.start)..usize::from(between.end)];
    between.is_empty() || between.contains([' ', '\t', '<'])
}

/// Whether what stands behind the word at the cursor is what `keyword` has there, as its `shape` says.
pub(super) fn has_behind(p: &mut Parser<'_>, keyword: &str, shape: Shape) -> bool {
    // `Todo { … }` makes a record, and `List<Todo>` is a type.
    let is_type = p
        .current_text()
        .starts_with(|c: char| c.is_ascii_uppercase());
    if is_type && matches!(p.nth(1), SyntaxKind::L_BRACE | SyntaxKind::LT) {
        return false;
    }
    match shape {
        Shape::Value => {
            starts_value_after_word(p, 1)
                || (keyword == "return" && p.nth(1) == SyntaxKind::L_BRACE)
        }
        Shape::Header => {
            has_block(p, 0)
                && match keyword {
                    "everyFrame" => true,
                    // `foo (a) { … }` and `watch (a) { … }` are calls with a block.
                    "for" => holds_no_argument(p, 1) && !holds_parameter(p),
                    "match" => is_before_arms(p),
                    _ => !holds_parameter(p),
                }
        }
        Shape::Block => {
            let block =
                1 + usize::from(keyword == "after" && p.nth_is_contextual_kw(1, "response"));
            p.nth(block) == SyntaxKind::L_BRACE
                || (keyword == "else" && p.nth(1) == SyntaxKind::KW_IF)
        }
        Shape::Declaration => starts_declaration(p, keyword),
    }
}

/// Whether what the declaration of a `keyword` names stands behind the word at the cursor.
fn starts_declaration(p: &mut Parser<'_>, keyword: &str) -> bool {
    match p.nth(1) {
        SyntaxKind::KW_FUNCTION
        | SyntaxKind::KW_ASYNC
        | SyntaxKind::KW_MUT
        | SyntaxKind::L_BRACE => return true,
        SyntaxKind::STRING_OPEN => return keyword == "import" || junk::string_before_block(p, 1),
        SyntaxKind::STAR => {
            return matches!(keyword, "import" | "export") && at_star_of_module(p, 1);
        }
        SyntaxKind::NAME => {
            let next = p.nth_text(1);
            if p.nth_is_contextual_kw(2, "from")
                || (keyword == "export" && (is_keyword(next) || declares_elsewhere(next)))
            {
                return true;
            }
        }
        _ => {}
    }
    let Some(ty) = type_in_code_at(p, 1) else {
        return false;
    };
    let has_name = p.nth(ty.end) == SyntaxKind::NAME && !p.nth_break_before(ty.end);
    let behind = ty.end + usize::from(has_name);
    ends_line(p, behind)
        || matches!(
            p.nth(behind),
            SyntaxKind::EQ | SyntaxKind::L_BRACE | SyntaxKind::L_PAREN | SyntaxKind::KW_FOR
        )
}

/// Whether `word` starts a declaration in another language: `const`, `async`.
fn declares_elsewhere(word: &str) -> bool {
    words::row(word, Place::Declaration).is_some()
        || words::row(word, Place::Statement)
            .is_some_and(|row| row.row().read_as == ReadAs::Declaration)
}

/// Whether lookahead token `n`, straight after a word on its line, starts a value, and goes on from
/// that word as it would from no name.
pub(crate) fn starts_value_after_word(p: &mut Parser<'_>, n: usize) -> bool {
    let kind = p.nth(n);
    match kind {
        // `a b = 1` declares a `b`, and `a and b` has an operator of another language.
        SyntaxKind::NAME => {
            (p.nth(n + 1) != SyntaxKind::EQ || p.nth_break_before(n + 1))
                && !expr::is_infix_word(p, n)
        }
        SyntaxKind::LT => junk::at_tag_after_word(p, n) || junk::at_component_after_word(p, n),
        SyntaxKind::BANG | SyntaxKind::BAD_STRING => !p.nth_is_contiguous_with_prev(n),
        SyntaxKind::KW_AWAIT => true,
        // `number.parse(a)`
        SyntaxKind::KW_STRING | SyntaxKind::KW_NUMBER | SyntaxKind::KW_BOOLEAN => {
            p.nth(n + 1) == SyntaxKind::DOT
        }
        // A call goes on from a name, and a lambda from none.
        SyntaxKind::L_PAREN => {
            parens::after_parens(p, n).is_some_and(|after| after.kind == SyntaxKind::FAT_ARROW)
        }
        SyntaxKind::L_BRACE
        | SyntaxKind::AT_BRACE
        | SyntaxKind::PLACEHOLDER
        | SyntaxKind::KW_FUNCTION => false,
        _ => expr::is_primary_start(kind) && !continues_value(kind, false),
    }
}

/// Whether the parentheses after the word at the cursor hold a function's parameter: `(string a)`.
pub(super) fn holds_parameter(p: &mut Parser<'_>) -> bool {
    type_in_code_at(p, 2).is_some_and(|ty| {
        p.nth(ty.end) == SyntaxKind::NAME
            && matches!(p.nth(ty.end + 1), SyntaxKind::COMMA | SyntaxKind::R_PAREN)
    })
}

#[cfg(test)]
mod tests;
