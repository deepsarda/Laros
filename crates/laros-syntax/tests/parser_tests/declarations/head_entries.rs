//! What a page's `head` may hold (Language specification → Declarations → Components, pages and
//! layouts): `HeadBlock = "head" "{" Fields(HeadEntry) "}"` with `HeadEntry = FieldInit |
//! identifier Call`, so each entry is a field, like `title: post.title`, or a name's call, like
//! `meta(…)` or `link(…)`, and nothing else. A value that is neither is one error over it and the
//! rest of its line, in one error node; a value that already reported its own error gets no
//! second one (Compiler → 10. The front end → The parser → Recovery, rule 1).

use laros_diagnostics::{
    NoteId,
    messages::{S020, S021, S065, S097},
};

use crate::{Diag, Entry, assert_errors, assert_parse, assert_tree, at, behind, diag};

fn in_a_page(head: &str) -> String {
    format!("page P() {{\n  {head}\n}}\n")
}

/// The one error over `part`, the `nth` time it's written, which is no head entry.
fn no_entry(input: &str, part: &str, nth: usize) -> Diag {
    let at = at(input, part, nth);
    if part.starts_with("title") {
        diag(S097::Title {}, at, part)
    } else {
        diag(S097::AnythingElse {}, at, part)
    }
}

/// Each line is a value, and no field or name's call: one error over the whole of it.
#[test]
fn a_value_that_is_no_field_and_no_names_call_is_one_error_over_it() {
    for part in [
        "title",
        "1 + 2",
        "page.meta(name: \"a\", content: \"b\")",
        "title = \"x\"",
        "meta<T>(x)",
        "\"text\"",
        "(string x) => x",
        "if (x) { 1 } else { 2 }",
    ] {
        let input = in_a_page(&format!("head {{ {part} }}"));
        assert_errors(Entry::File, &input, &[no_entry(&input, part, 0)]);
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
    let checked = assert_errors(Entry::File, input, &[no_entry(input, "title", 1)]);
    assert_eq!(checked.count(laros_syntax::SyntaxKind::HEAD_ENTRY), 3);
}

/// A name's call is a name with its `(` on the same line: `meta` alone on a line is a bare
/// name, and `(x)` on the next is a value of its own, an error each.
#[test]
fn a_name_and_its_arguments_on_two_lines_are_two_errors() {
    let input = "page P() {\n  head {\n    meta\n    (x)\n  }\n}\n";
    assert_errors(
        Entry::File,
        input,
        &[no_entry(input, "meta", 0), no_entry(input, "(x)", 0)],
    );
}

#[test]
fn entries_separated_by_commas_are_each_checked() {
    let input = in_a_page("head { title,\n    3, meta(a) }");
    let checked = assert_errors(
        Entry::File,
        &input,
        &[no_entry(&input, "title", 0), no_entry(&input, "3", 0)],
    );
    assert_eq!(checked.count(laros_syntax::SyntaxKind::HEAD_ENTRY), 1);
}

/// What follows a line's call on its line is reported where a field's value that breaks off
/// is: right behind the call, where the `,` is missing. The call stays an entry.
#[test]
fn what_follows_a_lines_call_is_one_error_behind_the_call() {
    for head in ["head { meta(name: \"a\").x }", "head { meta(a) meta(b) }"] {
        let input = in_a_page(head);
        let checked = assert_errors(
            Entry::File,
            &input,
            &[diag(
                S020::CommaOrNewLine {
                    place: NoteId::Here,
                },
                behind(&input, ")", 1),
                "",
            )
            .with_its_edit(Entry::File, &input)],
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
    assert_errors(
        Entry::File,
        &input,
        &[diag(
            S021::Bracket {
                open: "(",
                close: ")",
            },
            at(&input, "(", 1),
            "(",
        )
        .safe_over(behind(&input, "(", 1), ")")],
    );

    let input = in_a_page("head { 1 + }");
    assert_parse(
        "head_sum_missing_its_right_side",
        Entry::File,
        &input,
        &[diag(
            S065::Value {
                sign: "+",
                what: NoteId::MissingValue,
            },
            at(&input, "+", 0).end..at(&input, "+", 0).end,
            "",
        )
        .not_safe_over(at(&input, "+ ", 0), "")],
    );
}

/// The errors above are the same with every form. A tree is kept once for each way the parser recovers.
#[test]
fn the_whole_trees_of_head_entries() {
    for (name, entry, input) in [
        (
            "head_bare_name",
            Entry::File,
            "page P() {\n  head { title }\n}\n",
        ),
        (
            "head_string",
            Entry::File,
            "page P() {\n  head { \"text\" }\n}\n",
        ),
    ] {
        assert_tree(name, entry, input);
    }
}
