//! JavaScript's `{ id, title }`, where a name alone is a field and its value (`S201`). A `FieldInit` and a
//! `MapEntry` of Laros are a name or a key, a `:` and a value (Language specification → Expressions
//! → Grammar). In a record's braces it's one error for each line, and its quick fix writes the values of all
//! names on that line. Braces with no type before them may be meant for a record, a map or a function's named
//! values, so the error shows all three and has no quick fix.
//!
//! In a record literal a line break or a `;` stands between two fields as a comma does (Language specification
//! → How to read this specification → Grammar notation, `Fields(X)`), so the names may stand on lines too.

use laros_diagnostics::{
    NoteId,
    messages::{S020, S173, S201},
};
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_errors, assert_parse, at, behind, check, diag};

/// The error of the names alone on one line of a record's braces. `marked` is that part of `input`, with a `¦`
/// behind each name that has no value: the error is at the first, and the quick fix writes the values of all.
pub(super) fn names_in_a_record(input: &str, marked: &str) -> Diag {
    let (name, _) = marked.split_once('¦').expect("a name alone");
    let line = at(input, &marked.replace('¦', ""), 0);
    let first = line.start..line.start + name.len();
    let mut written = String::new();
    for part in marked.split_inclusive('¦') {
        let code = part.strip_suffix('¦').expect("a name at the end");
        let is_of_name = |c: char| c.is_ascii_alphanumeric();
        let name = code.rsplit(|c| !is_of_name(c)).next().expect("a name");
        if !written.is_empty() {
            written.push_str(code);
        }
        written.push_str(&format!(": {name}"));
    }
    diag(S201::FieldWithoutAValue { name }, first.clone(), name)
        .safe_over(first.end..line.end, &written)
}

/// The error of the `nth` `name` in `input`, which stands alone in braces with no type before them.
pub(super) fn name_in_braces(input: &str, name: &str, nth: usize) -> Diag {
    diag(S201::NameAloneInAMap { name }, at(input, name, nth), name)
}

#[test]
fn names_alone_in_a_records_braces_are_one_error_for_each_line_that_writes_their_values() {
    for (input, lines) in [
        ("x = Todo { id }\ny = 2\n", &["id¦"][..]),
        ("x = Todo { id, title }\ny = 2\n", &["id¦, title¦"]),
        ("x = Todo { id: 1, title }\ny = 2\n", &["title¦"]),
        (
            "save(Todo { id, at: g(1, 2), title }, 1)\n",
            &["id¦, at: g(1, 2), title¦"],
        ),
        ("return Ok(Todo { id; title; })\n", &["id¦; title¦"]),
        (
            "x = Todo {\n  id\n  title\n  done: true\n}\ny = 2\n",
            &["id¦", "title¦"],
        ),
        (
            "x = Todo {\n  id, title,\n  done: true,\n  at\n}\ny = 2\n",
            &["id¦, title¦", "at¦"],
        ),
    ] {
        let expected: Vec<Diag> = lines
            .iter()
            .map(|line| names_in_a_record(input, line))
            .collect();
        assert_errors(Entry::Body, input, &expected);
    }
}

#[test]
fn a_name_alone_in_braces_with_no_type_before_them_is_one_error_with_no_quick_fix() {
    for (entry, input) in [
        (Entry::Body, "save({ id, title })\ny = 2\n"),
        (Entry::Body, "x = { id }\ny = 2\n"),
        (Entry::Body, "return { id: 1, title: 2, id }\n"),
        (Entry::Body, "x = { \"a-b\": 1, id }\ny = 2\n"),
        (Entry::Body, "g(() => ({ id; title }))\n"),
        (Entry::Content, "<Card data=@{{ id }} />\n<i>z</i>\n"),
    ] {
        let nth = input.matches("id").count() - 1;
        assert_errors(entry, input, &[name_in_braces(input, "id", nth)]);
    }
}

/// Each name is a field of its own, and none is another one's value. What stands below a name alone in braces with
/// no type is in an error node.
#[test]
fn the_trees_of_names_alone_in_a_records_braces_and_in_others() {
    let input = concat!(
        "Todo t = Todo { id, title; done: true }\n",
        "save({\n",
        "  id\n",
        "  title: 1\n",
        "})\n",
        "y = 2\n",
    );
    let checked = assert_parse(
        "names_that_stand_for_their_fields",
        Entry::Body,
        input,
        &[
            names_in_a_record(input, "id¦, title¦"),
            name_in_braces(input, "id", 1),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::RECORD_FIELD), 4);
    assert_eq!(checked.count(SyntaxKind::BRACES_EXPR), 1);
}

/// With no type before the braces, `{ done = true }` may be meant for an assignment too, so only a record's quick
/// fix is safe.
#[test]
fn an_equals_sign_behind_a_fields_name_is_one_error_whose_quick_fix_writes_a_colon() {
    let error = |input: &str| {
        let sign = at(input, "= true", 0).start;
        diag(S173::Field { kind: "field" }, sign..sign + 1, "=")
    };
    let input = "x = Todo { id: 1, done = true }\ny = 2\n";
    assert_errors(Entry::Body, input, &[error(input).safe(":")]);
    let input = "x = { id: 1, done = true }\ny = 2\n";
    assert_errors(Entry::Body, input, &[error(input).not_safe(":")]);
}

/// With their values written, the same braces have no error.
#[test]
fn braces_with_a_value_for_each_name_have_no_error() {
    let input = concat!(
        "save({ id: id, title: title })\n",
        "Todo t = Todo { id: id, title: title }\n",
        "x = { id: id }\n",
    );
    let checked = assert_parse("fields_with_their_names_as_values", Entry::Body, input, &[]);
    assert_eq!(checked.count(SyntaxKind::RECORD_FIELD), 5);
    assert_eq!(checked.count(SyntaxKind::BRACES_EXPR), 2);
    assert_eq!(checked.count(SyntaxKind::MAP_EXPR), 0);
}

/// A line's end inside a field is no end of it: its `:`, its value and the rest of its value may
/// stand on the line below. In a block, names on lines are statements.
#[test]
fn fields_over_lines_and_names_on_lines_in_a_block_have_no_error() {
    let input = concat!(
        "x = Todo {\n",
        "  id:\n",
        "    title\n",
        "  title\n",
        "    : t.name\n",
        "  done: true\n",
        "}\n",
        "x = Todo { id: a; title: b; }\n",
        "x = {\n",
        "  id\n",
        "    : 1,\n",
        "  title\n",
        "    .size: 2,\n",
        "}\n",
        "x = {\n",
        "  id: a,\n",
        "  title:\n",
        "    b,\n",
        "}\n",
        "g(() => {\n",
        "  id\n",
        "  title\n",
        "})\n",
        "if (a) { id; title }\n",
    );
    let checked = assert_parse("fields_over_lines", Entry::Body, input, &[]);
    assert_eq!(checked.count(SyntaxKind::RECORD_FIELD), 7);
    assert_eq!(checked.count(SyntaxKind::MAP_ENTRY), 2);
    assert_eq!(checked.count(SyntaxKind::EXPR_STMT), 5);
}

/// On one line with nothing between them, the second name is the first one's value, and only the `:`
/// is missing.
#[test]
fn two_names_on_one_line_are_a_field_and_its_value() {
    for input in [
        "x = Todo { id title }\ny = 2\n",
        "x = Todo {\n  id title\n}\ny = 2\n",
        "save({ id title })\ny = 2\n",
    ] {
        let expected = diag(
            S020::Colon {
                place: NoteId::AfterWord.with(["id"]),
            },
            behind(input, "id", 0),
            "",
        )
        .safe(":");
        assert_eq!(check(Entry::Body, input).diags, [expected], "{input:?}");
    }
}
