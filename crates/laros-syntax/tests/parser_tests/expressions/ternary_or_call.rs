//! A postfix `?` passes an error up, and a call may follow it (Language specification →
//! Expressions → Grammar: "`Postfix = Primary { Selector | Call | Index | "?" }`"). JavaScript's
//! `c ? a : b` is one error, and what tells the two apart is the `:` after the first value.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::{Entry, assert_parse, at, diag};

#[test]
fn a_call_after_a_question_mark_is_a_call_whatever_colons_its_arguments_hold() {
    let checked = assert_parse(
        "calls_after_a_question_mark",
        Entry::Body,
        concat!(
            "Todo a = load()?(1)\n",
            "Todo a = load()?(id: 1)\n",
            "Todo a = load()?({ \"id\": 1 })\n",
            "Todo a = load()?((number x) => { \"id\": x })\n",
            "Todo a = load()?.make(id: 1)?(b)\n",
            "f({ (a?): 1, c?: 2 })\n",
        ),
        &[],
    );
    assert_eq!(checked.count(SyntaxKind::TRY_EXPR), 7);
}

/// `MountDecl = "mount" Type identifier "=" Expression [ "cleanup" Block ]` (Language specification
/// → Declarations): the block after a `?` is the cleanup's, whatever it holds, and no value of a
/// ternary. Whether a `?` may stand there is a question of types.
#[test]
fn a_question_mark_before_a_cleanup_is_a_question_mark() {
    let input = concat!(
        "component C(boolean open) {\n",
        "  mount Chart a = make()? cleanup { a.destroy() }\n",
        "  mount Chart b = make(id: 1)? cleanup {\n",
        "    if (open) { show(<Card title=\"a: b\" />) }\n",
        "    log.info(\"gone\", id: 1)\n",
        "  }\n",
        "  mount Chart c = make()? cleanup { show(<b>c</b>) }\n",
        "  mount Chart d = make()?\n",
        "  <p>a</p>\n",
        "}\n",
    );
    let checked = assert_parse("question_marks_before_a_cleanup", Entry::File, input, &[]);
    assert_eq!(checked.count(SyntaxKind::MOUNT_DECL), 4);
    assert_eq!(checked.count(SyntaxKind::TRY_EXPR), 4);
}

#[test]
fn a_ternary_is_one_error_whatever_its_values_look_like() {
    let input = concat!(
        "x = c ? a : b\n",
        "x = c ? (a) : b\n",
        "x = c ? (a) : (b)\n",
        "x = c ? f(id: 1) : [b]\n",
        "x = c ? -a : b\n",
        "g()\n",
    );
    let expected: Vec<_> = (0..5)
        .map(|nth| {
            diag(
                Code::S059,
                at(input, "?", nth),
                "?",
                "`c ? a : b` is JavaScript's, and Laros has no ? : operator",
                "Write if (c) a else b.",
            )
        })
        .collect();
    assert_parse("ternaries", Entry::Body, input, &expected);
}

/// The `:` that counts stands outside each string, whatever the string and its `${ }` hold, and may
/// start a line.
#[test]
fn a_ternary_with_colons_in_its_strings_or_over_lines_is_one_error() {
    for (name, input) in [
        (
            "ternary_with_a_hole_in_its_string",
            "x = c ? \"a ${b} : e\" : d\ny = 2\n",
        ),
        (
            "ternary_with_a_map_in_its_strings_hole",
            "x = c ? \"a ${f({ \"k\": 1 })}\" : d\ny = 2\n",
        ),
        (
            "ternary_with_a_string_over_lines",
            "x = c ? \"\"\"\n  a : ${b}\n  \"\"\" : d\ny = 2\n",
        ),
        (
            "ternary_with_its_parts_on_lines_of_their_own",
            "x = c\n  ? a\n  : b\ny = 2\n",
        ),
        (
            "ternary_with_its_colon_on_the_next_line",
            "x = c ? a\n  : b\ny = 2\n",
        ),
    ] {
        let expected = [diag(
            Code::S059,
            at(input, "?", 0),
            "?",
            "`c ? a : b` is JavaScript's, and Laros has no ? : operator",
            "Write if (c) a else b.",
        )];
        let checked = assert_parse(name, Entry::Body, input, &expected);
        assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 2, "{input}");
    }
}

/// The `?` that ends the line above is a value's own, and waits for no `:`.
#[test]
fn a_ternary_below_a_line_that_ends_with_a_question_mark_is_one_error() {
    let input = "x = c?\ny = c ? -a : b\n";
    assert_parse(
        "ternary_below_a_question_mark",
        Entry::Body,
        input,
        &[diag(
            Code::S059,
            at(input, "?", 1),
            "?",
            "`c ? a : b` is JavaScript's, and Laros has no ? : operator",
            "Write if (c) a else b.",
        )],
    );
}

/// A tag's `<` right after the `?` starts a value too, so the end tag is that element's and the
/// `:` the ternary's.
#[test]
fn a_ternary_between_elements_is_one_error_in_an_insertion_and_in_code() {
    let input = concat!(
        "component C() {\n",
        "  Markup m = c ? <b>a</b> : <i>d</i>\n",
        "  <p>@{c ? <b>a</b> : <i>d</i>}</p>\n",
        "  <p>@{if (c) <b>a</b> else <i>d</i>}</p>\n",
        "}\n",
    );
    let ternary = |nth| {
        diag(
            Code::S059,
            at(input, "?", nth),
            "?",
            "`c ? a : b` is JavaScript's, and Laros has no ? : operator",
            "Write if (c) { <p>a</p> } else { <b>b</b> }.",
        )
    };
    let checked = assert_parse(
        "ternaries_between_elements",
        Entry::File,
        input,
        &[ternary(0), ternary(1)],
    );
    assert_eq!(checked.count(SyntaxKind::ELEMENT), 8);
}
