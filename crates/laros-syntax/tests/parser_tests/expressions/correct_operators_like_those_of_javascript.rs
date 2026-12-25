//! Laros's own operators that share a character with one of JavaScript's have no error: `+= 1` beside
//! `++`, `==` beside `===`, a union's `|` beside a bitwise one, and a `?` with a `:` after it that no
//! `? :` holds. So does each form that the advice for those writes (Language specification → Lexical
//! structure → Operators and punctuation), and what looks like one in a text.

use super::correct_values_in_every_place::assert_no_error_anywhere;
use crate::{Entry, check};

/// Asserts that no line of `lines` has an error, alone or between others.
#[track_caller]
fn assert_no_error(entry: Entry, around: &[&str], lines: &[&str]) {
    for place in around {
        for line in lines {
            let input = place.replace('§', line);
            assert_eq!(check(entry, &input).diags, [], "{input:?}");
        }
    }
}

#[test]
fn laros_form_of_each_operator_of_javascript_is_correct_as_a_value() {
    assert_no_error_anywhere(&[
        "count == 3",
        "todo.title != \"\"",
        "math.pow(rate, years)",
        "math.bitAnd(flags, 4) != 0",
        "math.bitOr(flags, MASK)",
        "math.bitXor(flags, MASK)",
        "math.shiftLeft(1, level)",
        "math.shiftRight(size, 2)",
        "math.shiftRightUnsigned(size, 2)",
        "math.bitNot(flags)",
        "ready && open || done",
        "name ?? \"\"",
        "name ?? (first || last)",
        "(name ?? first) || last",
        "(ready && open) ?? done",
        "count - -1",
        "load()? ?? { \"a\": 1 }",
        "find(id)?.title ?? \"a ? b : c\"",
        "state is Open || state is Closed",
        "open && check()",
        "open || check()",
        "math.bitAnd(flags, READ) == 0",
        "open && READ == 0",
        "math.bitOr(math.bitOr(a, b), c)",
        "a || b || c",
    ]);
}

const IN_A_BODY: [&str; 5] = [
    "§\n",
    "open()\n§\nclose()\n",
    "if (ready) { § }\nclose()\n",
    "listen(() => {\n  §\n})\nclose()\n",
    "for (Todo todo of todos) {\n  §\n  close()\n}\n",
];

#[test]
fn laros_form_of_each_operator_of_javascript_is_correct_as_a_statement() {
    let lines = [
        "count += 1",
        "count -= 1",
        "todo.count += 1",
        "sizes[0] -= 1",
        "sizes[at] += 1",
        "count += -1",
        "flags = math.bitAnd(flags, 4)",
        "todo.flags = math.shiftLeft(todo.flags, 1)",
        "name = name ?? \"\"",
        "open = open && (ready || done)",
        "open = open || ready && done",
        "if (done) { save(todo) } else { cancel() }",
        "if (count == 3) { count += 1 }",
        "if (open) { count += 1 }",
        "if (!open) { count += 1 }",
        "if (math.bitAnd(flags, READ) == 0) { save() }",
        "if (open && check()) { save() }",
        "Markup? shown = if (done) { <p>Done</p> } else { null }",
        "Markup? shown = if (done) { null } else { <p>Open</p> }",
        "show(if (done) { <p>Done</p> } else { null })",
        "if (none) { save() } else if (many) { cancel() }",
        "string shown = if (done) \"yes\" else \"no\"",
        "string shown = if (none) \"0\" else if (many) \"9\" else \"1\"",
        "listen(() => count += 1)",
    ];
    assert_no_error(Entry::Body, &IN_A_BODY, &lines);
}

/// "`|` … separates the members of a union's declaration and the alternatives of a pattern."
#[test]
fn a_bar_between_the_members_of_a_union_or_of_a_pattern_is_correct() {
    let declarations = [
        "union Shape = Circle | Square",
        "union Shape = Circle | Square | Triangle",
        "union Plan =\n  | Free\n  | Pro(number seats)",
    ];
    let around = ["§\n", "number above = 1\n§\nrecord Below { string s }\n"];
    assert_no_error(Entry::File, &around, &declarations);
    let matches = [
        "match (shape) { Circle | Square => save(); _ => cancel() }",
        "string shown = match (count) { 1 | 2 => \"few\"; _ => \"many\" }",
        "match (shape) {\n  Circle\n  | Square => save()\n  _ => cancel()\n}",
    ];
    assert_no_error(Entry::Body, &IN_A_BODY, &matches);
}

/// The `?` of a type that may be `null`, and the one that passes a failure up, with a `:` further on.
#[test]
fn a_question_mark_before_a_colon_of_something_else_is_correct() {
    let lines = [
        "Todo? next = find(at: 1)",
        "Todo? next = if (done) null else find(at: 1)",
        "Map<string, Todo?> known = { \"a\": null }",
        "known = { load()?: 1 }",
        "known = { \"a\": load()?, \"b\": 2 }",
        "save(first: load()?, second: 2)",
        "save((Todo? todo) => { \"a\": todo })",
        "known = Todo { at: load()?; done: true }",
        "shown = \"@{load()?}: @{name}\"",
        "for (Todo? todo of todos) { save(todo: todo) }",
    ];
    assert_no_error(Entry::Body, &IN_A_BODY, &lines);
}

#[test]
fn a_text_with_operators_of_javascript_in_it_is_correct() {
    let lines = [
        "<p>a === b, a !== b, a ** 2</p>",
        "<p>C++ or i--</p>",
        "<p>done ? yes : no</p>",
        "<p>@{load()}? yes : no</p>",
        "<p title=\"done ? yes : no\">1 | 2 ^ 3 ~ 4</p>",
        "<p>@{\"a ? b : c\"} @{\"i++ && x === y\"}</p>",
        "<!-- done ? yes : no, i++ -->",
    ];
    let around = ["§\n", "<b>above</b>\n§\n<i>below</i>\n", "<div>§</div>\n"];
    assert_no_error(Entry::Content, &around, &lines);
}
