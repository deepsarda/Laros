//! A tagged string in backticks, as `` sql`…` `` is in JavaScript. In Laros "nothing stands between
//! the name and the quote" either (Language specification → Lexical structure → Literals → Strings), so
//! the backticks are all that's wrong with it.

use laros_diagnostics::Code;

use super::{about_code, on_one_line, over_lines};
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

/// Places with `§` right after the name that tags a string.
const PLACES: [(Entry, &str); 6] = [
    (
        Entry::Body,
        "List<Row> r = db.query(sql§)\nlog.info(\"x\")\n",
    ),
    (Entry::Body, "log.info(a, sql§, b)\nlog.info(\"x\")\n"),
    (Entry::Body, "return sql§\n"),
    (Entry::Body, "sql§\nlog.info(\"x\")\n"),
    (Entry::File, "Sql q = sql§\nstring b = \"x\"\n"),
    (Entry::File, "Sql q = sql§"),
];

#[test]
fn a_tagged_string_in_backticks_on_one_line_is_one_error() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for string in ["`select 1`", "`select ${id}`", "``"] {
            wrong.extend(differs(place, string, "\"x\"", |start| {
                on_one_line(start, string)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * 3);
}

#[test]
fn a_tagged_string_in_backticks_over_several_lines_is_one_error() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for string in [
            "`\n  select *\n  from a\n`",
            "`select ${id}\n  from a`",
            "`select *\r\n  from a`",
        ] {
            wrong.extend(differs(place, string, "\"x\"", |start| {
                over_lines(start, string, about_code(string))
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * 3);
}

/// The error of `string`, which starts at byte `start` behind a member. "Only a single name tags a
/// string. Behind a member, a call, an index or type arguments the string is an argument", so the advice
/// is that call (Language specification → Lexical structure → Literals → Strings → Tagged strings, rule 1).
fn over_lines_behind_a_member(start: usize, string: &str) -> Diag {
    let fix = over_lines(start, string, "").fix.replace(
        "Write `\"\"\"` for each backtick",
        "Write a call, with `(\"\"\"` for the first backtick and `\"\"\")` for the last, since only a single name tags a string",
    );
    Diag {
        fix,
        ..over_lines(start, string, "")
    }
}

/// The name before each string stays a name.
#[test]
fn the_tree_of_strings_over_several_lines_tagged_by_a_name_and_by_a_member() {
    let input = concat!(
        "List<Row> r = db.query(sql`\n",
        "  select ${id}\n",
        "`)\n",
        "x = styled.button`\n",
        "  color: red;\n",
        "`\n",
        "log.info(\"x\")\n",
    );
    let [by_a_name, by_a_member] = ["`\n  select ${id}\n`", "`\n  color: red;\n`"];
    let expected = [
        over_lines(
            at(input, by_a_name, 0).start,
            by_a_name,
            about_code(by_a_name),
        ),
        over_lines_behind_a_member(at(input, by_a_member, 0).start, by_a_member),
    ];
    assert_parse(
        "tagged_strings_in_backticks_over_several_lines",
        Entry::Body,
        input,
        &expected,
    );
}

/// `from` can't tag the file it names. That's the first of two mistakes, so the backticks are told once
/// there's a space.
#[test]
fn the_tree_of_an_import_whose_from_touches_a_string_in_backticks() {
    let input = "import b from`./b`\nimport c from `./c`\nstring a = \"x\"\n";
    let expected = [
        diag(
            Code::S020,
            at(input, "from`./b`", 0),
            "from`./b`",
            "expected `from`, found `from`./b``",
            "Put a space after `from`: a name that touches a string tags it.",
        ),
        on_one_line(at(input, "`./c`", 0).start, "`./c`"),
    ];
    assert_parse(
        "from_touches_a_string_in_backticks",
        Entry::File,
        input,
        &expected,
    );
}
