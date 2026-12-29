//! The complete tree for each way the parser goes on behind a missing piece: "a tree of the whole file, an
//! error node where the text breaks off, and everything around it intact" (Compiler → 10. The front end →
//! The parser → Recovery). The other tests compare a part of the tree, or only its errors.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{S065, S067};

use super::said;
use super::said::Place::{After, AfterThisText};
use super::{Fix, assert_all_right, unmark, wrong_errors};
use crate::{Entry, assert_snapshot, check};

#[track_caller]
fn assert_trees(cases: &[(&str, Entry, &str, Message, Fix)]) {
    for (name, entry, text, says, fix) in cases {
        assert_all_right([wrong_errors(*entry, text, says, *fix)]);
        let input = unmark(text).0;
        assert_snapshot(name, &input, &check(*entry, &input));
    }
}

/// The bracket ends at the next statement, at the `{` of its header, or at the other half of the one
/// around it.
#[test]
fn trees_of_a_bracket_that_ends_without_its_other_half() {
    let open = said::never_closed;
    assert_trees(&[
        (
            "missing_paren_above_a_statement",
            Entry::Body,
            "save«(»a,\nnumber y = 2\n",
            open("("),
            Fix::To("save(a,)\nnumber y = 2\n"),
        ),
        (
            "missing_square_bracket_lines_above_a_statement",
            Entry::Body,
            "x = «[»\n  \"tea\",\n  \"milk\"\nnumber y = 2\n",
            said::never_closed_above("[", 4),
            Fix::No,
        ),
        (
            "missing_paren_of_a_header",
            Entry::Body,
            "if «(»count > 1 {\n  save()\n} else {\n  stop()\n}\nnumber y = 2\n",
            open("("),
            Fix::To("if (count > 1) {\n  save()\n} else {\n  stop()\n}\nnumber y = 2\n"),
        ),
        (
            "missing_paren_of_a_list_of_parameters",
            Entry::File,
            "function void f«(»number a, string b {\n  save(a)\n}\nrecord R { string s }\n",
            open("("),
            Fix::To("function void f(number a, string b) {\n  save(a)\n}\nrecord R { string s }\n"),
        ),
        (
            "missing_paren_in_a_list",
            Entry::Body,
            "x = [save«(»a]\nnumber y = 2\n",
            open("("),
            Fix::To("x = [save(a)]\nnumber y = 2\n"),
        ),
        (
            "missing_paren_in_the_code_of_a_string",
            Entry::Body,
            "x = \"hi @{save«(»a} there\"\nnumber y = 2\n",
            open("("),
            Fix::To("x = \"hi @{save(a)} there\"\nnumber y = 2\n"),
        ),
        (
            "missing_paren_in_the_code_of_an_attribute",
            Entry::Content,
            "<p title=@{save«(»a} class=\"b\">c</p>",
            open("("),
            Fix::To("<p title=@{save(a)} class=\"b\">c</p>"),
        ),
    ]);
}

#[test]
fn trees_of_type_arguments_that_end_without_their_other_half() {
    let open = said::types_never_closed;
    assert_trees(&[
        (
            "missing_angle_bracket_of_a_result",
            Entry::File,
            "function List«<»number f() {\n  return a\n}\n",
            open(),
            Fix::No,
        ),
        (
            "missing_angle_bracket_of_a_variable",
            Entry::Body,
            "Map«<»string, List<number> xs = a\nnumber y = 2\n",
            open(),
            Fix::No,
        ),
        (
            "missing_angle_bracket_of_a_parameter",
            Entry::File,
            "function void f(List«<»number xs, string b) { }\n",
            open(),
            Fix::No,
        ),
    ]);
}

/// No node stands for a value or a name that isn't there.
#[test]
fn trees_of_a_line_that_lacks_a_value_or_a_name() {
    assert_trees(&[
        (
            "missing_value_above_a_note_and_a_statement",
            Entry::Body,
            "x = a +«» <!-- a note -->\n\nnumber y = 2\n",
            said::value("+"),
            Fix::No,
        ),
        (
            "missing_name_behind_a_dot_in_page_text",
            Entry::Content,
            "<p>hi @{user.«»} there</p>",
            said::after_a_dot("`user`"),
            Fix::No,
        ),
        (
            "missing_value_of_an_attribute",
            Entry::Content,
            "<p title=«»\n  class=\"b\">c</p>",
            said::value("="),
            Fix::No,
        ),
        (
            "attribute_in_front_of_a_block",
            Entry::Body,
            "@atch (e)«» { save() }\nnumber y = 2\n",
            said::a_type(")"),
            Fix::No,
        ),
        (
            "missing_value_of_an_arm",
            Entry::Body,
            "x = match (a) {\n  1 =>«»\n  _ => 2\n}\n",
            said::value("=>"),
            Fix::No,
        ),
        (
            "missing_name_of_a_parameter",
            Entry::File,
            "function void f(string«», number b) { }\n",
            said::only_a_type("parameter"),
            Fix::No,
        ),
        (
            "missing_name_of_a_function",
            Entry::File,
            "function void«» (number a) { save(a) }\n",
            said::no_name("function", "function void save()"),
            Fix::No,
        ),
        (
            "missing_name_for_everything",
            Entry::File,
            "import *«» from \"~/a\"\nrecord R { string s }\n",
            said::no_name_for_everything(),
            Fix::No,
        ),
        (
            "missing_path_above_a_declaration",
            Entry::File,
            "import { a } from«»\n\nrecord R { string s }\n",
            said::no_path(),
            Fix::No,
        ),
    ]);
}

/// Both sides of the gap are read as if the sign were there.
#[test]
fn trees_of_two_parts_without_what_goes_between_them() {
    assert_trees(&[
        (
            "missing_comma_at_a_lines_end",
            Entry::Body,
            "x = [\n  \"tea\"«»\n  \"milk\",\n]\n",
            said::a_comma(AfterThisText),
            Fix::To("x = [\n  \"tea\",\n  \"milk\",\n]\n"),
        ),
        (
            "missing_comma_between_parameters",
            Entry::File,
            "component X(\n  string title«»\n  string sub\n) {\n  <p>a</p>\n}\n",
            said::a_comma(After("title")),
            Fix::To("component X(\n  string title,\n  string sub\n) {\n  <p>a</p>\n}\n"),
        ),
        (
            "missing_colon_of_a_key",
            Entry::Body,
            "x = { \"tea\"«» 3, \"milk\": 4 }\n",
            said::a_colon(AfterThisText),
            Fix::To("x = { \"tea\": 3, \"milk\": 4 }\n"),
        ),
        (
            "missing_arrow_of_an_arm",
            Entry::Body,
            "x = match (a) {\n  1«» \"one\"\n  _ => \"more\"\n}\n",
            said::an_arrow(After("1")),
            Fix::To("x = match (a) {\n  1 => \"one\"\n  _ => \"more\"\n}\n"),
        ),
        (
            "missing_brace_of_a_record",
            Entry::File,
            "record R«» string a }\nrecord B { string s }\n",
            said::a_bracket("{", After("R")),
            Fix::To("record R { string a }\nrecord B { string s }\n"),
        ),
    ]);
}

/// What can't be used is an error node of its own.
#[test]
fn trees_of_a_sign_that_does_not_fit() {
    assert_trees(&[
        (
            "comma_with_nothing_in_front_of_it",
            Entry::Body,
            "save(«,» a)\n",
            said::does_not_fit("`,`"),
            Fix::No,
        ),
        (
            "colon_in_a_condition",
            Entry::Body,
            "if (a«:» b) { save() }\nnumber y = 2\n",
            said::does_not_fit("`:`"),
            Fix::No,
        ),
        (
            "comma_between_two_values",
            Entry::Body,
            "x = a«,» b\nnumber y = 2\n",
            S067::CommaBetweenValues {}.into(),
            Fix::No,
        ),
    ]);
}

/// The two brackets are read as what they are, with no value between them.
#[test]
fn trees_of_two_brackets_with_nothing_between_them() {
    assert_trees(&[
        (
            "square_brackets_with_nothing_in_them",
            Entry::Body,
            "x = xs«[]»\nnumber y = 2\n",
            S065::Index {}.into(),
            Fix::No,
        ),
        (
            "parentheses_with_nothing_in_them",
            Entry::Body,
            "x = («»)\nnumber y = 2\n",
            said::value("("),
            Fix::No,
        ),
    ]);
}
