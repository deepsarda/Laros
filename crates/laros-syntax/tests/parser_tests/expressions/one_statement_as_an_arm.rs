//! `Ok(post) => return post`, `Err(e) => failed = e`: "an arm without braces is one statement. It's never a
//! declaration" (Language specification → Patterns → Arms, rule 3). Where the `match` is "a statement of its own, or
//! all of a lambda's body", any statement will do. Where it's "a value in a statement", an arm holds a value.
//!
//! So the tree of such an arm has the statement itself in the place of a value, with nothing around it.

use laros_diagnostics::{messages::S154, words::Place::Behind};

use crate::around::{assert_none, differs};
use crate::reads_as::shape;
use crate::{Entry, assert_parse, at, check, diag, of_word};

/// Texts with `§` for an arm of a `match` that's a statement, or all of a lambda's body.
pub(super) const PLACES: [(Entry, &str); 13] = [
    (Entry::Body, "match (s) {\n  §\n  B => g()\n}\ny = 2\n"),
    (Entry::Body, "match (s) {\n  B => {}\n  §\n}\ny = 2\n"),
    (Entry::Body, "match (s) { §; _ => {} }\ny = 2\n"),
    (Entry::Body, "match (s) { § }"),
    (Entry::MatchArms, "§\n_ => 3\n"),
    // The last statement of a function that returns a value.
    (
        Entry::File,
        "function string f(Status s) {\n  match (s) {\n    §\n    _ => return \"b\"\n  }\n}\nrecord R { string s }\n",
    ),
    // All that an arm of another one holds, with its braces and without, and a block of one that is a value.
    (
        Entry::Body,
        "match (s) {\n  B => match (t) {\n    §\n    _ => g()\n  }\n  _ => {}\n}\ny = 2\n",
    ),
    (
        Entry::Body,
        "match (s) { B => { match (t) { § } }; _ => {} }\ny = 2\n",
    ),
    (
        Entry::Body,
        "x = match (s) { B => { match (t) { §; _ => 1 } }; _ => 2 }\ny = 2\n",
    ),
    // A lambda's body.
    (
        Entry::Body,
        "l.map((Todo t) => match (t) { §; _ => 2 })\ny = 2\n",
    ),
    (
        Entry::Body,
        "x = () => match (s) {\n  §\n  _ => 2\n}\ny = 2\n",
    ),
    (
        Entry::Content,
        "<button on:click=@{() => match (s) { §; _ => g() }}>a</button>",
    ),
    (
        Entry::Content,
        "<button on:click=@{() => { match (s) { §; _ => g() } }}>a</button>",
    ),
];

/// Each kind of statement that isn't a declaration, but for an `if` and a `for`, which `if_after_an_arms_arrow` has.
const STATEMENTS: [&str; 18] = [
    "n = b",
    "n += 1",
    "a.b = c",
    "l[0] = c",
    "l[l[0]].b -= f(2)",
    "n = if (b) 1 else 2",
    "return",
    "return b",
    "return \"b; c\"",
    "return f(\n      b,\n      c,\n    )",
    "return { \"b\": 1 }",
    "return if (b) 1 else 2",
    "return match (b) { 1 => 2; _ => 3 }",
    "continue",
    "break",
    "while (b) { g() }",
    "while (b) { n += 1; g() }",
    "after response { g() }",
];

const PATTERNS: [&str; 4] = ["A", "A(b, c)", "1 | 2", "_"];

/// What may stand between an arm's `=>` and what it holds.
const BEHIND_THE_ARROW: [&str; 4] = [" ", "\n      ", "\n\n      ", " <!-- it's one -->\n      "];

/// The tree of `statement`, which stands alone in a function's body.
pub(super) fn alone(statement: &str) -> String {
    let checked = check(Entry::Body, &format!("{statement}\n"));
    assert_eq!(checked.found, [], "{statement:?}");
    let mut nodes = checked.root().children();
    let own = nodes.next().expect("a statement");
    assert_eq!(nodes.next(), None, "{statement:?} is one statement");
    shape(&own)
}

#[test]
fn any_statement_but_a_declaration_is_an_arm_without_braces() {
    let mut wrong = Vec::new();
    for (entry, place) in PLACES {
        for pattern in PATTERNS {
            let around = check(entry, &place.replace('§', &format!("{pattern} => v")));
            assert_eq!(around.found, [], "{place:?}");
            let around = shape(&around.root());
            assert_eq!(around.matches("PATH_EXPR[v]").count(), 1, "{place:?}");
            for statement in STATEMENTS {
                let meant = around.replace("PATH_EXPR[v]", &alone(statement));
                for between in BEHIND_THE_ARROW {
                    let input = place.replace('§', &format!("{pattern} =>{between}{statement}"));
                    let checked = check(entry, &input);
                    let read = shape(&checked.root());
                    if !checked.found.is_empty() {
                        wrong.push(format!("{input:?}\n  {:?}", checked.found));
                    } else if read != meant {
                        wrong.push(format!("{input:?}\n  read  {read}\n  meant {meant}"));
                    }
                }
            }
        }
    }
    let all = PLACES.len() * PATTERNS.len() * STATEMENTS.len() * BEHIND_THE_ARROW.len();
    assert_none(&wrong, all);
}

#[test]
fn the_trees_of_statements_as_arms() {
    assert_parse(
        "statements_as_arms",
        Entry::File,
        concat!(
            "function Post open(string id) {\n",
            "  match (load(id)) {\n",
            "    Ok(post) => return post\n",
            "    Err(e) => failed = e\n",
            "  }\n",
            "  for (Todo t of all) {\n",
            "    match (t.state) {\n",
            "      Done => continue\n",
            "      Late(by) =>\n",
            "        <!-- it's one too many -->\n",
            "        late[by] += 1\n",
            "      Lost => while (late.length > 0) { late.removeLast() }\n",
            "      _ => break\n",
            "    }\n",
            "  }\n",
            "  match (n) { 1 => t = 1; 2 => return; _ => {} }\n",
            "}\n",
        ),
        &[],
    );
}

/// "Statements of a test" are statements as any other.
#[test]
fn a_statement_that_only_a_test_has_is_an_arm_too() {
    assert_parse(
        "statements_of_a_test_as_arms",
        Entry::File,
        concat!(
            "test \"a\" {\n",
            "  match (n) {\n",
            "    1 => assert n == 1\n",
            "    2 =>\n",
            "      assert n == 2\n",
            "    3 => mock listTodos => []\n",
            "    _ => provide user\n",
            "  }\n",
            "}\n",
        ),
        &[],
    );
}

/// What looks like a statement and is a value, so it's an arm of a `match` that is a value too.
#[test]
fn a_comparison_and_a_call_named_like_a_statement_are_values_of_an_arm() {
    assert_parse(
        "values_like_statements_as_arms",
        Entry::Body,
        concat!(
            "x = match (s) {\n",
            "  1 => n == 3\n",
            "  2 => l[0] == c\n",
            "  3 =>\n",
            "    assert(n)\n",
            "  4 => after(n)\n",
            "  _ => () => n = 1\n",
            "}\n",
            "y = 2\n",
        ),
        &[],
    );
}

/// What's wrong in the statement is said as it is anywhere else.
#[test]
fn a_mistake_in_an_arms_statement_is_the_one_of_the_statement_alone() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (written, right) in [("n++", " += 1"), ("n--", " -= 1")] {
            let arm = format!("A => {written}");
            wrong.extend(differs(place, &arm, "A => { g() }", |start| {
                let sign = start + arm.len() - 2;
                of_word(&written[1..], Behind, sign..sign + 2).safe(right)
            }));
        }
        let arm = "A => g().name = \"a\"";
        wrong.extend(differs(place, arm, "A => { g() }", |start| {
            let target = at(arm, "g().name", 0);
            let target = start + target.start..start + target.end;
            diag(S154 {}, target, "g().name")
        }));
    }
    assert_none(&wrong, 3 * PLACES.len());
}
