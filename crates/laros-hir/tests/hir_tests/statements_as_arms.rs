//! `1 => return "a"` is `1 => { return "a" }`: "an arm without braces is one statement", and "an arm with braces is a
//! block of the same kind" (Language specification → Patterns → Arms, rule 3). So the whole body is the same either
//! way, and no stage behind this one has to tell them apart.

use laros_hir::{Expr, MatchArmBody};

use crate::body_value_match::lowered;

/// Declarations with `ARM` for what the first arm of a `match` holds, where the `match` is a statement or all of a
/// lambda's body.
const PLACES: [(&str, &str); 6] = [
    (
        "lib/a.lr",
        "function void f(number n, List<number> xs) {\n  mut number t = 0\n  match (n) { 1 => ARM; _ => {} }\n}\n",
    ),
    // The last statement of a function that returns a value.
    (
        "lib/a.lr",
        "function string f(number n, List<number> xs) {\n  mut number t = 0\n  match (n) { 1 => ARM; _ => return \"b\" }\n}\n",
    ),
    (
        "lib/a.lr",
        "function void f(number n, List<number> xs) {\n  mut number t = 0\n  for (number x of xs) {\n    match (n) { 1 => ARM; _ => {} }\n  }\n}\n",
    ),
    (
        "lib/a.lr",
        "function void f(number n, List<number> xs) {\n  mut number t = 0\n  match (n) { 1 => match (t) { 2 => ARM; _ => {} }; _ => {} }\n}\n",
    ),
    (
        "lib/a.lr",
        "function void f(number n, List<number> xs) {\n  mut number t = 0\n  xs.forEach((number x) => match (x) { 1 => ARM; _ => {} })\n}\n",
    ),
    (
        "c.component.lr",
        "component C(number n, List<number> xs) {\n  mut number t = 0\n  <button on:click=@{() => match (n) { 1 => ARM; _ => {} }}>a</button>\n}\n",
    ),
];

const STATEMENTS: [&str; 9] = [
    "t = 1",
    "t += n",
    "xs[0] = 1",
    "return",
    "return \"a\"",
    "return match (n) { 1 => \"a\"; _ => \"b\" }",
    "continue",
    "break",
    "while (t < 9) { t += 1 }",
];

#[test]
fn a_statement_as_an_arm_is_a_block_that_holds_it() {
    for (path, place) in PLACES {
        for statement in STATEMENTS {
            let with_braces = place.replace("ARM", &format!("{{ {statement} }}"));
            let (meant, errors) = lowered(path, &with_braces);
            assert_eq!(errors, [], "{with_braces}");
            // On the line of the arrow, on the one below, and below a comment and an empty line.
            for between in ["", "\n      ", " <!-- a note -->\n\n      "] {
                let written = place.replace("ARM", &format!("{between}{statement}"));
                let (body, errors) = lowered(path, &written);
                assert_eq!(errors, [], "{written}");
                assert_eq!(body, meant, "{written}");
            }
        }
    }
}

/// The value of such an arm may be the value of the `match`, so it isn't put in a block.
#[test]
fn a_value_as_an_arm_is_no_block() {
    for (path, place) in PLACES {
        let (body, errors) = lowered(path, &place.replace("ARM", "t == 1"));
        assert_eq!(errors, [], "{place}");
        let values = body.exprs.iter().filter(|(_, expr)| {
            let Expr::Match { arms, .. } = expr else {
                return false;
            };
            matches!(arms[0].body, MatchArmBody::Expr(value)
                if matches!(body.exprs[value], Expr::Binary { .. }))
        });
        assert_eq!(values.count(), 1, "{place}");
    }
}
