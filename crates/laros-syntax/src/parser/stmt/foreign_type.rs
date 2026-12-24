//! A type declared as in another language, in a body or at a file's top level: `type User = { … }`,
//! `enum Color { Red, Green }`, `class User { … }`, `data class Point(val x: Int)`, `trait Shape {
//! … }` (Language specification → Declarations).
//!
//! Each is one error at its words, which says what to write here, and the rest is skipped with it.

use laros_base::TextRange;
use laros_diagnostics::{Code, NoteId};

use crate::SyntaxKind;
use crate::name_case::right_name;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::decls::JoinedTypes;
use crate::parser::foreign::{
    fills_a_message, in_upper_camel_case, is_foreign_word, is_word_before_a_types, record_example,
    report_word, tokens_range, union_example,
};
use crate::parser::stmt::junk::ends_line;
use crate::parser::stmt::misplaced;
use crate::parser::stmt::type_instead::{WrittenType, type_instead};
use crate::parser::{Parser, decls};

/// How many words before the one that declares a type are read, like `public abstract`.
const MOST_WORDS: usize = 4;

/// A type's declaration, told ahead by lookahead tokens.
#[derive(Debug, Clone, Copy)]
pub(super) struct ForeignType {
    /// Its first word, after the `export default` that may stand before it.
    first: usize,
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
    foreign_type_from(p, 0)
}

/// Whether [a type's declaration](foreign_type_at) of another language stands at the cursor.
pub(crate) fn at_foreign_type(p: &mut Parser<'_>) -> bool {
    foreign_type_at(p).is_some()
}

/// [`foreign_type_at`] lookahead token `first`.
fn foreign_type_from(p: &mut Parser<'_>, first: usize) -> Option<ForeignType> {
    let mut word = first;
    let mut is_abstract = false;
    while word < first + MOST_WORDS && is_word(p, word) && is_word_before_a_types(p.nth_text(word))
    {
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
        "type" => return type_of_words_at(p, first, word),
        "enum" => (Declares::Enum, is_block_or_types(p, after)),
        "class" | "struct" if is_enum => (Declares::Enum, is_block_or_types(p, after)),
        "class" if is_abstract => (Declares::AbstractClass, goes_on(p, after)),
        "class" | "struct" => (Declares::Class, goes_on(p, after)),
        "trait" | "protocol" => (Declares::Interface, goes_on(p, after)),
        "interface" if word > first => (Declares::Interface, goes_on(p, after)),
        "record" if word > first => (Declares::Record, goes_on(p, after)),
        _ => return None,
    };
    let is_laros = matches!(p.nth_text(word), "interface" | "record");
    is_declared.then_some(ForeignType {
        first,
        declares,
        word,
        refused: if is_laros { word } else { word + 1 },
    })
}

/// The declaration whose `type` is lookahead token `word`: TypeScript's, with a `=`, or Go's, as in
/// `type User struct {` and `type Id string`.
fn type_of_words_at(p: &mut Parser<'_>, first: usize, word: usize) -> Option<ForeignType> {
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
        first,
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
    report_foreign_type(p, ty);
    for _ in 0..ty.word {
        p.bump();
    }
    misplaced::bump_through_name(p);
    misplaced::skip_declaration(p);
    if ty.declares == Declares::Type {
        return;
    }
    // What it extends, its bounds and its block may each start a line of their own, as C# writes
    // them, after its fields too.
    while !is_after_block(p) && decls::bump_heritage(p) {
        misplaced::skip_declaration(p);
    }
    if p.at(SyntaxKind::L_BRACE) && !is_after_block(p) {
        p.skip_construct();
        misplaced::skip_declaration(p);
    }
}

/// Reports the declaration `ty` at the cursor, with what stands for it in Laros.
fn report_foreign_type(p: &mut Parser<'_>, ty: ForeignType) {
    let name = p.nth_range(ty.word + 1);
    let words = tokens_range(p, 0, ty.refused);
    let export = if ty.first > 0 { "export " } else { "" };
    let (instead, example) = match ty.declares {
        Declares::Type => {
            let written = WrittenType::at(p, ty.word + 1);
            if let Some(joined) = JoinedTypes::at(p, written.value) {
                let head = written.head();
                let fix = joined.named.record(p, export, &head, joined.fields);
                p.error_at(Code::S156, words, [p.quote(words), fix]);
                return;
            }
            type_instead(p, &written)
        }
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
    report_word(p, words, instead, format!("{export}{example}"));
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

/// `union Color = Red | Green` for the `enum` called `name`, with its own names.
fn enum_example(p: &mut Parser<'_>, name: TextRange) -> String {
    let (types, after) = decls::type_params_after(p, name);
    let open = decls::end_of_heritage(p, after).unwrap_or(after);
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
pub(super) fn case_name(p: &Parser<'_>, token: Ahead) -> Option<String> {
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
pub(super) fn type_name(p: &Parser<'_>, name: TextRange) -> String {
    let written = &p.text()[name];
    in_upper_camel_case(written).unwrap_or_else(|| written.to_owned())
}
