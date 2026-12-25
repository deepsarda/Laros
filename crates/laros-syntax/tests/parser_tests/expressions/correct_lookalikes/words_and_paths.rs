//! A `.` between names, a `:` in every place that has one, and a type and a name where they declare
//! something: what stands in Laros where other languages write `Plan::Free`, `Title = "a"` and
//! `number a => a` (Language specification → Lexical structure → Operators and punctuation).

use super::{PLACES, assert_correct};
use crate::{Entry, assert_parse};

#[test]
fn a_path_of_names_has_no_error_in_any_place_of_a_value() {
    let paths = [
        "Plan.Free",
        "Plan.Team(1)",
        "ui.Plan.Free",
        "a.b.c.d",
        "a.b\n  .c",
        "a?.b.c",
        "a.string",
        "std.string",
        "std.f(1)",
        "p == Plan.Free",
        "p is Plan.Free",
    ];
    assert_correct(&paths, &PLACES);
}

#[test]
fn the_trees_of_colons_that_belong_where_they_stand() {
    let input = concat!(
        "f(a: b.c, d: e)\n",
        "x = { \"a\": b, \"c\": d }\n",
        "x = Todo { a: b, c: Plan.Free }\n",
        "match (p) {\n",
        "  Plan.Free | Plan.Pro => 1\n",
        "  Plan.Team(n) => n\n",
        "}\n",
        "x = \"a::b @{c}: d\"\n",
    );
    assert_parse("colons_in_their_places", Entry::Body, input, &[]);
}

/// A type and a name with no parentheses around them declare a variable, a loop's item, a field or a
/// pattern's name, and a `=>` behind the last of them is its arm's.
#[test]
fn the_trees_of_a_type_and_a_name_with_no_parentheses() {
    let input = concat!(
        "record Todo { string title, User? owner }\n",
        "function number f(number a, ui.Todo b) {\n",
        "  number c = a\n",
        "  mut Todo d = b\n",
        "  for (Todo e of l) { g(e) }\n",
        "  return match (d) {\n",
        "    Todo t => c\n",
        "    ui.Todo u => { g(u) }\n",
        "    Done => Todo.Free\n",
        "    Open => Free\n",
        "    other => other\n",
        "  }\n",
        "}\n",
    );
    assert_parse(
        "types_and_names_with_no_parentheses",
        Entry::File,
        input,
        &[],
    );
}
