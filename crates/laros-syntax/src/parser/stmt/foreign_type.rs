//! A type declared as in another language, in a body or at a file's top level: `type User = { … }`,
//! `enum Color { Red, Green }`, `class User { … }`, `data class Point(val x: Int)`, `trait Shape {
//! … }` (Language specification → Declarations).
//!
//! Each is one error at its words, which says what to write here, and the rest is skipped with it.

use laros_base::TextRange;
use laros_diagnostics::{Code, MessageLine, NoteId};

use crate::SyntaxKind;
use crate::name_case::right_name;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::foreign::{
    LarosType, TypeInLaros, fills_a_message, in_upper_camel_case, is_foreign_null, is_foreign_word,
    is_word_before_a_types, record_example, report_word, tokens_range, type_in_laros,
    union_example, whole_type_at,
};
use crate::parser::parts::end_of_brackets;
use crate::parser::stmt::junk::ends_line;
use crate::parser::stmt::misplaced;
use crate::parser::type_scan::{LtBelow, TypeNames};
use crate::parser::{Parser, decls};

/// How many words before the one that declares a type are read, like `public abstract`.
const MOST_WORDS: usize = 4;

/// A type's declaration, told ahead by lookahead tokens.
#[derive(Debug, Clone, Copy)]
pub(super) struct ForeignType {
    declares: Declares,
    /// The word that declares it. Its name is the next token.
    word: usize,
    /// Where the words end that Laros has none of.
    refused: usize,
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
    /// `abstract class`, whose functions other types have.
    AbstractClass,
    /// `public record`, as Java and C# write one.
    Record,
    /// `trait`, `protocol`, or `public interface`.
    Interface,
}

/// The type's declaration at the cursor that's written as in another language, if one stands there.
/// After its name comes what the other language writes next. A name alone, a `(` and a `:` may follow
/// two words of a text too, so there the name starts as a type's does.
pub(super) fn foreign_type_at(p: &mut Parser<'_>) -> Option<ForeignType> {
    let mut word = 0;
    let mut is_abstract = false;
    while word < MOST_WORDS && is_word(p, word) && is_word_before_a_types(p.nth_text(word)) {
        is_abstract |= p.nth_text(word) == "abstract";
        word += 1;
    }
    let mut is_enum = false;
    if is_word(p, word) && p.nth_text(word) == "enum" && is_class_word(p, word + 1) {
        is_enum = true; // Kotlin's `enum class`
        word += 1;
    }
    if !is_word(p, word) || p.nth(word + 1) != SyntaxKind::NAME {
        return None;
    }
    let after = word + 2;
    let (declares, is_declared) = match p.nth_text(word) {
        "type" => return type_of_words_at(p, word),
        "enum" => (Declares::Enum, is_block_or_types(p, after)),
        "class" | "struct" if is_enum => (Declares::Enum, is_block_or_types(p, after)),
        "class" if is_abstract => (Declares::AbstractClass, goes_on(p, after)),
        "class" | "struct" => (Declares::Class, goes_on(p, after)),
        "trait" | "protocol" => (Declares::Interface, goes_on(p, after)),
        "interface" if word > 0 => (Declares::Interface, goes_on(p, after)),
        "record" if word > 0 => (Declares::Record, goes_on(p, after)),
        _ => return None,
    };
    let is_laros = matches!(p.nth_text(word), "interface" | "record");
    is_declared.then_some(ForeignType {
        declares,
        word,
        refused: if is_laros { word } else { word + 1 },
    })
}

/// The declaration whose `type` is lookahead token `word`: TypeScript's, with a `=`, or Go's, as in
/// `type User struct {` and `type Id string`.
fn type_of_words_at(p: &mut Parser<'_>, word: usize) -> Option<ForeignType> {
    let after = word + 2;
    let is_type = matches!(
        p.nth(after),
        SyntaxKind::KW_STRING | SyntaxKind::KW_NUMBER | SyntaxKind::KW_BOOLEAN
    ) || is_foreign_word(p, after);
    let declares = match p.nth(after) {
        SyntaxKind::EQ | SyntaxKind::LT => Declares::Type,
        _ if p.nth_break_before(after) => return None,
        SyntaxKind::NAME if p.nth(after + 1) == SyntaxKind::L_BRACE => match p.nth_text(after) {
            "struct" => Declares::Class,
            "interface" => Declares::Interface,
            _ => return None,
        },
        _ if is_type && is_upper(p, word + 1) && ends_line(p, after + 1) => Declares::Type,
        _ => return None,
    };
    Some(ForeignType {
        declares,
        word,
        refused: word + 1,
    })
}

/// Whether lookahead token `n` is a name with another token after it on its line.
fn is_word(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth(n) == SyntaxKind::NAME && !p.nth_break_before(n + 1)
}

fn is_class_word(p: &mut Parser<'_>, n: usize) -> bool {
    is_word(p, n) && matches!(p.nth_text(n), "class" | "struct")
}

fn is_upper(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth_text(n).starts_with(|c: char| c.is_ascii_uppercase())
}

/// Whether lookahead token `after`, which stands after a type's name, goes on with its declaration
/// or ends it.
fn goes_on(p: &mut Parser<'_>, after: usize) -> bool {
    let is_block = is_block_or_types(p, after)
        || p.nth_is_contextual_kw(after, "extends")
        || p.nth_is_contextual_kw(after, "implements");
    let may_be = matches!(p.nth(after), SyntaxKind::L_PAREN | SyntaxKind::COLON);
    is_block || ((may_be || ends_line(p, after)) && is_upper(p, after - 1))
}

/// Whether a `{` or type parameters stand at lookahead token `after`, which stands after a type's
/// name.
fn is_block_or_types(p: &mut Parser<'_>, after: usize) -> bool {
    p.nth(after) == SyntaxKind::L_BRACE
        || (p.nth(after) == SyntaxKind::LT && !p.nth_break_before(after))
}

/// Reads the declaration `ty` at the cursor into the node open around it: one error at its words,
/// and the rest skipped with it.
pub(super) fn parse_foreign_type(p: &mut Parser<'_>, ty: ForeignType) {
    let name = p.nth_range(ty.word + 1);
    let (instead, example) = match ty.declares {
        Declares::Type => type_instead(p, ty.word + 1),
        Declares::Enum => (NoteId::AUnion, enum_example(p, name)),
        Declares::Class | Declares::Record => (NoteId::ARecord, record_instead(p, ty)),
        Declares::AbstractClass => {
            let name = type_name(p, name);
            let example = format!(
                "interface {name} {{ … }} for its methods, and impl {name} for … {{ … }} for each \
                 type that has them"
            );
            (NoteId::AnInterface, example)
        }
        Declares::Interface => {
            let name = type_name(p, name);
            (NoteId::AnInterface, format!("interface {name} {{ … }}"))
        }
    };
    let words = tokens_range(p, 0, ty.refused);
    report_word(p, words, instead, example);
    for _ in 0..ty.word {
        p.bump();
    }
    misplaced::bump_through_name(p);
    misplaced::skip_declaration(p);
    if ty.declares != Declares::Type && p.at(SyntaxKind::L_BRACE) && !is_after_block(p) {
        p.skip_construct(); // its block starts the next line, as C# writes it
        misplaced::skip_declaration(p);
    }
}

fn is_after_block(p: &Parser<'_>) -> bool {
    p.last_token_range()
        .is_some_and(|last| &p.text()[last] == "}")
}

/// What stands for a class: a record for its data, with the fields that stand in parentheses after
/// its name, and an `impl` for its methods, where it may have some.
fn record_instead(p: &mut Parser<'_>, ty: ForeignType) -> String {
    let written = p.nth_range(ty.word + 1);
    let name = type_name(p, written);
    let types = decls::type_params_after(p, written).0;
    let head = format!("{name}{types}");
    let (record, has_methods) = match decls::fields_after(p, written) {
        Some(fields) => (record_example(&head, &fields.written), fields.has_body),
        None => (
            format!("record {head} {{ … }}"),
            ty.declares != Declares::Record,
        ),
    };
    if !has_methods {
        return record;
    }
    if types.is_empty() {
        return format!("{record} for its data, and impl {name} {{ … }} for its methods");
    }
    // A record with type parameters has no `impl` (Language specification → Types → Interfaces,
    // rule 3).
    let value = right_name(&name, false).unwrap_or_else(|| "value".to_owned());
    format!(
        "{record} for its data, and function … name{types}({head} {value}) {{ … }} for each of its \
         methods"
    )
}

/// What stands for the type whose name is lookahead token `name`, by its value: a record for braces,
/// for a tuple and for a type made out of another's fields, a union for types with a `|` between
/// them, and a newtype for anything else. A list of a type that has no name needs both: `record
/// Value { … }, and newtype Rows(List<Value>)`. A newtype has no type parameters, so one that has
/// some is a record: `record Maybe<T> { T? value }`.
fn type_instead(p: &mut Parser<'_>, name: usize) -> (NoteId, String) {
    let written = p.nth_range(name);
    let (types, types_end) = decls::type_params_after(p, written);
    let mut value = name + 1;
    // Type parameters may have a `=` and braces of their own, as in `<T extends { id: string }>`.
    while p.nth(value) != SyntaxKind::EOF && p.nth_offset(value) < types_end {
        value += 1;
    }
    while p.nth(value) != SyntaxKind::EQ && !ends_line(p, value) {
        value += 1; // some that aren't closed
    }
    let value = if p.nth(value) == SyntaxKind::EQ {
        value + 1
    } else {
        name + 1 // Go's `type Id string`
    };
    let name = type_name(p, written);
    let head = format!("{name}{types}");
    let a_record = (NoteId::ARecord, format!("record {head} {{ … }}"));
    let is_made_of_another = p.nth(value) == SyntaxKind::NAME
        && type_in_laros(p.nth_text(value)) == Some(TypeInLaros::MadeOfAnother);
    if is_made_of_another {
        return a_record;
    }
    let whole = whole_type_at(p, value, TypeNames::Foreign, LtBelow::TypeArgs)
        .filter(|ty| ends_line(p, ty.end))
        .map(|ty| ty.in_laros_leaving_any_out(p));
    let start = usize::from(p.nth_range(value).start());
    let has_braces =
        p.nth(value) == SyntaxKind::L_BRACE && p.nth(value + 1) != SyntaxKind::L_BRACKET;
    if is_joined_to_another(p, start) {
        return (NoteId::AUnion, union_example(&head, &[]));
    }
    if let Some(with_another) = whole
        .as_ref()
        .and_then(|ty| newtype_with_another(&name, ty))
    {
        return if types.is_empty() {
            with_another
        } else {
            a_record
        };
    }
    let made_of = |ty: &str| {
        if types.is_empty() {
            (NoteId::ANewtype, format!("newtype {name}({ty})"))
        } else {
            let field = format!("{ty} value");
            (NoteId::ARecord, record_example(&head, &[field]))
        }
    };
    if has_braces {
        return a_record;
    }
    if let Some(ty) = &whole
        && let Some(tuple) = ty.declares.as_ref().filter(|ty| ty.code == Code::S172)
    {
        return (NoteId::ARecord, tuple.named(&head));
    }
    let is_one_value = p.text()[start..].starts_with(['"', '\'']);
    if let Some(ty) = whole.as_ref().filter(|ty| ty.is_nullable && !ty.is_untold)
        && !ty.needs_declaration()
        && !is_one_value
    {
        return made_of(&ty.text); // `string | null`
    }
    if let Some(cases) = cases_joined_by_pipes(p, start) {
        return (NoteId::AUnion, union_example(&head, &cases));
    }
    if whole
        .as_ref()
        .is_some_and(|ty| ty.made_of_another.is_some())
    {
        return a_record; // `A & B`
    }
    match type_inside(whole) {
        Some(ty) => made_of(&ty),
        None if types.is_empty() => made_of("string"),
        None => a_record,
    }
}

/// What stands for the type called `name` that's `ty`, where that holds one with no name, which
/// has to be declared too: `record Value { … }, and newtype Rows(List<Value>)`.
fn newtype_with_another(name: &str, ty: &LarosType) -> Option<(NoteId, String)> {
    let declared = ty.declares.as_ref().filter(|_| !ty.is_one_to_declare())?;
    let instead = if declared.code == Code::S172 {
        NoteId::ARecord
    } else {
        NoteId::AUnion
    };
    let example = format!("{}, and newtype {name}({})", declared.example, ty.text);
    Some((instead, example))
}

/// The one type that `ty` is, for a declaration that's made of it, where that can be told.
fn type_inside(ty: Option<LarosType>) -> Option<String> {
    ty.filter(|ty| ty.declares.is_none() && ty.text != "void")
        .map(|ty| ty.text)
}

/// Whether the braces or the brackets of a type open at byte `open` and a `|` joins another type to
/// it, so that each has fields of its own. A `null` is none.
fn is_joined_to_another(p: &mut Parser<'_>, open: usize) -> bool {
    let is_open = matches!(
        code_at(p, open).kind,
        SyntaxKind::L_BRACE | SyntaxKind::L_BRACKET
    );
    let Some(end) = is_open.then(|| end_of_brackets(p, open)).flatten() else {
        return false;
    };
    let pipe = code_at(p, end);
    let other = code_at(p, pipe.end);
    pipe.kind == SyntaxKind::PIPE
        && other.kind != SyntaxKind::KW_NULL
        && !is_foreign_null(&p.text()[other.start..other.end])
}

/// How many tokens of a type are read for its `|`s: more members than a message has room for.
const LONGEST_UNION: usize = 2 * MessageLine::Fix.most_chars();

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
        if ends || (joined && (!plain || fills_a_message(&cases))) {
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

/// `union Color = Red | Green` for the `enum` called `name`, with its own names.
fn enum_example(p: &mut Parser<'_>, name: TextRange) -> String {
    let (types, open) = decls::type_params_after(p, name);
    let first = code_at(p, open).end;
    let cases = enum_cases(p, first);
    let head = format!("{}{types}", type_name(p, name));
    union_example(&head, &cases)
}

/// The names of an `enum`'s members, which start at byte `at`, as a union names them, or as many of
/// them as a message has room for.
pub(crate) fn enum_cases(p: &Parser<'_>, mut at: usize) -> Vec<String> {
    let mut cases = Vec::new();
    // Past the name, each member may be given a value: `Red = "red"`.
    while !fills_a_message(&cases) {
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

/// The name written at `name`, as a type is named.
fn type_name(p: &Parser<'_>, name: TextRange) -> String {
    let written = &p.text()[name];
    in_upper_camel_case(written).unwrap_or_else(|| written.to_owned())
}
