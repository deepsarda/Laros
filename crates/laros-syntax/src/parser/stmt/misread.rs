//! Where a value's declaration written in another language's words or order starts a statement:
//! `let x = 3`, `string[] a = []`, `local string a = ""`, `x: number = 3`.
//!
//! What such a declaration looks like is told by [`pair_at`], as everywhere. Here a value, a
//! statement or a line of text could start the same way, so this decides which it is.

use laros_base::Name;
use laros_diagnostics::{Arg, messages::S085};

use crate::SyntaxKind;
use crate::parser::foreign::{
    After, Form, Pair, Place, Stands, Word, at_foreign_null, laros_name_of, pair_at,
    parse_covered_value, parse_pair_of_statement,
};
use crate::parser::stmt::junk::ends_line;
use crate::parser::stmt::{
    ContextualStmt, StmtList, ValueSite, borrowed, contextual_stmt_at, decl, misplaced, several,
};
use crate::parser::{Parser, expr};

/// Whether the word at the cursor starts something else than a declaration written another way: one
/// of the language's own, like `union U = A | B`, wherever it stands, a statement of the
/// language's, or another language's, like `throw e` or `not c`.
pub(super) fn is_another_statement(p: &mut Parser<'_>, site: ValueSite) -> bool {
    !matches!(contextual_stmt_at(p), None | Some(ContextualStmt::Value))
        || misplaced::at_top_level_item(p, StmtList::Code)
        || (site == ValueSite::Body && (borrowed::at_borrowed_stmt(p) || expr::at_foreign_word(p)))
}

/// The declaration at the cursor that's written another way than Laros writes one, in a list of
/// kind `list`, where [no other statement](is_another_statement) starts. In a body that produces
/// markup, a line of words is text (`S024`), as `size: string` and `hello there` are, so there more
/// tells a declaration without a value than a type and a name.
///
/// A file's top level holds only constants, so there one with a modifier is no declaration.
pub(super) fn misread_at(p: &mut Parser<'_>, site: ValueSite, list: StmtList) -> Option<Pair> {
    let pair = pair_at(p, 0, Place::Value(site))?;
    let declares = (0..pair.words).any(|n| pair.word(p, n) == Some(Word::Declares));
    if site == ValueSite::File && !declares && !pair.modifiers(p).is_empty() {
        return None;
    }
    let accepted = match pair.after {
        After::Value | After::ColonValue => true,
        After::Type(ty) => {
            p.nth(ty.end) == SyntaxKind::EQ
                || (p.nth(ty.end) == SyntaxKind::COMMA && is_told_by_words(p, pair))
                || (ends_line(p, ty.end) && (list != StmtList::UiBody || is_told_by_words(p, pair)))
        }
        After::BrokenType => false,
        After::End | After::Other if site == ValueSite::File => {
            pair.ty.is_some() || pair.word(p, 0) == Some(Word::Declares)
        }
        After::End | After::Other => stands_without_value(p, pair, list),
    };
    // The value declaration's own production reads one as Laros writes it.
    let is_right = pair.ty.is_some_and(|ty| ty.form == Form::Laros) && pair.is_in_order(p);
    (accepted && !is_right).then_some(pair)
}

/// Whether `pair`, with no value, is a declaration still.
fn stands_without_value(p: &mut Parser<'_>, pair: Pair, list: StmtList) -> bool {
    let ends = pair.after == After::End;
    let first = pair.word(p, 0);
    if first == Some(Word::Mut) {
        return true;
    }
    if list == StmtList::UiBody {
        // `let me know` is text, as `local news` and `short story` are.
        let of_language = pair.ty.is_some_and(|ty| {
            // `Tom & Jerry run` is text too.
            (matches!(ty.form, Form::TypeScript | Form::Void) && !ty.is_joined(p))
                || matches!(
                    p.nth(ty.start),
                    SyntaxKind::KW_STRING | SyntaxKind::KW_NUMBER | SyntaxKind::KW_BOOLEAN
                )
        });
        // `string[] a, b` and `let a, b`: more names follow. `let me see, please` is text.
        let goes_on = p.nth(pair.name + 1) == SyntaxKind::COMMA
            && (pair.ty.is_some() || several::has_names_alone(p, pair.name));
        // `int a` and `int a, b` are none, and `int a b` and `int a.` are.
        let is_word = pair.words == 0 && pair.ty.is_some_and(|ty| ty.is_word_for_type(p));
        return (is_word && several::has_names_alone(p, pair.name))
            || ((ends || goes_on) && (of_language || is_told_by_words(p, pair)));
    }
    if list == StmtList::Insertion && is_two_words(p, pair) {
        return false; // a value, and a word left over
    }
    // `hello there` is one, and so is `hello there, you`; `print user.name` is a word and a value.
    let goes_on_as_words = matches!(
        p.nth(pair.name + 1),
        SyntaxKind::NAME | SyntaxKind::COMMA | SyntaxKind::COLON | SyntaxKind::BANG
    );
    match pair.ty {
        Some(ty) => {
            pair.words > 0
                || pair.late > 0
                || (ty.form != Form::Laros && ends)
                || (ty.is_word_for_type(p) && goes_on_as_words)
        }
        None => first != Some(Word::Unknown) || ends || goes_on_as_words,
    }
}

/// Whether the words of `pair` tell that it's no line of text: a `mut` is one of them, or the only
/// one is a `let`, `const` or `var`. `let us begin` has another word before its last.
fn is_told_by_words(p: &mut Parser<'_>, pair: Pair) -> bool {
    let is_mut = (0..pair.words).any(|n| pair.word(p, n) == Some(Word::Mut));
    is_mut || (pair.words == 1 && pair.word(p, 0) == Some(Word::Declares))
}

/// Reads the declaration at the cursor, which `stands` there, into the node open around it, with its
/// one error, and returns that node's kind.
pub(super) fn parse_misread(
    p: &mut Parser<'_>,
    pair: Pair,
    site: ValueSite,
    stands: Stands,
) -> SyntaxKind {
    if is_two_words(p, pair) {
        parse_two_words(p);
        return SyntaxKind::VALUE_DECL;
    }
    if pair.is_in_order(p) {
        // Only its type is written another way.
        return decl::parse_value_decl_inner(p, site);
    }
    let covers_value = parse_pair_of_statement(p, pair, stands).covers_value;
    if p.eat(SyntaxKind::EQ) {
        if covers_value && at_foreign_null(p, 0) {
            parse_covered_value(p);
        } else {
            decl::parse_stmt_value(p, "=");
        }
    } else if !several::at_another(p) {
        p.recover_rest_of_statement();
    }
    SyntaxKind::VALUE_DECL
}

/// Whether `pair` is only two words that say nothing, like `hello there`.
fn is_two_words(p: &mut Parser<'_>, pair: Pair) -> bool {
    pair.words == 1
        && pair.ty.is_none()
        && matches!(pair.after, After::End | After::Other)
        && pair.word(p, 0) == Some(Word::Unknown)
        && laros_name_of(p.current_text()).is_none()
}

/// Two words where code goes: a declaration that stops after its name, so the second has no
/// starting value (Language specification → Markup → Text, rule 2). What was meant isn't known, so
/// neither is looked up, and nothing is declared.
fn parse_two_words(p: &mut Parser<'_>) {
    let err = p.start();
    p.bump();
    let name = p.current_range();
    let written = Arg::Name(Name::new(p.current_text()));
    p.error_at(S085 { name: written }, name);
    p.skip_rest_of_line();
    err.complete(p, SyntaxKind::ERROR);
}
