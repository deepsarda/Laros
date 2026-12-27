//! Two `;` in a row (Language specification → How to read this specification → Grammar notation:
//! "Two commas or two `;` in a row are a syntax error"). In every list whose items stand on lines
//! or between commas, the extra ones are one error and one error node, and the items around them
//! stay. One `;` between two items, and one after the last, are both allowed.

use laros_diagnostics::{NoteId, messages::S020};
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_errors, assert_parse, at, diag};

/// The error at the extra `;` of the `nth` `;;` of the input.
fn extra(input: &str, nth: usize) -> Diag {
    let extra = at(input, ";;", nth).end - 1;
    diag(
        S020::Leftover {
            found: NoteId::Quoted.with([";"]),
        },
        extra..extra + 1,
        ";",
    )
    .not_safe("")
}

#[test]
fn a_second_semicolon_between_two_members_is_one_error() {
    let input = concat!(
        "record A { string a;; string b; }\n",
        "collection P from \"x/*.md\" { string a;; string b; }\n",
        "interface N { function void a();; function void b(); }\n",
        "impl N for A { function void a() { };; function void b() { }; }\n",
        "store S { mut number a = 1;; mut number b = 2; }\n",
        "number x = 1;; number y = 2;\n",
        "function void f() { }\n",
    );
    assert_parse(
        "second_semicolon_between_members",
        Entry::File,
        input,
        &[
            extra(input, 0),
            extra(input, 1),
            extra(input, 2),
            extra(input, 3),
            extra(input, 4),
            extra(input, 5),
        ],
    );
}

#[test]
fn a_second_semicolon_between_two_entries_is_one_error() {
    let input = concat!(
        "tokens { color { a: \"x\";; b: \"y\";\n  };; space { c: 4px }; }\n",
        "theme Dark { color { a: \"x\";; b: \"y\" } }\n",
        "config { server { port: 1;; host: \"a\";\n  };;\n  env { string a;; string b; } }\n",
    );
    assert_parse(
        "second_semicolon_between_entries",
        Entry::File,
        input,
        &[
            extra(input, 0),
            extra(input, 1),
            extra(input, 2),
            extra(input, 3),
            extra(input, 4),
            extra(input, 5),
        ],
    );
}

#[test]
fn a_second_semicolon_between_two_statements_or_arms_is_one_error() {
    let input = concat!(
        "function void f() { a();; b(); }\n",
        "function void g() { match (a) { A => 1;; B => 2; } }\n",
        "component C() { number a = 1;; <p>a</p> }\n",
    );
    assert_errors(
        Entry::File,
        input,
        &[extra(input, 0), extra(input, 1), extra(input, 2)],
    );
}

/// A `head`'s entries are a list of the same form (Grammar notation, its row `Fields(X)`), so
/// the error offers the same two ways out.
#[test]
fn a_second_semicolon_between_two_head_entries_is_one_error() {
    let input = "page P() { head { title: \"a\";; description: \"b\"; }\n  <p>a</p>\n}\n";
    assert_errors(Entry::File, input, &[extra(input, 0)]);
}

/// A record literal's fields are such a list too.
#[test]
fn a_semicolon_too_many_in_a_record_literal_is_one_error() {
    let input = concat!(
        "Todo a = Todo { a: \"x\";; b: \"y\" }\n",
        "Todo b = Todo { ; a: \"x\", b: \"y\" }\n",
    );
    let first = at(input, "{ ;", 0);
    let expected = [
        extra(input, 0),
        diag(
            S020::Leftover {
                found: NoteId::Quoted.with([";"]),
            },
            first.end - 1..first.end,
            ";",
        )
        .not_safe_over(first.start + 1..first.end, ""),
    ];
    let checked = assert_errors(Entry::File, input, &expected);
    assert_eq!(checked.count(SyntaxKind::RECORD_FIELD), 4);
}

#[test]
fn several_extra_semicolons_are_one_error_and_one_first_in_the_braces_is_too() {
    let input = concat!(
        "record A { string a;;;; string b }\n",
        "record B { ; string a }\n",
        "record C {\n",
        "  string a;;\n",
        "  string b\n",
        "}\n",
        "record Ok { string a; string b; }\n",
    );
    let field = |range: std::ops::Range<usize>, text: &str| {
        diag(
            S020::Leftover {
                found: NoteId::Quoted.with([text]),
            },
            range,
            text,
        )
    };
    let run = at(input, ";;;;", 0);
    let first = at(input, "{ ;", 0).end - 1;
    let last = at(input, ";;\n", 0);
    assert_errors(
        Entry::File,
        input,
        &[
            field(run.start + 1..run.end, ";;;").not_safe(""),
            // The space in front of it goes too.
            field(first..first + 1, ";").not_safe_over(first - 1..first + 1, ""),
            field(last.start + 1..last.start + 2, ";").not_safe(""),
        ],
    );
}

/// Items on lines stand "a `newline`, or `;`" apart, and "one `;` may follow" the last. The `;` may
/// stand on the line below the item it follows.
#[test]
fn one_semicolon_on_a_line_of_its_own_is_allowed() {
    assert_parse(
        "semicolon_on_a_line_of_its_own",
        Entry::File,
        concat!(
            "import { a } from \"./b\"\n",
            ";\n",
            "record R {\n",
            "  string a\n",
            "  ;\n",
            "  string b\n",
            "}\n",
            ";\n",
            "function void f() {\n",
            "  a()\n",
            "  ;\n",
            "  a()\n",
            "}\n",
            ";\n",
        ),
        &[],
    );
}
