//! Two `;` in a row (Language specification → How to read this specification → Grammar notation:
//! "Two commas or two `;` in a row are a syntax error"). In every list whose items stand on lines
//! or between commas, the extra ones are one error and one error node, and the items around them
//! stay. One `;` between two items, and one after the last, are both allowed.

use laros_diagnostics::Code;

use crate::{Diag, Entry, assert_parse, at, diag};

/// The error at the extra `;` of the `nth` `;;` of the input, where `item` was expected.
fn extra(input: &str, nth: usize, item: &str) -> Diag {
    let extra = at(input, ";;", nth).end - 1;
    diag(
        Code::S020,
        extra..extra + 1,
        ";",
        &format!("expected {item}, found `;`"),
        &format!("Remove `;`, or write {item} in its place."),
    )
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
            extra(input, 0, "a field"),
            extra(input, 1, "a field"),
            extra(input, 2, "a function signature"),
            extra(input, 3, "a function"),
            extra(input, 4, "a value or a function"),
            extra(input, 5, "a declaration"),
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
            extra(input, 0, "a token entry"),
            extra(input, 1, "a token group"),
            extra(input, 2, "a token entry"),
            extra(input, 3, "a config setting"),
            extra(input, 4, "a config setting"),
            extra(input, 5, "an environment declaration"),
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
    assert_parse(
        "second_semicolon_between_statements",
        Entry::File,
        input,
        &[
            extra(input, 0, "a statement"),
            extra(input, 1, "a `match` arm"),
            extra(input, 2, "a statement"),
        ],
    );
}

/// A `head`'s entries are a list of the same form (Grammar notation, its row `Fields(X)`), so
/// the error offers the same two ways out.
#[test]
fn a_second_semicolon_between_two_head_entries_is_one_error() {
    let input = "page P() { head { title: \"a\";; description: \"b\"; }\n  <p>a</p>\n}\n";
    assert_parse(
        "second_semicolon_between_head_entries",
        Entry::File,
        input,
        &[extra(input, 0, "a head entry")],
    );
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
            Code::S020,
            range,
            text,
            &format!("expected a field, found `{text}`"),
            &format!("Remove `{text}`, or write a field in its place."),
        )
    };
    let run = at(input, ";;;;", 0);
    let first = at(input, "{ ;", 0);
    let last = at(input, ";;\n", 0);
    assert_parse(
        "several_extra_semicolons",
        Entry::File,
        input,
        &[
            field(run.start + 1..run.end, ";;;"),
            field(first.end - 1..first.end, ";"),
            field(last.start + 1..last.start + 2, ";"),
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
