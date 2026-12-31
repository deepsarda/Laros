//! A value was tested for `null`, and the test says nothing any more where the value is used, since it may have changed
//! by then (Language specification → Expressions → How long a narrowing lasts, rules 2 and 3). The error says that,
//! wherever the `null` is in the way: "Test it first" is what the reader has done.

use laros_diagnostics::messages::{T010, T011, T016, T024, T028};

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

/// A row is a function or some markup of a component. All of its state may change while the page is open.
const COUNTER: InProject<'static> = InProject {
    path: "components/counter.component.lr",
    item: "Counter",
    before: "\
record Odd { number age }
component Counter(void greet(string name), number? most) {
  mut number? n = null
  mut boolean? sure = null
  mut string? s = null
  mut List<number>? list = null
  mut Map<string, number>? ages = null
  mut Odd? odd = null",
    after: "}\n",
    beside: &[],
    without_a_type: &["log"],
};

/// A row is the body of a plain function.
const WORK: InProject<'static> = InProject {
    path: "lib/work.lr",
    item: "work",
    before: "\
function void greet(string name) { log.info(\"hello\", name: name) }
function void work(number? start, string? name, Map<string, number>? known, boolean open, List<number> xs) {",
    ..COUNTER
};

fn ended(name: &str) -> Says {
    T016::NarrowingEndedByHandler { name }.into()
}

fn ended_by_the_loop(name: &str) -> Says {
    T016::NarrowingEndedByLoop { name }.into()
}

/// The right row has a constant, which can't change.
#[test]
fn state_that_was_tested_in_a_function_may_be_null_again_in_each_place_that_needs_a_value() {
    let now = |code: &str| format!("function void f() {{\n  number? now = n\n  {code}\n}}");
    COUNTER.assert_mistakes(vec![
        // An operand, on either side, and what an assignment updates.
        (
            "function void f() { if (n != null) { n = «n» + 1 } }",
            ended("n"),
            &now("if (now != null) { n = now + 1 }"),
        ),
        (
            "function void f() { if (n != null) { n = 1 + «n» } }",
            ended("n"),
            &now("if (now != null) { n = 1 + now }"),
        ),
        (
            "function void f() { if (n != null) { «n» += 1 } }",
            ended("n"),
            &now("if (now != null) { n = now + 1 }"),
        ),
        (
            "function void f() { if (n != null) { n = -«n» } }",
            ended("n"),
            &now("if (now != null) { n = -now }"),
        ),
        (
            "function void f() { if (n != null) { string text = \"@{«n» + 1}\" } }",
            ended("n"),
            &now("if (now != null) { string text = \"@{now + 1}\" }"),
        ),
        // A comparison, also in the test itself.
        (
            "function void f() { if (n != null) { boolean low = «n» < 3 } }",
            ended("n"),
            &now("if (now != null) { boolean low = now < 3 }"),
        ),
        (
            "function void f() { if (n != null && «n» > 3) { n = 3 } }",
            ended("n"),
            &now("if (now != null && now > 3) { n = 3 }"),
        ),
        // Behind a branch that returns.
        (
            "function number f() {\n  if (n == null) { return 0 }\n  return «n» * 2\n}",
            ended("n"),
            "function number f() {\n  number? now = n\n  if (now == null) { return 0 }\n  return now * 2\n}",
        ),
        // A yes or no.
        (
            "function void f() { if (sure != null) { if («sure») { greet(\"you\") } } }",
            ended("sure"),
            "function void f() {\n  boolean? now = sure\n  if (now != null) { if (now) { greet(\"you\") } }\n}",
        ),
        (
            "function void f() { if (sure != null) { if (!«sure») { greet(\"you\") } } }",
            ended("sure"),
            "function void f() {\n  boolean? now = sure\n  if (now != null) { if (!now) { greet(\"you\") } }\n}",
        ),
        (
            "function void f() { if (sure != null && «sure») { greet(\"you\") } }",
            ended("sure"),
            "function void f() {\n  boolean? now = sure\n  if (now != null && now) { greet(\"you\") }\n}",
        ),
        (
            "function void f() { if (sure == null || «sure») { greet(\"you\") } }",
            ended("sure"),
            "function void f() {\n  boolean? now = sure\n  if (now == null || now) { greet(\"you\") }\n}",
        ),
        // The list of a loop, and an entry and a field that are set.
        (
            "function void f() { if (list != null) { for (number x of «list») { n = x } } }",
            ended("list"),
            "function void f() {\n  List<number>? now = list\n  if (now != null) { for (number x of now) { n = x } }\n}",
        ),
        (
            "function void f() { if (ages != null) { «ages[\"a\"]» = 1 } }",
            ended("ages"),
            "function void f() {\n  mut Map<string, number>? own = ages\n  if (own != null) { own[\"a\"] = 1 }\n}",
        ),
        (
            "function void f() { if (odd != null) { «odd.age» = 1 } }",
            ended("odd"),
            "function void f() {\n  mut Odd? own = odd\n  if (own != null) { own.age = 1 }\n}",
        ),
        // In a text, and in markup that a function gives.
        (
            "function void f() { if (s != null) { s = \"@{«s»}!\" } }",
            ended("s"),
            "function void f() {\n  string? now = s\n  if (now != null) { s = \"@{now}!\" }\n}",
        ),
        (
            "function void f() { greet(\"@{if (n != null) «n» else 0}\") }",
            ended("n"),
            &now("greet(\"@{if (now != null) now else 0}\")"),
        ),
        (
            "function Markup f() {\n  if (n != null) { return <p>@{«n»}</p> }\n  return <p>None</p>\n}",
            ended("n"),
            "function Markup f() {\n  number? now = n\n  if (now != null) { return <p>@{now}</p> }\n  return <p>None</p>\n}",
        ),
        // A field, by its whole path.
        (
            "function void f() { if (odd != null) { number next = «odd.age» + 1 } }",
            ended("odd"),
            "function void f() {\n  Odd? now = odd\n  if (now != null) { number next = now.age + 1 }\n}",
        ),
    ]);
}

#[test]
fn a_value_that_was_tested_around_a_lambda_or_an_effect_may_be_null_again_in_it() {
    COUNTER.assert_mistakes(vec![
        (
            "if (n != null) { <button on:click=@{() => { «n» += 1 }}>More</button> }",
            ended("n"),
            "if (n != null) { <button on:click=@{() => { n = 1 }}>More</button> }",
        ),
        // A prop may change as well.
        (
            "if (most != null) { <button on:click=@{() => { n = «most» - 1 }}>Most</button> }",
            ended("most"),
            "if (most != null) { <button on:click=@{() => { n = (most ?? 1) - 1 }}>Most</button> }",
        ),
        (
            "effect { if (n != null) { log.info(\"more\", next: «n» + 1) } }",
            ended("n"),
            "effect {\n  number? now = n\n  if (now != null) { log.info(\"more\", next: now + 1) }\n}",
        ),
    ]);
    WORK.assert_mistakes(vec![(
        "mut number? n = start\nif (n != null) { List<number> more = xs.map((number x) => x + «n») }",
        ended("n"),
        "if (start != null) { List<number> more = xs.map((number x) => x + start) }",
    )]);
}

/// A round starts behind the one before it. In the right row, the test runs again in each round.
#[test]
fn a_variable_that_was_tested_in_front_of_a_loop_that_assigns_it_may_be_null_again() {
    WORK.assert_mistakes(vec![
        (
            "mut number? n = start\nif (n != null) { while («n» < 3) { n = null } }",
            ended_by_the_loop("n"),
            "mut number? n = start\nwhile (n != null && n < 3) { n = null }",
        ),
        (
            "mut number? n = start\nif (n != null) {\n  while (open) {\n    «n» += 1\n    n = null\n  }\n}",
            ended_by_the_loop("n"),
            "mut number? n = start\nwhile (open) {\n  if (n != null) { n += 1 }\n  n = null\n}",
        ),
        (
            "mut string? s = name\nif (s != null) {\n  while (open) {\n    greet(\"@{«s»}!\")\n    s = null\n  }\n}",
            ended_by_the_loop("s"),
            "mut string? s = name\nwhile (open) {\n  if (s != null) { greet(\"@{s}!\") }\n  s = null\n}",
        ),
        (
            "mut Map<string, number>? ages = known\nif (ages != null) {\n  while (open) {\n    «ages[\"a\"]» = 1\n    ages = null\n  }\n}",
            ended_by_the_loop("ages"),
            "mut Map<string, number>? ages = known\nwhile (open) {\n  if (ages != null) { ages[\"a\"] = 1 }\n  ages = null\n}",
        ),
    ]);
}

/// Here "Test it first" is the right advice: no test was there, it covers other code, or the value was assigned since.
#[test]
fn a_value_that_no_test_covers_is_told_to_be_tested() {
    let may_be_null = |found| -> Says { T010::MaybeNull { found }.into() };
    WORK.assert_mistakes(vec![
        (
            "number next = «start» + 1",
            may_be_null("number?"),
            "if (start != null) { number next = start + 1 }",
        ),
        (
            "if (start != null) { greet(\"you\") }\nnumber next = «start» + 1",
            may_be_null("number?"),
            "if (start != null) {\n  greet(\"you\")\n  number next = start + 1\n}",
        ),
        (
            "mut number? n = start\nif (n != null) {\n  n = null\n  number next = «n» + 1\n}",
            may_be_null("number?"),
            "mut number? n = start\nif (n != null) {\n  number next = n + 1\n  n = null\n}",
        ),
        (
            "greet(\"@{«name»}!\")",
            T011::MaybeNullInText {
                shown: "name",
                ty: "string?",
            }
            .into(),
            "if (name != null) { greet(\"@{name}!\") }",
        ),
    ]);
    COUNTER.assert_mistakes(vec![
        (
            "function void f() { n = «n» + 1 }",
            may_be_null("number?"),
            "function void f() { n = (n ?? 0) + 1 }",
        ),
        (
            "function void f() { if («sure» && sure != null) { greet(\"you\") } }",
            may_be_null("boolean?"),
            "function void f() { if (sure ?? false) { greet(\"you\") } }",
        ),
        (
            "function void f() { «ages[\"a\"]» = 1 }",
            T024::MaybeNull {
                found: "Map<string, number>?",
            }
            .into(),
            "function void f() { ages = { \"a\": 1 } }",
        ),
        (
            "<p>@{«n»}</p>",
            T028::MaybeNull {
                shown: "n",
                ty: "number?",
            }
            .into(),
            "if (n != null) { <p>@{n}</p> }",
        ),
    ]);
}

/// What takes a `null` has no error, though the test in front of it says nothing any more.
#[test]
fn a_use_that_is_right_for_a_null_stays_right_behind_a_test_that_ended() {
    COUNTER.assert_right(&[
        "function void f() { if (n != null) { n = (n ?? 0) + 1 } }",
        "function void f() { if (s != null) { n = s?.length ?? 0 } }",
        "function void f() { if (n != null) { number? same = n } }",
        "function void f() { if (n != null) { boolean three = n == 3 } }",
        "<p>@{if (n != null) n else 0}</p>",
    ]);
}
