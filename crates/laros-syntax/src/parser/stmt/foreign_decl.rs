//! A declaration written as in another language, in a body or at a file's top level: `let x = 3`,
//! `type User = { … }`, `enum Color { Red, Green }`, `class User { … }`, `int x = 3`,
//! `int f() { … }`, `const f = () => …` (Language specification → Declarations).
//!
//! Each is one error at its first word, which says what to write here. None of the words is a
//! keyword, so one only starts a declaration with a name after it on its line, and with what the
//! other language writes next: a value, a call or an assignment of that name reads as ever.

use laros_diagnostics::{Code, NoteId};

use crate::SyntaxKind;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::foreign::{
    MOST_PARTS, Stands, TypeInLaros, in_upper_camel_case, is_declaring_word, report_word,
    type_in_laros, union_example, whole_type_at,
};
use crate::parser::parts::{self, Names};
use crate::parser::stmt::decl::ValueSite;
use crate::parser::stmt::foreign_call::{foreign_call_at, parse_foreign_call};
use crate::parser::stmt::junk::ends_line;
use crate::parser::stmt::{
    StmtList, decl, foreign_function, misplaced, misread, parse_foreign_function, several,
};
use crate::parser::type_scan::{LtBelow, TypeNames};
use crate::parser::{Parser, decls};

/// Reads the declaration at the cursor that's written as in another language, if one stands there,
/// into the node open around it, and returns that node's kind. A value is still a `VALUE_DECL`, and
/// a function kept in a constant a `FUNCTION_DECL`, so its name is declared; anything else is an
/// error node through its end.
pub(crate) fn parse_foreign_declaration(p: &mut Parser<'_>, site: ValueSite) -> Option<SyntaxKind> {
    parse_in_list(p, site, StmtList::Code)
}

/// [`parse_foreign_declaration`] in a body's list of kind `list`: where a body produces markup, a
/// line of words is text.
pub(super) fn parse_in_list(
    p: &mut Parser<'_>,
    site: ValueSite,
    list: StmtList,
) -> Option<SyntaxKind> {
    if let Some(word) = word_at(p, 0) {
        parse_declaration(p, word);
        return Some(SyntaxKind::ERROR);
    }
    if let Some(several) = several::several_at(p, site) {
        several::parse_several(p, several);
        return Some(SyntaxKind::ERROR);
    }
    if let Some(function) = decls::constant_function_at(p, 0) {
        decls::parse_constant_function(p, function);
        return Some(SyntaxKind::FUNCTION_DECL);
    }
    if let Some(declaration) = foreign_call_at(p) {
        parse_foreign_call(p, declaration);
        return Some(SyntaxKind::ERROR);
    }
    if let Some(value) = parts_value_at(p) {
        parse_value_in_parts(p, value);
        return Some(SyntaxKind::ERROR);
    }
    if misread::is_another_statement(p, site) {
        return None;
    }
    if let Some(function) = foreign_function::at_statement(p) {
        parse_foreign_function(p, function, "() { … }");
        return Some(SyntaxKind::ERROR);
    }
    let misread = misread::misread_at(p, site, list)?;
    if let Some(several) = several::several_of(p, misread) {
        several::parse_several(p, several);
        return Some(SyntaxKind::ERROR);
    }
    let stands = Stands::here(p, list);
    Some(misread::parse_misread(p, misread, site, stands))
}

/// Whether a declaration written as in another language stands at the cursor in a list of
/// statements.
pub(super) fn at_foreign_declaration(p: &mut Parser<'_>) -> bool {
    word_at(p, 0).is_some()
        || several::several_at(p, ValueSite::Body).is_some()
        || parts_value_at(p).is_some()
        || decls::constant_function_at(p, 0).is_some()
        || foreign_call_at(p).is_some()
        || (!misread::is_another_statement(p, ValueSite::Body)
            && (foreign_function::at_statement(p).is_some()
                || misread::misread_at(p, ValueSite::Body, StmtList::Code).is_some()))
}

/// Whether a [foreign declaration](at_foreign_declaration) stands at the cursor that has its error at
/// its first word, like `class A { }`, `void f() { }` and `let x = 1`, and not at a value's type.
pub(super) fn at_foreign_word(p: &mut Parser<'_>) -> bool {
    at_foreign_declaration(p)
        && (word_at(p, 0).is_some()
            || is_declaring_word(p, 0)
            || foreign_function::at_statement(p).is_some())
}

/// What a word of another language declares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Declares {
    /// `type`.
    Type,
    /// `enum`.
    Enum,
    /// `class`, or `struct`.
    Class,
}

/// What lookahead token `n` declares, when it's a word that does, with a name after it.
fn word_at(p: &mut Parser<'_>, n: usize) -> Option<Declares> {
    if p.nth(n) != SyntaxKind::NAME || p.nth(n + 1) != SyntaxKind::NAME || p.nth_break_before(n + 1)
    {
        return None;
    }
    let after = n + 2;
    let (word, declares) = match p.nth_text(n) {
        "type" => (
            Declares::Type,
            matches!(p.nth(after), SyntaxKind::EQ | SyntaxKind::LT),
        ),
        "enum" => (Declares::Enum, p.nth(after) == SyntaxKind::L_BRACE),
        "class" | "struct" => (
            Declares::Class,
            matches!(p.nth(after), SyntaxKind::L_BRACE | SyntaxKind::LT)
                || p.nth_is_contextual_kw(after, "extends")
                || p.nth_is_contextual_kw(after, "implements"),
        ),
        _ => return None,
    };
    declares.then_some(word)
}

/// A type's declaration: one error at its word, and the rest skipped with it.
fn parse_declaration(p: &mut Parser<'_>, word: Declares) {
    let (instead, example) = match word {
        Declares::Type => type_instead(p),
        Declares::Enum => (NoteId::AUnion, enum_example(p)),
        Declares::Class => {
            let name = type_name(p);
            let example = format!(
                "record {name} {{ … }} for its data, and impl {name} {{ … }} for its methods"
            );
            (NoteId::ARecord, example)
        }
    };
    let word = p.current_range();
    report_word(p, word, instead, example);
    misplaced::bump_through_name(p);
    misplaced::skip_declaration(p);
}

/// What stands for `type Name = …`, by what follows the `=`: a record for braces and for a type
/// made out of another's fields, a union for types with a `|` between them, and a newtype for
/// anything else.
fn type_instead(p: &mut Parser<'_>) -> (NoteId, String) {
    let name = type_name(p);
    let mut value = 2;
    while p.nth(value) != SyntaxKind::EQ && !ends_line(p, value) {
        value += 1; // type parameters
    }
    value += 1;
    let made_of_another = p.nth(value) == SyntaxKind::NAME
        && type_in_laros(p.nth_text(value)) == Some(TypeInLaros::MadeOfAnother);
    let a_record = (NoteId::ARecord, format!("record {name} {{ … }}"));
    let holds_fields =
        p.nth(value) == SyntaxKind::L_BRACE && p.nth(value + 1) != SyntaxKind::L_BRACKET;
    if made_of_another || holds_fields {
        return a_record;
    }
    let start = usize::from(p.nth_range(value).start());
    if let Some(cases) = cases_joined_by_pipes(p, start) {
        return (NoteId::AUnion, union_example(&name, &cases));
    }
    let whole = whole_type_at(p, value, TypeNames::Foreign, LtBelow::TypeArgs)
        .filter(|ty| ends_line(p, ty.end));
    let whole = whole.map(|ty| ty.in_laros_leaving_any_out(p));
    if whole
        .as_ref()
        .is_some_and(|ty| ty.made_of_another.is_some())
    {
        return a_record; // `A & B`
    }
    let inside = whole
        .filter(|ty| ty.declares.is_none() && ty.text != "void")
        .map_or_else(|| "string".to_owned(), |ty| ty.text);
    (NoteId::ANewtype, format!("newtype {name}({inside})"))
}

/// How many tokens of a type are read for its `|`s.
const LONGEST_UNION: usize = 64;

/// The members of the type written from byte `at` on, when a `|` joins them. Empty when one of
/// them is no plain name.
fn cases_joined_by_pipes(p: &Parser<'_>, mut at: usize) -> Option<Vec<String>> {
    let mut cases = Vec::new();
    let mut joined = false;
    let mut plain = true;
    let mut after_pipe = true;
    for _ in 0..LONGEST_UNION {
        let token = code_at(p, at);
        let pipe = token.kind == SyntaxKind::PIPE;
        let ends = matches!(
            token.kind,
            SyntaxKind::EOF | SyntaxKind::SEMI | SyntaxKind::R_BRACE
        ) || (!pipe && !after_pipe && p.text()[at..token.start].contains('\n'));
        if ends {
            break;
        }
        joined |= pipe;
        if !pipe {
            plain &= after_pipe;
            cases.extend(case_name(p, token));
        }
        after_pipe = pipe;
        at = token.end;
    }
    if !plain {
        cases.clear();
    }
    joined.then_some(cases)
}

/// `union Color = Red | Green` for the `enum` at the cursor, with its own names.
fn enum_example(p: &mut Parser<'_>) -> String {
    let name = type_name(p);
    let open = p.nth_range(2);
    union_example(&name, &enum_cases(p, usize::from(open.end())))
}

/// The names of an `enum`'s members, which start at byte `at`, as a union names them, or one more
/// of them than a message shows.
pub(crate) fn enum_cases(p: &Parser<'_>, mut at: usize) -> Vec<String> {
    let mut cases = Vec::new();
    // Past the name, each member may be given a value: `Red = "red"`.
    while cases.len() <= MOST_PARTS {
        let member = code_at(p, at);
        let Some(case) = case_name(p, member) else {
            break;
        };
        cases.push(case);
        let mut read_to = member.end;
        let mut token = code_at(p, read_to);
        while !matches!(
            token.kind,
            SyntaxKind::COMMA | SyntaxKind::R_BRACE | SyntaxKind::EOF
        ) && !p.text()[read_to..token.start].contains('\n')
        {
            // The token is read with the blanks after it, as a string may go on over lines.
            read_to = token.start;
            token = code_at(p, token.end);
        }
        if token.kind != SyntaxKind::COMMA {
            break;
        }
        at = token.end;
    }
    cases
}

/// `token` as a union names a member: a name or a string's words, starting uppercase, or a type of
/// the language as it is. `None` for anything else.
fn case_name(p: &Parser<'_>, token: Ahead) -> Option<String> {
    let text = &p.text()[token.start..token.end];
    match token.kind {
        SyntaxKind::KW_STRING | SyntaxKind::KW_NUMBER | SyntaxKind::KW_BOOLEAN => {
            Some(text.to_owned())
        }
        SyntaxKind::NAME | SyntaxKind::STRING_CLOSE => in_upper_camel_case(text),
        _ => None,
    }
}

/// The name of the type declared at the cursor, after its word, as a type is named.
fn type_name(p: &mut Parser<'_>) -> String {
    let written = p.nth_text(1);
    in_upper_camel_case(written).unwrap_or_else(|| written.to_owned())
}

/// The name at lookahead token `n`, where a value or a function has one, or `other` when none
/// starts as that one does.
pub(super) fn name_or<'a>(p: &mut Parser<'a>, n: usize, other: &'static str) -> &'a str {
    let name = p.nth_text(n);
    if name.starts_with(|c: char| c.is_ascii_lowercase()) {
        name
    } else {
        other
    }
}

/// The declaration of a value taken apart.
#[derive(Debug, Clone, Copy)]
struct ValueInParts {
    /// Where the value starts. There's none yet in `const { a }: Props`, as while it's being typed.
    value: Option<usize>,
}

/// The value taken apart at the cursor, if one is: `const { a, b } = c` or
/// `let [a, b]: string[] = c`.
fn parts_value_at(p: &mut Parser<'_>) -> Option<ValueInParts> {
    if !is_declaring_word(p, 0) || p.nth_is_contiguous_with_prev(1) || !parts::opens_at(p, 1) {
        return None;
    }
    let value = parts::value_after(p, 1);
    (value.is_some() || parts::awaits_value(p, 1)).then_some(ValueInParts { value })
}

/// The declaration of a value taken apart, with its one error at the word: each name is one to
/// declare.
fn parse_value_in_parts(p: &mut Parser<'_>, ValueInParts { value }: ValueInParts) {
    let word = p.current_range();
    let open = p.nth_range(1).start().into();
    let advice = parts::read_each_on_its_own(p, open, value);
    p.error_at(Code::S156, word, [p.quote(word), advice]);
    p.bump();
    parts::parse_parts(p, Names::Values);
    if value.is_none() {
        parts::skip_type_without_value(p);
        return;
    }
    parts::skip_type(p);
    // A string left open in the parts holds the `=` too.
    if p.eat(SyntaxKind::EQ) {
        decl::parse_stmt_value(p, "=");
    }
}
