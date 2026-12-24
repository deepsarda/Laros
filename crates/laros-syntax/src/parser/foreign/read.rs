//! Reading a type and a name written as in another language, with their one error. The name is
//! declared all the same, and how a value is kept stays as it was meant, so whatever uses it below
//! gives nothing more.

use laros_base::TextRange;
use laros_diagnostics::{Code, NoteId};

use crate::SyntaxKind;
use crate::name_case::name_of_value;
use crate::parser::foreign::laros_type::LarosType;
use crate::parser::foreign::names::{is_foreign_null, laros_name_in_type};
use crate::parser::foreign::pair::{After, Pair, Place, Word, is_declaring_word, is_uppercase};
use crate::parser::foreign::report::{
    report_pair, report_type, report_void, report_word, short_value,
};
use crate::parser::foreign::stands::Stands;
use crate::parser::foreign::type_at::{Form, TypeAt, type_at, whole_type_at};
use crate::parser::foreign::undeclared::Takes;
use crate::parser::foreign::value_type::{told_by_body, told_by_value};
use crate::parser::stmt::ValueSite;
use crate::parser::type_scan::{LtBelow, TypeNames};
use crate::parser::{CompletedMarker, Parser, decls, expr};

/// A pair that was read, for a message about what follows it.
#[derive(Debug)]
pub(crate) struct PairRead {
    pub(crate) name: TextRange,
    /// Its type as Laros writes it, if it has one that a value can have.
    pub(crate) ty: Option<String>,
    /// Whether its error speaks for its value too: that of a `let`, a `const` or a `var`, which is
    /// about the whole declaration, or another whose advice writes the value out.
    pub(crate) covers_value: bool,
}

/// Reads the `pair` at the cursor, which is out of Laros's order or has words of another
/// language's, into the node open around it, with its one error.
pub(crate) fn parse_pair(p: &mut Parser<'_>, pair: Pair) -> PairRead {
    parse_pair_of_statement(p, pair, Stands::Freely)
}

/// [`parse_pair`] in a statement that `stands` there.
pub(crate) fn parse_pair_of_statement(p: &mut Parser<'_>, pair: Pair, stands: Stands) -> PairRead {
    let in_laros = pair.type_in_laros(p);
    let name = p.nth_range(pair.name);
    let is_declared = (0..pair.words).any(|n| pair.word(p, n) == Some(Word::Declares));
    let has_short_value = !short_value(p, pair).is_empty();
    let from = p.checkpoint();
    // A type with a mistake of its own has that one alone, unless a word before is wrong too.
    if pair.after != After::BrokenType || pair.words > 0 {
        let to_write = match pair.place {
            Place::WithDefault(_) | Place::Alone | Place::AfterWord => {
                name_of_value(&p.text()[name])
            }
            Place::Value(_) | Place::Item => name_to_write(p, pair.name),
        };
        report_pair(p, pair, in_laros.as_ref(), &to_write, stands);
    }
    let writes_value = has_short_value
        && p.codes_since(from.errors())
            .any(|code| matches!(code, Code::S149 | Code::S174));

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
        covers_value: is_declared || writes_value,
    }
}

/// Reads the value after the `=` before the cursor, where an error already says what to write for
/// it. An `undefined` or a `nil` that's all of it is a `null` there, so it's an error node: a value
/// that's lost, of which nothing more is said.
pub(crate) fn parse_covered_value(p: &mut Parser<'_>) {
    let value = expr::expect_expr_after(p, "=");
    if let Some(value) = value
        && let Some(written) = value.span(p)
        && is_foreign_null(&p.text()[written])
    {
        value.restate(p, SyntaxKind::ERROR);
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
    let Some(ty) = whole_type_at(p, 0, TypeNames::Any, LtBelow::TypeArgs) else {
        let _ = decls::parse_type_node(p);
        return None;
    };
    let laros = ty.in_laros(p);
    parse_type_of_pair(p, ty);
    Some(laros)
}

/// Reads the type `ty` at the cursor, which no value has in Laros however it's written, with its
/// one error. Where it's a declaration's, `words` are the ones before it that stay, like `mut `, for
/// a message that writes out all of the declaration, and its place `takes` some types.
pub(crate) fn parse_refused_type(
    p: &mut Parser<'_>,
    ty: TypeAt,
    words: Option<&str>,
    takes: Takes,
) -> (CompletedMarker, LarosType) {
    let mut laros = ty.in_laros(p);
    let written = ty.range(p);
    let has_name = p.nth(ty.end) == SyntaxKind::NAME && !p.nth_break_before(ty.end);
    if has_name {
        laros = match p.nth(ty.end + 1) {
            SyntaxKind::EQ => told_by_value(p, ty, laros, Some(ty.end + 2)),
            SyntaxKind::L_PAREN | SyntaxKind::LT => told_by_body(p, ty, laros, ty.end),
            _ => laros,
        };
    }
    let declaration = words
        .filter(|_| has_name)
        .map(|words| format!("{words}{} {}", laros.text, p.nth_text(ty.end)));
    report_type(p, written, &laros, declaration, takes);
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

/// The type `ty` of a declaration, now at the cursor, as an error node: it's part of a mistake whose
/// error writes it out as it's meant.
pub(crate) fn parse_type_as_error(p: &mut Parser<'_>, ty: TypeAt) {
    parse_as_error(p, ty.at_cursor());
}

/// The type `ty` at the cursor as one error node, with a node for each plain type in it.
fn parse_as_error(p: &mut Parser<'_>, ty: TypeAt) -> CompletedMarker {
    let end = usize::from(ty.range(p).end());
    // Its brackets are part of the mistake, and none of the ones around it.
    let as_written = std::mem::replace(&mut p.reads_closes_as_written, true);
    let err = p.start();
    while p.offset() < end && !p.at(SyntaxKind::EOF) {
        let is_plain = p
            .scan_type_lookahead(0)
            .is_some_and(|after| usize::from(p.nth_range(after - 1).end()) <= end);
        if is_plain {
            let quiet = p.ctx().quiet();
            p.with_ctx(quiet, decls::parse_type);
        } else if p.at(SyntaxKind::NAME) && laros_name_in_type(p.current_text()).is_some() {
            let name = p.start();
            p.bump();
            name.complete(p, SyntaxKind::NAME_TYPE);
        } else if matches!(
            p.current(),
            SyntaxKind::STRING_OPEN | SyntaxKind::BAD_STRING
        ) {
            p.skip_construct();
        } else {
            let may_be_refused = ty.form == Form::Untold || p.at(SyntaxKind::REFUSED_BIT_AND);
            let token = p.checkpoint();
            p.bump();
            if may_be_refused && p.found_mistake_since(token) {
                p.cover_since(token); // the `&` of `Foo & Bar`
            }
        }
    }
    p.reads_closes_as_written = as_written;
    err.complete(p, SyntaxKind::ERROR)
}
