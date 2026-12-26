//! A type declared as in another language, in a body or at a file's top level: `type User = { … }`,
//! `enum Color { Red, Green }`, `class User { … }`, `abstract class Shape`, `trait Shape { … }`
//! (Language specification → Declarations).
//!
//! Its word has a row in the table of words, which says what to write. The name is declared, so what
//! uses it has no error of its own, and the rest is skipped, with its block.

use laros_diagnostics::words::{self, Place, ReadAs, Topic};

use crate::SyntaxKind;
use crate::parser::foreign::{is_foreign_word, is_word_before_a_types, tokens_range};
use crate::parser::stmt::junk::ends_line;
use crate::parser::stmt::misplaced;
use crate::parser::{Parser, decls};

/// A type's declaration, told ahead by lookahead tokens.
#[derive(Debug, Clone, Copy)]
pub(super) struct ForeignType {
    /// What declares it, as its row has it: `class`, or `abstract class`.
    declares: &'static str,
    /// The last of its words. Its name is the next token.
    word: usize,
}

/// The type's declaration at the cursor that's written as in another language, if one stands there.
/// After its name comes what the other language writes next. A name alone, a `(` and a `:` may follow
/// two words of a text too, so there the name starts as a type's does.
pub(super) fn foreign_type_at(p: &mut Parser<'_>) -> Option<ForeignType> {
    foreign_type_from(p, 0)
}

/// [`foreign_type_at`] lookahead token `first`.
fn foreign_type_from(p: &mut Parser<'_>, first: usize) -> Option<ForeignType> {
    let mut word = first;
    while word < first + decls::MOST_WORDS
        && is_word(p, word)
        && is_word_before_a_types(p.nth_text(word))
    {
        word += 1;
    }
    let mut declares = declared_by(p, word)?;
    if word > first {
        let with_word_before = format!("{} {declares}", p.nth_text(word - 1));
        declares = declaring_words(&with_word_before).unwrap_or(declares);
    }
    if declares == "enum" && declared_by(p, word + 1).is_some() {
        word += 1; // Kotlin's `enum class`
    }
    let after = word + 2;
    let is_declared = p.nth(word + 1) == SyntaxKind::NAME
        && if declares == "type" {
            is_type_of_words(p, after)
        } else {
            goes_on(p, after)
        };
    is_declared.then_some(ForeignType { declares, word })
}

/// What the word at lookahead token `n` declares, before a name on its line.
fn declared_by(p: &mut Parser<'_>, n: usize) -> Option<&'static str> {
    if is_word(p, n) {
        declaring_words(p.nth_text(n))
    } else {
        None
    }
}

/// `words` as their row has them, where that's of a declaration with a name and a block that's no
/// function's.
fn declaring_words(words: &str) -> Option<&'static str> {
    let row = words::row(words, Place::Declaration)?.row();
    let declares = row.read_as == ReadAs::Declaration && row.topic != Topic::Functions;
    row.words
        .iter()
        .copied()
        .find(|&word| declares && word == words)
}

/// Whether what stands at lookahead token `after` follows the name behind a `type`: TypeScript's `=`,
/// a block, or Go's types, as in `type User struct {` and `type Id string`.
fn is_type_of_words(p: &mut Parser<'_>, after: usize) -> bool {
    let is_type = matches!(
        p.nth(after),
        SyntaxKind::KW_STRING | SyntaxKind::KW_NUMBER | SyntaxKind::KW_BOOLEAN
    ) || is_foreign_word(p, after);
    match p.nth(after) {
        SyntaxKind::EQ | SyntaxKind::LT | SyntaxKind::L_BRACE => true,
        _ if p.nth_break_before(after) => false,
        SyntaxKind::NAME if p.nth(after + 1) == SyntaxKind::L_BRACE => true,
        _ => is_type && is_upper(p, after - 1) && ends_line(p, after + 1),
    }
}

/// Whether lookahead token `n` is a name with another token after it on its line.
fn is_word(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth(n) == SyntaxKind::NAME && !p.nth_break_before(n + 1)
}

fn is_upper(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth_text(n).starts_with(|c: char| c.is_ascii_uppercase())
}

/// Whether lookahead token `after`, which stands after a type's name, goes on with its declaration
/// or ends it.
fn goes_on(p: &mut Parser<'_>, after: usize) -> bool {
    let may_be = matches!(p.nth(after), SyntaxKind::L_PAREN | SyntaxKind::COLON);
    p.nth(after) == SyntaxKind::L_BRACE
        || (p.nth(after) == SyntaxKind::LT && !p.nth_break_before(after))
        || p.nth_is_contextual_kw(after, "extends")
        || p.nth_is_contextual_kw(after, "implements")
        || ((may_be || ends_line(p, after)) && is_upper(p, after - 1))
}

/// Reads the type's declaration written as in another language after an `export default` at the
/// cursor, `export default class User { … }`, if one stands there. All its words have the one
/// error.
pub(crate) fn parse_type_exported_by_default(p: &mut Parser<'_>) -> bool {
    if !p.at(SyntaxKind::KW_EXPORT) || !p.nth_is_contextual_kw(1, "default") {
        return false;
    }
    let ty = foreign_type_from(p, 2);
    if let Some(ty) = ty {
        parse_foreign_type(p, ty);
    }
    ty.is_some()
}

/// Reads the declaration `ty` at the cursor into the node open around it: one error at its words,
/// and the rest skipped with it.
pub(super) fn parse_foreign_type(p: &mut Parser<'_>, ty: ForeignType) {
    let words = tokens_range(p, 0, ty.word + 1);
    p.error_of_word(ty.declares, Place::Declaration, words);
    for _ in 0..ty.word {
        p.bump();
    }
    misplaced::bump_through_name(p);
    misplaced::skip_declaration(p);
    // What it builds on, its bounds and its block may each start a line of their own.
    while goes_on_below(p) {
        p.skip_construct();
        misplaced::skip_declaration(p);
    }
}

/// Whether the line at the cursor goes on with the type above, which had no block yet.
fn goes_on_below(p: &mut Parser<'_>) -> bool {
    let had_block = p
        .last_token_range()
        .is_some_and(|last| &p.text()[last] == "}");
    let goes_on = matches!(p.current(), SyntaxKind::L_BRACE | SyntaxKind::COLON)
        || matches!(p.current_text(), "extends" | "implements" | "where");
    goes_on && !had_block
}
