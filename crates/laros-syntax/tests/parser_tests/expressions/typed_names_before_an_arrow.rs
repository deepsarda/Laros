//! `number a => a * 2`, a lambda whose parameter has its type and lacks its parentheses: "`(number a) =>
//! a * 2`" (Language specification → Lexical structure → Operators and punctuation), since a lambda is
//! `"(" List(LambdaParam) ")" "=>"` and a body (Expressions → Lambdas). It's one error over the type and
//! the name. In a `match`, `Todo t => …` is an arm, and stays one.

use laros_diagnostics::{NoteId, messages::S020};
use laros_syntax::SyntaxKind;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The error of the parameter `written`, which starts at byte `start`, whose fix writes `lambda`.
fn no_parentheses(start: usize, written: &str, lambda: &str) -> Diag {
    diag(
        S020 {
            expected: NoteId::Quoted.with(["("]),
            found: NoteId::Quoted.with([written]),
            fix: NoteId::WriteInstead.with([lambda]),
        },
        start..start + written.len(),
        written,
    )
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

/// Types, and each as Laros writes it.
const TYPES: [(&str, &str); 14] = [
    ("number", "number"),
    ("string", "string"),
    ("boolean", "boolean"),
    ("Todo", "Todo"),
    ("Todo?", "Todo?"),
    ("ui.Todo", "ui.Todo"),
    ("List<Todo>", "List<Todo>"),
    ("Map<string, List<Todo>>", "Map<string, List<Todo>>"),
    // Another language's name for a type is part of the one mistake.
    ("int", "number"),
    ("String", "string"),
    ("bool", "boolean"),
    ("string[]", "List<string>"),
    ("Todo[]", "List<Todo>"),
    ("int?", "number?"),
];

/// Bodies, and each as the fix writes it.
const BODIES: [(&str, &str); 5] = [
    ("a.b * 2", "a.b * 2"),
    ("g(a, 1)", "g(a, 1)"),
    ("{ g(a) }", "{ g(a) }"),
    ("Todo { a: 1 }", "Todo { a: 1 }"),
    // A block over lines isn't quoted.
    ("{\n    g(a)\n    g(b)\n  }", "{ … }"),
];

/// Asserts that a parameter of each type before `arrow` is the one error, and the lambda is read.
#[track_caller]
fn assert_one_error_each(arrow: &str) {
    let mut wrong = Vec::new();
    for (entry, place) in PLACES {
        for (ty, laros) in TYPES {
            for (body, shown) in BODIES {
                let text = place.replace('§', &format!("§ {body}"));
                let param = format!("{ty} a");
                let written = format!("{param} {arrow}");
                let right = format!("({laros} a) =>");
                wrong.extend(differs((entry, &text), &written, &right, |start| {
                    no_parentheses(start, &param, &format!("{right} {shown}"))
                }));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * TYPES.len() * BODIES.len());
}

#[test]
fn a_typed_parameter_without_parentheses_is_one_error_in_every_place_of_a_value() {
    assert_one_error_each("=>");
}

/// The parentheses and the arrow are one mistake, and the fix has both.
#[test]
fn a_typed_parameter_without_parentheses_before_a_thin_arrow_is_one_error_too() {
    assert_one_error_each("->");
}

#[test]
fn the_trees_of_lambdas_whose_typed_parameter_has_no_parentheses() {
    let input = concat!(
        "x = l.map(number a => a * 2)\n",
        "x = l.map(int[] b -> { g(b) })\n",
        "f(1, ui.Todo c => c.d, 2)\n",
        "y = 1\n",
    );
    let error =
        |written: &str, lambda: &str| no_parentheses(at(input, written, 0).start, written, lambda);
    assert_parse(
        "typed_names_before_an_arrow",
        Entry::Body,
        input,
        &[
            error("number a", "(number a) => a * 2"),
            error("int[] b", "(List<number> b) => { g(b) }"),
            error("ui.Todo c", "(ui.Todo c) => c.d"),
        ],
    );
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
            no_parentheses(start, "number a", "(number a) => a * 2")
        }));
    }
    assert_none(&wrong, 3);
}

#[test]
fn lambdas_with_their_parentheses_are_no_error() {
    let mut texts = 0;
    for (entry, place) in PLACES {
        for (_, ty) in TYPES {
            for (body, _) in BODIES {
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
