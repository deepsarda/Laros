//! How two operators group: "Operators follow JavaScript's precedence", and the table of it
//! (Language specification → Expressions → Precedence). Every two of them are tried, in both orders,
//! so each level is told from the ones beside it.

use laros_diagnostics::Code;
use laros_syntax::ast::AssignStmt;

use crate::operators::shape;
use crate::{all, errors, parse_body_snippet};

/// The operators between two values: the level each has in the table, how it's written, and its name
/// in a [`shape`]. "Left to right" is how every level groups.
const BETWEEN: [(u8, &str, &str); 15] = [
    (3, "*", "Mul"),
    (3, "/", "Div"),
    (3, "%", "Rem"),
    (4, "+", "Add"),
    (4, "-", "Sub"),
    (5, "<", "Lt"),
    (5, "<=", "Le"),
    (5, ">", "Gt"),
    (5, ">=", "Ge"),
    (5, "is", "Is"),
    (6, "==", "Eq"),
    (6, "!=", "Ne"),
    (7, "&&", "And"),
    (8, "||", "Or"),
    (9, "??", "Nullish"),
];

/// The operators before a value, at level 2, above every one of [`BETWEEN`].
const BEFORE: [(&str, &str); 3] = [("!", "Not"), ("-", "Neg"), ("await ", "Await")];

/// The value of `x = <expr>` as a tree of its operators, and its errors' codes.
fn read(expr: &str) -> (String, Vec<Code>) {
    let parse = parse_body_snippet(&format!("x = {expr}\n"));
    let [assign] = all::<AssignStmt>(&parse)
        .try_into()
        .unwrap_or_else(|_| panic!("not one assignment: {expr}"));
    let codes = errors(&parse).into_iter().map(|(code, _)| code).collect();
    (shape(&assign.rhs().expect("a value")), codes)
}

/// What's written after `operator`: "a type or a union case, never a value" after an `is` (rule 4),
/// and `value` after any other.
fn right_of<'a>(operator: &str, value: &'a str) -> &'a str {
    if operator == "is" { "T" } else { value }
}

#[test]
fn every_two_operators_group_by_their_levels() {
    let mut wrong = Vec::new();
    for (level, first, name) in BETWEEN {
        for (next_level, second, next_name) in BETWEEN {
            // Nothing that binds tighter than an `is` can take the type on its right, and a `<` there
            // starts that type's arguments.
            if first == "is" && (next_level < level || second == "<") {
                continue;
            }
            let (b, c) = (right_of(first, "b"), right_of(second, "c"));
            let expr = format!("a {first} {b} {second} {c}");
            let tree = if level <= next_level {
                format!("({next_name} ({name} a {b}) {c})")
            } else {
                format!("({name} a ({next_name} {b} {c}))")
            };
            // "Mixing `??` with `&&` or `||` needs parentheses, as in JavaScript" (rule 1).
            let codes = match (level, next_level) {
                (9, 7 | 8) => vec![Code::S018],
                (7 | 8, 9) => vec![Code::S086],
                _ => vec![],
            };
            let found = read(&expr);
            if found != (tree.clone(), codes) {
                wrong.push(format!("{expr}: {found:?}, not {tree}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn an_operator_before_a_value_takes_only_that_value() {
    for (before, name) in BEFORE {
        for (_, between, other) in BETWEEN {
            let b = right_of(between, "b");
            assert_eq!(
                read(&format!("{before}a {between} {b}")),
                (format!("({other} ({name} a) {b})"), vec![]),
                "{before}a {between} {b}"
            );
            if between != "is" {
                assert_eq!(
                    read(&format!("a {between} {before}b")),
                    (format!("({other} a ({name} b))"), vec![]),
                    "a {between} {before}b"
                );
            }
        }
        // Level 1 is above it.
        for value in ["a.b", "a?.b", "a[0]", "a(1)", "a.b(1)[c].d"] {
            assert_eq!(
                read(&format!("{before}{value}")),
                (format!("({name} {value})"), vec![]),
                "{before}{value}"
            );
        }
    }
}
