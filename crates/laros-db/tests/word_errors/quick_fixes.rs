//! "A quick fix never changes what a program means" (`docs/errors.md`, What a row holds). After each one
//! the program has no error, and it does what the reader meant: `console.log` with two values, or
//! `this.count` where nothing is called `count`, can't be fixed by a swap, so there's none.

use laros_diagnostics::words::{Place, row};

use super::places::type_args_behind;
use super::{File, Fixed, Found, assert_all, errors_of, unmarked, without_fix, words_at};

const LR: &str = "lib/a.lr";
const COMPONENT: &str = "components/a.component.lr";

/// Asserts that `text` has one error, and that its quick fix, a safe one, leaves `fixed`, which has none.
#[track_caller]
fn assert_fixed(path: &str, text: &str, fixed: &str) {
    let found = errors_of(&[(path, text)]);
    let [error] = &found[..] else {
        panic!("one error is wanted, not {found:?}:\n{text}");
    };
    let expected = Fixed {
        text: fixed.to_owned(),
        safe: true,
    };
    assert_eq!(error.fixed.as_ref(), Some(&expected), "{text}");
    assert_eq!(errors_of(&[(path, fixed)]), [], "{fixed}");
}

/// Asserts that `text` has one error, at its `«…»`, and no quick fix.
#[track_caller]
fn assert_not_fixed(path: &str, marked: &str) {
    let (text, marks) = unmarked(marked);
    let found = errors_of(&[(path, &text)]);
    let [error] = &found[..] else {
        panic!("one error is wanted, not {found:?}:\n{text}");
    };
    assert_eq!(error.range.as_ref(), marks.first(), "{text}");
    assert_eq!(error.fixed, None, "{text}");
}

/// `code` in a function with some values, in place of the `§`.
fn in_a_function(code: &str) -> String {
    let head = "record User { string name }\nfunction void go(User user, string name, number n, string? maybe, List<string> names)";
    format!("{head} {{\n  {code}\n}}\n")
}

/// The words at `place` that have the error of their row and whose quick fix is a swap, each with what goes
/// in its place.
fn swapped_at(place: Place) -> impl Iterator<Item = (&'static str, String)> {
    words_at(place).filter_map(|(_, row, word)| Some((word, row.swapped(word)?)))
}

/// Every row whose quick fix is a swap, wherever its word is used.
#[test]
fn a_program_has_no_error_after_a_swap() {
    let mut swaps = 0;
    assert_all(|wrong| {
        let values: [File<'_>; 6] = [
            (LR, "function void go() { § }\n"),
            (LR, "function void go() { log.info(§, a: [§]) }\n"),
            (LR, "number a = §\n"),
            (LR, "function void go() { log.info(\"@{§}\") }\n"),
            (
                COMPONENT,
                "component C() {\n  effect { log.info(§) }\n  <p>a</p>\n}\n",
            ),
            (
                COMPONENT,
                "component C() { <button on:click=@{() => §}>a</button> }\n",
            ),
        ];
        let types: [File<'_>; 3] = [
            (LR, "function void go(§ a, List<§> b) { log.info(a, b) }\n"),
            (
                LR,
                "record R { §? a }\nfunction §? go(R r) { return r.a }\n",
            ),
            (
                LR,
                "function void go(string s) { log.info(json.parse<§>(s)) }\n",
            ),
        ];
        for (place, files, uses) in [
            (
                Place::Name,
                &values[..],
                &["§", "§(1)", "§.size", "§.go(1)"][..],
            ),
            (Place::Type, &types[..], &["§"][..]),
        ] {
            for (word, written) in swapped_at(place) {
                swaps += 1;
                let args = if place == Place::Type {
                    type_args_behind(word)
                } else {
                    ""
                };
                for (path, file) in files {
                    for code in uses {
                        let [before, after] = [word, &written].map(|name| {
                            file.replace('§', &code.replace('§', &format!("{name}{args}")))
                        });
                        // Each error swaps its own word: all of them together leave the right program.
                        let mut text = before.clone();
                        while let Some(error) = errors_of(&[(path, &text)]).first() {
                            let Some(fixed) = &error.fixed else { break };
                            text.clone_from(&fixed.text);
                        }
                        if text != after {
                            wrong
                                .0
                                .push(format!("{before}  becomes\n{text}  and not\n{after}"));
                        }
                        wrong.check_correct(&[(path, &after)]);
                    }
                }
            }
        }
    });
    assert!(swaps > 15, "{swaps} words are swapped");
}

/// "None of their names is reserved: a variable called `text` hides the module in its scope" (API
/// reference → 3. The common modules). There, `json.stringify` would read the reader's own `json`, so
/// nothing is swapped. `JSON.stringify(json)` and `time = Date.now()` are everyday JavaScript.
#[test]
fn nothing_is_swapped_for_a_name_that_the_readers_own_one_hides() {
    let declaring: [File<'_>; 6] = [
        (
            LR,
            "function void go(string OWN) { log.info(OWN, a: WORD) }\n",
        ),
        (
            LR,
            "function void go() {\n  string OWN = \"a\"\n  log.info(OWN, a: WORD)\n}\n",
        ),
        (
            LR,
            "function void go() {\n  string OWN = WORD\n  log.info(OWN)\n}\n",
        ),
        (
            LR,
            "function void go(List<string> l) { l.forEach((string OWN) => log.info(OWN, a: WORD)) }\n",
        ),
        (
            LR,
            "string OWN = \"a\"\nfunction void go() { log.info(OWN, a: WORD) }\n",
        ),
        (
            LR,
            "import { OWN } from \"parts\"\nfunction void go() { log.info(OWN, a: WORD) }\n",
        ),
    ];
    let mut tried = 0;
    assert_all(|wrong| {
        for (word, written) in swapped_at(Place::Name) {
            let (module, _) = written.split_once('.').unwrap_or((&written, ""));
            // A type's name isn't one that a value has.
            if module.starts_with(|c: char| c.is_ascii_uppercase()) {
                continue;
            }
            tried += 1;
            for (path, file) in declaring {
                let text = file.replace("OWN", module).replace("WORD", word);
                let fixed: Vec<Option<Fixed>> = errors_of(&[(path, &text)])
                    .into_iter()
                    .map(|error| error.fixed)
                    .collect();
                if fixed != [None] {
                    wrong.0.push(format!("{text}  becomes {fixed:?}"));
                }
            }
        }
    });
    assert!(tried > 10, "{tried} words are swapped for a module");
    // The same for `console.log`, whose quick fix is its own.
    assert_not_fixed(
        LR,
        "function void go(string log) { «console.log»(\"a\") }\n",
    );
    // In a component, and where the name is declared further down.
    for text in [
        "component C(string json) { <p>@{«JSON.stringify»(json)}</p> }\n",
        "component C() {\n  mut string json = \"a\"\n  <p>@{«JSON.stringify»(json)}</p>\n}\n",
    ] {
        assert_not_fixed(COMPONENT, text);
    }
    assert_not_fixed(
        LR,
        "function void go() {\n  string text = «JSON.stringify»(1)\n  string json = text\n  log.info(json)\n}\n",
    );
}

/// The same for a type: with a `Json` of the reader's own, `JSON` may well mean another one.
#[test]
fn no_type_is_swapped_for_one_that_the_reader_declares() {
    let declaring: [File<'_>; 4] = [
        (
            LR,
            "record OWN { string s }\nfunction void go(OWN a, WORD b) { log.info(a, b) }\n",
        ),
        (
            LR,
            "union OWN = First | Second\nrecord R { OWN a; WORD b }\n",
        ),
        (
            LR,
            "import { OWN } from \"parts\"\nfunction void go(OWN a, WORD b) { log.info(a, b) }\n",
        ),
        (
            LR,
            "function void go<OWN>(OWN a, WORD b) { log.info(a, b) }\n",
        ),
    ];
    assert_all(|wrong| {
        for (word, written) in swapped_at(Place::Type) {
            // Nobody can call a type of their own `number`, or `dom.Event`.
            if !written.starts_with(|c: char| c.is_ascii_uppercase()) {
                continue;
            }
            let word = format!("{word}{}", type_args_behind(word));
            for (path, file) in declaring {
                let text = file.replace("OWN", &written).replace("WORD", &word);
                let found = errors_of(&[(path, &text)]);
                let fixed: Vec<_> = found.into_iter().map(|error| error.fixed).collect();
                if fixed != [None] {
                    wrong.0.push(format!("{text}  becomes {fixed:?}"));
                }
            }
        }
    });
}

/// A log starts with a text. Any other value needs a name after it, which only the reader knows.
#[test]
fn console_log_is_swapped_only_with_one_text_thats_written_out() {
    for (js, laros) in [
        ("console.log", "log.info"),
        ("console.info", "log.info"),
        ("console.warn", "log.warn"),
        ("console.error", "log.error"),
    ] {
        for given in ["\"saved\"", "\"\"", "\"it's {name}\""] {
            assert_fixed(
                LR,
                &in_a_function(&format!("{js}({given})")),
                &in_a_function(&format!("{laros}({given})")),
            );
        }
        for given in [
            "",
            "name",
            "n",
            "user.name",
            "\"hi @{name}\"",
            "\"a\" + name",
            "[name, name]",
            "\"saved\", name",
            "\"a\", name, n",
            "name: name",
            "\"saved\", name: name",
        ] {
            assert_not_fixed(LR, &in_a_function(&format!("«{js}»({given})")));
        }
        // Not called, or a member of what the call gives.
        assert_not_fixed(LR, &in_a_function(&format!("names.forEach(«{js}»)")));
        assert_not_fixed(LR, &in_a_function(&format!("log.info(«{js}»)")));
    }
    // In a lambda, in a component's handler, and one in another.
    assert_fixed(
        COMPONENT,
        "component C() {\n  <button on:click=@{() => console.log(\"a\")}>a</button>\n}\n",
        "component C() {\n  <button on:click=@{() => log.info(\"a\")}>a</button>\n}\n",
    );
    assert_not_fixed(
        LR,
        &in_a_function("«console.table»(names)").replace("«console.table»", "«console».table"),
    );
}

/// `json.stringify` has a name for each further value: `JSON.stringify(user, null, 2)` is another thing to
/// write.
#[test]
fn json_stringify_is_swapped_only_with_one_value() {
    for given in ["user", "\"a\"", "[name, name]", "user.name", "n + 1"] {
        assert_fixed(
            LR,
            &in_a_function(&format!("log.info(\"a\", b: JSON.stringify({given}))")),
            &in_a_function(&format!("log.info(\"a\", b: json.stringify({given}))")),
        );
    }
    for given in ["", "user, null, 2", "user, [\"name\"]", "value: user"] {
        let code = format!("log.info(\"a\", b: «JSON.stringify»({given}))");
        assert_not_fixed(LR, &in_a_function(&code));
    }
    assert_not_fixed(LR, &in_a_function("names.map(«JSON.stringify»)"));
}

/// "`Result<T, DecodeError> json.parse<T>(string text)`" (API reference → 3.7 `json`).
#[test]
fn the_error_of_a_text_that_is_no_json_is_swapped_for_the_one_of_json_parse() {
    let read = |error: &str| {
        format!(
            "record Order {{ string title }}\nfunction Result<Order, {error}> read(string body) {{\n  return json.parse<Order>(body)\n}}\n"
        )
    };
    for word in ["JsonError", "SyntaxError"] {
        assert_fixed(LR, &read(word), &read("DecodeError"));
    }
}

/// `null` for a value. `null` has no members, and isn't called.
#[test]
fn undefined_is_swapped_where_it_stands_for_a_value() {
    for word in ["undefined", "nil"] {
        for code in [
            "string? s = §",
            "log.info(§)",
            "if (maybe == §) { log.info(1) }",
            "if (§ != maybe) { log.info(1) }",
            "log.info(maybe ?? §)",
            "log.info([§], a: §)",
            "log.info(if (n == 1) name else §)",
        ] {
            let [before, after] =
                [word, "null"].map(|name| in_a_function(&code.replace('§', name)));
            let mut text = before.clone();
            for _ in 0..code.matches('§').count() {
                let found = errors_of(&[(LR, &text)]);
                text = found[0].fixed.clone().expect("a quick fix").text;
            }
            assert_eq!(text, after);
            assert_eq!(errors_of(&[(LR, &after)]), [], "{after}");
        }
        for code in [
            "log.info(«§».size)",
            "«§»(1)",
            "log.info(maybe is «§»)",
            "log.info(«§»?.size)",
        ] {
            assert_not_fixed(LR, &in_a_function(&code.replace('§', word)));
        }
    }
    // By itself, a `None` may be a case of a union that this file never names.
    for code in ["log.info(«None».size)", "log.info(«None»?.size)"] {
        assert_not_fixed(LR, &in_a_function(code));
    }
}

/// `notFound` ends the page by itself. The empty `()` go, and what a call is given is for the reader to
/// take out.
#[test]
fn not_found_is_no_call_and_loses_only_parentheses_with_nothing_in_them() {
    let component = |code: &str| {
        format!("component C(string? maybe, number n) {{\n  {code}\n  <p>@{{n}}</p>\n}}\n")
    };
    let error = row("notFound", Place::CalledWord).expect("a row");
    assert_all(|wrong| {
        for (path, marked, fixed) in [
            (
                COMPONENT,
                component("if (n == 0) { «notFound»() }"),
                Some(component("if (n == 0) { notFound }")),
            ),
            (
                COMPONENT,
                component("string name = maybe ?? «notFound»()"),
                Some(component("string name = maybe ?? notFound")),
            ),
            (
                LR,
                in_a_function("return «notFound»()"),
                Some(in_a_function("return notFound")),
            ),
            (
                COMPONENT,
                component("if (n == 0) { «notFound»(\"gone\") }"),
                None,
            ),
        ] {
            let (text, marks) = unmarked(&marked);
            if let Some(fixed) = &fixed {
                wrong.check_correct(&[(path, fixed)]);
            }
            let expected = Found {
                fixed: fixed.map(|text| Fixed { text, safe: true }),
                ..without_fix(error, "notFound", marks[0].clone())
            };
            wrong.check(&[(path, &text)], &[expected]);
        }
    });
}

/// `this.count` is `count` where something's called so.
#[test]
fn this_is_swapped_for_the_name_behind_it_only_where_thats_declared() {
    let component = |code: &str| {
        format!(
            "component C(string title) {{\n  mut number count = 0\n  <button on:click=@{{() => {{ {code} }}}}>@{{title}}</button>\n}}\n"
        )
    };
    for (before, after) in [
        ("log.info(this.count)", "log.info(count)"),
        ("this.count = this2", "count = this2"),
        ("log.info(this.title.length)", "log.info(title.length)"),
        ("log.info(props.title)", "log.info(title)"),
    ] {
        let [before, after] = [before, after].map(|code| component(&code.replace("this2", "1")));
        assert_fixed(COMPONENT, &before, &after);
    }
    for code in [
        "log.info(«this».other)",
        "log.info(«this»)",
        "«this».setState(1)",
        "log.info(«this».state.count)",
        "log.info(«props».other)",
        "log.info(«props»)",
    ] {
        assert_not_fixed(COMPONENT, &component(code));
    }
}

/// In an `impl` it's always `self`, whatever is declared.
#[test]
fn this_in_an_impl_is_swapped_for_self() {
    let method = |code: &str| {
        format!(
            "record User {{ string name }}\nimpl User {{\n  function void go(string name) {{ log.info({code}) }}\n}}\n"
        )
    };
    for (before, after) in [
        ("this.name", "self.name"),
        ("this", "self"),
        ("this.name.length", "self.name.length"),
        ("[this]", "[self]"),
    ] {
        assert_fixed(LR, &method(before), &method(after));
    }
}
