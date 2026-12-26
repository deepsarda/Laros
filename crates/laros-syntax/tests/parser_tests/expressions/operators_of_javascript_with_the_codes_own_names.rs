//! JavaScript's operators that "don't exist": "each of them is one compile error" (Language specification →
//! Lexical structure → Operators and punctuation), and what stands around it is read as if Laros's form
//! stood there. The one of `? :` "shows the `if` with the code's own names and values", so that's asserted
//! with names that no message would make up. All in every place where a value or a statement stands.

use laros_diagnostics::messages::S059;
use laros_diagnostics::words::Place::{self, Before, Behind, Between};

use super::operators_of_other_languages_in_every_place::PLACES;
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag, of_word};

/// Code with an operator of another language, and Laros's form of the whole.
pub(super) struct Mistake {
    written: String,
    /// Where the operator starts in `written`.
    at: usize,
    right: String,
    /// Its error. What the edit writes over, if that isn't the operator alone, is counted from the start of
    /// `written`.
    error: Diag,
}

impl Mistake {
    /// `written`, whose `op` has the `error`.
    fn new(written: String, op: &str, right: String, error: Diag) -> Self {
        Self {
            at: written.find(op).expect("the operator"),
            written,
            right,
            error,
        }
    }

    /// `written` with the sign `op`, whose error is its row for the `place`.
    pub(super) fn of_sign(written: String, op: &str, place: Place, right: String) -> Self {
        Self::new(written, op, right, of_word(op, place, 0..0))
    }

    /// What's wrong with it in `place`, if anything: it's another error, or the tree around it isn't the one
    /// around Laros's form.
    fn wrong_in(&self, place: (Entry, &str)) -> Option<String> {
        differs(place, &self.written, &self.right, |start| {
            let sign = start + self.at;
            let over = self.error.over.as_ref();
            Diag {
                at: sign..sign + self.error.text.len(),
                over: over.map(|over| start + over.start..start + over.end),
                ..self.error.clone()
            }
        })
    }
}

/// The operators between two values, with each two of `values` around them.
fn between(values: &[(&str, &str)]) -> Vec<Mistake> {
    let mut all = Vec::new();
    for (left, right) in values {
        for (op, meant) in [
            ("===", format!("{left} == {right}")),
            ("!==", format!("{left} != {right}")),
            ("^", format!("math.bitXor({left}, {right})")),
            ("<<", format!("math.shiftLeft({left}, {right})")),
            (">>", format!("math.shiftRight({left}, {right})")),
            (">>>", format!("math.shiftRightUnsigned({left}, {right})")),
            ("&", format!("{left} && {right}")),
            ("|", format!("{left} || {right}")),
            ("**", format!("math.pow({left}, {right})")),
        ] {
            let written = format!("{left} {op} {right}");
            all.push(Mistake::of_sign(written, op, Between, meant));
        }
    }
    all
}

/// `~` before each of `values`.
fn before(values: &[&str]) -> Vec<Mistake> {
    let not = |value: &&str| {
        let right = format!("math.bitNot({value})");
        Mistake::of_sign(format!("~{value}"), "~", Before, right)
    };
    values.iter().map(not).collect()
}

/// A `? :` of a condition and two values, and `right`, Laros's form of it.
fn ternary(written: &str, right: &str) -> Mistake {
    let instead = right;
    let error = diag(S059 { instead }, 0..0, "?");
    Mistake::new(written.to_owned(), "?", right.to_owned(), error)
}

/// Asserts that each of `mistakes` is its one error in each of `places`.
#[track_caller]
pub(super) fn assert_told<'a>(
    places: impl IntoIterator<Item = &'a (Entry, &'a str)>,
    mistakes: &[Mistake],
) {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for &place in places {
        for mistake in mistakes {
            all += 1;
            wrong.extend(mistake.wrong_in(place));
        }
    }
    assert_none(&wrong, all);
}

#[test]
fn an_operator_between_two_values_is_one_error_in_every_place() {
    let mistakes = between(&[
        ("flags", "mask"),
        ("todo.flags", "4"),
        ("0xff", "limit()"),
        ("sizes[0]", "!open"),
        ("(count > 1)", "true"),
    ]);
    assert_told(&PLACES, &mistakes);
}

#[test]
fn a_tilde_is_one_error_in_every_place() {
    assert_told(
        &PLACES,
        &before(&["flags", "todo.flags", "sizes[0]", "limit()"]),
    );
}

/// A statement's `? :` has braces, so it's in a test of its own below.
#[test]
fn a_ternary_is_told_the_if_with_its_own_condition_and_values_in_every_place() {
    let mistakes = [
        ternary("done ? \"yes\" : \"no\"", "if (done) \"yes\" else \"no\""),
        ternary("count > 1 ? count : 1", "if (count > 1) count else 1"),
        ternary(
            "!todo.done && open ? todo.title : null",
            "if (!todo.done && open) todo.title else null",
        ),
        ternary("done ? [1] : sizes", "if (done) [1] else sizes"),
        ternary("find(id) ? 1 : -1", "if (find(id)) 1 else -1"),
        ternary(
            "user is Admin ? \"all\" : user.role",
            "if (user is Admin) \"all\" else user.role",
        ),
        // Its own parentheses are the header's.
        ternary("(done) ? 1 : 2", "if (done) 1 else 2"),
    ];
    let of_values = PLACES.iter().filter(|(_, text)| !stands_alone(text));
    assert_told(of_values, &mistakes);
}

/// Whether the value of `text` is a statement of its own.
fn stands_alone(text: &str) -> bool {
    text.contains("\n§\n") || text.contains("; § }")
}

pub(super) const IN_A_BODY: [(Entry, &str); 6] = [
    (Entry::Body, "open()\n§\nclose()\n"),
    (Entry::Body, "if (ready) { § }\nclose()\n"),
    (Entry::Body, "for (Todo todo of todos) {\n  §\n}\nclose()\n"),
    (Entry::Body, "listen(() => { open(); § })\nclose()\n"),
    (
        Entry::File,
        "function void work() {\n  §\n}\nrecord Below { string s }\n",
    ),
    (
        Entry::Content,
        "<Button onClick=@{() => { open(); § }} />\n<i>below</i>\n",
    ),
];

#[test]
fn a_ternary_as_a_statement_is_told_the_if_with_its_own_calls_in_braces() {
    let mistakes = [
        ternary(
            "done ? save(todo) : cancel()",
            "if (done) { save(todo) } else { cancel() }",
        ),
        ternary(
            "count > 1 ? todo.remove() : null",
            "if (count > 1) { todo.remove() }",
        ),
        ternary(
            "count > 1 ? null : cancel()",
            "if (count > 1) { } else { cancel() }",
        ),
    ];
    assert_told(&IN_A_BODY[..], &mistakes);
}

/// "For markup, `if (c) { <p>a</p> } else { <b>b</b> }`, which stands in a body too."
#[test]
fn a_ternary_of_markup_is_told_the_if_with_its_own_elements_in_braces() {
    let mistakes = [
        ternary(
            "done ? <p>Done</p> : <b>Open</b>",
            "if (done) { <p>Done</p> } else { <b>Open</b> }",
        ),
        ternary(
            "todos.isEmpty() ? <Empty /> : <List todos=@{todos} />",
            "if (todos.isEmpty()) { <Empty /> } else { <List todos=@{todos} /> }",
        ),
        ternary(
            "done ? <p>Done</p> : \"Open\"",
            "if (done) { <p>Done</p> } else { \"Open\" }",
        ),
    ];
    let places = [
        (Entry::Body, "Markup shown = §\nclose()\n"),
        (Entry::Body, "return §\n"),
        (Entry::Body, "show(() => §)\nclose()\n"),
        (Entry::Content, "<div>@{§}</div>\n<i>below</i>\n"),
        (
            Entry::File,
            "component Shown(boolean done) {\n  §\n}\nrecord Below { string s }\n",
        ),
    ];
    assert_told(&places, &mistakes);
    // Its value is used in all but the last place. An empty block has none.
    let beside_null = [
        ternary(
            "done ? <p>Done</p> : null",
            "if (done) { <p>Done</p> } else { null }",
        ),
        ternary(
            "done ? null : <b>Open</b>",
            "if (done) { null } else { <b>Open</b> }",
        ),
    ];
    assert_told(&places[..places.len() - 1], &beside_null);
}

/// "`laros fix` writes `count += 1` only where `count++` is a whole statement, or all of a lambda's body."
#[test]
fn a_count_alone_is_one_error_whose_edit_writes_the_assignment() {
    let mut mistakes = Vec::new();
    for value in ["count", "todo.count", "sizes[0]", "sizes[todo.at]"] {
        for (op, assign) in [("++", " += 1"), ("--", " -= 1")] {
            let right = format!("{value}{assign}");
            let behind = of_word(op, Behind, 0..0).safe(assign);
            let before = of_word(op, Behind, 0..0).safe_over(0..value.len() + 2, &right);
            for (written, error) in [
                (format!("{value}{op}"), behind),
                (format!("{op}{value}"), before),
            ] {
                mistakes.push(Mistake::new(written, op, right.clone(), error));
            }
        }
    }
    let lambdas = [
        (Entry::Body, "listen(() => §)\nclose()\n"),
        (Entry::Body, "listen(1, () => §, 2)\nclose()\n"),
        (
            Entry::Content,
            "<Button onClick=@{() => §} />\n<i>below</i>\n",
        ),
    ];
    // A line that starts with `--` could go on with the one above.
    let (behind, _): (Vec<_>, Vec<_>) = mistakes.into_iter().partition(|mistake| mistake.at > 0);
    assert_told(IN_A_BODY.iter().chain(&lambdas), &behind);
}

/// "`a ? 1 : b ? 2 : 3` is one error for the whole chain". One in parentheses, or in the first place, is a
/// mistake of its own, which shows on a line of its own, and what the outer one's advice writes has no
/// other in it.
#[test]
fn a_ternary_inside_another_is_told_its_own_if_unless_it_goes_on_as_a_chain() {
    for (written, inner, outer) in [
        (
            "none ? 0 : many ? 9 : 1",
            "",
            "if (none) 0 else if (many) 9 else 1",
        ),
        (
            "none ? §many ? 9 : 1 : 0",
            "if (many) 9 else 1",
            "if (none) if (many) 9 else 1 else 0",
        ),
        (
            "none ? 0 : §(many ? 9 : 1)",
            "if (many) 9 else 1",
            "if (none) 0 else if (many) 9 else 1",
        ),
    ] {
        for before_the_inner in ["", "\n  "] {
            let written = written.replace('§', before_the_inner);
            let input = format!("number shown = {written}\nclose()\n");
            let told = |nth, right: &str| diag(S059 { instead: right }, at(&input, "?", nth), "?");
            let mut expected = vec![told(0, outer)];
            if !inner.is_empty() && !before_the_inner.is_empty() {
                expected.push(told(1, inner));
            }
            assert_eq!(check(Entry::Body, &input).diags, expected, "{input:?}");
            let followed = input.replace(&written, outer);
            assert_eq!(check(Entry::Body, &followed).diags, [], "{followed:?}");
        }
    }
}

#[test]
fn the_trees_of_operators_of_javascript_with_the_codes_own_names() {
    let input = concat!(
        "string shown = done ? \"yes\" : \"no\"\n",
        "if (count === 3) {\n  count++ }\n",
        "flags &= 4\n",
        "name ??= \"\"\n",
        "save(1 + rate ** years,\n  ~flags)\n",
        "string text = \"@{count !== 1 ? many : one}\"\n",
        "string text = \"@{count == 2 ? many : one}\"\n",
    );
    let sign = |op: &str, place| of_word(op, place, at(input, op, 0));
    let ternary = |start: usize, instead: &str| diag(S059 { instead }, start..start + 1, "?");
    assert_parse(
        "operators_of_javascript_with_the_codes_own_names",
        Entry::Body,
        input,
        &[
            ternary(at(input, "?", 0).start, "if (done) \"yes\" else \"no\""),
            sign("===", Between),
            sign("++", Behind).safe(" += 1"),
            sign("&=", Between),
            sign("??=", Between),
            sign("**", Between),
            sign("~", Before),
            sign("!==", Between),
            ternary(
                at(input, "? many", 1).start,
                "if (count == 2) many else one",
            ),
        ],
    );
}
