//! "A break ends a statement only where the statement could be complete" (Language specification →
//! Lexical structure → Statements and line breaks), and `Plan p =` isn't. So the value stands on
//! the next line, also where the line below that one starts with a word and a type, as
//! `derived stripe.Charge c = f()` does: `Plan.Pro` and `derived` are no type and name of a third
//! declaration.

use laros_diagnostics::{NoteId, messages::S065};
use laros_syntax::SyntaxKind;

use crate::around::{assert_none, differs};
use crate::reads_as::without_trivia;
use crate::{Diag, Entry, check, diag};

const COMPONENT: &str = "component C() {\n  §\n}\n";
const STORE: &str = "store S {\n  §\n}\n";

/// What's wrong with `first` and `second` on two lines above `below`, in the `§` of `text`, if
/// anything: the errors or the tree aren't those of the two on one line.
fn reads_otherwise(
    (entry, text): (Entry, &str),
    first: &str,
    second: &str,
    below: &str,
) -> Option<String> {
    let of = |between: &str| {
        let input = text.replace('§', &format!("{first}{between}{second}\n  {below}"));
        let checked = check(entry, &input);
        let tree = without_trivia(&checked.root());
        (input, checked.diags, tree)
    };
    let (line, errors, one) = of(" ");
    assert_eq!(errors, [], "{line:?}");
    let (input, diags, two) = of("\n    ");
    (!diags.is_empty() || one != two).then(|| format!("{input:?}\n  {diags:?}"))
}

/// Declarations that start with a word or a name before their type.
const BELOW: [&str; 10] = [
    "derived stripe.Charge c = f()",
    "derived Charge c = f()",
    "derived stripe.Charge? c = f()",
    "derived stripe.List<stripe.Charge> c = f()",
    "source stripe.Charge c = f()",
    "mut stripe.Charge c = f()",
    "url mut stripe.Charge c = f()",
    "local mut stripe.Charge c = f()",
    "stripe.Charge c = f()",
    "derived.push(1)",
];

#[test]
fn a_value_below_its_equals_sign_is_read_with_it_above_any_declaration() {
    let mut wrong = Vec::new();
    let unfinished = [
        "Plan p =",
        "mut Plan p =",
        "derived Plan p =",
        "Plan p = a ??",
        "Plan p = if (a) b else",
        "Fn p = () =>",
        "boolean p = a is",
        "p =",
    ];
    let values = ["Plan.Pro", "Pro", "stripe.Pro"];
    for first in unfinished {
        for second in values {
            for below in BELOW {
                let place = (Entry::File, COMPONENT);
                wrong.extend(reads_otherwise(place, first, second, below));
            }
        }
    }
    assert_none(&wrong, unfinished.len() * values.len() * BELOW.len());
}

#[test]
fn a_value_below_its_equals_sign_is_read_with_it_in_a_store_and_in_a_function() {
    let mut wrong = Vec::new();
    for (place, first, below) in [
        (
            (Entry::File, STORE),
            "mut Plan p =",
            "derived stripe.Charge c = f()",
        ),
        (
            (Entry::File, STORE),
            "derived Plan p =",
            "mut stripe.Charge c = f()",
        ),
        (
            (Entry::Body, "§\n"),
            "Plan p =",
            "mut stripe.Charge c = f()",
        ),
        ((Entry::Body, "§\n"), "Plan p =", "source.charge = 1"),
        ((Entry::Body, "§\n"), "p =", "stripe.Charge c = f()"),
    ] {
        wrong.extend(reads_otherwise(place, first, "Plan.Pro", below));
    }
    assert_none(&wrong, 5);
}

/// "Type arguments and type parameters open on the line of the name they belong to" (rule 2 there), so an
/// element below a value is one, though `Plan.Pro<Button> save` could be a type and a name.
#[test]
fn a_value_below_its_sign_is_read_with_it_above_an_element() {
    let unfinished = [
        "Plan p =",
        "p +=",
        "p = a ??",
        "p = a &&",
        "p = a +",
        "p = a ==",
        "p = -",
        "p = !",
        "p = a is",
        "Fn p = () =>",
        "Plan p = if (a) b else",
    ];
    let values = ["Plan.Pro", "Pro", "lib.Plan.Pro", "x.Pro"];
    // Only a word in lowercase letters could be a variable's name.
    let elements = ["<Button>save</Button>", "<Button>save = 1</Button>"];
    let mut wrong = Vec::new();
    for first in unfinished {
        for second in values {
            for element in elements {
                let line = COMPONENT.replace('§', &format!("{first} {second}\n  {element}"));
                assert_eq!(check(Entry::File, &line).count(SyntaxKind::ELEMENT), 1);
                let place = (Entry::File, COMPONENT);
                wrong.extend(reads_otherwise(place, first, second, element));
            }
        }
    }
    assert_none(&wrong, unfinished.len() * values.len() * elements.len());
}

/// The `=` has no value where the next line is a declaration of its own.
#[test]
fn an_equals_sign_above_a_whole_declaration_is_one_error_and_both_stay() {
    let mut wrong = Vec::new();
    let others = [
        "Plan.Pro c = f()",
        "Plan other = 1",
        "Map<string, number> x = y",
        "Plan.Pro<Button> save = 1",
        "Plan derived = f()",
        "Plan cleanup = f()",
        "Plan as = f()",
        "mount Plan q = f() cleanup { g() }",
    ];
    let declarations = BELOW.iter().filter(|line| line.ends_with(" c = f()"));
    let below: Vec<&str> = declarations.copied().chain(others).collect();
    for line in &below {
        let text = COMPONENT.replace('§', &format!("§\n  {line}"));
        wrong.extend(differs(
            (Entry::File, &text),
            "Plan p =",
            "Plan p = v",
            |start| missing_value("=", start + "Plan p =".len()),
        ));
    }
    assert_none(&wrong, below.len());
}

#[test]
fn a_plus_and_equals_sign_above_a_whole_declaration_is_one_error_and_both_stay() {
    let text = COMPONENT.replace('§', "§\n  Plan.Pro x = 1");
    let wrong = differs((Entry::File, &text), "p +=", "p += v", |start| {
        missing_value("+=", start + "p +=".len())
    });
    assert_eq!(wrong, None);
}

/// Below the name of its type a `<` opens no type arguments.
#[test]
fn a_type_above_its_type_arguments_is_an_error() {
    let input = "Map\n<string, number> x = y\n";
    assert_ne!(check(Entry::Body, input).diags, []);
}

fn missing_value(sign: &str, end: usize) -> Diag {
    diag(
        S065::Value {
            sign,
            what: NoteId::MissingValue,
        },
        end..end,
        "",
    )
}

/// Inside `( )` a break ends nothing, so a pattern's type and its name may be on two lines.
#[test]
fn a_type_and_the_name_below_it_are_one_pattern() {
    let mut wrong = Vec::new();
    let types = [
        "never",
        "never?",
        "Self",
        "string",
        "Todo",
        "stripe.Charge",
        "List<Todo>",
        "(() => void)",
    ];
    let matches = [
        (Entry::Body, "x = match (a) {\n  F(§) => 1\n  _ => 2\n}\n"),
        (
            Entry::Body,
            "x = match (a) {\n  F(b, §, c) => 1\n  _ => 2\n}\n",
        ),
    ];
    for place in matches {
        for ty in types {
            let (entry, text) = place;
            let one = check(entry, &text.replace('§', &format!("{ty} l")));
            assert_eq!(one.diags, [], "{ty}");
            let input = text.replace('§', &format!("{ty}\n      l"));
            let two = check(entry, &input);
            if !two.diags.is_empty() || without_trivia(&one.root()) != without_trivia(&two.root()) {
                wrong.push(format!("{input:?}\n  {:?}", two.diags));
            }
        }
    }
    assert_none(&wrong, matches.len() * types.len());
}
