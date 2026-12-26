//! Inputs that broke a property before, each checked on its own as the random cases are, so a
//! fix stays fixed whatever the random cases happen to draw.

use laros_test_support::fuzz::{Input, assert_passes};

use crate::check_input;
use crate::invariants::{file, parse};
use crate::well_formed::check_well_formed;

/// An attribute call cut off at the end of a function body, before its `)`.
#[test]
fn an_attribute_call_cut_off_inside_a_function_body_parses_without_panicking() {
    assert_passes(
        &Input::one("file", "function void f() {\n  @deprecated(\"x\"\n"),
        check_input,
    );
}

/// A tag whose name starts with a non-ASCII letter followed by a digit, inside a component.
#[test]
fn a_tag_name_of_a_non_ascii_letter_and_a_digit_keeps_its_ranges_on_character_boundaries() {
    assert_passes(
        &Input::one("file", "component C() {\n  <é3x>hi\n}"),
        check_input,
    );
}

/// A parameter list cut off by a stray `}`, or by an optional's `?` with no type before it:
/// no parameter is written, so no empty `PARAM` node stands for one.
#[test]
fn a_parameter_list_cut_off_by_a_stray_closer_writes_no_empty_parameter() {
    for text in ["function e(}", "layout n(?"] {
        assert_passes(&Input::one("file", text), check_input);
    }
}

/// A type parameter list with nothing but a `,` in it: no empty `TYPE_PARAM` node.
#[test]
fn a_type_parameter_list_holding_only_a_comma_writes_no_empty_type_parameter() {
    assert_passes(&Input::one("file", "function<,"), check_input);
}

/// An import's braces with nothing but a `,` in them: no empty `ERROR` node.
#[test]
fn an_import_list_holding_only_a_comma_writes_no_empty_error() {
    assert_passes(&Input::one("file", "import{,"), check_input);
}

/// The first key's form doesn't fix the others': a field whose name is a reserved word is
/// written quoted among bare ones, and a map's key is any expression.
#[test]
fn a_quoted_key_may_follow_a_bare_one_in_braces() {
    assert_passes(
        &Input::one("file", "Tool a = { mode: 1, \"function\": tool }\n"),
        check_well_formed,
    );
}

/// A `?` that passes an error up, then a call whose arguments hold a `:` of their own: it isn't
/// JavaScript's `? :`.
#[test]
fn a_call_with_a_named_argument_may_follow_a_question_mark() {
    for text in [
        "Todo a = load()?(id: 1)\n",
        "Todo a = load()?({ \"id\": 1 })\n",
    ] {
        assert_passes(&Input::one("file", text), check_well_formed);
    }
}

/// A word in other letters straight after a clean statement, a value or a declaration: nothing
/// of Laros starts with it, so it's an error node, and has an error.
#[test]
fn a_word_in_other_letters_after_clean_code_has_an_error() {
    for text in [
        "function void f() {\n  number x = 30 名s\n}\n",
        "component C(){\"\"é}",
        "component C(){<p>@{a é}</p>}",
        "number x = 30 名s\n",
    ] {
        assert_passes(&Input::one("file", text), check_input);
    }
}

/// An `@{ }` whose code broke at a closing tag and still reached its `}`: it isn't left open,
/// so what's wrong inside is what has the error.
#[test]
fn an_insertion_with_a_closing_tag_after_a_type_has_an_error() {
    for text in [
        "component C(){<p>@{C</}</p>}",
        "component C() {\n  <p>@{List</b}</p>\n}\n",
        "component C() {\n  <p class=@{C</}>b</p>\n}\n",
    ] {
        assert_passes(&Input::one("file", text), check_input);
    }
}

/// A `mount`'s value that ends in `?`, before its `cleanup`, whose block holds an element: the
/// `?` isn't JavaScript's, though a tag stands somewhere after it.
#[test]
fn a_cleanup_with_an_element_may_follow_a_question_mark() {
    let text = "component C() {\n  mount T x = make()? cleanup { <Card /> }\n}\n";
    assert_passes(&Input::one("file", text), check_well_formed);
}

/// A `mount`'s value on the line below its `=`, which reads like a function's type up to the
/// `cleanup` behind it.
#[test]
fn a_lambda_in_a_lambda_below_its_equals_sign_may_have_a_cleanup() {
    let text = concat!(
        "@client component Shape() {\n",
        "\tmount Todo it =\n",
        "\t\t() => () => Plan.Pro cleanup {\n",
        "\t\tsave()\n",
        "\t}\n",
        "}\n",
    );
    assert_passes(&Input::one("file", text), check_well_formed);
}

/// The `}` of a `match` is its own, whatever word starts the line below it.
#[test]
fn a_statement_of_a_test_may_follow_a_match() {
    for statement in [
        "mock f => 10m",
        "assert (Todo a) => a",
        "provide (Todo a) => b",
    ] {
        let text = format!("test \"a\" {{\n  match (a) {{ A => b }}\n  {statement}\n}}\n");
        assert_passes(&Input::one("file", text), check_well_formed);
    }
}

/// Wrong text that once had no error, over the token that's wrong: a character, a string of the
/// wrong quotes or one left open, a number or an escape, in places that skipped it.
#[test]
fn a_wrong_token_has_an_error_wherever_it_stands() {
    let in_a_function = [
        "x += 1é",
        "a.trim()é",
        "a.b() the row that's there",
        "List<\"x> a = []",
        "Map<string, \"x> b = []",
        "High < \"x",
        "Box<number, \"x>(1)",
        "Box<\"x> { a: 1 }",
    ]
    .map(|statement| format!("function void f() {{\n  {statement}\n}}\n"));
    let whole = [
        "type Status] = \"open\" | 'closed'\n",
        "List<\"x> a = []\n",
        "component C() {\n  <p>@{a 名}</p>\n}\n",
        "component C() {\n  <a href=@{C</b}>a</a>\n}\n",
        "page P() {\n  head { x `2` }\n}\n",
        "page P() {\n  head { x 012 2..3 \"\\q\" }\n}\n",
        "page P() {\n  <Boundary>@catch ;a) { }</Boundary>\n}\n",
    ]
    .map(str::to_owned);
    for text in in_a_function.into_iter().chain(whole) {
        assert_passes(&Input::one("file", text), check_input);
    }
}

/// A `new` with no class, below a tag or a string that breaks off: what was read last before its name is
/// text. As code it would be the name itself, or a type behind a comment that ends below the `new`.
#[test]
fn a_new_with_no_class_below_a_line_that_breaks_off_parses_without_panicking() {
    for (entry, text) in [
        ("body", "<b{ \nx=new("),
        ("file", "component C() {\n  <b{ \n  x=new("),
        ("body", "\" \nx=new("),
        ("body", "<b>/* \n.T x=new() */ Y"),
        ("body", "<b \"/* \n.T x=new( */ Y { }"),
        ("body", "\"/*\n.T x=new()\n*/ Y"),
    ] {
        assert_passes(&Input::one(entry, text), check_input);
    }
}

/// A call of the program's own `catch`. The quotes, the `)` and the `{` in the text and in the attributes of
/// what it's given are no code, and there's no block behind it.
#[test]
fn a_call_named_like_another_languages_statement_may_hold_an_element() {
    let given = concat!(
        "value: <p aria-current=\"a @{if (\"\") { 1 } else { 2 }}\n",
        "@{list}\" href=\"/todos/@{list}\" type=\"text\">\n",
        "</p>",
    );
    for word in ["catch", "switch", "unless", "evry", "effect"] {
        let text = format!("function void f(number list) {{\n  {word}({given})\n}}\n");
        assert_passes(&Input::one("file", text), check_well_formed);
    }
}

/// The `if` that's a value in an arm, since something stands behind its `}`, and has no `else`. With one, it's
/// correct, and its tree holds the value all the same.
#[test]
fn an_else_if_of_an_arm_with_something_behind_it_is_a_value() {
    for behind in [".b()", "?.b", "[0]", "(1)", "\n.b()"] {
        let chain = "match (s) { 1=>if(a){\"\"}else if(b){\"\"}";
        let text = format!("{chain}{behind} }}");
        assert_passes(&Input::one("body", text), check_input);
        let text = format!("{chain}else{{\"\"}}{behind} }}");
        assert_passes(&Input::one("body", text), check_well_formed);
    }
}

/// A closing tag cut off behind its `:` in a hole that nothing closes. The tag ends with the hole, before the
/// quote, and nothing of it stands behind that.
#[test]
fn a_closing_tag_cut_off_in_an_open_hole_parses_without_panicking() {
    for text in ["f(\"@{</g:\"", "f(\"${</g:\""] {
        assert_passes(&Input::one("body", text), check_input);
        assert_passes(&Input::one("file", text), check_input);
    }
}

/// Rust's `&mut` in a call, with the end of the file where its value goes: no empty node stands for the value,
/// and there's an error.
#[test]
fn a_call_cut_off_behind_a_borrowed_word_writes_no_empty_node() {
    for entry in ["body", "file"] {
        let text = "f(&mut";
        assert_passes(&Input::one(entry, text), check_input);
        assert!(!parse(entry, &file(), text).errors().is_empty(), "{entry}");
    }
}
