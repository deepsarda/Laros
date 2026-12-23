//! A declaration written as in another language, in a body or at a file's top level: `let x = 3`,
//! `type User = { … }`, `enum Color { Red, Green }`, `class User { … }`, `int x = 3`,
//! `int f() { … }` (Language specification → Declarations).
//!
//! Each is one error at its first word, which says what to write here. None of the words is a
//! keyword, so one only starts a declaration with a name after it on its line, and with what the
//! other language writes next: a value, a call or an assignment of that name reads as ever.

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::stmt::decl::ValueSite;
use crate::parser::stmt::junk::ends_line;
use crate::parser::stmt::{
    StmtList, decl, foreign_function, foreign_type, misplaced, misread, parse_foreign_function,
    parts,
};
use crate::parser::{Parser, note};

/// Reads the declaration at the cursor that's written as in another language, if one stands there,
/// into the node open around it, and returns that node's kind. A value is still a `VALUE_DECL`, so
/// its name is declared; anything else is an error node through its end.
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
    if at_parts(p) {
        parse_value_in_parts(p);
        return Some(SyntaxKind::ERROR);
    }
    if misread::is_another_statement(p, site) {
        return None;
    }
    if let Some(function) = foreign_function::at_statement(p, 0) {
        parse_foreign_function(p, function, "() { … }");
        return Some(SyntaxKind::ERROR);
    }
    let misread = misread::misread_at(p, site, list)?;
    misread::parse_misread(p, misread);
    Some(SyntaxKind::VALUE_DECL)
}

/// Whether a declaration written as in another language stands at the cursor in a list of
/// statements.
pub(super) fn at_foreign_declaration(p: &mut Parser<'_>) -> bool {
    word_at(p, 0).is_some()
        || at_parts(p)
        || (!misread::is_another_statement(p, ValueSite::Body)
            && (foreign_function::at_statement(p, 0).is_some()
                || misread::misread_at(p, ValueSite::Body, StmtList::Code).is_some()))
}

/// Whether lookahead token `n` starts a declaration that has its own error at its first word.
pub(super) fn is_foreign_word(p: &mut Parser<'_>, n: usize) -> bool {
    word_at(p, n).is_some()
        || foreign_function::at_statement(p, n).is_some()
        || (misread::is_declaring_word(p, n)
            && matches!(
                p.nth(n + 1),
                SyntaxKind::NAME | SyntaxKind::L_BRACE | SyntaxKind::L_BRACKET
            ))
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
    report_word(p, 0, instead, example);
    misplaced::bump_through_name(p);
    misplaced::skip_declaration(p);
}

/// Reports lookahead token `n`, a word that starts a declaration elsewhere, with what stands for it
/// here and an `example` of that.
pub(super) fn report_word(p: &mut Parser<'_>, n: usize, instead: NoteId, example: String) {
    let range = p.nth_range(n);
    report_words(p, range, instead, example);
}

/// [`report_word`] for the words in `range`.
pub(super) fn report_words(p: &mut Parser<'_>, range: TextRange, instead: NoteId, example: String) {
    p.error_at(
        Code::S156,
        range,
        [p.quote(range), note(instead), Arg::Text(example.into())],
    );
}

/// What stands for `type Name = …`, by what follows the `=`: a record for braces, a union for
/// types with a `|` between them, and a newtype for anything else.
fn type_instead(p: &mut Parser<'_>) -> (NoteId, String) {
    let name = type_name(p);
    let mut value = 2;
    while p.nth(value) != SyntaxKind::EQ && !ends_line(p, value) {
        value += 1; // type parameters
    }
    value += 1;
    if p.nth(value) == SyntaxKind::L_BRACE {
        return (NoteId::ARecord, format!("record {name} {{ … }}"));
    }
    let start = usize::from(p.nth_range(value).start());
    if let Some(cases) = cases_joined_by_pipes(p, start) {
        return (NoteId::AUnion, union_example(&name, &cases));
    }
    let whole = if foreign_type::is_foreign_name(p, value) && ends_line(p, value + 1) {
        Some(value + 1)
    } else {
        foreign_type::scan(p, value).or_else(|| foreign_type::end_of_type(p, value))
    };
    let inside = match whole {
        Some(end) if ends_line(p, end) => {
            foreign_type::in_laros(&p.text()[start..usize::from(p.nth_range(end - 1).end())])
        }
        _ => "string".to_owned(),
    };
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
    let mut at = usize::from(p.nth_range(2).end());
    let mut cases = Vec::new();
    // Past the name, each member may be given a value: `Red = "red"`.
    while cases.len() <= MOST_CASES {
        let member = code_at(p, at);
        let Some(case) = case_name(p, member) else {
            break;
        };
        cases.push(case);
        let mut token = code_at(p, member.end);
        while !matches!(
            token.kind,
            SyntaxKind::COMMA | SyntaxKind::R_BRACE | SyntaxKind::EOF
        ) && !p.text()[member.end..token.start].contains('\n')
        {
            token = code_at(p, token.end);
        }
        if token.kind != SyntaxKind::COMMA {
            break;
        }
        at = token.end;
    }
    union_example(&name, &cases)
}

/// The most cases a message writes out: a `…` stands for more.
const MOST_CASES: usize = 4;

fn union_example(name: &str, cases: &[String]) -> String {
    if cases.is_empty() {
        return format!("union {name} = First | Second");
    }
    let mut written = cases[..cases.len().min(MOST_CASES)].join(" | ");
    if cases.len() > MOST_CASES {
        written.push_str(" | …");
    }
    format!("union {name} = {written}")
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

/// `text`'s words as a type is named: `UserRole` for `user_role`. `None` when it starts with no
/// letter.
fn in_upper_camel_case(text: &str) -> Option<String> {
    let words = text.split(|c: char| !c.is_ascii_alphanumeric());
    let name: String = words
        .filter_map(|word| {
            let first = word.chars().next()?;
            Some(first.to_ascii_uppercase().to_string() + &word[first.len_utf8()..])
        })
        .collect();
    name.starts_with(|c: char| c.is_ascii_uppercase())
        .then_some(name)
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

/// How many tokens are read ahead for the close of the parts and the `=` after it.
const LONGEST_PARTS: usize = 64;

/// Whether a value taken apart stands at the cursor: `const { a, b } = c` or `let [a, b] = c`.
fn at_parts(p: &mut Parser<'_>) -> bool {
    if !misread::is_declaring_word(p, 0) || p.nth_is_contiguous_with_prev(1) {
        return false;
    }
    let (open, close) = match p.nth(1) {
        SyntaxKind::L_BRACE => (SyntaxKind::L_BRACE, SyntaxKind::R_BRACE),
        SyntaxKind::L_BRACKET => (SyntaxKind::L_BRACKET, SyntaxKind::R_BRACKET),
        _ => return false,
    };
    let mut depth = 0usize;
    for n in 1..LONGEST_PARTS {
        let kind = p.nth(n);
        if kind == open {
            depth += 1;
        } else if kind == close {
            depth -= 1;
            if depth == 0 {
                return p.nth(n + 1) == SyntaxKind::EQ;
            }
        } else if kind == SyntaxKind::EOF {
            return false;
        }
    }
    false
}

/// [`at_parts`]'s declaration, with its one error at the word: each name is one to declare.
fn parse_value_in_parts(p: &mut Parser<'_>) {
    let mut name = 2;
    while p.nth(name) != SyntaxKind::NAME && !ends_line(p, name) {
        name += 1;
    }
    let name = name_or(p, name, "name");
    report_word(p, 0, NoteId::AType, format!("string {name}"));
    p.bump();
    parts::parse_parts(p);
    // A string left open in the parts holds the `=` too.
    if p.eat(SyntaxKind::EQ) {
        decl::parse_stmt_value(p, "=");
    }
}
