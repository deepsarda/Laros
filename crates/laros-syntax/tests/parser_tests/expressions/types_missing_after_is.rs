//! "What follows `is` is a type, or a union's case without its fields" (Language specification →
//! Lexical structure → Operators and punctuation). A line that ends with an operator goes on below
//! it, unless "the next line starts a declaration or a statement": then what's missing is one error
//! at the line's end (Compiler → 10. The front end → The parser → Recovery, item 3).

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::statements::values_missing_at_a_lines_end::{
    DECLARATIONS_OF_A_FILE, STATEMENTS_OF_A_BODY,
};
use crate::{Diag, Entry, assert_parse, at, diag};

/// The error right after the `is` that ends at `end`.
fn no_type(end: usize) -> Diag {
    diag(
        Code::S065,
        end..end,
        "",
        "a type is missing after `is`",
        "Write the type, or remove the `is`.",
    )
}

#[test]
fn an_is_above_any_statement_or_declaration_is_one_error_where_its_type_goes() {
    let mut places: Vec<(Entry, String)> = Vec::new();
    for text in STATEMENTS_OF_A_BODY
        .iter()
        .chain(&["y = 1\n", "Todo t = b\n", "y += 1\n"])
    {
        places.push((Entry::Body, format!("x = §\n{text}")));
        places.push((
            Entry::Body,
            format!("if (b) {{\n  x = §\n  {text}}}\nz = 1\n"),
        ));
    }
    for text in DECLARATIONS_OF_A_FILE {
        places.push((Entry::File, format!("number x = §\n{text}")));
    }
    places.push((
        Entry::Body,
        "x = match (c) {\n  1 => §\n  _ => d\n}\nz = 1\n".to_owned(),
    ));
    let mut wrong = Vec::new();
    for (entry, text) in &places {
        wrong.extend(differs((*entry, text), "a is", "a", |start| {
            no_type(start + "a is".len())
        }));
    }
    assert_none(&wrong, places.len());
}

#[test]
fn the_type_after_an_is_may_stand_on_the_line_below() {
    let input = concat!(
        "x = a is\n  string\n",
        "x = a is\n  Todo && b\n",
        "x = a is\n  List<string>\n",
        "x = a is\n  Todo?\n",
        "x = match (c) {\n  1 => a is\n    Todo\n  _ => d\n}\n",
        "y = 1\n",
    );
    assert_parse("types_below_an_is", Entry::Body, input, &[]);
}

#[test]
fn the_trees_of_an_is_with_no_type() {
    let input = concat!("x = a is\n", "Todo t = b\n", "x = c is\n", "return x\n",);
    assert_parse(
        "is_with_no_type",
        Entry::Body,
        input,
        &[
            no_type(at(input, "a is", 0).end),
            no_type(at(input, "c is", 0).end),
        ],
    );
}
