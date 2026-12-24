//! "The advice has the statement's own condition, with Laros's operators in it" (Language specification →
//! Statements → Statements of other languages), and `unless`, `until` and `do … while` have its opposite.
//! So for any values of its variables, the advised condition holds exactly when the statement's block runs.
//! Many conditions are put together here, and both sides are worked out for all of those values.

use laros_syntax::{SyntaxKind, SyntaxNode};

use crate::around::assert_none;
use crate::{Entry, check};

/// The values of `a`, `b`, `c` and `n`.
type Values = [bool; 4];

/// A condition: what it means, however it's written.
#[derive(Clone)]
enum Condition {
    /// `a`, `b` or `c`, by its number.
    Is(usize),
    /// `n == 1`.
    Compared,
    Not(Box<Self>),
    And(Box<Self>, Box<Self>),
    Or(Box<Self>, Box<Self>),
}

/// How a language writes `not`, `and` and `or`. Python's `not` is of all that's compared behind it, and a
/// `!` is only of the one value.
#[derive(Clone, Copy)]
struct Signs {
    not: &'static str,
    and: &'static str,
    or: &'static str,
    not_takes_a_comparison: bool,
}

const LANGUAGES: [Signs; 2] = [
    Signs {
        not: "not ",
        and: "and",
        or: "or",
        not_takes_a_comparison: true,
    },
    Signs {
        not: "!",
        and: "&&",
        or: "||",
        not_takes_a_comparison: false,
    },
];

impl Condition {
    fn holds(&self, values: Values) -> bool {
        match self {
            Self::Is(name) => values[*name],
            Self::Compared => values[3],
            Self::Not(value) => !value.holds(values),
            Self::And(left, right) => left.holds(values) && right.holds(values),
            Self::Or(left, right) => left.holds(values) || right.holds(values),
        }
    }

    /// How it's written with `signs`, with no parentheses but those it needs.
    fn written(&self, signs: Signs) -> String {
        let in_parens = |value: &Self, needs: bool| {
            let written = value.written(signs);
            if needs {
                format!("({written})")
            } else {
                written
            }
        };
        match self {
            Self::Is(name) => ["a", "b", "c"][*name].to_owned(),
            Self::Compared => "n == 1".to_owned(),
            Self::Not(value) => {
                let needs = match **value {
                    Self::And(..) | Self::Or(..) => true,
                    Self::Compared => !signs.not_takes_a_comparison,
                    Self::Is(_) | Self::Not(_) => false,
                };
                format!("{}{}", signs.not, in_parens(value, needs))
            }
            Self::And(left, right) => {
                let side = |value: &Self| in_parens(value, matches!(value, Self::Or(..)));
                format!("{} {} {}", side(left), signs.and, side(right))
            }
            Self::Or(left, right) => {
                format!(
                    "{} {} {}",
                    left.written(signs),
                    signs.or,
                    right.written(signs)
                )
            }
        }
    }
}

/// Each condition of two of the simple ones, and its opposite.
fn conditions() -> Vec<Condition> {
    let not = |value: &Condition| Condition::Not(Box::new(value.clone()));
    let and =
        |a: &Condition, b: &Condition| Condition::And(Box::new(a.clone()), Box::new(b.clone()));
    let or = |a: &Condition, b: &Condition| Condition::Or(Box::new(a.clone()), Box::new(b.clone()));
    let (a, b, c) = (Condition::Is(0), Condition::Is(1), Condition::Is(2));
    let n = Condition::Compared;
    let simple = [
        a.clone(),
        n.clone(),
        not(&b),
        not(&n),
        not(&not(&c)),
        and(&a, &b),
        or(&b, &n),
        and(&not(&a), &c),
        or(&not(&n), &b),
        not(&and(&b, &c)),
        not(&or(&a, &n)),
    ];
    let mut all = simple.to_vec();
    for left in &simple {
        for right in &simple {
            all.extend([and(left, right), or(left, right)]);
        }
    }
    let opposites: Vec<Condition> = all.iter().map(not).collect();
    all.extend(opposites);
    all
}

/// Whether the Laros condition at `node` holds.
fn holds_in_laros(node: &SyntaxNode, values: Values) -> bool {
    let sides: Vec<SyntaxNode> = node.children().collect();
    let sign = |kind: SyntaxKind| node.children_with_tokens().any(|part| part.kind() == kind);
    match (node.kind(), &sides[..]) {
        (SyntaxKind::PAREN_EXPR, [value]) => holds_in_laros(value, values),
        (SyntaxKind::PREFIX_EXPR, [value]) if sign(SyntaxKind::BANG) => {
            !holds_in_laros(value, values)
        }
        (SyntaxKind::BIN_EXPR, [left, right]) if sign(SyntaxKind::AMP_AMP) => {
            holds_in_laros(left, values) && holds_in_laros(right, values)
        }
        (SyntaxKind::BIN_EXPR, [left, right]) if sign(SyntaxKind::PIPE_PIPE) => {
            holds_in_laros(left, values) || holds_in_laros(right, values)
        }
        (SyntaxKind::BIN_EXPR, _) if node.text() == "n == 1" => values[3],
        (SyntaxKind::PATH_EXPR, []) => {
            let name = node.text().to_string();
            let name = ["a", "b", "c"].iter().position(|own| *own == name);
            values[name.expect("one of the variables")]
        }
        _ => panic!("no condition of the ones tried: {node:#?}"),
    }
}

/// The condition that the advice `fix` writes: the one of the `break`, or the header's.
fn advised(fix: &str) -> Option<&str> {
    let (_, code) = fix.split_once("Write `")?;
    let (code, end) = match code.split_once("…; if (") {
        Some((_, code)) => (code, ") { break }"),
        None => (code.split_once('(')?.1, ") { … }`"),
    };
    Some(&code[..code.find(end)?])
}

#[test]
fn an_advised_condition_holds_exactly_when_the_block_of_the_statement_runs() {
    // Whether the advice has the opposite, as a `break` has of what a `while` goes on for.
    let statements = [
        (Entry::Body, "if (z) { f() } elif (§) { g() }\n", false),
        (Entry::Body, "unless (§) { g() }\n", true),
        (Entry::Body, "until (§) { g() }\n", true),
        (Entry::Body, "do { g() } while (§)\n", true),
        (Entry::Body, "do { g() } until (§)\n", false),
        (Entry::Content, "<p>@unless (§) { <b>x</b> }</p>\n", true),
    ];
    let conditions = conditions();
    let mut wrong = Vec::new();
    for (entry, statement, is_opposite) in statements {
        for signs in LANGUAGES {
            for condition in &conditions {
                let input = statement.replace('§', &condition.written(signs));
                let diags = check(entry, &input).diags;
                let same = match &diags[..] {
                    [error] => advised(&error.fix).is_some_and(|advised| {
                        let laros = check(Entry::Body, &format!("x = {advised}\n"));
                        assert_eq!(laros.diags, [], "{advised:?}");
                        let assigned = laros.root().first_child().expect("the statement");
                        let value = assigned.last_child().expect("its value");
                        (0..16_u8).all(|bits| {
                            let values = [1, 2, 4, 8].map(|bit| bits & bit != 0);
                            holds_in_laros(&value, values)
                                == (condition.holds(values) != is_opposite)
                        })
                    }),
                    _ => false,
                };
                if !same {
                    wrong.push(format!("{input:?}\n  {diags:?}"));
                }
            }
        }
    }
    assert_eq!(conditions.len(), 506);
    assert_none(
        &wrong,
        statements.len() * LANGUAGES.len() * conditions.len(),
    );
}
