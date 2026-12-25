//! A `return` "in a block of an `if` or a `match` used as a value, whose value is its last line", in
//! the body of a component, a page or a layout: such a body has none (Language specification →
//! Declarations → Components, pages and layouts, rule 8). What's returned on the last line is the
//! block's value already, so only the word goes, and `laros fix` takes it out. That's so in each
//! branch of an `if` or a `match` on that line, and in a branch without braces. Anywhere else in the
//! block it would leave early, which a value can't, so the block has to choose on its last line.

use laros_diagnostics::{Arg, NoteId, messages::S180};

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

/// Whose body it is, and files with `§` for the last line of a block whose value something takes.
fn blocks() -> [(Arg, &'static str); 19] {
    [
        // The value of a variable.
        (
            Arg::from(NoteId::AComponent),
            "component Card(boolean b) {\n  string s = if (b) { § } else { \"c\" }\n  <p>@{s}</p>\n}\nnumber n = 1\n",
        ),
        (
            Arg::from(NoteId::AComponent),
            "component Card(boolean b) {\n  string s = if (b) {\n    \"c\"\n  } else {\n    §\n  }\n}\nnumber n = 1\n",
        ),
        (
            Arg::from(NoteId::AComponent),
            "component Card(boolean b) {\n  mut string s = if (b) { \"c\" } else if (!b) {\n    string t = \"d\"\n    §\n  } else { \"e\" }\n  <p>@{s}</p>\n}\nnumber n = 1\n",
        ),
        (
            Arg::from(NoteId::AComponent),
            "component Card(number a) {\n  string s = match (a) {\n    1 => { § }\n    _ => \"c\"\n  }\n  <p>@{s}</p>\n}\nnumber n = 1\n",
        ),
        (
            Arg::from(NoteId::AComponent),
            "component Card(number a) {\n  derived string s = match (a) {\n    1 => \"c\"\n    _ => {\n      string t = \"d\"\n      §\n    }\n  }\n  <p>@{s}</p>\n}\nnumber n = 1\n",
        ),
        // One block in another.
        (
            Arg::from(NoteId::AComponent),
            "component Card(boolean b) {\n  string s = if (b) {\n    string t = if (c) { § } else { \"d\" }\n    t\n  } else { \"e\" }\n  <p>@{s}</p>\n}\nnumber n = 1\n",
        ),
        // An insertion.
        (
            Arg::from(NoteId::AComponent),
            "component Card(boolean b) {\n  <p>@{if (b) { § } else { \"c\" }}</p>\n}\nnumber n = 1\n",
        ),
        (
            Arg::from(NoteId::AComponent),
            "component Card(number a) {\n  <p>d @{match (a) { 1 => { § }; _ => \"c\" }} e</p>\n}\nnumber n = 1\n",
        ),
        // An attribute, which is one alone or has text around it.
        (
            Arg::from(NoteId::AComponent),
            "component Card(boolean b) {\n  <p title=@{if (b) { § } else { \"c\" }}>d</p>\n}\nnumber n = 1\n",
        ),
        (
            Arg::from(NoteId::AComponent),
            "component Card(boolean b) {\n  <p title=\"d @{if (b) { \"c\" } else { § }}\">e</p>\n}\nnumber n = 1\n",
        ),
        // An argument.
        (
            Arg::from(NoteId::AComponent),
            "component Card(boolean b) {\n  string s = f(if (b) { § } else { \"c\" }, 1)\n  <p>@{s}</p>\n}\nnumber n = 1\n",
        ),
        (
            Arg::from(NoteId::AComponent),
            "component Card(number a) {\n  <p>@{f(2, name: match (a) { 1 => { § }; _ => \"c\" })}</p>\n}\nnumber n = 1\n",
        ),
        // In a branch and in a row of the body.
        (
            Arg::from(NoteId::AComponent),
            "component Card(boolean b, boolean c) {\n  if (b) {\n    string s = if (c) { § } else { \"c\" }\n    <p>@{s}</p>\n  }\n  <p>d</p>\n}\nnumber n = 1\n",
        ),
        (
            Arg::from(NoteId::AComponent),
            "component Card(boolean b, List<string> l) {\n  for (string s of l; key s) {\n    <p>@{if (b) { § } else { s }}</p>\n  }\n}\nnumber n = 1\n",
        ),
        (
            Arg::from(NoteId::APage),
            "page Home(string id) {\n  string s = if (id == \"\") { § } else { id }\n  <p>@{s}</p>\n}\nnumber n = 1\n",
        ),
        (
            Arg::from(NoteId::APage),
            "export page Home(string id) {\n  <p>@{if (id == \"\") { § } else { id }}</p>\n}\nnumber n = 1\n",
        ),
        (
            Arg::from(NoteId::ALayout),
            "layout Frame(Markup children) {\n  string s = match (a) {\n    1 => { § }\n    _ => \"c\"\n  }\n  <main title=@{s}>@{children}</main>\n}\nnumber n = 1\n",
        ),
        (
            Arg::from(NoteId::ALayout),
            "layout Frame(Markup children) {\n  <main title=@{if (a) { § } else { \"c\" }}>@{children}</main>\n}\nnumber n = 1\n",
        ),
        (
            Arg::from(NoteId::AComponent),
            "component A() { <p>a</p> }\ncomponent Card(boolean b) { <p>@{if (b) { § } else { \"c\" }}</p> }\ncomponent B() { <p>b</p> }\n",
        ),
    ]
}

/// The same for a branch without braces, which is a value itself.
fn branches() -> [(Arg, &'static str); 12] {
    [
        (
            Arg::from(NoteId::AComponent),
            "component Card(boolean b) {\n  string s = if (b) § else \"c\"\n  <p>@{s}</p>\n}\nnumber n = 1\n",
        ),
        (
            Arg::from(NoteId::AComponent),
            "component Card(boolean b) {\n  string s = if (b) \"c\" else §\n  <p>@{s}</p>\n}\nnumber n = 1\n",
        ),
        (
            Arg::from(NoteId::AComponent),
            "component Card(boolean b) {\n  derived string s = if (b) \"c\" else if (!b) § else \"d\"\n  <p>@{s}</p>\n}\nnumber n = 1\n",
        ),
        (
            Arg::from(NoteId::AComponent),
            "component Card(number a) {\n  string s = match (a) {\n    1 => §\n    _ => \"c\"\n  }\n  <p>@{s}</p>\n}\nnumber n = 1\n",
        ),
        (
            Arg::from(NoteId::AComponent),
            "component Card(number a) {\n  mut string s = match (a) { 1 => \"c\"; _ => § }\n  <p>@{s}</p>\n}\nnumber n = 1\n",
        ),
        (
            Arg::from(NoteId::AComponent),
            "component Card(boolean b) {\n  <p>@{if (b) § else \"c\"}</p>\n}\nnumber n = 1\n",
        ),
        (
            Arg::from(NoteId::AComponent),
            "component Card(boolean b) {\n  <p title=@{if (b) § else \"c\"}>d</p>\n}\nnumber n = 1\n",
        ),
        (
            Arg::from(NoteId::AComponent),
            "component Card(number a) {\n  <p title=\"d @{match (a) { 1 => §; _ => \"c\" }}\">e</p>\n}\nnumber n = 1\n",
        ),
        (
            Arg::from(NoteId::AComponent),
            "component Card(boolean b) {\n  string s = f(if (b) \"c\" else §, 1)\n  <p>@{s}</p>\n}\nnumber n = 1\n",
        ),
        (
            Arg::from(NoteId::APage),
            "page Home(string id) {\n  <p>@{if (id == \"\") § else id}</p>\n}\nnumber n = 1\n",
        ),
        (
            Arg::from(NoteId::ALayout),
            "layout Frame(Markup children) {\n  <main title=@{if (a) § else \"c\"}>@{children}</main>\n}\nnumber n = 1\n",
        ),
        (
            Arg::from(NoteId::ALayout),
            "layout Frame(Markup children) {\n  string s = match (a) {\n    1 => \"c\"\n    _ => §\n  }\n  <main title=@{s}>@{children}</main>\n}\nnumber n = 1\n",
        ),
    ]
}

/// The one error at the `return` that starts at `start`, in the body of `whose`.
fn no_return(start: usize, whose: impl Into<Arg>, fix: impl Into<Arg>) -> Diag {
    diag(S180 { whose, fix }, start..start + "return".len(), "return")
}

/// The same where only the word goes, which `laros fix` does.
fn only_the_word(start: usize, whose: impl Into<Arg>) -> Diag {
    no_return(start, whose, NoteId::RemoveIt.with(["return"])).safe("")
}

/// The value alone stands in place of the `return`, with no error and with the same tree around it.
#[test]
fn a_return_on_the_last_line_of_a_blocks_value_is_one_error_that_removes_the_word() {
    let values = [
        "\"b\"", "\"b\";", "null", "(null)", "a", "f(1)", "1 + 2", "!open", "a.b",
    ];
    let mut wrong = Vec::new();
    for (whose, file) in blocks() {
        for value in values {
            let written = format!("return {value}");
            wrong.extend(differs((Entry::File, file), &written, value, |start| {
                only_the_word(start, whose.clone())
            }));
        }
    }
    assert_none(&wrong, blocks().len() * values.len());
}

/// `if (b) return "x" else "y"` and `1 => return "x"`: the branch is the value, so it needs no
/// braces once the word is gone.
#[test]
fn a_return_in_a_branch_of_a_value_without_braces_is_one_error_that_removes_the_word() {
    let values = [
        "\"b\"", "null", "(null)", "a", "f(1)", "1 + 2", "!open", "a.b",
    ];
    let mut wrong = Vec::new();
    for (whose, file) in branches() {
        for value in values {
            let written = format!("return {value}");
            wrong.extend(differs((Entry::File, file), &written, value, |start| {
                only_the_word(start, whose.clone())
            }));
        }
    }
    assert_none(&wrong, branches().len() * values.len());
}

/// Last lines of a block that choose already, with `§` for the last line of one of their branches.
const CHOICES: [&str; 6] = [
    "if (c) { § } else { \"z\" }",
    "if (c) { \"z\" } else { § }",
    "if (c) { \"y\" } else if (!c) { § } else { \"z\" }",
    "g(); if (c) { h(); § } else { \"z\" }",
    "match (c) { 1 => { § }; _ => \"z\" }",
    "if (c) { if (d) { § } else { \"y\" } } else { \"z\" }",
];

/// `if (c) { return "x" } else { return "y" }` on the last line is the block's value, and so is what
/// each of its branches ends in.
#[test]
fn a_return_in_an_if_or_a_match_on_the_last_line_is_one_error_that_removes_the_word() {
    let values = ["\"b\"", "\"b\";", "null", "f(1)"];
    let mut wrong = Vec::new();
    for (whose, file) in blocks() {
        for choice in CHOICES {
            let file = file.replace('§', choice);
            for value in values {
                let written = format!("return {value}");
                wrong.extend(differs((Entry::File, &file), &written, value, |start| {
                    only_the_word(start, whose.clone())
                }));
            }
        }
    }
    assert_none(&wrong, blocks().len() * CHOICES.len() * values.len());
}

/// It gives that branch no value either.
#[test]
fn a_return_of_nothing_in_an_if_or_a_match_on_the_last_line_is_told_to_choose_there() {
    let mut wrong = Vec::new();
    for (whose, file) in blocks() {
        for choice in CHOICES {
            let file = file.replace('§', choice);
            wrong.extend(differs((Entry::File, &file), "return", "\"b\"", |start| {
                no_return(start, whose.clone(), NoteId::TheLastLineIsTheValue)
            }));
        }
    }
    assert_none(&wrong, blocks().len() * CHOICES.len());
}

/// It gives the block no value, so there's more to do than to take the word out.
#[test]
fn a_return_of_nothing_in_a_blocks_value_is_told_to_choose_on_the_last_line() {
    let mut wrong = Vec::new();
    let returns = ["return", "return;"];
    for (whose, file) in blocks() {
        for written in returns {
            wrong.extend(differs((Entry::File, file), written, "\"b\"", |start| {
                no_return(start, whose.clone(), NoteId::TheLastLineIsTheValue)
            }));
        }
    }
    assert_none(&wrong, blocks().len() * returns.len());
}

/// An early `return` above the block's last line, `if (c) { return "x" }`, leaves nothing early
/// here: the `if` is a statement whose value nothing takes.
#[test]
fn a_return_in_an_if_above_the_last_line_is_told_to_choose_on_it() {
    let mut wrong = Vec::new();
    let above = [
        "if (c) { § }; \"z\"",
        "if (c) { g(); § }; \"z\"",
        "if (c) { g() } else { § }; \"z\"",
        "if (c) { g() } else if (!c) { § } else { h() }; \"z\"",
        "string t = \"y\"; if (c) { § }; t",
    ];
    let returns = [
        "return",
        "return null",
        "return \"x\"",
        "return \"x\";",
        "return f(1)",
    ];
    for (whose, file) in blocks() {
        for lines in above {
            let file = file.replace('§', lines);
            for written in returns {
                wrong.extend(differs((Entry::File, &file), written, "g()", |start| {
                    no_return(start, whose.clone(), NoteId::TheLastLineIsTheValue)
                }));
            }
        }
    }
    assert_none(&wrong, blocks().len() * above.len() * returns.len());
}

/// "A function, a lambda and a handler inside the body have their `return` as anywhere", with such a
/// block around them or inside them.
#[test]
fn a_return_in_a_function_or_a_lambda_in_a_blocks_value_is_no_error() {
    let input = concat!(
        "component Card(List<number> l, boolean b) {\n",
        "  List<number> all = if (b) {\n",
        "    function number twice(number a) { return a * 2 }\n",
        "    l.map((number a) => { return twice(a) })\n",
        "  } else { [] }\n",
        "  Markup button = if (b) {\n",
        "    <button on:click=@{() => { if (b) { return }; g() }}>a</button>\n",
        "  } else { <p>c</p> }\n",
        "  function string name(number a) {\n",
        "    string s = if (a > 1) { return \"b\" } else { \"c\" }\n",
        "    return match (a) {\n",
        "      1 => { return s }\n",
        "      _ => \"d\"\n",
        "    }\n",
        "  }\n",
        "  <p title=@{f(if (b) { g(() => { return 1 }) } else { 2 })}>@{name(1)}@{button}</p>\n",
        "  <ul>@for (number a of all; key a) { <li>@{a}</li> }</ul>\n",
        "}\n",
        "page Home(boolean b) {\n",
        "  <p>@{if (b) { f(() => { return 1 }) } else { 2 }}</p>\n",
        "}\n",
        "layout Frame(Markup children, boolean b) {\n",
        "  number a = match (b) {\n",
        "    true => { f(() => { return 1 }) }\n",
        "    _ => 2\n",
        "  }\n",
        "  <main title=@{a}>@{children}</main>\n",
        "}\n",
    );
    assert_parse(
        "returns_of_code_in_blocks_used_as_a_value",
        Entry::File,
        input,
        &[],
    );
}

#[test]
fn the_trees_of_returns_in_blocks_used_as_a_value() {
    let input = concat!(
        "component Card(boolean b, number a) {\n",
        "  string s = if (b) { return \"c\" } else {\n    return null }\n",
        "  string t = match (a) {\n",
        "    1 => {\n",
        "      if (b) { return \"d\" }\n",
        "      \"e\"\n",
        "    }\n",
        "    _ => { return }\n",
        "  }\n",
        "  string u = if (b) {\n",
        "    if (a > 1) { return \"x\" } else {\n      return \"y\" }\n",
        "  } else if (a > 0) return \"z\" else t\n",
        "  string v = match (a) { 1 => return u;\n    _ => return t }\n",
        "  <p title=@{if (b) { return s } else { t }}>\n",
        "    @{f(if (b) { return s } else { v })}</p>\n",
        "}\n",
        "page Home() { <p>@{if (a) { return 1 } else { 2 }}</p> }\n",
        "layout Frame(Markup children) {\n",
        "  string s = if (a) { return \"b\" } else { \"c\" }\n",
        "  <main title=@{s}>@{children}</main>\n",
        "}\n",
        "number n = 1\n",
    );
    let removed = |nth: usize, whose: Arg| only_the_word(at(input, "return", nth).start, whose);
    let chosen = |nth: usize| {
        no_return(
            at(input, "return", nth).start,
            NoteId::AComponent,
            NoteId::TheLastLineIsTheValue,
        )
    };
    let checked = assert_parse(
        "returns_in_blocks_used_as_a_value",
        Entry::File,
        input,
        &[
            removed(0, Arg::from(NoteId::AComponent)),
            removed(1, Arg::from(NoteId::AComponent)),
            chosen(2),
            chosen(3),
            removed(4, Arg::from(NoteId::AComponent)),
            removed(5, Arg::from(NoteId::AComponent)),
            removed(6, Arg::from(NoteId::AComponent)),
            removed(7, Arg::from(NoteId::AComponent)),
            removed(8, Arg::from(NoteId::AComponent)),
            removed(9, Arg::from(NoteId::AComponent)),
            removed(10, Arg::from(NoteId::AComponent)),
            removed(11, Arg::from(NoteId::APage)),
            removed(12, Arg::from(NoteId::ALayout)),
        ],
    );
    assert_eq!(checked.root().children().count(), 4);
}
