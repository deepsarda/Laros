//! A `new()` is of the type that's written before the name, so the parser reads back from the `=` to find
//! it. Behind a tag that breaks off, or a string left open, what it finds there was read as text. As code
//! the same characters could be the name itself, or a comment that ends only behind the `new`, and both
//! once ended the program with a panic. Not random at all: each start of such text, with each piece of a
//! type or a comment behind it, and then each form of the declaration.

use laros_test_support::fuzz::{Fuzz, Input};

use crate::check_input;

/// What makes the parser read on as text, or stops short of it: an unfinished tag, a string left open, a
/// comment, a name with a sign that it can't have, and nothing at all.
const STARTS: [&str; 26] = [
    "",
    "<b{ ",
    "<b{ T",
    "<b { // ",
    "<b ",
    "<b c",
    "<b \"",
    "<b /* ",
    "<b T_",
    "<b_T",
    "<b>",
    "<b>{",
    "<b>T_",
    "<b>@",
    "<p>/* a */ ",
    "<T",
    "<T_",
    "<T-",
    "<T.T",
    "<é",
    "</T",
    "@T",
    "\"",
    "\" ",
    "y = \"",
    "y = \"T ",
];

/// What stands right before the name: parts of a type, and comments that hide a part of one, or that
/// are never closed.
const BEFORE_THE_NAME: [&str; 28] = [
    "",
    "\n",
    "// ",
    "//\n",
    "// .",
    "//.T ",
    "// . T ",
    "//\n.T ",
    "// > . T<a> ",
    "/* .",
    "/*.T ",
    "/* . T ",
    "/* \n.T ",
    "/* \nT.",
    "/*\nT.T ",
    "a . T ",
    "é.T ",
    "éT ",
    "T\n",
    "T<",
    "T<a>> ",
    "T< // > ",
    "T[ // ] ",
    "T? // ",
    " // ? ",
    "_",
    "é",
    "1",
];

/// The name with its `new`, some with a `*/` behind it, which closes a comment from above.
const DECLARATIONS: [&str; 9] = [
    "x=new(",
    "X=new(",
    "x = new(\nY.b",
    "X=new [",
    "X = new() { a: 1 }\ny.z = 1",
    "X=new() { 1 }\nY",
    "x=new() */ Y",
    "x=new( */ Y { }",
    "x=new() { a: 1 } */\n.Y",
];

#[test]
fn a_new_with_no_class_is_read_to_its_end_whatever_text_stands_before_its_name() {
    let inputs = STARTS.iter().flat_map(|start| {
        // One case holds all forms of the declaration: a thread for one alone costs more than its check.
        BEFORE_THE_NAME.iter().map(move |before| Input {
            files: DECLARATIONS
                .iter()
                .map(|new| ("body".to_owned(), format!("{start}{before}{new}")))
                .collect(),
        })
    });
    Fuzz::new("new below broken text", 0).run_each(inputs.collect(), check_input);
}
