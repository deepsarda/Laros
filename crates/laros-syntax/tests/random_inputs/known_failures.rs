//! Inputs that broke a property before, each checked on its own as the random cases are, so a
//! fix stays fixed whatever the random cases happen to draw.

use laros_test_support::fuzz::{Input, assert_passes};

use crate::check_input;
use crate::invariants::{errors_of, file, parse};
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
    for word in ["catch", "swich", "unless", "evry", "effect"] {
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

/// An attribute's quoted value that's left open in two holes, both left open too. The value ends with the hole
/// around it, before that one's quote, and nothing of it stands behind that.
#[test]
fn a_quoted_value_left_open_in_an_open_hole_parses_without_panicking() {
    for (entry, text) in [
        ("file", "x = \"@{f(\"@{<a b=\"c=\")"),
        ("body", "x = \"@{f(\"@{<a b=\"c=\")"),
        ("body", "s(\"@{f(\"@{<a b=\"c=\")"),
        ("file", "component C() {\n  <p title=\"@{f(\"@{<a b=\"c=\")"),
    ] {
        assert_passes(&Input::one(entry, text), check_input);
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

/// A newtype whose `(` is still open where the next one starts, with a lost `)` behind that: no empty error node
/// stands at the end of the first one, also with a comment and an empty line between the two.
#[test]
fn a_newtype_cut_off_by_the_next_one_writes_no_empty_error_node() {
    for text in [
        "newtype U(s\nnewtype,e)",
        "newtype U(s <!-- a -->\n\nnewtype,e)",
    ] {
        assert_passes(&Input::one("file", text), check_input);
        let (_, errors) = errors_of("file", text);
        assert!(!errors.is_empty(), "{text:?} has no error");
    }
}

/// A character that no code may hold, before an `is` with several types. The better words for the `is`
/// once went to the error of the character.
#[test]
fn a_stray_character_before_is_with_several_types_parses_without_panicking() {
    for (entry, text) in [
        ("body", "a\ris|S"),
        ("body", "z=1#is|1"),
        ("file", "z=1#is|1"),
        ("body", "\"(⟧\nis|\""),
        (
            "body",
            "(a) { 1 => 2; _  3 }a\r is Circle | Square ? <p>x</p> : nul",
        ),
    ] {
        assert_passes(&Input::one(entry, text), check_input);
    }
}

/// A declaration of another language with its clause on the line below, in something that nothing closes.
/// The parser once went on to the clause, past the end of what's open, and stood still there for good.
#[test]
fn a_clause_on_the_next_line_never_stops_the_parser() {
    for (entry, text) in [
        ("body", "@{enum S\nwhere T:"),
        ("file", "component{enum S\nwhere T:"),
        ("body", "(){enum e<\nwhere T:"),
        ("body", "()=>{enum C\n:h"),
        ("body", "<A b=@{enum Shape<T>\nwhere\n    T: Iterat"),
        ("content", "@{enum h<\nwhere T:"),
        ("content", "@{class R\nextends r{}"),
    ] {
        assert_passes(&Input::one(entry, text), check_input);
    }
}

/// Several names declared at once, in something unfinished. The declaration once ended at its comma, and
/// the next one started there and held nothing: an empty node. So did the first one of a list that starts
/// with its comma, below a lone `@`.
#[test]
fn a_declaration_of_several_names_in_something_unfinished_leaves_no_empty_node() {
    for (entry, text) in [
        ("file", "function f() number h,\na"),
        ("file", "component C() number h = 1,\nz = 2\n"),
        ("file", "layout m string c=\"\",\nz"),
        ("file", "mponent C()number h,\na"),
        ("file", "C(@{string f,\nz="),
        ("body", "()=>{const v,\nz"),
        ("body", "@\n,b"),
    ] {
        assert_passes(&Input::one(entry, text), check_input);
    }
}

/// A misspelled word with a `(` behind it, where a statement starts. No row of the table of other languages'
/// words is about it as it's written, only about the word that was meant.
#[test]
fn a_misspelled_word_before_parentheses_parses_without_panicking() {
    for (entry, text) in [
        ("body", "moun()=>void"),
        ("file", "function void f() {\n  moun()=>void\n}\n"),
        ("file", "component C() {\n  moun()=>void\n}\n"),
    ] {
        assert_passes(&Input::one(entry, text), check_input);
    }
}

/// A letter or a sign of several bytes behind a header's parentheses, where its `{` goes. What reads ahead
/// into those braces once went on from the middle of that character.
#[test]
fn a_character_of_several_bytes_behind_a_headers_parentheses_parses_without_panicking() {
    for header in [
        "z = switch (a)",
        "z = switch ()",
        "z = match (a)",
        "z = if (a)",
        "switch (a)",
        "match (a)",
        "mtach (a)",
        "if (a)",
        "while (a)",
        "for (T b of a)",
        "try { g() } catch (e)",
    ] {
        for behind in ["…", " …", "é", " é", "\né"] {
            let text = format!("{header}{behind}\ny = 2\n");
            assert_passes(&Input::one("body", &text), check_input);
            let (_, errors) = errors_of("body", &text);
            assert!(!errors.is_empty(), "{text:?} has no error");
        }
    }
}

/// Svelte's `{#each names as name}` with a string in the name's place, whose `t` is no name. The error node for
/// the name once stood there with nothing in it.
#[test]
fn an_each_block_with_a_string_where_its_name_goes_leaves_no_empty_node() {
    for (entry, text) in [
        ("body", "<>{#each as t\"\"}"),
        ("body", "<>{#each xs as t\"\"}</>"),
        ("file", "component C() {\n  <p>{#each as t\"\"}</p>\n}\n"),
    ] {
        assert_passes(&Input::one(entry, text), check_input);
        let (_, errors) = errors_of(entry, text);
        assert!(!errors.is_empty(), "{text:?} has no error");
    }
}

/// A `.` on the line below a union's last case, as in a field that somebody sets. One part of the parser took
/// the two lines for a case and another for `Square.rounded`, so neither read on, and the parser stood still.
#[test]
fn a_dot_on_the_line_below_a_unions_case_never_stops_the_parser() {
    for text in [
        "union Shape {\n  Circle\n  Square\n  .rounded\n}\n",
        "union Shape\n  Circle\n  Square\n  .rounded\n",
        "union Shape {\n  Circle,\n  Square\n  .rounded,\n}\n",
        "union Shape {\n  Circle\n  Square\n  .size = 1\n}\n",
    ] {
        assert_passes(&Input::one("file", text), check_input);
        let (_, errors) = errors_of("file", text);
        assert!(!errors.is_empty(), "{text:?} has no error");
    }
}

/// Another language's `elif` behind an `@if`'s block, with its `(` on a line that ends an element left open around
/// them. The word was taken without its header, and the `if` it stands for was a node with nothing in it.
#[test]
fn an_elif_above_a_line_that_ends_its_element_leaves_no_empty_if() {
    for (entry, text) in [
        ("body", "<>@if {\nelif\n(){"),
        ("body", "<>@if (a) {}\nelse {}\nelif\n(b) {"),
        (
            "file",
            "component C() {\n  <p>@if (a) {\n  elsif\n  (b) {\n",
        ),
    ] {
        assert_passes(&Input::one(entry, text), check_input);
        let (_, errors) = errors_of(entry, text);
        assert!(!errors.is_empty(), "{text:?} has no error");
    }
}
