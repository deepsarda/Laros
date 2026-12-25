//! `::` between two names, as Rust, C++ and PHP write it: `Plan::Free` (`S149`). Laros has none, and
//! writes a `.` there in a value, in a pattern and in a type alike. So it's read as that `.` wherever
//! it stands, and nothing after it is read another way (Language specification → Lexical structure →
//! Operators and punctuation).

use laros_diagnostics::{
    Arg, Change, Diagnostic, Edit, NoteId, Place, enough_to_show, messages::S149,
};

use crate::lexer::Src;

pub(super) const JOINT: &str = "::";

/// The one error of the `::` at byte `at`, which joins two names, or `None` where the `::` before it on
/// the same path has it: `a::b::c` is one mistake.
pub(super) fn error_of(src: Src<'_>, at: usize) -> Option<Diagnostic> {
    let text = src.text;
    let start = name_before(text, at)?;
    let is_first = !text[..start].ends_with(JOINT) || !joins_names(text, start - JOINT.len());
    if !is_first {
        return None;
    }
    let mut path = text[start..at].to_owned();
    let mut changes = Vec::new();
    let mut joint = at;
    while joins_names(text, joint) {
        let name = joint + JOINT.len();
        changes.push(Change::Text {
            at: src.at(joint, name),
            place: Place::Replace,
            text: ".".to_owned(),
        });
        joint = end_of_name(text, name);
        if enough_to_show(&path).len() == path.len() {
            path.push('.');
            path.push_str(&text[name..joint]);
        }
    }
    let end = at + JOINT.len();
    let fix = Arg::Note(NoteId::WriteInstead, [Arg::Text(path.into())].into());
    let edit = Edit {
        changes: changes.into(),
        safe: true,
    };
    Some(
        src.error(
            S149 {
                word: src.quote(at, end),
                fix,
            },
            at,
            end,
        )
        .with_edit(edit),
    )
}

/// Whether the name that ends at byte `end` is the namespace of a built-in type, as in C++'s
/// `std::string`: such a type stands in none.
pub(super) fn is_namespace_of_type(text: &str, end: usize) -> bool {
    let ty = end + JOINT.len();
    joins_names(text, end)
        && matches!(
            &text[ty..end_of_name(text, ty)],
            "string" | "number" | "boolean"
        )
}

/// The one error of the namespace from byte `start` to byte `end` before [a built-in
/// type](is_namespace_of_type).
pub(super) fn error_of_namespace(src: Src<'_>, start: usize, end: usize) -> Diagnostic {
    let ty = &src.text[end..end_of_name(src.text, end)];
    let fix = Arg::Note(NoteId::WriteInstead, [Arg::Text(ty.into())].into());
    src.fixable_error(
        S149 {
            word: src.quote(start, end),
            fix,
        },
        (start, end),
        "",
    )
}

/// Whether a `::` stands at byte `at` with a name on each side that it touches.
pub(super) fn joins_names(text: &str, at: usize) -> bool {
    let after = text[at..].strip_prefix(JOINT);
    after.is_some_and(|after| after.starts_with(starts_name)) && name_before(text, at).is_some()
}

/// Where the name starts that ends at byte `end`, if one does.
fn name_before(text: &str, end: usize) -> Option<usize> {
    let name = text[..end].rsplit(|c| !is_in_name(c)).next()?;
    name.starts_with(starts_name).then(|| end - name.len())
}

fn end_of_name(text: &str, start: usize) -> usize {
    let rest = &text[start..];
    start + rest.find(|c| !is_in_name(c)).unwrap_or(rest.len())
}

fn starts_name(c: char) -> bool {
    c.is_alphabetic() || c == '_'
}

fn is_in_name(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}
