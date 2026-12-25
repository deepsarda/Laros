//! A keyword spelled wrong where it starts a statement or a declaration: `retrun a`, `whlie (a) {
//! … }`, `recrod Todo { … }` (Language specification → Statements → Statements of other
//! languages).
//!
//! Any other word is a name, and a person's own may be a letter away from a keyword. So one is a
//! misspelling only where no name can stand: what follows it on its line goes on from none, and is
//! what follows the keyword. It's one error at the word, which is then read as the keyword, so
//! what the statement holds has only the mistakes of its own.

use laros_diagnostics::{Arg, NoteId, messages::S159, nearest_name};

use crate::SyntaxKind;
use crate::lexer::ELSE_IFS;
use crate::parser::closes::continues_value;
use crate::parser::foreign::{laros_name_of, type_in_code_at};
use crate::parser::markup::{else_if_instead, parens_before_block};
use crate::parser::stmt::block_below::{has_block, is_alone_above_block};
use crate::parser::stmt::parens::{self, TokensAhead};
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

/// What follows a keyword where it starts its statement or its declaration, by which it's told from
/// a name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Follow {
    /// A value.
    Value,
    /// `( value ) {`
    Header,
    /// `( value ) {`, and an arm's `=>` in the block.
    MatchHeader,
    /// `(Duration dt) {`
    FrameHeader,
    /// `(Todo t of todos) {`
    ForHeader,
    /// `{`
    Block,
    /// `response {`
    ResponseBlock,
    /// `{` or `if`
    ElseBranch,
    /// `Todo t = …`
    Variable,
    /// `mut`
    Mut,
    /// `CanvasElement canvas`, or a `cookie`'s `string theme`.
    TypeAndName,
    /// `void f(`. With no type, the function is told by [`foreign_function_at`], whose one error says
    /// both.
    ///
    /// [`foreign_function_at`]: crate::parser::stmt::foreign_function_at
    Function,
    /// `{ a } from "…"`, `* as a from "…"`, `a from "…"` or `"…"`
    Imported,
    /// Another declaration.
    Exported,
    /// `function`
    ExposedFunction,
    /// `Todo {`
    NameAndBlock,
    /// `Card(`
    NameAndParams,
    /// `State = …`
    NameAndMembers,
    /// `Show for Todo {`
    Implemented,
    /// `todos from "…"`
    NameAndSource,
    /// `User`, or a `tag`'s `Todo(string id)`.
    NameAlone,
    /// `"…" {`
    TextAndBlock,
}

/// The keywords that something follows, and what. One that stands alone, like `break`, reads as a
/// name, so only name lookup can tell a misspelling of it.
const KEYWORDS: [(&str, Follow); 48] = [
    ("return", Follow::Value),
    ("raise", Follow::Value),
    ("await", Follow::Value),
    ("assert", Follow::Value),
    ("provide", Follow::Value),
    ("mock", Follow::Value),
    ("if", Follow::Header),
    ("while", Follow::Header),
    ("match", Follow::MatchHeader),
    ("for", Follow::ForHeader),
    ("every", Follow::Header),
    ("after", Follow::Header),
    ("after", Follow::ResponseBlock),
    ("everyFrame", Follow::FrameHeader),
    ("else", Follow::ElseBranch),
    ("effect", Follow::Block),
    ("head", Follow::Block),
    ("style", Follow::Block),
    ("config", Follow::Block),
    ("tokens", Follow::Block),
    ("messages", Follow::Block),
    ("mut", Follow::Variable),
    ("derived", Follow::Variable),
    ("source", Follow::Variable),
    ("mount", Follow::Variable),
    ("url", Follow::Mut),
    ("local", Follow::Mut),
    ("ref", Follow::TypeAndName),
    ("function", Follow::Function),
    ("import", Follow::Imported),
    ("export", Follow::Exported),
    ("expose", Follow::ExposedFunction),
    ("component", Follow::NameAndParams),
    ("page", Follow::NameAndParams),
    ("layout", Follow::NameAndParams),
    ("newtype", Follow::NameAndParams),
    ("record", Follow::NameAndBlock),
    ("interface", Follow::NameAndBlock),
    ("store", Follow::NameAndBlock),
    ("theme", Follow::NameAndBlock),
    ("union", Follow::NameAndMembers),
    ("impl", Follow::Implemented),
    ("collection", Follow::NameAndSource),
    ("session", Follow::NameAlone),
    ("tag", Follow::NameAlone),
    ("cookie", Follow::TypeAndName),
    ("metric", Follow::TypeAndName),
    ("test", Follow::TextAndBlock),
];

/// Reads the word at the cursor as the keyword it misspells, with its one error, if it stands at
/// `place` where only that keyword can.
pub(crate) fn read_misspelled_keyword(p: &mut Parser<'_>, place: KeywordPlace) {
    if !p.at(SyntaxKind::NAME) || p.nth_break_before(1) || !is_apart_from_next(p, 0) {
        return;
    }
    // Most names go on as no keyword does: `a.b`, `a = b`, `a(b)`.
    let goes_on_as_a_name = match p.nth(1) {
        SyntaxKind::DOT | SyntaxKind::EQ | SyntaxKind::L_BRACKET => true,
        SyntaxKind::L_PAREN => {
            let is_lambda =
                parens::after_parens(p, 1).is_some_and(|after| after.kind == SyntaxKind::FAT_ARROW);
            !is_lambda && !has_block(p, 0)
        }
        _ => false,
    };
    if goes_on_as_a_name {
        return;
    }
    let written = p.current_text();
    if !may_misspell(written) || laros_name_of(written).is_some() {
        return;
    }
    // Nearly every other word stops here, before the text after it is read for each keyword.
    if nearest(written, KEYWORDS.iter().map(|&(keyword, _)| keyword)).is_none() {
        return;
    }
    let may_be_text = place == KeywordPlace::Statement(StmtList::UiBody) && junk::at_text_line(p);
    let mut possible = Vec::new();
    for (keyword, follow) in KEYWORDS {
        if stands_at(p, keyword, place)
            && nearest(written, [keyword]).is_some()
            && follows(p, keyword, follow)
            && !(may_be_text && matches!(follow, Follow::Value | Follow::NameAlone))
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
        if let Some(condition) = condition.filter(|_| is_header) {
            let advice = else_if_instead(p, Some(condition));
            read_with_advice(p, has_at, "else", advice);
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
pub(crate) fn misspells_else(written: &str) -> bool {
    may_misspell(written) && nearest(written, ["else"]).is_some()
}

/// Whether `written` is a misspelling of another language's `else if` in one word: `elseIf`.
pub(crate) fn misspells_else_if(written: &str) -> bool {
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
pub(crate) fn read_as_keyword(p: &mut Parser<'_>, has_at: bool, keyword: &'static str) {
    read_with_advice(p, has_at, keyword, did_you_mean(keyword));
}

/// [`read_as_keyword`], with the error's `advice`.
fn read_with_advice(p: &mut Parser<'_>, has_at: bool, keyword: &'static str, advice: Arg) {
    let n = usize::from(has_at);
    let whole = p.current_range().cover(p.nth_range(n));
    let written = Arg::Text(p.text()[whole].into());
    p.error_at(
        S159 {
            word: written,
            fix: advice,
        },
        whole,
    );
    p.read_word_as(n, keyword);
}

fn did_you_mean(keyword: &str) -> Arg {
    Arg::Note(
        NoteId::DidYouMeanTheKeyword,
        [Arg::Text(keyword.into())].into(),
    )
}

/// Whether `written` can be a misspelling at all: not a keyword itself, nor a word of another
/// language that's no misspelling, though it's a letter away from one of Laros's.
pub(super) fn may_misspell(written: &str) -> bool {
    written.len() > 1
        && written != "def"
        && !borrowed::is_borrowed_word(written)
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

/// Whether what stands after the word at the cursor is what `keyword` has there, as `follow` says,
/// and goes on from no name.
pub(super) fn follows(p: &mut Parser<'_>, keyword: &str, follow: Follow) -> bool {
    let next = p.nth(1);
    let is_type = p
        .current_text()
        .starts_with(|c: char| c.is_ascii_uppercase());
    match follow {
        Follow::Value => match next {
            // `Todo { … }` makes a record, and `List<Todo>` is a type.
            SyntaxKind::L_BRACE => keyword == "return" && !is_type,
            SyntaxKind::LT if is_type => false,
            _ => starts_value_after_word(p, 1),
        },
        Follow::Header => has_block(p, 0) && !holds_parameter(p),
        Follow::MatchHeader => has_block(p, 0) && is_before_arm(p),
        Follow::FrameHeader => has_block(p, 0),
        Follow::ForHeader => has_block(p, 0) && holds_item_of_list(p),
        Follow::Block => next == SyntaxKind::L_BRACE && !is_type,
        Follow::ResponseBlock => {
            p.nth_is_contextual_kw(1, "response") && p.nth(2) == SyntaxKind::L_BRACE
        }
        Follow::ElseBranch => {
            next == SyntaxKind::KW_IF || (next == SyntaxKind::L_BRACE && !is_type)
        }
        Follow::Variable => name_after_type(p).is_some_and(|end| p.nth(end) == SyntaxKind::EQ),
        Follow::Mut => next == SyntaxKind::KW_MUT,
        Follow::TypeAndName => name_after_type(p).is_some_and(|end| ends_line(p, end)),
        Follow::Function => name_after_type(p).is_some_and(|end| p.nth(end) == SyntaxKind::L_PAREN),
        Follow::Imported => match next {
            SyntaxKind::L_BRACE => !is_type,
            SyntaxKind::STAR => p.nth_is_contextual_kw(2, "as") && p.nth(3) == SyntaxKind::NAME,
            SyntaxKind::NAME => p.nth_is_contextual_kw(2, "from"),
            SyntaxKind::STRING_OPEN => true,
            _ => false,
        },
        Follow::Exported => starts_declaration_after_word(p),
        Follow::ExposedFunction => next == SyntaxKind::KW_FUNCTION,
        Follow::NameAndBlock => after_type_name(p) == Some(SyntaxKind::L_BRACE),
        Follow::NameAndParams => after_type_name(p) == Some(SyntaxKind::L_PAREN),
        Follow::NameAndMembers => after_type_name(p) == Some(SyntaxKind::EQ),
        Follow::Implemented => matches!(
            after_type_name(p),
            Some(SyntaxKind::KW_FOR | SyntaxKind::L_BRACE)
        ),
        Follow::NameAndSource => next == SyntaxKind::NAME && p.nth_is_contextual_kw(2, "from"),
        Follow::NameAlone => {
            next == SyntaxKind::NAME
                && (ends_line(p, 2) || (keyword == "tag" && p.nth(2) == SyntaxKind::L_PAREN))
        }
        Follow::TextAndBlock => next == SyntaxKind::STRING_OPEN && junk::string_before_block(p, 1),
    }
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

/// Whether the parentheses after the word at the cursor hold an `of`, or what other languages have
/// there: an `in`, or a `;`.
fn holds_item_of_list(p: &mut Parser<'_>) -> bool {
    let Some((close, _)) = parens::close_of(p, 1) else {
        return false;
    };
    let mut tokens = TokensAhead::from(2);
    loop {
        let token = tokens.next(p);
        if token.start >= close.start {
            return false;
        }
        let is_found = token.kind == SyntaxKind::SEMI
            || parens::is_word(p, token, "of")
            || parens::is_word(p, token, "in");
        if is_found {
            return true;
        }
    }
}

/// Whether the block after the word at the cursor and its parentheses starts with an arm of a
/// `match`: a pattern on one line, then `=>`.
pub(super) fn is_before_arm(p: &mut Parser<'_>) -> bool {
    const LONGEST_PATTERN: usize = 32;
    let Some((_, mut tokens)) = parens::close_of(p, 1) else {
        return false;
    };
    tokens.next(p); // `{`
    let mut open = 0usize;
    for read in 0..LONGEST_PATTERN {
        let token = tokens.next(p);
        match token.kind {
            SyntaxKind::FAT_ARROW if open == 0 => return read > 0,
            SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET | SyntaxKind::L_BRACE => open += 1,
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::R_BRACE if open > 0 => {
                open -= 1;
            }
            SyntaxKind::R_PAREN
            | SyntaxKind::R_BRACKET
            | SyntaxKind::R_BRACE
            | SyntaxKind::SEMI
            | SyntaxKind::EOF => return false,
            _ if read > 0 && token.break_before => return false,
            _ => {}
        }
    }
    false
}

/// The lookahead token after a type and a name on the line of the word at the cursor.
fn name_after_type(p: &mut Parser<'_>) -> Option<usize> {
    let ty = type_in_code_at(p, 1)?;
    (p.nth(ty.end) == SyntaxKind::NAME && !p.nth_break_before(ty.end)).then_some(ty.end + 1)
}

/// What stands after the name of a type, with its type parameters if it has some, that follows the
/// word at the cursor.
fn after_type_name(p: &mut Parser<'_>) -> Option<SyntaxKind> {
    let is_type =
        p.nth(1) == SyntaxKind::NAME && p.nth_text(1).starts_with(|c: char| c.is_ascii_uppercase());
    let end = p.scan_type_lookahead(1).filter(|_| is_type)?;
    Some(p.nth(end))
}

/// Whether what an `export` stands before follows the word at the cursor.
fn starts_declaration_after_word(p: &mut Parser<'_>) -> bool {
    match p.nth(1) {
        SyntaxKind::KW_FUNCTION | SyntaxKind::L_BRACE => true,
        // `a * as` alone multiplies.
        SyntaxKind::STAR => {
            (p.nth_is_contextual_kw(2, "from") && p.nth(3) == SyntaxKind::STRING_OPEN)
                || (p.nth_is_contextual_kw(2, "as") && p.nth(3) == SyntaxKind::NAME)
        }
        SyntaxKind::NAME => {
            let word = p.nth_text(1);
            let declares = matches!(
                word,
                "default" | "async" | "const" | "let" | "var" | "type" | "enum" | "class"
            ) || is_keyword(word);
            (declares && !p.nth_break_before(2) && !p.continues_value_at(2))
                || name_after_type(p).is_some_and(|end| p.nth(end) == SyntaxKind::EQ)
        }
        _ => name_after_type(p).is_some_and(|end| p.nth(end) == SyntaxKind::EQ),
    }
}

#[cfg(test)]
mod tests;
