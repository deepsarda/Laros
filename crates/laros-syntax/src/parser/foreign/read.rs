//! Reading a type and a name written as in another language, with their one error. The name is
//! declared all the same, and how a value is kept stays as it was meant, so whatever uses it below
//! gives nothing more.

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::parser::foreign::laros_type::LarosType;
use crate::parser::foreign::names::laros_name_in_type;
use crate::parser::foreign::pair::{After, Pair, Place, Word, is_declaring_word, is_uppercase};
use crate::parser::foreign::report::{report_pair, report_type, report_void, report_word};
use crate::parser::foreign::type_at::{Form, TypeAt, tokens_range, type_at};
use crate::parser::stmt::ValueSite;
use crate::parser::type_scan::TypeNames;
use crate::parser::{CompletedMarker, Parser, decls, expr};

/// A pair that was read, for a message about what follows it.
#[derive(Debug)]
pub(crate) struct PairRead {
    pub(crate) name: TextRange,
    /// Its type as Laros writes it, if it has one that a value can have.
    pub(crate) ty: Option<String>,
}

/// Reads the `pair` at the cursor, which is out of Laros's order or has words of another
/// language's, into the node open around it, with its one error.
pub(crate) fn parse_pair(p: &mut Parser<'_>, pair: Pair) -> PairRead {
    let in_laros = pair.type_in_laros(p);
    let name = p.nth_range(pair.name);
    // A type with a mistake of its own has that one alone, unless a word before is wrong too.
    if pair.after != After::BrokenType || pair.words > 0 {
        let to_write = match pair.place {
            Place::Alone | Place::AfterWord => p.text()[name].to_owned(),
            Place::Value(_) | Place::Item => name_to_write(p, pair.name),
        };
        report_pair(p, pair, in_laros.as_ref(), &to_write);
    }

    let mut words = WordReader::of(p, pair);
    for _ in 0..pair.words {
        words.bump(p);
    }
    if let Some(ty) = pair.ty {
        parse_type_of_pair(p, ty.at_cursor());
    }
    for _ in 0..pair.late {
        words.bump(p);
    }
    decls::parse_name_def(p);
    if matches!(
        pair.after,
        After::Type(_) | After::BrokenType | After::ColonValue
    ) {
        let colon = p.start();
        p.eat(SyntaxKind::QUESTION);
        p.bump();
        colon.complete(p, SyntaxKind::ERROR);
    }
    match pair.after {
        After::Type(ty) => parse_type_of_pair(p, ty.at_cursor()),
        After::BrokenType => {
            let _ = decls::parse_type_node(p);
        }
        _ => {}
    }
    PairRead {
        name,
        ty: in_laros.map(|ty| ty.text),
    }
}

/// Takes the `let`, `const` or `var` at the cursor, if one stands before what's no type and name,
/// like `const 5`, with its error, and returns whether it did. What follows then is read as it is
/// with no such word.
pub(crate) fn refuse_declaring_word(p: &mut Parser<'_>) -> bool {
    if !is_declaring_word(p, 0) {
        return false;
    }
    let word = p.current_range();
    report_word(p, word, NoteId::AType, "string name".to_owned());
    let err = p.start();
    p.bump();
    err.complete(p, SyntaxKind::ERROR);
    true
}

/// Whether a `:=` stands at the cursor, which Go and Python write for a `=`. No valid code has one
/// after a value.
pub(crate) fn at_colon_eq(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::COLON)
        && !p.current_break_before()
        && p.nth(1) == SyntaxKind::EQ
        && p.nth_is_contiguous_with_prev(1)
}

/// Reports the `:=` [at the cursor](at_colon_eq), which stands for `laros`.
pub(crate) fn report_colon_eq(p: &mut Parser<'_>, laros: &str) {
    let operator = tokens_range(p, 0, 2);
    let args = [Arg::Text(":=".into()), expr::write_instead(laros)];
    p.error_with_fix(Code::S149, operator, args, laros);
}

/// Takes the `:` of a `:=` at the cursor, if one stands there after an assignment's target, with its
/// error, and leaves the `=`. What it's to declare a new name has another: [`parse_pair`] reads it.
pub(crate) fn refuse_colon_of_assignment(p: &mut Parser<'_>) {
    if !at_colon_eq(p) {
        return;
    }
    report_colon_eq(p, "=");
    let colon = p.start();
    p.bump();
    colon.complete(p, SyntaxKind::ERROR);
}

/// The name at lookahead token `n` as the message about its declaration writes it. One with a
/// capital is a mistake of its own, reported here, and is written as that error renames it.
pub(crate) fn name_to_write(p: &mut Parser<'_>, n: usize) -> String {
    if is_uppercase(p, n) {
        let range = p.nth_range(n);
        decls::report_uppercase_constant(p, range)
    } else {
        p.nth_text(n).to_owned()
    }
}

/// Takes the words of a pair.
struct WordReader {
    /// The place's own words are tokens of the declaration, so the value is kept as it was meant.
    main: Option<Word>,
    place: Place,
    main_read: bool,
}

impl WordReader {
    fn of(p: &mut Parser<'_>, pair: Pair) -> Self {
        let keeps = match pair.place {
            Place::Value(ValueSite::Body) => pair.modifiers(p),
            _ => Vec::new(),
        };
        let main = keeps
            .iter()
            .copied()
            .find(|word| *word != Word::Mut)
            .or_else(|| keeps.first().copied());
        Self {
            main,
            place: pair.place,
            main_read: false,
        }
    }

    /// Takes the word at the cursor: the main modifier and the `mut` after it as the declaration's
    /// own tokens, and any other in an error node.
    fn bump(&mut self, p: &mut Parser<'_>) {
        let word = super::pair::word_at(p, 0, self.place);
        if word.is_some() && word == self.main && !self.main_read {
            self.main_read = true;
            p.bump_remap(match word {
                Some(Word::Url) => Some(SyntaxKind::URL_KW),
                Some(Word::Local) => Some(SyntaxKind::LOCAL_KW),
                Some(Word::Derived) => Some(SyntaxKind::DERIVED_KW),
                Some(Word::Source) => Some(SyntaxKind::SOURCE_KW),
                _ => None,
            });
        } else if word == Some(Word::Mut)
            && self.main_read
            && matches!(self.main, Some(Word::Url | Word::Local))
        {
            p.bump();
        } else {
            let err = p.start();
            p.bump();
            err.complete(p, SyntaxKind::ERROR);
        }
    }
}

/// The type `ty` of a pair at the cursor, whose error writes it right: one that Laros writes
/// another way is an error node, so nothing is looked up in it.
fn parse_type_of_pair(p: &mut Parser<'_>, ty: TypeAt) {
    if ty.form == Form::Laros && !ty.in_laros(p).changed {
        decls::parse_type(p);
    } else {
        parse_as_error(p, ty);
    }
}

/// Reads the type at the cursor, which is part of a mistake whose error writes it out as it's
/// meant, and returns it as Laros writes it. One with a mistake of its own has that one's error.
pub(crate) fn parse_type_in_a_mistake(p: &mut Parser<'_>) -> Option<LarosType> {
    let Some(ty) = type_at(p, 0, TypeNames::Any) else {
        let _ = decls::parse_type_node(p);
        return None;
    };
    let laros = ty.in_laros(p);
    parse_type_of_pair(p, ty);
    Some(laros)
}

/// Reads the type `ty` at the cursor, which no value has in Laros however it's written, with its
/// one error. Where it's a declaration's, `words` are the ones before it that stay, like `mut `, for
/// a message that writes out all of the declaration.
pub(crate) fn parse_refused_type(
    p: &mut Parser<'_>,
    ty: TypeAt,
    words: Option<&str>,
) -> (CompletedMarker, LarosType) {
    let laros = ty.in_laros(p);
    let written = ty.range(p);
    let has_name = p.nth(ty.end) == SyntaxKind::NAME && !p.nth_break_before(ty.end);
    let declaration = words
        .filter(|_| has_name)
        .map(|words| format!("{words}{} {}", laros.text, p.nth_text(ty.end)));
    report_type(p, written, &laros, declaration);
    (parse_as_error(p, ty), laros)
}

/// Takes the `void` at the cursor, or the `void?`, as the type of the name after it, with its error.
pub(crate) fn parse_void_before_name(p: &mut Parser<'_>, void: TypeAt) {
    let range = void.range(p);
    let name = p.nth_range(void.end);
    report_void(p, range, name);
    parse_as_error(p, void);
}

/// Whether a `void` and a name stand at lookahead token `n`, on one line: no value has that type.
pub(crate) fn void_before_name_at(p: &mut Parser<'_>, n: usize) -> Option<TypeAt> {
    if p.nth(n) != SyntaxKind::KW_VOID {
        return None;
    }
    type_at(p, n, TypeNames::Foreign)
        .filter(|ty| p.nth(ty.end) == SyntaxKind::NAME && !p.nth_break_before(ty.end))
}

/// The type `ty` at the cursor as one error node, with a node for each plain type in it.
fn parse_as_error(p: &mut Parser<'_>, ty: TypeAt) -> CompletedMarker {
    let end = usize::from(ty.range(p).end());
    let err = p.start();
    while p.offset() < end && !p.at(SyntaxKind::EOF) {
        let is_plain = p
            .scan_type_lookahead(0)
            .is_some_and(|after| usize::from(p.nth_range(after - 1).end()) <= end);
        if is_plain {
            let quiet = p.ctx().quiet();
            p.with_ctx(quiet, decls::parse_type);
        } else if p.at(SyntaxKind::NAME) && laros_name_in_type(p.current_text(), false).is_some() {
            let name = p.start();
            p.bump();
            name.complete(p, SyntaxKind::NAME_TYPE);
        } else if matches!(
            p.current(),
            SyntaxKind::STRING_OPEN | SyntaxKind::BAD_STRING
        ) {
            p.skip_construct();
        } else {
            p.bump();
        }
    }
    err.complete(p, SyntaxKind::ERROR)
}
