//! Laros's own operators that share a character with one of JavaScript's have no error: `+= 1` beside
//! `++`, `==` beside `===`, a union's `|` beside a bitwise one, and a `?` with a `:` after it that no
//! `? :` holds. So does each form that the advice for those writes (Language specification → Lexical
//! structure → Operators and punctuation), and what looks like one in a text.

use laros_syntax::SyntaxKind;

use super::correct_values_in_every_place::assert_no_error_anywhere;
use crate::{Entry, assert_parse, check};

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

/// JavaScript's pattern between slashes, as in `(/ b /)`, stands only behind a sign that a value has to follow.
/// A member may be called `return`, as each reserved word may (Language specification → Expressions → Grammar).
#[test]
fn two_slashes_behind_a_value_divide_twice() {
    assert_parse(
        "divisions_in_a_row",
        Entry::Body,
        concat!(
            "a / b / 2\n",
            "x = [(a) / 2 / b, xs[0] / 2 / a, h()? / 2 / a]\n",
            "x = it.return / 2 / b\n",
            "x = it. return / 2 / b\n",
            "x = it.\n",
            "    return / 2 / b\n",
            "x = a <!-- (or b, -->\n",
            "    / b\n",
            "    / 2\n",
        ),
        &[],
    );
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

/// `?.` before a name, a `?` that passes an error up with an index behind it, and `??` before a list
/// or a parenthesis.
#[test]
fn an_optional_member_and_an_index_after_a_question_mark_are_no_error() {
    let input = concat!(
        "x = u?.v\n",
        "x = u?.v?.w\n",
        "x = u?.v[0]\n",
        "x = u?.f(1)\n",
        "x = u[0]?.v\n",
        "x = u ?? [0]\n",
        "x = u ?? (a)\n",
        "x = load()?\n",
        "x = load()?.v\n",
        "x = load()?[0]\n",
        "if (u != null) { x = u[0] }\n",
        "if (onDone != null) { onDone() }\n",
        "x = \"u?.[0] onDone?.()\"\n",
        "<p title=\"u?.[0]\">u?.[0] onDone?.()</p>\n",
    );
    let checked = assert_parse("optional_members_and_indexes", Entry::Body, input, &[]);
    assert_eq!(checked.root().children().count(), 14);
}

/// `a - b > c` is a subtraction and a comparison, a `.` and a `?.` read members, and text is text.
#[test]
fn the_characters_of_an_arrow_where_they_belong_have_no_error() {
    let input = concat!(
        "x = a - b > c\n",
        "x = a-b>c\n",
        "x = a - 1 >b\n",
        "x = a-(b)>c\n",
        "x = a.b?.c\n",
        "x = [a -1, b > c]\n",
        "x = \"a->b\" <!-- a->b -->\n",
        "x = (number n) => -n\n",
        "x = l.map((number n) => n)\n",
    );
    let checked = check(Entry::Body, input);
    assert_eq!(checked.diags, []);
    assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 9);
    let markup = "<p title=\"a->b\">a->b, -> and ?-> @{\"a->b\"}</p>\n";
    let checked = check(Entry::Content, markup);
    assert_eq!(checked.diags, []);
    assert_eq!(checked.count(SyntaxKind::INSERTION_EXPR), 1);
}

/// A `!` before a value, the operator `!=`, the start of the next line's statement, and any `!` in a
/// text.
#[test]
fn a_bang_before_a_value_and_one_in_a_text_are_no_error() {
    let input = concat!(
        "x = a != b\n",
        "x = a!=b\n",
        "x = a!=!b\n",
        "x = !u\n",
        "x = !!u\n",
        "x = !u.v\n",
        "x = a && !b\n",
        "if (!u) { g(!u, a != b) }\n",
        "x = u\n",
        "!b\n",
        "x = \"@{u}! u!.v\"\n",
        "<p title=\"@{u}! u!\">Hi @{u}! u!.v u![0]</p>\n",
    );
    let checked = assert_parse("bangs_before_values_and_in_texts", Entry::Body, input, &[]);
    assert_eq!(checked.root().children().count(), 12);
}

/// "`(` then `)`, or `( Type lowercase_name (, | ) | =)` … is a lambda" (Compiler → 10. The front end →
/// The parser → Where the grammar alone can't choose), and these are none.
#[test]
fn a_minus_beside_a_comparison_stays_two_operators() {
    let input = concat!(
        "x = a - b > c\n",
        "x = a -b > c\n",
        "x = a-b>c\n",
        "x = (a) - b > c\n",
        "x = (a) -b > c\n",
        "x = f(a) - b > c\n",
        "x = f(a)-1 > -c\n",
        "x = a > -b\n",
        "x = \"a -> b\" <!-- a -> b -->\n",
    );
    assert_parse("minus_signs_beside_a_comparison", Entry::Body, input, &[]);
    let checked = check(Entry::Content, "<p>a -> b, (number a) -> a</p>\n");
    assert_eq!(checked.diags, []);
}
