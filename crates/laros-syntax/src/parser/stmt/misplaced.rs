//! What a body can't hold though Laros has it: a declaration of a file's top level, a statement of
//! a test outside one, and a block with its header missing or wrong.

use laros_base::TextRange;
use laros_diagnostics::messages::{S077, S157};
use laros_diagnostics::words;

use crate::SyntaxKind;
use crate::parser::foreign::{After, Place, pair_at};
use crate::parser::stmt::bodies::{Bodies, BodyOf};
use crate::parser::stmt::borrowed::at_bare_header;
use crate::parser::stmt::junk::ends_line;
use crate::parser::stmt::{
    StmtList, decl, foreign_decl, in_function, parens, parse_block, parse_block_after_response,
    parse_expr_or_assign_stmt, parse_keyword_value_stmt,
};
use crate::parser::{Nest, Parser, decls, expected_found, expr, quoted, token};

/// Parses what a body can't hold at the cursor, in a list of kind `list`, if it starts there: a
/// statement of a test, or a block with no header of its own.
pub(super) fn parse_misplaced(p: &mut Parser<'_>, list: StmtList) -> bool {
    parse_test_stmt_outside(p, list) || parse_block_with_wrong_header(p)
}

/// Whether an item only a file's top level holds starts at the cursor: `import`, `export`,
/// `expose`, or a declaration that a word like `record` starts. In a body that produces markup, a
/// line of nothing but words is text, whatever its first word is. The words of other languages may
/// stand before the declaration, like `private`.
pub(super) fn at_top_level_item(p: &mut Parser<'_>, list: StmtList) -> bool {
    if matches!(
        p.current(),
        SyntaxKind::KW_IMPORT | SyntaxKind::KW_EXPORT | SyntaxKind::KW_EXPOSE
    ) {
        return true;
    }
    if (p.at_contextual_kw("cookie") || p.at_contextual_kw("metric")) && !p.nth_break_before(1) {
        return name_of_cookie(p).is_some();
    }
    let word = decls::words_before_declaration(p);
    decls::is_declaration_at(p, word)
        && !(list == StmtList::UiBody
            && p.nth(word + 1) == SyntaxKind::NAME
            && ends_words(p, word + 2))
}

/// Where the name stands that the `cookie` or the `metric` at the cursor declares, with its type on
/// either side of it. `cookie any day` may be words of a text.
fn name_of_cookie(p: &mut Parser<'_>) -> Option<usize> {
    let pair = pair_at(p, 1, Place::AfterWord)?;
    let has_type =
        matches!(pair.after, After::Type(_)) || pair.ty.is_some_and(|ty| !ty.starts_lowercase(p));
    has_type.then_some(pair.name)
}

/// Whether what stands at lookahead token `n`, after two words, makes them two words of a text: the
/// line's end, another word or a `,`.
fn ends_words(p: &mut Parser<'_>, n: usize) -> bool {
    ends_line(p, n)
        || (p.nth(n) == SyntaxKind::NAME && !p.nth_is_contextual_kw(n, "from"))
        || matches!(
            p.nth(n),
            SyntaxKind::COMMA | SyntaxKind::COLON | SyntaxKind::BANG | SyntaxKind::DOT
        )
}

/// A file's item in a body: one error at the word that declares it (Language specification → Statements),
/// and one error node through its end. After an `export` or an `expose`, a value or a function is a
/// body's own, and is read as one, so the error is at that word, whose quick fix takes it out.
pub(super) fn parse_top_level_item(p: &mut Parser<'_>) {
    let err = p.start();
    // Its place is the mistake, so nothing is said of the words before it.
    for _ in 0..decls::words_before_declaration(p) {
        p.bump();
    }
    let word = p.current_range();
    if matches!(p.current(), SyntaxKind::KW_EXPORT | SyntaxKind::KW_EXPOSE) {
        p.bump();
        if foreign_decl::at_foreign_word(p) || decls::words_before_function(p) > 0 {
            // That word has the one error, on the line below too, so the list always reads it.
            p.last_token_can_end_stmt = false;
        } else {
            read_after_export(p, word);
        }
    } else {
        if p.at(SyntaxKind::KW_IMPORT) {
            p.error_here(S157::Import {});
        } else {
            report_declaration(p);
        }
        bump_through_name(p);
        skip_declaration(p);
    }
    err.complete(p, SyntaxKind::ERROR);
}

/// Reports the declaration at the cursor, which only a file's top level holds.
fn report_declaration(p: &mut Parser<'_>) {
    let word = p.current_range();
    let message = S157::Declaration {
        word: p.quote(word),
    };
    p.error_at(message, word);
}

/// Reads what stands after the refused `export` at `word`, just consumed: nothing, where that's a value or a
/// function on its line, which the list reads as its next item, or a declaration, which is skipped.
fn read_after_export(p: &mut Parser<'_>, word: TextRange) {
    let message = S157::Export {
        word: p.quote(word),
    };
    let is_a_bodys = !p.current_break_before()
        && (p.at(SyntaxKind::KW_FUNCTION)
            || p.is_type_then_value_ident()
            || super::is_upper_type_args_stmt_start(p));
    if is_a_bodys {
        let taken_out = TextRange::new(word.start(), p.current_range().start());
        p.error_with_wider_fix(message, word, taken_out, "");
        p.last_token_can_end_stmt = false;
        return;
    }
    if decls::at_declaration(p) {
        // Without the `export`, it would be the next error.
        report_declaration(p);
        bump_through_name(p);
    } else {
        p.error_at(message, word);
    }
    skip_declaration(p);
}

/// Takes the word at the cursor, which starts a declaration that can't stand there, through the
/// name it declares and the types after that, or an `import`'s names. Each name is a `NAME_DEF`
/// straight in the error node around, so what uses it is known to use a name whose declaration is
/// broken.
pub(crate) fn bump_through_name(p: &mut Parser<'_>) {
    if p.at(SyntaxKind::KW_IMPORT) {
        decls::bump_through_names(p);
        return;
    }
    let name = match p.current_text() {
        "impl" => None, // its type is declared elsewhere
        "cookie" | "metric" => name_of_cookie(p),
        _ => Some(1),
    };
    let name = name.filter(|&n| p.nth(n) == SyntaxKind::NAME && !p.nth_break_before(n));
    p.bump();
    if let Some(name) = name {
        for _ in 1..name {
            p.bump();
        }
        decls::parse_name_def(p);
        decls::bump_types_after_name(p);
    }
}

/// Skips the rest of a declaration that can't stand there, after its word, with its braces, through
/// the line it ends on. One that breaks off never takes the next declaration's line.
pub(crate) fn skip_declaration(p: &mut Parser<'_>) {
    while !at_declaration_end(p) {
        p.skip_construct();
    }
}

/// Whether a declaration that can't stand there ends at the cursor, whatever it lacks.
pub(super) fn at_declaration_end(p: &mut Parser<'_>) -> bool {
    matches!(
        p.current(),
        SyntaxKind::EOF | SyntaxKind::SEMI | SyntaxKind::R_BRACE
    ) || p.at_enclosing_close_bracket()
        || p.statement_ends_at_line_break(false)
        || (p.current_break_before() && at_next_declaration(p))
}

/// Whether the line at the cursor starts another declaration, whatever the one before it lacks, one
/// written as in another language too.
fn at_next_declaration(p: &mut Parser<'_>) -> bool {
    matches!(p.current(), SyntaxKind::KW_FUNCTION | SyntaxKind::KW_MUT)
        || at_top_level_item(p, StmtList::Code)
        || p.is_type_then_value_ident()
        || foreign_decl::at_foreign_word(p)
}

/// `assert`, `mock` or `provide` outside every `test`, where it's an ordinary name (Language
/// specification → Statements → Statements in a test, rule 1), with a value after it as no name
/// has: one error at the word. The statement is read as in a test, so its names still resolve.
fn parse_test_stmt_outside(p: &mut Parser<'_>, list: StmtList) -> bool {
    if p.test_stmts()
        || !(p.at_contextual_kw("assert")
            || p.at_contextual_kw("mock")
            || p.at_contextual_kw("provide"))
        || p.nth_break_before(1)
        || !starts_value(p.nth(1))
        || (list == StmtList::UiBody && p.nth(1) == SyntaxKind::NAME && ends_words(p, 2))
    {
        return false;
    }
    let err = p.start();
    let word = p.current_range();
    let written = p.current_text();
    p.error_of_word(written, words::Place::Statement, word);
    match written {
        "assert" => parse_keyword_value_stmt(p, SyntaxKind::ASSERT_STMT),
        "provide" => parse_keyword_value_stmt(p, SyntaxKind::PROVIDE_STMT),
        _ => decl::parse_mock_stmt(p),
    }
    err.complete(p, SyntaxKind::ERROR);
    true
}

/// Whether a token of `kind`, on a name's line, starts another value: nothing goes on with a name
/// like that.
pub(super) const fn starts_value(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::NAME
            | SyntaxKind::NUMBER
            | SyntaxKind::DURATION_LIT
            | SyntaxKind::SIZE_LIT
            | SyntaxKind::PERCENT_LIT
            | SyntaxKind::STRING_OPEN
            | SyntaxKind::MULTILINE_STRING_OPEN
            | SyntaxKind::BAD_STRING
            | SyntaxKind::KW_TRUE
            | SyntaxKind::KW_FALSE
            | SyntaxKind::KW_NULL
            | SyntaxKind::KW_NOTHING
            | SyntaxKind::KW_NOT_FOUND
            | SyntaxKind::KW_SELF
            | SyntaxKind::BANG
    )
}

/// A block whose header is missing or isn't its own: one error at what stands in its place, and
/// the block is read.
fn parse_block_with_wrong_header(p: &mut Parser<'_>) -> bool {
    if !p.at(SyntaxKind::NAME) {
        return false;
    }
    match p.current_text() {
        "after" | "every" | "everyFrame" if at_broken_timer(p) => parse_broken_timer(p),
        "after" if p.nth_is_contextual_kw(1, "response") && !p.nth_break_before(1) => {
            if !(ends_line(p, 2) || at_parens_then_brace(p, 2)) {
                return false;
            }
            let m = p.start();
            p.bump(); // `after`
            p.bump(); // `response`
            refuse_parens(p, "{");
            parse_block_after_response(p);
            m.complete(p, SyntaxKind::AFTER_RESPONSE_STMT);
        }
        "effect" if at_foreign_head(p, 1) => decl::parse_effect_decl(p),
        // A `mount` keeps the value it makes: code that runs once and keeps nothing is an `effect`.
        "mount" if at_foreign_head(p, 1) => {
            let m = p.start();
            let word = p.current_range();
            p.bump();
            refuse_foreign_head(p, "mount", word);
            parse_body_of_callback(p);
            decl::parse_cleanup_clause(p);
            m.complete(p, SyntaxKind::ERROR);
        }
        "mount" if p.nth(1) == SyntaxKind::L_BRACE => {
            let m = p.start();
            let word = p.current_range();
            p.error_of_word("mount", words::Place::CalledWord, word);
            p.bump();
            parse_block(p);
            decl::parse_cleanup_clause(p);
            m.complete(p, SyntaxKind::ERROR);
        }
        // What it cleans up after stands before it, and takes it with it.
        "cleanup" if p.nth(1) == SyntaxKind::L_BRACE || at_foreign_head(p, 1) => {
            let m = p.start();
            let word = p.current_range();
            if holds_open_string(p, 1) {
                p.bump();
                read_head_with_open_string(p);
            } else {
                p.error_at(
                    S077 {
                        found: p.quote(word),
                    },
                    word,
                );
                p.bump();
                if let Some(head) = skip_foreign_head(p) {
                    p.cover(head);
                }
            }
            parse_body_of_callback(p);
            m.complete(p, SyntaxKind::ERROR);
        }
        _ => return false,
    }
    true
}

/// Whether `after`, `every` or `everyFrame` has its block on its line and no `(` before it, or its
/// parentheses and then a statement where its `{` goes.
fn at_broken_timer(p: &mut Parser<'_>) -> bool {
    if p.nth(1) == SyntaxKind::L_PAREN {
        return parens::after_parens(p, 1).is_some_and(|after| starts_value(after.kind));
    }
    if p.nth_is_contextual_kw(1, "response") {
        return false;
    }
    p.nth(1) == SyntaxKind::L_BRACE || at_bare_header(p) == Some(SyntaxKind::L_BRACE)
}

/// A timer that lacks its parentheses or its braces.
fn parse_broken_timer(p: &mut Parser<'_>) {
    let stmt = p.start();
    let timer = p.start();
    let mut bodies = Bodies::of_statement_here(p, StmtList::Code);
    let of = match p.current_text() {
        "after" => BodyOf::After,
        "every" => BodyOf::Every,
        _ => BodyOf::EveryFrame,
    };
    p.bump();
    let header = p.paren_header(|p| {
        if of == BodyOf::EveryFrame {
            decls::parse_type(p);
            decls::parse_name_def(p);
        } else {
            expr::parse_expr(p);
        }
    });
    in_function(p, |p| bodies.parse_after(p, header, of));
    timer.complete(p, SyntaxKind::TIMER_EXPR);
    stmt.complete(p, SyntaxKind::EXPR_STMT);
}

/// Whether `( … ) {` stands at lookahead token `n`, on the line of the one before.
fn at_parens_then_brace(p: &mut Parser<'_>, n: usize) -> bool {
    !p.nth_break_before(n) && parens::parens_then_brace(p, n)
}

/// Whether the `() =>` of a callback stands at lookahead token `n`, on the line of the word before it, as
/// another language's `effect () => { … }` has one. It may be `async`.
fn at_callback(p: &mut Parser<'_>, n: usize) -> bool {
    let open = n + usize::from(p.nth_is_contextual_kw(n, "async"));
    !p.nth_break_before(n)
        && !p.nth_break_before(open)
        && parens::after_parens(p, open).is_some_and(|after| after.kind == SyntaxKind::FAT_ARROW)
}

/// Whether a word that has only its block in Laros, like `effect`, has more before it at lookahead token
/// `n`: a [callback's `() =>`](at_callback), or the parentheses of a call, `effect() { … }`.
pub(super) fn at_foreign_head(p: &mut Parser<'_>, n: usize) -> bool {
    at_callback(p, n) || at_parens_then_brace(p, n)
}

/// Takes what [stands before the block](at_foreign_head) at the cursor, if anything does, as an error
/// node. Its error is the caller's.
fn skip_foreign_head(p: &mut Parser<'_>) -> Option<TextRange> {
    if !at_foreign_head(p, 0) {
        return None;
    }
    let from = p.checkpoint();
    let err = p.start();
    p.eat(SyntaxKind::NAME); // `async`
    skip_brackets(p);
    p.eat(SyntaxKind::FAT_ARROW);
    err.complete(p, SyntaxKind::ERROR);
    p.span_since(from)
}

/// Whether a string is left open in the [head](at_foreign_head) at lookahead token `n`.
fn holds_open_string(p: &mut Parser<'_>, n: usize) -> bool {
    let open = n + usize::from(p.nth_is_contextual_kw(n, "async"));
    at_foreign_head(p, n) && parens::hold_open_string(p, open)
}

/// Reads the [head](at_foreign_head) at the cursor that a string is left open in. That string's error
/// is the one, since it took what makes the head another language's (Compiler → 10. The front end →
/// The parser → Recovery, rule 3). The block it opened is the token at the cursor from then on.
fn read_head_with_open_string(p: &mut Parser<'_>) {
    let err = p.start();
    p.eat(SyntaxKind::NAME); // `async`
    expr::parse_arg_list(p);
    err.complete(p, SyntaxKind::ERROR);
    let _ = p.at_swallowed_brace();
}

/// [Takes](skip_foreign_head) what stands between the `keyword` at `word`, just consumed, and its block, with
/// one error at the word.
pub(super) fn refuse_foreign_head(p: &mut Parser<'_>, keyword: &str, word: TextRange) {
    if holds_open_string(p, 0) {
        read_head_with_open_string(p);
        return;
    }
    if let Some(head) = skip_foreign_head(p) {
        p.error_of_word(keyword, words::Place::CalledWord, word);
        p.cover(head);
    }
}

/// What a callback runs, after its `=>`: a block, or a value on its line. Returns whether it's a block.
pub(super) fn parse_body_of_callback(p: &mut Parser<'_>) -> bool {
    let is_block = p.at(SyntaxKind::L_BRACE);
    if is_block {
        parse_block(p);
    } else if p.eat_swallowed_block() {
        return true; // a string left open before the `=>` took it, as in `effect("x) => {`
    } else if !ends_line(p, 0) {
        in_function(p, |p| parse_expr_or_assign_stmt(p, StmtList::Code));
    }
    is_block
}

/// Takes the parentheses at the cursor, if any, as one error node with one error, where `expected`
/// follows.
pub(super) fn refuse_parens(p: &mut Parser<'_>, expected: &str) {
    if !p.at(SyntaxKind::L_PAREN) || p.current_break_before() {
        return;
    }
    if parens::hold_open_string(p, 0) {
        read_head_with_open_string(p);
        return;
    }
    let err = p.start();
    let from = p.checkpoint();
    skip_brackets(p);
    if let Some(parens) = p.span_since(from) {
        let found = quoted(p.quote(parens));
        p.error_at(expected_found(token(expected), found, true), parens);
    }
    err.complete(p, SyntaxKind::ERROR);
}

/// Takes the parentheses or the braces at the cursor with all that's in them, which is part of an
/// error that the caller always reports. When a string left open in the parentheses swallowed the
/// `{` after them, as in `switch ("x) {`, it's the token at the cursor from then on.
///
/// They're counted as open while they're read, so ones never closed end where the indentation does
/// (Compiler → 10. The front end → The parser → Recovery, rule 4), and not with the file.
pub(crate) fn skip_brackets(p: &mut Parser<'_>) {
    let (nest, close) = if p.at(SyntaxKind::L_BRACE) {
        (Nest::Block, SyntaxKind::R_BRACE)
    } else {
        (Nest::Paren, SyntaxKind::R_PAREN)
    };
    let from = p.checkpoint();
    let _ = p.nested(nest, |p| {
        p.bump();
        while !(p.at(close) || p.at(SyntaxKind::EOF) || p.at_enclosing_close_bracket()) {
            if nest == Nest::Paren && p.at(SyntaxKind::L_BRACE) && p.last_token_can_end_stmt {
                break; // the body after a `(` left open: `fn g(number a {`
            }
            p.skip_construct();
        }
        p.expect_close();
    });
    if let Some(brackets) = p.span_since(from) {
        p.cover(brackets);
    }
    let _ = p.at_swallowed_brace();
}
