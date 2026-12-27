//! "A line break after any other token, like `+`, `,`, `=` or `(`, continues the statement" (Language
//! specification → Lexical structure → Statements and line breaks, rule 1), so a value stands on the line
//! below its `=` with whatever goes on with it there: the `cleanup { … }` of a `mount`, an `is`, an `else`
//! or a `per`. A value like `() => Plan.Pro` reads like a type too, and `cleanup` is a name anywhere else
//! (Keywords → Contextual keywords), so `() => Plan.Pro cleanup` is a declaration's type and name only
//! where no `{` follows.

use laros_diagnostics::{NoteId, messages::S065, words::Place};

use crate::around::{assert_none, differs};
use crate::reads_as::without_trivia;
use crate::type_errors::no_word_function;
use crate::{Entry, assert_errors, assert_parse, at, check, diag, of_word};

/// What's wrong with `lines`, a component's body, if anything: it has an error, or another tree than
/// `line`, the same code with fewer line breaks, which has none.
#[track_caller]
fn reads_otherwise(line: &str, lines: &str) -> Option<String> {
    let [one, several] =
        [line, lines].map(|body| check(Entry::File, &format!("component C() {{\n  {body}\n}}\n")));
    assert_eq!(one.diags, [], "{line:?}");
    let same = without_trivia(&one.root()) == without_trivia(&several.root());
    (!several.diags.is_empty() || !same).then(|| format!("{lines:?}\n  {:?}", several.diags))
}

/// What may stand between an `=` and the value below it.
const BREAKS: [&str; 4] = ["\n    ", "\n\n    ", "\r\n    ", " <!-- a note -->\n    "];

/// Values that are no lambda, most of which could be a type.
const VALUES: [&str; 32] = [
    "x",
    "x.y",
    "Plan",
    "Plan.Pro",
    "stripe.Charge",
    "stripe.Plan.Pro",
    // Words that are names here.
    "page",
    "derived",
    "cleanup",
    "cleanup.first",
    // `Primary` starts with a type's word too (Expressions → Grammar).
    "string",
    "x?",
    "Plan.Pro?",
    "(x)",
    "(Plan)",
    "(Plan.Pro)",
    "((Plan.Pro))",
    "(Plan.Pro)?",
    "(() => Plan.Pro)",
    "(() => () => Plan.Pro)?",
    "f()",
    // What stands in a call's parentheses could be a type too: `(Pro) cleanup`.
    "f(Pro)",
    "f (Pro)",
    "f((Pro))",
    "f(string)",
    "f(() => Pro)",
    "f(Pro).x",
    "f(Pro)[0]",
    "count(Plan.Pro)",
    "count(Plan.Pro)?",
    // These start a declaration of their own elsewhere.
    "cookie(Plan.Pro)",
    "metric(Pro)",
];

const LAMBDAS: [&str; 19] = [
    "() => x",
    "() => x.y",
    "() => Plan",
    "() => Plan.Pro",
    "() => string",
    "() => x?",
    "() => Plan.Pro?",
    "() => (Plan.Pro)",
    "() => (() => Plan.Pro)",
    "() => cleanup",
    "() => f()",
    "() => () => x",
    "() => () => Plan.Pro",
    "() => () => () => Plan.Pro",
    "(Todo t) => t",
    "(Todo t) => Plan.Pro",
    "(Todo t, number n) => () => Plan.Pro",
    // Its body is an assignment.
    "() => x = Plan.Pro",
    "() => () => x.y = Plan.Pro",
];

/// Values with a word in them, whose last part could be a type.
const LONGER_VALUES: [&str; 6] = [
    "a ?? Plan.Pro",
    "a is Plan",
    "if (a) x else Plan.Pro",
    "if (a) x else () => Plan.Pro",
    "match (a) { _ => Plan.Pro }",
    "await x",
];

/// Lines that end before a value of any form, and lines that end before one that's no lambda.
const BEFORE_ANY: [&str; 4] = [
    "mount Todo it =",
    "mount () => Plan it =",
    "mount Todo it = if (a) b else",
    "mount Todo it = () =>",
];
const BEFORE_NO_LAMBDA: [&str; 4] = [
    "mount Todo it = a +",
    "mount Todo it = a ??",
    "mount Todo it = !",
    "mount Todo it = await",
];

/// Every line that ends before a value, with every value that may stand there.
fn mounts() -> Vec<(&'static str, &'static str)> {
    let any = BEFORE_ANY.iter().flat_map(|line| {
        let values = VALUES.iter().chain(&LAMBDAS).chain(&LONGER_VALUES);
        values.map(move |value| (*line, *value))
    });
    let no_lambda = BEFORE_NO_LAMBDA
        .iter()
        .flat_map(|line| VALUES.iter().map(move |value| (*line, *value)));
    any.chain(no_lambda).collect()
}

#[test]
fn a_mounted_value_on_the_line_below_keeps_its_cleanup() {
    let mut wrong = Vec::new();
    let mounts = mounts();
    for (first, value) in &mounts {
        let clause = "cleanup { save() }\n  <p>a</p>";
        let line = format!("{first} {value} {clause}");
        for between in BREAKS {
            let lines = format!("{first}{between}{value} {clause}");
            wrong.extend(reads_otherwise(&line, &lines));
        }
    }
    assert_none(&wrong, mounts.len() * BREAKS.len());
}

/// "`IsTarget = Type`" (Expressions → Grammar), so what stands below the `is` is a type, and the word
/// behind it no name either.
#[test]
fn a_type_below_an_is_keeps_the_cleanup_of_its_mount() {
    let mut wrong = Vec::new();
    let types = [
        "Plan",
        "stripe.Plan",
        "Plan?",
        "string",
        "List<Todo>",
        "Map<string, () => Plan>",
        "(Plan)",
        "() => Plan",
        "(() => Plan)?",
    ];
    for ty in types {
        for between in BREAKS {
            let [line, lines] = [" ", between].map(|between| {
                format!("mount boolean it = a is{between}{ty} cleanup {{ save() }}\n  <p>a</p>")
            });
            wrong.extend(reads_otherwise(&line, &lines));
        }
    }
    assert_none(&wrong, types.len() * BREAKS.len());
}

/// A line that starts with "`cleanup` followed by `{` after a `mount` initializer" goes on with the one
/// above (Statements and line breaks, rule 2), wherever the value stands.
#[test]
fn a_cleanup_on_a_line_of_its_own_belongs_to_the_mounted_value_above_it() {
    let mut wrong = Vec::new();
    let mounts = mounts();
    let clause = "cleanup {\n    save()\n  }\n  <p>a</p>";
    for (first, value) in &mounts {
        let line = format!("{first} {value} {clause}");
        for between in [" ", "\n    "] {
            for above in ["\n  ", "\n\n  ", " <!-- a note -->\n  "] {
                let lines = format!("{first}{between}{value}{above}{clause}");
                wrong.extend(reads_otherwise(&line, &lines));
            }
        }
    }
    assert_none(&wrong, mounts.len() * 6);
}

/// Declarations of something called `cleanup`.
const NAMED_CLEANUP: [&str; 14] = [
    "string cleanup = \"x\"",
    "Todo cleanup = make()",
    "Todo? cleanup = null",
    "stripe.Charge cleanup = make()",
    "List<Todo> cleanup = []",
    "() => void cleanup = () => save()",
    "() => Plan cleanup = make()",
    "() => () => Plan cleanup = make()",
    "(() => Plan)? cleanup = null",
    "mut Todo cleanup = make()",
    "derived Todo cleanup = make()",
    "mount Todo cleanup = make() cleanup { save() }",
    "ref dom.Element cleanup",
    "function void cleanup() { save() }",
];

#[test]
fn a_declaration_named_cleanup_may_follow_a_mounted_value_with_no_cleanup() {
    let mut wrong = Vec::new();
    let mounts = mounts();
    for (first, value) in &mounts {
        for below in NAMED_CLEANUP {
            let line = format!("{first} {value}\n  {below}");
            let lines = format!("{first}\n    {value}\n  {below}");
            wrong.extend(reads_otherwise(&line, &lines));
        }
    }
    assert_none(&wrong, mounts.len() * NAMED_CLEANUP.len());
}

#[test]
fn an_equals_sign_above_a_declaration_named_cleanup_is_one_error_and_both_stay() {
    let mut wrong = Vec::new();
    let unfinished = [
        "mount Todo it =",
        "mount () => Plan it =",
        "Todo it =",
        "mut Todo it =",
    ];
    for first in unfinished {
        for below in NAMED_CLEANUP {
            let text = format!("component C() {{\n  §\n  {below}\n  <p>a</p>\n}}\n");
            let right = format!("{first} v");
            wrong.extend(differs((Entry::File, &text), first, &right, |start| {
                let end = start + first.len();
                diag(
                    S065::Value {
                        sign: "=",
                        what: NoteId::MissingValue,
                    },
                    end..end,
                    "",
                )
            }));
        }
    }
    assert_none(&wrong, unfinished.len() * NAMED_CLEANUP.len());
}

/// A line that no value starts like isn't read with the `=` above it, and has the error it has alone.
#[test]
fn a_wrong_declaration_below_an_equals_sign_is_an_error_beside_the_missing_value() {
    let missing = diag(
        S065::Value {
            sign: "=",
            what: NoteId::MissingValue,
        },
        3..3,
        "",
    );
    let let_below = "x =\n  let y = 1\n";
    let function_below = "x =\n  Todo load(string id) { g() }\n";
    for (input, below) in [
        (
            let_below,
            of_word("let", Place::Statement, at(let_below, "let", 0)),
        ),
        (
            function_below,
            no_word_function(function_below, "Todo load"),
        ),
    ] {
        assert_errors(Entry::Body, input, &[missing.clone(), below]);
    }
}

/// The words that the grammar has straight behind a value, beside `cleanup`: `is`, the `else` of an `if`
/// that gives a value, and the `per` of a rate.
#[test]
fn the_other_words_behind_a_value_stay_with_it_on_the_line_below() {
    let mut wrong = Vec::new();
    let mut rows = vec![("Rate it =".to_owned(), "5 per 1m".to_owned())];
    for value in VALUES {
        rows.push(("boolean it =".to_owned(), format!("{value} is Plan")));
    }
    for value in VALUES.iter().chain(&LAMBDAS).chain(&LONGER_VALUES) {
        rows.push(("Todo it = if (a)".to_owned(), format!("{value} else b")));
        rows.push(("Todo it =".to_owned(), format!("if (a) {value} else b")));
    }
    for (first, value) in &rows {
        for between in BREAKS {
            let [line, lines] =
                [" ", between].map(|between| format!("{first}{between}{value}\n  <p>a</p>"));
            wrong.extend(reads_otherwise(&line, &lines));
        }
    }
    assert_none(&wrong, rows.len() * BREAKS.len());
}

/// Where another language's word "stands as the operator, it's one compile error there" (Operators and
/// punctuation), on the line below too, though a type and a name read the same.
#[test]
fn a_word_of_another_language_behind_a_value_on_the_line_below_is_one_error() {
    let mut wrong = Vec::new();
    let words = ["and", "or", "instanceof"];
    let values: Vec<_> = VALUES.iter().chain(&LAMBDAS).collect();
    for word in words {
        for value in &values {
            let text = "component C() {\n  boolean it =\n    §\n  <p>a</p>\n}\n";
            let line = format!("{value} {word} B");
            wrong.extend(differs((Entry::File, text), &line, "a == b", |start| {
                let at = start + value.len() + 1;
                of_word(word, Place::Between, at..at + word.len())
            }));
        }
    }
    assert_none(&wrong, words.len() * values.len());
}

#[test]
fn the_tree_of_a_lambda_in_a_lambda_with_its_cleanup_below_the_equals_sign() {
    let input = concat!(
        "@client component Shape() {\n",
        "\tmount Todo it =\n",
        "\t\t() => () => Plan.Pro cleanup {\n",
        "\t\tsave()\n",
        "\t}\n",
        "}\n",
    );
    assert_parse(
        "lambda_in_a_lambda_with_its_cleanup_below_the_equals_sign",
        Entry::File,
        input,
        &[],
    );
}
