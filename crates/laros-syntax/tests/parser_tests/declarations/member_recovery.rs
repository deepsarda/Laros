//! A token no member can start inside a declaration's braces is one error and one error
//! node, and the declarations after it still parse. An operator that only stands between two
//! values can't start anything, so the fix offers to remove it as well as to replace it.

use laros_diagnostics::Code;

use laros_syntax::SyntaxKind;

use super::missing;
use crate::{Checked, Entry, assert_parse, assert_snapshot, at, check, diag};

macro_rules! bad_member {
    ($($name:ident: $input:literal, at $needle:literal, $message:literal, $fix:literal;)*) => {$(
        #[test]
        fn $name() {
            let input: &str = $input;
            let checked = check(Entry::File, input);
            assert_eq!(
                checked.diags,
                [diag(Code::S020, at(input, $needle, 0), $needle, $message, $fix)]
            );
            // The one error node holds the bad token, and no zero-width member or error
            // node stands in front of it.
            assert_eq!(error_texts(&checked), [$needle]);
            assert_snapshot(stringify!($name), input, &checked);
        }
    )*};
}

fn error_texts(checked: &Checked) -> Vec<String> {
    checked
        .root()
        .descendants()
        .filter(|n| n.kind() == SyntaxKind::ERROR)
        .map(|n| n.text().to_string())
        .collect()
}

bad_member! {
    a_plus_in_a_record_is_not_a_field:
        "record Foo { + }\n", at "+",
        "expected a field, found `+`", "Remove `+`, or write a field in its place.";
    a_plus_in_an_env_block_is_not_a_declaration:
        "config { env { + } }\n", at "+",
        "expected a type, found `+`", "Remove `+`, or write a type in its place.";
    a_plus_in_tokens_is_not_a_group:
        "tokens { + }\n", at "+",
        "expected a name, found `+`", "Remove `+`, or write a name in its place.";
    a_plus_in_a_token_group_is_not_a_token:
        "tokens { color { + } }\n", at "+",
        "expected a name, found `+`", "Remove `+`, or write a name in its place.";
    a_plus_in_a_head_is_not_an_entry:
        "page P() { head { + } }\n", at "+",
        "expected a head entry, found `+`", "Remove `+`, or write a head entry in its place.";
    a_plus_in_a_record_literal_is_not_a_field:
        "function void f() { x = User { + } }\n", at "+",
        "expected a name, found `+`", "Remove `+`, or write a name in its place.";
}

/// An attribute must be followed by the member it's on. The error is reported at the first
/// token no production can take there (Language specification → Grammar notation),
/// which is the interface's `}`, since `@public` itself was taken as an attribute; the attribute
/// left with no member is the error node, so the `}` still closes the interface (Recovery, rule
/// 2: a closer is never swallowed).
#[test]
fn a_dangling_attribute_in_an_interface_is_one_error_and_the_next_function_parses() {
    let input = "interface Foo {\n  @public\n}\nfunction number bar() { return 1 }\n";
    assert_parse(
        "interface_dangling_attribute",
        Entry::File,
        input,
        &[diag(
            Code::S020,
            at(input, "}", 0),
            "}",
            "expected a function signature, found `}`",
            "Add a function signature here.",
        )],
    );
}

#[test]
fn a_dangling_attribute_in_an_impl_is_one_error_and_the_next_function_parses() {
    let input = "impl Foo {\n  @public\n}\nfunction number bar() { return 1 }\n";
    assert_parse(
        "impl_dangling_attribute",
        Entry::File,
        input,
        &[diag(
            Code::S020,
            at(input, "}", 0),
            "}",
            "expected a function, found `}`",
            "Add a function here.",
        )],
    );
}

/// A cookie is declared at a file's top level (Language specification →
/// Declarations → Other declarations). Its type and its name are part of the one error, which is one
/// error node, and the functions stay.
#[test]
fn a_cookie_in_an_impl_or_a_store_is_one_error_and_the_function_below_parses() {
    let cookie = "cookie List<string> seen";
    let below = "\n  function void f() { log.info(seen) }\n}\nrecord R { string s }\n";
    let in_impl = format!("impl R {{\n  {cookie}{below}");
    let in_store = format!("store S {{\n  {cookie}{below}");
    for (name, input, expected) in [
        (
            "impl_with_a_cookie",
            &in_impl,
            diag(
                Code::S020,
                at(&in_impl, "cookie", 0),
                "cookie",
                "expected a function, found `cookie`",
                "Add a function here.",
            ),
        ),
        (
            "store_with_a_cookie",
            &in_store,
            diag(
                Code::S118,
                at(&in_store, cookie, 0),
                cookie,
                "a store holds values and functions, so `cookie List<string> seen` can't stand in it",
                "Move it out of the store, to the top level of the file.",
            ),
        ),
    ] {
        let checked = assert_parse(name, Entry::File, input, &[expected]);
        assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 1, "{input}");
        assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1, "{input}");
    }
}

/// A field of a record literal is a name and its value, so a value alone lacks its name.
#[test]
fn a_value_with_no_name_in_a_record_literal_is_one_error_and_the_line_below_is_whole() {
    let input = "x = Todo { a: 1; 2 }\ny = 2\n";
    let checked = assert_parse(
        "a_value_with_no_name_in_a_record_literal",
        Entry::Body,
        input,
        &[missing(input, "a name", "2", 0)],
    );
    assert_eq!(error_texts(&checked), ["2"]);
}

/// A member still being typed, on the last line of a file: the brace it lacks is an error of its own.
#[test]
fn a_word_alone_in_a_store_is_one_error_with_the_stores_brace_or_without_it() {
    let word = |input: &str| {
        diag(
            Code::S118,
            at(input, "head", 0),
            "head",
            "a store holds values and functions, so `head` can't stand in it",
            "Move it into a function of the store.",
        )
    };
    let closed = "store S {\n  mut number n = 0\n  head\n}\n";
    assert_parse(
        "a_word_alone_in_a_store",
        Entry::File,
        closed,
        &[word(closed)],
    );
    let open = "store S {\n  mut number n = 0\n  head";
    assert_parse(
        "a_word_alone_in_a_store_that_ends_with_the_file",
        Entry::File,
        open,
        &[
            diag(
                Code::S021,
                at(open, "{", 0),
                "{",
                "this `{` is never closed",
                "Close it with `}` where its block ends.",
            ),
            word(open),
        ],
    );
}

#[test]
fn a_stray_brace_in_match_arms_is_one_error_and_no_empty_arm() {
    let checked = check(Entry::MatchArms, "}");
    assert_eq!(
        checked.diags,
        [diag(
            Code::S022,
            0..1,
            "}",
            "this `}` closes nothing: no `{` is open here",
            "Remove it, or add the `{` it was meant to close.",
        )]
    );
    assert_eq!(error_texts(&checked), ["}"]);
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 0);
    assert_snapshot("match_arms_stray_brace", "}", &checked);
}

/// The `@` is a declaration still being typed, and the store's values above it and its `}` stay.
#[test]
fn an_at_sign_alone_in_a_store_is_one_error_at_what_follows_it() {
    let input = concat!(
        "store Cart {\n",
        "  mut number n = 0\n",
        "  @\n",
        "}\n",
        "record R { string s }\n",
    );
    assert_parse(
        "store_with_an_at_sign_alone",
        Entry::File,
        input,
        &[diag(
            Code::S020,
            at(input, "}", 0),
            "}",
            "expected an attribute name, found `}`",
            "Add an attribute name here.",
        )],
    );
}

/// `functionstring area()`: the space was left out. The word isn't `function`, and the line is one
/// error node, with its parentheses.
#[test]
fn a_word_that_starts_with_function_in_an_interface_is_one_error_and_the_next_function_parses() {
    let input = concat!(
        "interface Shape {\n",
        "  functionstring name()\n",
        "  function number area()\n",
        "}\n",
        "record R { string s }\n",
    );
    let checked = assert_parse(
        "interface_function_with_its_space_left_out",
        Entry::File,
        input,
        &[diag(
            Code::S020,
            at(input, "functionstring", 0),
            "functionstring",
            "expected a function signature, found `functionstring`",
            "Add a function signature here.",
        )],
    );
    assert_eq!(error_texts(&checked), ["functionstring name()"]);
}
