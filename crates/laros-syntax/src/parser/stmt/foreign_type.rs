//! A type declared as in another language, in a body or at a file's top level: `type User = { … }`,
//! `enum Color { Red, Green }`, `class User { … }`, `data class Point(val x: Int)`, `trait Shape {
//! … }` (Language specification → Declarations).
//!
//! Each is one error at its words, which says what to write here, and the rest is skipped with it.

use laros_base::TextRange;
use laros_diagnostics::{NoteId, messages::S156};

use crate::SyntaxKind;
use crate::name_case::right_name;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::decls::JoinedTypes;
use crate::parser::foreign::{
    fills_a_message, in_upper_camel_case, is_foreign_word, is_word_before_a_types, record_example,
    report_word, tokens_range, union_example,
};
use crate::parser::sharing::export_before;
use crate::parser::stmt::junk::ends_line;
use crate::parser::stmt::misplaced;
use crate::parser::stmt::type_instead::{WrittenType, type_instead};
use crate::parser::{Parser, decls};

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
    /// `public record Point(int x)`, as Java and C# write one.
    Record,
    /// `trait`, `protocol`, or `public interface Shape : IOther`.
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
    while word < first + decls::MOST_WORDS
        && is_word(p, word)
        && is_word_before_a_types(p.nth_text(word))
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
        "enum" => (Declares::Enum, goes_on(p, after)),
        "class" | "struct" if is_enum => (Declares::Enum, goes_on(p, after)),
        "class" if is_abstract => (Declares::AbstractClass, goes_on(p, after)),
        "class" | "struct" => (Declares::Class, goes_on(p, after)),
        "trait" | "protocol" => (Declares::Interface, goes_on(p, after)),
        // With only its braces after its name it's Laros's own, and the words before it are its
        // mistake.
        "record" if word > first => {
            let name = p.nth_range(word + 1);
            let has_fields = decls::fields_after(p, name).is_some();
            (Declares::Record, has_fields || has_heritage(p, name))
        }
        "interface" if word > first => {
            let name = p.nth_range(word + 1);
            (Declares::Interface, has_heritage(p, name))
        }
        _ => return None,
    };
    let is_laros = matches!(p.nth_text(word), "record" | "interface");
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

/// Whether the type named at `name` goes on with the types that it extends, or with the bounds of its
/// type parameters: `public interface Shape : IOther`. No type of Laros's has any.
fn has_heritage(p: &mut Parser<'_>, name: TextRange) -> bool {
    let after = decls::type_params_after(p, name).1.start;
    decls::end_of_heritage(p, after).is_some()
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
    let export = export_before(p, ty.first > 0);
    let (instead, example) = match ty.declares {
        Declares::Type => {
            let written = WrittenType::at(p, ty.word + 1);
            if let Some(joined) = JoinedTypes::at(p, written.value) {
                let head = written.head();
                let fix = joined.named.record(p, export, &head, joined.fields);
                p.error_at(
                    S156 {
                        word: p.quote(words),
                        fix,
                    },
                    words,
                );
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
    let (types, next) = decls::type_params_after(p, name);
    let cases = start_of_block(p, next)
        .map(|block| enum_cases(p, block))
        .unwrap_or_default();
    let head = format!("{}{types}", type_name(p, name));
    union_example(&head, &cases)
}

/// The tokens of another language's `enum`. Rust's `'a` opens no string.
struct EnumTokens {
    at: usize,
    /// Whether a lifetime may stand there: after the `&` of `&'a str`, or the `<` of `Cow<'a, str>`.
    may_be_lifetime: bool,
}

impl EnumTokens {
    const fn from(at: usize) -> Self {
        Self {
            at,
            may_be_lifetime: false,
        }
    }

    fn next(&mut self, p: &Parser<'_>) -> Ahead {
        let token = code_at(p, self.at);
        let text = &p.text()[token.start..token.end];
        let is_quote = text.starts_with('\'')
            && (self.may_be_lifetime || token.kind == SyntaxKind::STRING_OPEN);
        self.at = if is_quote { token.start + 1 } else { token.end };
        self.may_be_lifetime = matches!(text, "&" | "<");
        token
    }

    /// Reads past the close of the bracket read last. `None` where nothing closes it before the next
    /// declaration.
    fn pass_brackets(&mut self, p: &Parser<'_>) -> Option<()> {
        let mut depth = 1usize;
        while depth > 0 {
            let token = self.next(p);
            match token.kind {
                SyntaxKind::EOF => return None,
                _ if starts_enum(p, token) => return None,
                SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET | SyntaxKind::L_BRACE => depth += 1,
                SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::R_BRACE => depth -= 1,
                _ => {}
            }
        }
        Some(())
    }
}

/// Whether `token` starts the next declaration with cases, so that no text is read for two of them.
fn starts_enum(p: &Parser<'_>, token: Ahead) -> bool {
    matches!(&p.text()[token.start..token.end], "enum" | "union")
}

/// Where the block of an `enum` starts, after its `{`. `token` follows its name and type parameters.
/// What it extends and the bounds of those may stand between, on lines of their own, however the
/// other language writes them: `where T: Fn(Red) -> Blue,`. `None` where it has no block.
fn start_of_block(p: &Parser<'_>, mut token: Ahead) -> Option<usize> {
    let mut tokens = EnumTokens::from(token.end);
    let mut goes_on = false;
    loop {
        let joins = matches!(
            &p.text()[token.start..token.end],
            "where" | "extends" | "implements" | "," | ":" | "+" | "&"
        );
        match token.kind {
            SyntaxKind::L_BRACE => return Some(token.end),
            _ if token.break_before && !(goes_on || joins) => return None,
            SyntaxKind::EOF | SyntaxKind::SEMI | SyntaxKind::R_BRACE => return None,
            _ if starts_enum(p, token) => return None,
            SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET => tokens.pass_brackets(p)?,
            _ => {}
        }
        goes_on = joins;
        token = tokens.next(p);
    }
}

/// The names of an `enum`'s members, which start at byte `at`, as a union names them, or as many of
/// them as a message has room for.
pub(crate) fn enum_cases(p: &Parser<'_>, at: usize) -> Vec<String> {
    let mut cases = Vec::new();
    let mut next = Some(at);
    while let Some(at) = next.filter(|_| !fills_a_message(&cases)) {
        let first = code_at(p, at);
        let member = named_by_case(p, first).unwrap_or(first);
        let Some(case) = case_name(p, member) else {
            break;
        };
        cases.push(case);
        next = next_member(p, member.end);
    }
    cases
}

/// The name after `word`, where that's the `case` that Swift and PHP write before their members:
/// `case north, south`.
fn named_by_case(p: &Parser<'_>, word: Ahead) -> Option<Ahead> {
    if &p.text()[word.start..word.end] != "case" {
        return None;
    }
    let name = code_at(p, word.end);
    (!name.break_before && case_name(p, name).is_some()).then_some(name)
}

/// Where the member after the one whose name ends at byte `at` starts. Past its name, each may hold
/// values or be given one: `Circle(r: number)`, `Red = "red"`.
fn next_member(p: &Parser<'_>, at: usize) -> Option<usize> {
    let mut tokens = EnumTokens::from(at);
    loop {
        let token = tokens.next(p);
        match token.kind {
            SyntaxKind::COMMA => return Some(token.end),
            SyntaxKind::R_BRACE | SyntaxKind::EOF => return None,
            SyntaxKind::SEMI => {
                let next = code_at(p, token.end);
                return named_by_case(p, next).map(|_| next.start);
            }
            _ if token.break_before => return named_by_case(p, token).map(|_| token.start),
            SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET | SyntaxKind::L_BRACE => {
                tokens.pass_brackets(p)?;
            }
            // A string left open goes on over lines.
            _ if p.text()[token.start..token.end].contains('\n') => return None,
            _ => {}
        }
    }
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
