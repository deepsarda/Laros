//! `number a => a * 2`, a lambda whose parameter has its type and lacks its parentheses: "`(number a) =>
//! a * 2`" (Language specification → Lexical structure → Operators and punctuation), since a lambda is
//! `"(" List(LambdaParam) ")" "=>"` and a body (Expressions → Lambdas). It's one error over the type and
//! the name. In a `match`, `Todo t => …` is an arm, and stays one.

use laros_diagnostics::{NoteId, messages::S020};
use laros_syntax::SyntaxKind;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_errors, assert_parse, at, check, diag};

/// The error of the parameter `written`, which starts at byte `start`. Its quick fix writes the parentheses.
fn no_parentheses(start: usize, written: &str) -> Diag {
    diag(
        S020::Bracket {
            missing: "(",
            place: NoteId::Here,
        },
        start..start + written.len(),
        written,
    )
    .safe(&format!("({written})"))
}

/// Each place of a value, with `§` for the lambda.
const PLACES: [(Entry, &str); 13] = [
    (Entry::Body, "x = §\ny = 1\n"),
    (Entry::Body, "() => void x = §\ny = 1\n"),
    (Entry::Body, "return §\n"),
    (Entry::Body, "l.map(§)\ny = 1\n"),
    (Entry::Body, "l.map(§).f()\ny = 1\n"),
    (Entry::Body, "f(1, §, b)\ny = 1\n"),
    (Entry::Body, "f(a: §)\ny = 1\n"),
    (Entry::Body, "x = (§)\ny = 1\n"),
    (Entry::Body, "x = [§, 2]\ny = 1\n"),
    (Entry::Body, "x = Todo { a: § }\ny = 1\n"),
    (Entry::Body, "x = { \"a\": § }\ny = 1\n"),
    (Entry::Content, "<p>@{l.map(§)}</p>\n"),
    (Entry::File, "Todo a = §\nrecord Below { string s }\n"),
];

const TYPES: [&str; 10] = [
    "number",
    "string",
    "boolean",
    "Todo",
    "Todo?",
    "ui.Todo",
    "List<Todo>",
    "Map<string, List<Todo>>",
    "List<string>",
    "number?",
];

const BODIES: [&str; 5] = [
    "a.b * 2",
    "g(a, 1)",
    "{ g(a) }",
    "Todo { a: 1 }",
    "{\n    g(a)\n    g(b)\n  }",
];

#[test]
fn a_typed_parameter_without_parentheses_is_one_error_in_every_place_of_a_value() {
    let mut wrong = Vec::new();
    for (entry, place) in PLACES {
        let text = place.replace('§', "§ => { g(a) }");
        for ty in TYPES {
            let param = format!("{ty} a");
            let right = format!("({param})");
            wrong.extend(differs((entry, &text), &param, &right, |start| {
                no_parentheses(start, &param)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * TYPES.len());
}

/// The arrow of Java and Kotlin is a mistake of its own, and shows once the parentheses are there.
#[test]
fn a_typed_parameter_without_parentheses_before_a_thin_arrow_has_the_error_of_its_parentheses() {
    let input = "x = l.map(number a -> a * 2)\ny = 1\n";
    let expected = no_parentheses(at(input, "number a", 0).start, "number a");
    let checked = assert_errors(Entry::Body, input, &[expected]);
    assert_eq!(checked.count(SyntaxKind::LAMBDA_EXPR), 1);
}

/// "Arm = Pattern … `=>`", and a pattern may be a type and a name (Statements → match).
#[test]
fn a_type_and_a_name_before_the_arrow_of_an_arm_stay_a_pattern() {
    let input = concat!(
        "x = match (a) {\n",
        "  Todo t => t.title\n",
        "  ui.User u => u.name\n",
        "  string s => s\n",
        "  number n => \"@{n}\"\n",
        "}\n",
        "match (a) { Todo t => { g(t) }; string s => g(s); _ => {} }\n",
        "x = match (a) { Todo t => 1; string s => 2; _ => 3 }\n",
        "l.map((Todo t) => match (t) {\n",
        "  Done d => d.at\n",
        "  Open o => o.at\n",
        "})\n",
    );
    let checked = assert_parse("arms_of_a_type_and_a_name", Entry::Body, input, &[]);
    assert_eq!(checked.count(SyntaxKind::LAMBDA_EXPR), 1);
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 12);
}

/// What an arm gives may be a lambda with the same mistake, and the arms around it stay arms.
#[test]
fn a_typed_parameter_without_parentheses_in_an_arms_value_is_one_error() {
    let mut wrong = Vec::new();
    for place in [
        "x = match (a) {\n  Todo t => f(§ a * 2)\n  User u => u.f\n}\ny = 1\n",
        "x = match (a) { Todo t => f(§ a * 2); User u => u.f }\ny = 1\n",
        "match (a) {\n  Todo t => { l.each(§ a * 2) }\n  User u => {}\n}\ny = 1\n",
    ] {
        let place = (Entry::Body, place);
        wrong.extend(differs(place, "number a =>", "(number a) =>", |start| {
            no_parentheses(start, "number a")
        }));
    }
    assert_none(&wrong, 3);
}

#[test]
fn lambdas_with_their_parentheses_are_no_error() {
    let mut texts = 0;
    for (entry, place) in PLACES {
        for ty in TYPES {
            for body in BODIES {
                let input = place.replace('§', &format!("({ty} a) => {body}"));
                let checked = check(entry, &input);
                assert_eq!(checked.diags, [], "{input:?}");
                let lambdas = checked.count(SyntaxKind::LAMBDA_EXPR);
                assert_eq!(lambdas, 1, "{input:?}");
                texts += 1;
            }
        }
    }
    assert_eq!(texts, PLACES.len() * TYPES.len() * BODIES.len());
}
