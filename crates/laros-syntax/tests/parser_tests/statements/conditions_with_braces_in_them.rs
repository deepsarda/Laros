//! A condition with a map or a function's body in it, `unless (f({ a: 1 })) { … }`, has braces of its own,
//! and the block starts only behind its `)`. "The advice has the statement's own condition" (Language
//! specification → Statements → Statements of other languages), so such a statement is the same one error
//! as with any other condition, and the condition is there whole. So is `else (…) { … }`, "which lacks its
//! `if`", what a `foreach` goes through, and a parameter's value in a function without its `function`.
//!
//! The last tests are the other way round: "A function of yours may have one as its name", so a call with
//! such arguments is one, also above a map or a block, and Laros's own statements have no error.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S020, S156, S159},
};

use super::conditions_in_the_advice::{BODY, IFS_AND_LOOPS, OTHERS};
use crate::around::{assert_none, differs};
use crate::reads_as::without_trivia;
use crate::{Entry, check, diag};

/// A condition with braces, the one that Laros has, and its opposite.
const WITH_BRACES: [(&str, &str, &str); 8] = [
    ("f({ a: 1 })", "f({ a: 1 })", "!f({ a: 1 })"),
    (
        "f({ \"a\": { \"b\": 1 } })",
        "f({ \"a\": { \"b\": 1 } })",
        "!f({ \"a\": { \"b\": 1 } })",
    ),
    ("f({ })", "f({ })", "!f({ })"),
    (
        "xs.any((T x) => { return x.done })",
        "xs.any((T x) => { return x.done })",
        "!xs.any((T x) => { return x.done })",
    ),
    (
        "f({ a: 1 }) == 2",
        "f({ a: 1 }) == 2",
        "!(f({ a: 1 }) == 2)",
    ),
    (
        "a and f({ b: 1 })",
        "a && f({ b: 1 })",
        "!(a && f({ b: 1 }))",
    ),
    ("not f({ a: 1 })", "!f({ a: 1 })", "f({ a: 1 })"),
    ("f({ a: b === c })", "f({ a: b == c })", "!f({ a: b == c })"),
];

#[test]
fn a_condition_with_braces_in_it_stands_whole_in_the_advice() {
    let mut wrong = Vec::new();
    for statement in IFS_AND_LOOPS.iter().chain(&OTHERS) {
        for (condition, right, turned) in WITH_BRACES {
            let meant = if statement.opposite { turned } else { right };
            wrong.extend(differs(
                statement.place,
                &statement.written.replace('§', condition),
                &statement.advice_filled_in(meant),
                |start| statement.error(start, meant),
            ));
        }
    }
    let all = (IFS_AND_LOOPS.len() + OTHERS.len()) * WITH_BRACES.len();
    assert_none(&wrong, all);
}

/// "The block's `{` may stand on the next line, as in C# and PHP, with the same one error."
#[test]
fn a_condition_with_braces_above_the_statements_block_stands_whole_in_the_advice_too() {
    let mut wrong = Vec::new();
    let mut all = 0;
    for statement in IFS_AND_LOOPS.iter().chain(&OTHERS) {
        // In markup the `{` stands on the word's line, and as a value a `switch (a)` above braces may be a
        // call above a map: the rule is for "where one starts a statement".
        let (entry, text) = statement.place;
        let starts_one = entry == Entry::Body && !text.starts_with("x = ");
        if !starts_one || !statement.written.contains("(§) {") {
            continue;
        }
        let written = statement.written.replace("(§) {", "(§)\n{");
        for (condition, right, turned) in WITH_BRACES {
            let meant = if statement.opposite { turned } else { right };
            wrong.extend(differs(
                statement.place,
                &written.replace('§', condition),
                &statement.advice_filled_in(meant),
                |start| statement.error(start, meant),
            ));
            all += 1;
        }
    }
    assert_eq!(all, 7 * WITH_BRACES.len());
    assert_none(&wrong, all);
}

#[test]
fn an_else_with_such_a_condition_and_a_block_is_one_error_that_writes_its_if() {
    let mut wrong = Vec::new();
    for (condition, right, _) in WITH_BRACES {
        for text in [
            "if (a) { g() } else § { h() }\nz = 1\n",
            "if (a) { g() } else §\n{ h() } else { i() }\nz = 1\n",
        ] {
            wrong.extend(differs(
                (Entry::Body, text),
                &format!("({condition})"),
                &format!("if ({right})"),
                |start| {
                    diag(
                        S020 {
                            expected: NoteId::Quoted.with(["if"]),
                            found: NoteId::Quoted.with(["("]),
                            fix: NoteId::WriteIt.with([format!("else if ({right}) {{ … }}")]),
                        },
                        start..start + 1,
                        "(",
                    )
                },
            ));
        }
    }
    assert_none(&wrong, WITH_BRACES.len() * 2);
}

#[test]
fn a_foreach_over_a_value_with_braces_is_one_error_that_keeps_the_value() {
    let lists = [
        "todos.filter((Todo t) => { return t.done })",
        "f({ a: 1 })",
        "todos.concat(f({ \"a\": { \"b\": 1 } }))",
    ];
    let mut wrong = Vec::new();
    for list in lists {
        for header in [
            format!("Todo todo in {list}"),
            format!("Todo todo of {list}"),
            format!("{list} as todo"),
        ] {
            let right = format!("for (Todo todo of {list})");
            wrong.extend(differs(
                BODY,
                &format!("foreach ({header}) {{ g(todo) }}"),
                &format!("{right} {{ g(todo) }}"),
                |start| {
                    diag(
                        S159 {
                            word: "foreach",
                            fix: NoteId::WriteInstead.with([format!("{right} {{ … }}")]),
                        },
                        start..start + "foreach".len(),
                        "foreach",
                    )
                },
            ));
        }
    }
    assert_none(&wrong, lists.len() * 3);
}

/// A misspelled word of Laros's is told by its form, `word (…) { … }`, too.
#[test]
fn a_misspelled_word_before_a_condition_with_braces_is_one_error() {
    let mut wrong = Vec::new();
    for (word, meant) in [("whlie", "while"), ("iff", "if")] {
        for (condition, ..) in WITH_BRACES.iter().filter(|row| row.0 == row.1) {
            wrong.extend(differs(
                BODY,
                &format!("{word} ({condition}) {{ g() }}"),
                &format!("{meant} ({condition}) {{ g() }}"),
                |start| {
                    diag(
                        S159 {
                            word,
                            fix: NoteId::DidYouMeanTheKeyword.with([meant]),
                        },
                        start..start + word.len(),
                        word,
                    )
                },
            ));
        }
    }
    let kept = WITH_BRACES.iter().filter(|row| row.0 == row.1).count();
    assert_none(&wrong, 2 * kept);
}

/// `FunctionDecl = "function" ReturnType identifier …` (Declarations → Functions). The advice shows a
/// parameter's value only where it's a plain one.
#[test]
fn a_function_without_its_word_whose_parameter_starts_as_a_map_is_one_error() {
    let places = [
        (Entry::File, "§\nrecord R { string s }\n"),
        (Entry::File, "function void f() {\n  §\n  g()\n}\n"),
        (Entry::File, "store S {\n  §\n  mut number n = 0\n}\n"),
    ];
    let functions = [
        ("Todo make", "Todo t = ¤", "{ id: 1 }", "{ return t }"),
        (
            "void run",
            "() => void then = ¤",
            "() => { g() }",
            "{ then() }",
        ),
        (
            "number a",
            "Map<string, number> m = ¤, number n = 1",
            "{ }",
            "{ return n }",
        ),
    ];
    let mut wrong = Vec::new();
    for place in places {
        for (name, params, value, block) in functions {
            let written = format!("{name}({}) {block}", params.replace('¤', value));
            let right = format!("function {written}");
            wrong.extend(differs(place, &written, &right, |start| {
                let shown = params.replace('¤', "…");
                diag(
                    S156 {
                        word: format!("{name}(…)"),
                        fix: NoteId::WriteOneLike.with([
                            Arg::from(NoteId::AFunction),
                            Arg::from(format!("function {name}({shown}) {{ … }}")),
                        ]),
                    },
                    start..start + name.len(),
                    name,
                )
            }));
        }
    }
    assert_none(&wrong, places.len() * functions.len());
}

/// Arguments with braces in them, some with whole statements.
const ARGUMENTS: [&str; 12] = [
    "f({ a: 1 })",
    "{ a: 1 }",
    "{ }",
    "{ \"a\": { \"b\": [1, { c: 2 }] } }",
    "() => { }",
    "() => { Todo t = f(); g(t) }",
    "a, () => {\n  Todo t = f()\n  g(t)\n}",
    "() => { for (Todo t of todos) { if (t.done) { g(t) } } }",
    "xs.map((T x) => { return { id: x.id } }), { a: 1 }",
    "a is Circle, { a: 1 }",
    "await f({ a: 1 })",
    "if (a) f({ b: 1 }) else c",
];

/// Another language's words, Laros's own with a mistake, and a name like any other.
const NAMES: [&str; 8] = [
    "unless", "switch", "until", "foreach", "elif", "whlie", "iff", "run",
];

/// What such a call may stand above or in, with `¤` for it.
const AROUND: [&str; 10] = [
    "¤\ny = 2\n",
    "¤; y = 2\n",
    "¤\n{ a: 1 }\ny = 2\n",
    "¤\n{ \"a\": 1, \"b\": { \"c\": 2 } }\ny = 2\n",
    "¤\n{ }\ny = 2\n",
    "¤\n[1].each(g)\ny = 2\n",
    "x = ¤\ny = 2\n",
    "x = [¤, { a: 1 }]\ny = 2\n",
    "if (¤) { g() }\ny = 2\n",
    "h(() => { ¤ })\ny = 2\n",
];

/// Compared with a call of a name that is like no word: no error, and the same tree.
#[test]
fn a_call_with_braces_in_its_arguments_is_one_whatever_its_name_and_what_stands_below() {
    let read = |text: &str, name: &str| {
        let checked = check(Entry::Body, &text.replace('§', name));
        let named = format!("\"{name}\"");
        let tree = without_trivia(&checked.root()).into_iter();
        let tree: Vec<String> = tree.map(|line| line.replace(&named, "\"§\"")).collect();
        (checked.diags, tree)
    };
    let mut wrong = Vec::new();
    for name in NAMES {
        let other = "z".repeat(name.len());
        for arguments in ARGUMENTS {
            for around in AROUND {
                let text = around.replace('¤', &format!("§({arguments})"));
                let meant = read(&text, &other);
                assert_eq!(meant.0, [], "{text:?}");
                let own = read(&text, name);
                if own != meant {
                    wrong.push(format!("{name}: {text:?}\n  {:?}", own.0));
                }
            }
        }
    }
    assert_none(&wrong, NAMES.len() * ARGUMENTS.len() * AROUND.len());
}

#[test]
fn laros_statements_and_functions_with_braces_in_their_parentheses_have_no_error() {
    let mut wrong = Vec::new();
    let mut all = 0;
    for (_, condition, _) in WITH_BRACES {
        for statement in [
            "if (§) { g() }",
            "if (§)\n{ g() }",
            "if (a) { g() } else if (§) { h() } else { i() }",
            "x = if (a) 1 else (§)",
            "while (§) { g() }",
            "match (§) { true => g(); _ => h() }",
            "for (T x of xs.filter((T y) => { return § })) { g(x) }",
            "function Todo make(Todo t = { id: 1 }, boolean b = §) { return t }",
        ] {
            let input = format!("{}\ny = 2\n", statement.replace('§', condition));
            let diags = check(Entry::Body, &input).diags;
            if !diags.is_empty() {
                wrong.push(format!("{input:?}\n  {diags:?}"));
            }
            all += 1;
        }
    }
    assert_none(&wrong, all);
}
