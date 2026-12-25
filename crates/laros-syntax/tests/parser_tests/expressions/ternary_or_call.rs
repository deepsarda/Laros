//! A postfix `?` passes an error up, and a call may follow it (Language specification →
//! Expressions → Grammar: "`Postfix = Primary { Selector | Call | Index | "?" }`"). JavaScript's
//! `c ? a : b` is one error, and what tells the two apart is the `:` after the first value.

use std::slice;

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::around::assert_none;
use crate::reads_as::without_trivia;
use crate::{Entry, assert_parse, at, check, diag};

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

/// The 28 reserved words (Lexical structure → Keywords → Reserved keywords).
const RESERVED: [&str; 28] = [
    "await", "boolean", "break", "continue", "else", "export", "expose", "false", "for",
    "function", "if", "import", "is", "match", "mut", "never", "notFound", "nothing", "null",
    "number", "raise", "return", "Self", "self", "string", "true", "void", "while",
];

/// "A reserved word used as a member name, directly after `.` or `?.`, counts as an `identifier`"
/// (Lexical structure → Statements and line breaks), so a statement or a field can end with one, and
/// the `:` on the line below is the next field's.
#[test]
fn a_member_named_like_a_keyword_above_another_field_is_no_ternary() {
    let chains = [
        "x?[1].§",
        "x?(1).§",
        "x?[1].a.§",
        "x?[1]?.§",
        "f(a)?[1].§",
        "x?[1].§.b",
        "x?[1].§(2)",
    ];
    // Each text with a line break between the two fields, and on one line.
    let places = [
        (
            "x = Todo {\n  a: ¤\n  b: 2\n}\ny = 2\n",
            "x = Todo { a: ¤; b: 2 }\ny = 2\n",
        ),
        (
            "x = Todo {\n  a: ¤\n  b: <p>c: d</p>\n}\ny = 2\n",
            "x = Todo { a: ¤; b: <p>c: d</p> }\ny = 2\n",
        ),
        ("f(Todo {\n  a: ¤\n  b: 2\n})\n", "f(Todo { a: ¤; b: 2 })\n"),
        (
            "x = {\n  a: ¤,\n  b: 2\n}\ny = 2\n",
            "x = { a: ¤, b: 2 }\ny = 2\n",
        ),
        (
            "x = {\n  \"a\": ¤,\n  \"b\": <p>c: d</p>\n}\n",
            "x = { \"a\": ¤, \"b\": <p>c: d</p> }\n",
        ),
        ("f(\n  a: ¤,\n  b: 2\n)\n", "f(a: ¤, b: 2)\n"),
    ];
    let mut wrong = Vec::new();
    for word in RESERVED {
        for chain in chains {
            let value = chain.replace('§', word);
            for (on_lines, on_one_line) in places {
                let meant = check(Entry::Body, &on_one_line.replace('¤', &value));
                assert_eq!(meant.diags, [], "{value:?} in {on_one_line:?}");
                let input = on_lines.replace('¤', &value);
                let checked = check(Entry::Body, &input);
                if !checked.diags.is_empty()
                    || without_trivia(&checked.root()) != without_trivia(&meant.root())
                {
                    wrong.push(format!("{input:?}\n  {:?}", checked.diags));
                }
            }
        }
    }
    assert_none(&wrong, RESERVED.len() * chains.len() * places.len());
}

/// With a `:` after such a member on its own line, it's the first value of a ternary.
#[test]
fn a_member_named_like_a_keyword_is_a_ternarys_value_too() {
    for value in ["[1].is : b", "a.match : b", "(1).if : b", "a.else :\n    b"] {
        let input = format!("x = Todo {{\n  a: c ? {value}\n  d: 2\n}}\ny = 2\n");
        let (first, _) = value.split_once(" :").expect("the colon");
        let expected = diag(
            Code::S059,
            at(&input, "?", 0),
            "?",
            "`? :` is JavaScript's, and Laros has no such operator",
            &format!("Write if (c) {first} else b."),
        );
        assert_eq!(check(Entry::Body, &input).diags, [expected], "{input:?}");
    }
}

#[test]
fn the_tree_of_a_records_field_that_ends_with_a_keywords_member() {
    let input = "x = Todo {\n  a: x?[1].is\n  b: load()?.for\n  c: 2\n}\ny = 2\n";
    let checked = assert_parse(
        "fields_that_end_with_a_keywords_member",
        Entry::Body,
        input,
        &[],
    );
    assert_eq!(checked.count(SyntaxKind::RECORD_FIELD), 3);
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
    let rights = [
        "if (c) a else b",
        "if (c) a else b",
        "if (c) a else b",
        "if (c) f(id: 1) else [b]",
        "if (c) -a else b",
    ];
    let expected: Vec<_> = rights
        .into_iter()
        .enumerate()
        .map(|(nth, right)| {
            diag(
                Code::S059,
                at(input, "?", nth),
                "?",
                "`? :` is JavaScript's, and Laros has no such operator",
                &format!("Write {right}."),
            )
        })
        .collect();
    assert_parse("ternaries", Entry::Body, input, &expected);
}

/// The `:` after the parentheses is the ternary's when a plain name follows it, and the type of a
/// lambda's result when a type does.
#[test]
fn a_ternary_whose_second_value_is_a_lambda_keeps_its_first_in_parentheses() {
    let no_type = |input: &str, name: &str, like: &str| {
        diag(
            Code::S103,
            at(input, name, 0),
            name,
            &format!("`{name}` has no type"),
            &format!("Write it before the name, like `{like}`."),
        )
    };
    for text in ["x = a ? (b)§: c => d\n", "f(a ? (b)§: c => d, 2)\ny = 2\n"] {
        let ternary = diag(
            Code::S059,
            at(text, "?", 0),
            "?",
            "`? :` is JavaScript's, and Laros has no such operator",
            // The lambda has a mistake of its own, so the advice doesn't copy it.
            "Write if (a) b else ….",
        );
        let on_one_line = text.replace('§', " ");
        let shown = check(Entry::Body, &on_one_line).diags;
        assert_eq!(shown, slice::from_ref(&ternary), "{on_one_line:?}");
        let over_lines = text.replace('§', "\n  ");
        assert_eq!(
            check(Entry::Body, &over_lines).diags,
            [ternary, no_type(&over_lines, "c", "(string c)")],
            "{over_lines:?}"
        );
    }
    let lambda = "x = (b): Todo => d\n";
    assert_eq!(
        check(Entry::Body, lambda).diags,
        [no_type(lambda, "b", "string b")]
    );
    let right = "x = if (a) (b) else (string c) => d\n";
    assert_eq!(check(Entry::Body, right).diags, []);
}

/// The `:` that counts stands outside each string, whatever the string and its `${ }` hold, and may
/// start a line.
#[test]
fn a_ternary_with_colons_in_its_strings_or_over_lines_is_one_error() {
    for (name, input, right) in [
        (
            "ternary_with_a_hole_in_its_string",
            "x = c ? \"a ${b} : e\" : d\ny = 2\n",
            "if (c) \"a ${b} : e\" else d",
        ),
        (
            "ternary_with_a_map_in_its_strings_hole",
            "x = c ? \"a ${f({ \"k\": 1 })}\" : d\ny = 2\n",
            "if (c) \"a ${f({ \"k\": 1 })}\" else d",
        ),
        (
            "ternary_with_a_string_over_lines",
            "x = c ? \"\"\"\n  a : ${b}\n  \"\"\" : d\ny = 2\n",
            "if (c) … else d",
        ),
        (
            "ternary_with_its_parts_on_lines_of_their_own",
            "x = c\n  ? a\n  : b\ny = 2\n",
            "if (c) a else b",
        ),
        (
            "ternary_with_its_colon_on_the_next_line",
            "x = c ? a\n  : b\ny = 2\n",
            "if (c) a else b",
        ),
    ] {
        let expected = [diag(
            Code::S059,
            at(input, "?", 0),
            "?",
            "`? :` is JavaScript's, and Laros has no such operator",
            &format!("Write {right}."),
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
            "`? :` is JavaScript's, and Laros has no such operator",
            "Write if (c) -a else b.",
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
            "`? :` is JavaScript's, and Laros has no such operator",
            "Write if (c) { <b>a</b> } else { <i>d</i> }.",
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
