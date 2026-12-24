//! What stands in Laros for a `type` of TypeScript's or Go's, by its value: `type Id = string`,
//! `type User = { … }`, `type Color = "red" | "green"` (Language specification → Declarations).

use laros_diagnostics::{Code, MessageLine, NoteId};

use crate::SyntaxKind;
use crate::parser::ahead::code_at;
use crate::parser::foreign::{
    LarosType, TypeInLaros, fills_a_message, is_foreign_null, record_example, type_in_laros,
    union_example, whole_type_at,
};
use crate::parser::parts::end_of_brackets;
use crate::parser::stmt::foreign_type::{case_name, type_name};
use crate::parser::stmt::junk::ends_line;
use crate::parser::type_scan::{LtBelow, TypeNames};
use crate::parser::{Parser, decls};

/// A type's declaration as TypeScript has it, or Go: its name and where its value stands.
#[derive(Debug)]
pub(super) struct WrittenType {
    name: String,
    /// Its type parameters, `<T>`, or nothing.
    types: String,
    /// The lookahead token that its value starts with.
    pub(super) value: usize,
}

impl WrittenType {
    /// The one whose name is lookahead token `name`.
    pub(super) fn at(p: &mut Parser<'_>, name: usize) -> Self {
        let written = p.nth_range(name);
        let (types, next) = decls::type_params_after(p, written);
        let mut value = name + 1;
        // Type parameters may have a `=` and braces of their own, as in `<T extends { id: string }>`.
        while p.nth(value) != SyntaxKind::EOF && p.nth_offset(value) < next.start {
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
        Self {
            name: type_name(p, written),
            types,
            value,
        }
    }

    /// `Page<T>`.
    pub(super) fn head(&self) -> String {
        format!("{}{}", self.name, self.types)
    }
}

/// What stands for the type that's `written`, by its value: a record for braces, for a tuple and for a
/// type made out of another's fields, a union for types with a `|` between them, and a newtype for
/// anything else. A list of a type that has no name needs both: `record Value { … }, and newtype
/// Rows(List<Value>)`. A newtype has no type parameters, so one that has some is a record: `record
/// Maybe<T> { T? value }`.
pub(super) fn type_instead(p: &mut Parser<'_>, written: &WrittenType) -> (NoteId, String) {
    let WrittenType { name, types, value } = written;
    let (head, value) = (written.head(), *value);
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
    if let Some(with_another) = whole.as_ref().and_then(|ty| newtype_with_another(name, ty)) {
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
    let cases = cases_joined_by_pipes(p, start);
    // One of them may well be called so.
    let has_none = cases.iter().flatten().any(|case| case == "None");
    let is_one_value = p.text()[start..].starts_with(['"', '\'']);
    if let Some(ty) = whole.as_ref().filter(|ty| ty.is_nullable && !ty.is_untold)
        && !ty.needs_declaration()
        && !is_one_value
        && !has_none
    {
        return made_of(&ty.text); // `string | null`
    }
    if let Some(cases) = cases {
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
