//! What a page's `head` may hold (Language specification → Declarations → Components, pages and
//! layouts): `HeadBlock = "head" "{" Fields(HeadEntry) "}"` with `HeadEntry = FieldInit |
//! identifier Call`, so each entry is a field, like `title: post.title`, or a name's call, like
//! `meta(…)` or `link(…)`, and nothing else. A value that is neither is one error over it and the
//! rest of its line, in one error node; a value that already reported its own error gets no
//! second one (Compiler → 10. The front end → The parser → Recovery, rule 1).

use laros_diagnostics::Code;

use crate::{Diag, Entry, assert_parse, at, diag};

fn in_a_page(head: &str) -> String {
    format!("page P() {{\n  {head}\n}}\n")
}

/// The one error over `part`, the `nth` time it's written, which is no head entry.
fn no_entry(input: &str, part: &str, nth: usize) -> Diag {
    diag(
        Code::S097,
        at(input, part, nth),
        part,
        &format!("`{part}` can't stand in head, which holds fields and meta(…) and link(…) lines"),
        "Write a field, like title: …, or a meta(…) or link(…) line.",
    )
}

/// Each line is a value, and no field or name's call: one error over the whole of it.
#[test]
fn a_value_that_is_no_field_and_no_names_call_is_one_error_over_it() {
    for (name, part) in [
        ("head_bare_name", "title"),
        ("head_sum", "1 + 2"),
        ("head_member_call", "page.meta(name: \"a\", content: \"b\")"),
        ("head_assignment", "title = \"x\""),
        ("head_call_with_type_arguments", "meta<T>(x)"),
        ("head_string", "\"text\""),
        ("head_lambda", "(string x) => x"),
        ("head_if_else", "if (x) { 1 } else { 2 }"),
    ] {
        let input = in_a_page(&format!("head {{ {part} }}"));
        assert_parse(name, Entry::File, &input, &[no_entry(&input, part, 0)]);
    }
}

/// Among fields and lines, only the bare name is an error; the rest stay entries.
#[test]
fn a_bare_name_among_fields_and_lines_is_the_one_error() {
    let input = concat!(
        "page P() {\n",
        "  head {\n",
        "    title: \"Home\"\n",
        "    title\n",
        "    meta(name: \"a\", content: \"b\")\n",
        "    link(rel: \"icon\", href: \"/f.png\")\n",
        "  }\n",
        "}\n",
    );
    let checked = assert_parse(
        "head_bare_name_among_entries",
        Entry::File,
        input,
        &[no_entry(input, "title", 1)],
    );
    assert_eq!(checked.count(laros_syntax::SyntaxKind::HEAD_ENTRY), 3);
}

/// A name's call is a name with its `(` on the same line: `meta` alone on a line is a bare
/// name, and `(x)` on the next is a value of its own, an error each.
#[test]
fn a_name_and_its_arguments_on_two_lines_are_two_errors() {
    let input = "page P() {\n  head {\n    meta\n    (x)\n  }\n}\n";
    assert_parse(
        "head_call_split_over_lines",
        Entry::File,
        input,
        &[no_entry(input, "meta", 0), no_entry(input, "(x)", 0)],
    );
}

#[test]
fn entries_separated_by_commas_are_each_checked() {
    let input = in_a_page("head { title, 3, meta(a) }");
    let checked = assert_parse(
        "head_comma_separated",
        Entry::File,
        &input,
        &[no_entry(&input, "title", 0), no_entry(&input, "3", 0)],
    );
    assert_eq!(checked.count(laros_syntax::SyntaxKind::HEAD_ENTRY), 1);
}

/// What follows a line's call on its line is reported where a field's value that breaks off
/// is: at the first token the list can't take. The call stays an entry.
#[test]
fn what_follows_a_lines_call_is_one_error_at_its_first_token() {
    for (name, head, found, nth) in [
        (
            "head_call_then_member",
            "head { meta(name: \"a\").x }",
            ".",
            0,
        ),
        (
            "head_two_calls_on_one_line",
            "head { meta(a) meta(b) }",
            "meta",
            1,
        ),
    ] {
        let input = in_a_page(head);
        let checked = assert_parse(
            name,
            Entry::File,
            &input,
            &[diag(
                Code::S020,
                at(&input, found, nth),
                found,
                &format!("expected `,` or `}}`, found `{found}`"),
                "Add `,` or `}` here.",
            )],
        );
        assert_eq!(
            checked.count(laros_syntax::SyntaxKind::HEAD_ENTRY),
            1,
            "{head}"
        );
    }
}

/// A value that reports its own error gets no second one for standing in `head`.
#[test]
fn a_broken_value_in_head_is_its_own_error_only() {
    let input = in_a_page("head { foo( }");
    assert_parse(
        "head_unclosed_call",
        Entry::File,
        &input,
        &[diag(
            Code::S021,
            at(&input, "(", 1),
            "(",
            "this `(` is never closed",
            "Close it with `)`.",
        )],
    );

    let input = in_a_page("head { 1 + }");
    assert_parse(
        "head_sum_missing_its_right_side",
        Entry::File,
        &input,
        &[diag(
            Code::S065,
            at(&input, "}", 0),
            "}",
            "a value is missing after `+`",
            "Write the value, or remove the `+`.",
        )],
    );
}
