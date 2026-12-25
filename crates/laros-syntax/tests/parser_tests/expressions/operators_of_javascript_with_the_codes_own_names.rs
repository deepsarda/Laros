//! JavaScript's operators that "don't exist": "each of them is one compile error, whose fix is the
//! table's right column, **written with the code's own names and values**, never with stand-ins like `a`
//! and `x`" (Language specification → Lexical structure → Operators and punctuation). So each is asserted
//! with names that no message would make up, in every place where a value or a statement stands, and what
//! its advice writes has no error there.

use laros_diagnostics::Code;

use super::operators_of_other_languages_in_every_place::PLACES;
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// One operator between or beside the code's own values, and Laros's forms of the whole.
pub(super) struct Mistake {
    written: String,
    /// Where the operator starts in `written`.
    at: usize,
    /// What its advice writes, one or the other.
    forms: Vec<String>,
    error: Diag,
}

impl Mistake {
    pub(super) fn new(written: String, op: &str, right: String, code: Code, message: &str) -> Self {
        let fix = format!("Write {right}.");
        Self::of_forms(written, op, vec![right], code, (message, &fix))
    }

    pub(super) fn of_forms(
        written: String,
        op: &str,
        forms: Vec<String>,
        code: Code,
        (message, fix): (&str, &str),
    ) -> Self {
        Self {
            at: written.find(op).expect("the operator"),
            written,
            forms,
            error: diag(code, 0..0, op, message, fix),
        }
    }

    /// What's wrong with it in `place`, if anything: it's another error, or one of the forms has one
    /// there, or changes what stands around it.
    fn wrong_in(&self, place: (Entry, &str)) -> Option<String> {
        self.forms.iter().find_map(|form| {
            differs(place, &self.written, form, |start| {
                let start = start + self.at;
                Diag {
                    at: start..start + self.error.text.len(),
                    ..self.error.clone()
                }
            })
        })
    }
}

/// The operators between two values, with each two of `values` around them.
fn between(values: &[(&str, &str)]) -> Vec<Mistake> {
    let mut all = Vec::new();
    for (left, right) in values {
        for (op, equals) in [("===", "=="), ("!==", "!=")] {
            let message =
                format!("`{op}` is JavaScript's. Laros's `{equals}` always compares values");
            let mut mistake = Mistake::new(
                format!("{left} {op} {right}"),
                op,
                format!("{left} {equals} {right}"),
                Code::S014,
                &message,
            );
            mistake.error = mistake.error.safe(equals);
            all.push(mistake);
        }
        for (op, name, function, code) in [
            ("^", "bitwise XOR", "bitXor", Code::S057),
            ("<<", "shift", "shiftLeft", Code::S057),
            (">>", "shift", "shiftRight", Code::S057),
            (">>>", "shift", "shiftRightUnsigned", Code::S057),
        ] {
            all.push(Mistake::new(
                format!("{left} {op} {right}"),
                op,
                format!("math.{function}({left}, {right})"),
                code,
                &format!("`{op}` is JavaScript's {name} operator, which Laros doesn't have"),
            ));
        }
        all.extend(["&", "|"].map(|op| either(left, op, right)));
        all.push(Mistake::new(
            format!("{left} ** {right}"),
            "**",
            format!("math.pow({left}, {right})"),
            Code::S056,
            "`**` is JavaScript's, and Laros has no exponent operator",
        ));
    }
    all
}

/// The message about a `&` or a `|`, and the function in `math` for it.
pub(super) fn bitwise(op: &str) -> (String, &'static str) {
    let (name, function) = match op {
        "&" => ("AND", "bitAnd"),
        _ => ("OR", "bitOr"),
    };
    let message =
        format!("`{op}` is JavaScript's bitwise {name} operator, which Laros doesn't have");
    (message, function)
}

/// `&` or `|` between two values that may be whole numbers or booleans.
fn either(left: &str, op: &str, right: &str) -> Mistake {
    let (message, function) = bitwise(op);
    let number = format!("math.{function}({left}, {right})");
    let boolean = format!("{left} {op}{op} {right}");
    let fix = format!("Write {number} for whole numbers, or {boolean} for booleans.");
    let written = format!("{left} {op} {right}");
    Mistake::of_forms(
        written,
        op,
        vec![number, boolean],
        Code::S058,
        (&message, &fix),
    )
}

/// `~` before each of `values`.
fn before(values: &[&str]) -> Vec<Mistake> {
    let not = |value: &&str| {
        Mistake::new(
            format!("~{value}"),
            "~",
            format!("math.bitNot({value})"),
            Code::S057,
            "`~` is JavaScript's bitwise NOT operator, which Laros doesn't have",
        )
    };
    values.iter().map(not).collect()
}

/// A `? :` of a condition and two values, and `right`, Laros's form of it.
fn ternary(written: &str, right: &str) -> Mistake {
    Mistake::new(
        written.to_owned(),
        "?",
        right.to_owned(),
        Code::S059,
        "`? :` is JavaScript's, and Laros has no such operator",
    )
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
fn an_operator_between_two_values_is_told_laros_form_of_them_in_every_place() {
    let mistakes = between(&[
        ("flags", "mask"),
        ("todo.flags", "MASK"),
        ("sizes[0]", "limit()"),
    ]);
    assert_told(&PLACES, &mistakes);
}

/// "The advice is the function alone … where a side is a number that's written out, the logical operator
/// alone where a side can only be a `boolean`, like a comparison, a `!a`, a `true` or an `is`."
#[test]
fn a_bitwise_operator_beside_a_number_or_a_boolean_is_told_the_one_form_that_fits() {
    let mut mistakes = Vec::new();
    for op in ["&", "|"] {
        let (message, function) = bitwise(op);
        for (left, right) in [
            ("flags", "4"),
            ("4", "flags"),
            ("todo.flags", "0xff"),
            ("limit()", "1"),
        ] {
            mistakes.push(Mistake::new(
                format!("{left} {op} {right}"),
                op,
                format!("math.{function}({left}, {right})"),
                Code::S058,
                &message,
            ));
        }
        for (left, right) in [
            ("!open", "ready"),
            ("ready", "!open"),
            ("open", "true"),
            ("false", "open"),
            ("(count > 1)", "open"),
            ("open", "(count == 1)"),
            ("(todo is Done)", "open"),
        ] {
            mistakes.push(Mistake::new(
                format!("{left} {op} {right}"),
                op,
                format!("{left} {op}{op} {right}"),
                Code::S058,
                &message,
            ));
        }
    }
    assert_told(&PLACES, &mistakes);
}

#[test]
fn a_tilde_is_told_the_function_with_the_value_behind_it_in_every_place() {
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

/// `++` and `--` alone, "`+= 1`, `-= 1`", and "a lambda's body may be the assignment itself, so for
/// `() => count++` it's just `count += 1`".
#[test]
fn a_count_alone_is_told_the_assignment_to_its_own_variable() {
    let mut mistakes = Vec::new();
    for value in ["count", "todo.count", "sizes[0]", "sizes[todo.at]"] {
        for (op, name, assign) in [("++", "increment", "+="), ("--", "decrement", "-=")] {
            for written in [format!("{value}{op}"), format!("{op}{value}")] {
                mistakes.push(Mistake::new(
                    written,
                    op,
                    format!("{value} {assign} 1"),
                    Code::S055,
                    &format!("`{op}` is JavaScript's, and Laros has no {name}"),
                ));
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
    let title = "`? :` is JavaScript's, and Laros has no such operator";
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
            let told = |nth, right: &str| {
                let fix = format!("Write {right}.");
                diag(Code::S059, at(&input, "?", nth), "?", title, &fix)
            };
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
    let refused = |code, op: &str, message: &str, right: &str| {
        diag(
            code,
            at(input, op, 0),
            op,
            message,
            &format!("Write {right}."),
        )
    };
    let no_ternary = "`? :` is JavaScript's, and Laros has no such operator";
    let mut second = refused(Code::S059, "?", no_ternary, "if (count == 2) many else one");
    second.at = at(input, " ? many", 1).start + 1..at(input, " ? many", 1).start + 2;
    assert_parse(
        "operators_of_javascript_with_the_codes_own_names",
        Entry::Body,
        input,
        &[
            refused(Code::S059, "?", no_ternary, "if (done) \"yes\" else \"no\""),
            refused(
                Code::S014,
                "===",
                "`===` is JavaScript's. Laros's `==` always compares values",
                "count == 3",
            )
            .safe("=="),
            refused(
                Code::S055,
                "++",
                "`++` is JavaScript's, and Laros has no increment",
                "count += 1",
            ),
            refused(
                Code::S149,
                "&=",
                "Laros has no `&=`",
                "flags = math.bitAnd(flags, 4)",
            ),
            refused(
                Code::S149,
                "??=",
                "Laros has no `??=`",
                "name = name ?? \"\"",
            ),
            refused(
                Code::S056,
                "**",
                "`**` is JavaScript's, and Laros has no exponent operator",
                "math.pow(rate, years)",
            ),
            refused(
                Code::S057,
                "~",
                "`~` is JavaScript's bitwise NOT operator, which Laros doesn't have",
                "math.bitNot(flags)",
            ),
            refused(
                Code::S014,
                "!==",
                "`!==` is JavaScript's. Laros's `!=` always compares values",
                "count != 1",
            )
            .safe("!="),
            second,
        ],
    );
}
