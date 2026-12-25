//! How much of someone's code an error shows. "Any other quote stops after 100 characters and ends
//! with `…`", and in the fix line "code it tells you to write stands there whole, up to 300
//! characters, since people copy it; longer code is cut there with `…`". "An `Edit` is never cut"
//! (Compiler → 12. Diagnostics → How a message's text is put together, rules 1 and 4).

use laros_diagnostics::{
    Arg, Message, NoSource, NoteId,
    messages::{S068, S104, S108, S126, S156, S159, S175, S178, S179, S181},
};

use crate::around::assert_none;
use crate::{Entry, check, diag_in_full};

/// A mistake with a long name in it, and its one error. `§` is the name everywhere, `¤` is the code
/// that a line shows, and `¢` a second piece of code there.
struct Long {
    entry: Entry,
    text: &'static str,
    message: Message,
    /// The error's own text, all of it.
    at: &'static str,
    /// The code in the message, where there's some.
    quoted: &'static str,
    advised: [&'static str; 2],
    /// The text that's replaced, and what `laros fix` writes there.
    rewrite: Option<[&'static str; 2]>,
}

/// A row that quotes nothing, tells one piece of code to write, and has no automatic fix.
fn plain(message: impl Into<Message>) -> Long {
    Long {
        entry: Entry::File,
        text: "",
        message: message.into(),
        at: "",
        quoted: "",
        advised: [""; 2],
        rewrite: None,
    }
}

fn rows() -> [Long; 13] {
    [
        Long {
            text: "import §, { b } from \"./a\"\n",
            at: "§, { b }",
            advised: ["import § from \"./a\"", "import { b } from \"./a\""],
            rewrite: Some([
                "§, { b } from \"./a\"",
                "§ from \"./a\"\nimport { b } from \"./a\"",
            ]),
            ..plain(S181 {
                first: "¤",
                second: "¢",
            })
        },
        // Each of the two is cut by itself.
        Long {
            text: "import a, { b } from \"./§\"\n",
            at: "a, { b }",
            advised: ["import a from \"./§\"", "import { b } from \"./§\""],
            rewrite: Some([
                "a, { b } from \"./§\"",
                "a from \"./§\"\nimport { b } from \"./§\"",
            ]),
            ..plain(S181 {
                first: "¤",
                second: "¢",
            })
        },
        Long {
            entry: Entry::Body,
            text: "let § = 1, b = 2\n",
            at: "let § = 1, b = 2",
            advised: ["mut number § = 1", "mut number b = 2"],
            ..plain(S156 {
                word: "let",
                fix: NoteId::WriteEachDeclaration.with(["¤", "¢"]),
            })
        },
        Long {
            entry: Entry::Body,
            text: "const § = 1\n",
            at: "const",
            advised: ["number § = 1", ""],
            ..plain(S156 {
                word: "const",
                fix: NoteId::WriteOneLike.with([Arg::from(NoteId::AType), Arg::from("¤")]),
            })
        },
        Long {
            text: "const § = (a: number) => a\n",
            at: "const",
            advised: ["function number §(number a) { … }", ""],
            ..plain(S156 {
                word: "const",
                fix: NoteId::WriteOneLike.with([Arg::from(NoteId::AFunction), Arg::from("¤")]),
            })
        },
        Long {
            entry: Entry::Body,
            text: "§: string = \"\"\n",
            at: "§: string",
            quoted: "§: string",
            advised: ["string §", ""],
            ..plain(S104 {
                found: "¤",
                fix: NoteId::WriteType.with(["¤"]),
            })
        },
        Long {
            text: "component Card({ § }) { <p>a</p> }\n",
            at: "{ § }",
            quoted: "{ § }",
            advised: ["component Card(string §)", ""],
            ..plain(S108 {
                found: "¤",
                fix: NoteId::WriteAParameterForEach.with(["¤"]),
            })
        },
        Long {
            text: "const Card = ({ § }) => <p>a</p>\n",
            at: "const Card = ({ § }) =>",
            quoted: "Card",
            advised: ["component Card(string §) { … }", ""],
            ..plain(S179 {
                name: "¤",
                kind: NoteId::AComponent,
                right: "¤",
                moved: "",
                rest: "",
            })
        },
        Long {
            text: "function void f(...§: string[]) { g() }\n",
            at: "...§: string[]",
            advised: ["List<string> §", ""],
            ..plain(S068 {
                fix: NoteId::TakeAList.with(["¤"]),
            })
        },
        Long {
            text: "newtype Id = §\n",
            at: "newtype Id = §",
            advised: ["newtype Id(§)", ""],
            rewrite: Some(["newtype Id = §", "newtype Id(§)"]),
            ..plain(S178 {
                what: NoteId::ABaseGoesInParentheses,
                fix: NoteId::WriteType.with(["¤"]),
            })
        },
        Long {
            text: "interface User { function void f(); §: string }\n",
            at: "§: string",
            advised: ["record UserData { string § }", ""],
            ..plain(S175 {
                fix: NoteId::MoveFieldsIntoARecord.with(["¤"]),
            })
        },
        Long {
            entry: Entry::Body,
            text: "for (let i = 0; i < §; i++) { g(i) }\n",
            at: "for (let i = 0; i < §; i++)",
            advised: ["for (number i of List.range(0, §)) { … }", ""],
            ..plain(S159 {
                word: "for (…; …; …)",
                fix: NoteId::WriteInstead.with(["¤"]),
            })
        },
        Long {
            entry: Entry::Content,
            text: "<ul>@for (Row r of §) { <li>a</li> }</ul>\n",
            at: "@for",
            advised: ["@for (Row r of §; key r.id) { … }", ""],
            ..plain(S126 { example: "¤" })
        },
    ]
}

/// The start of `code` up to `most` characters, and a `…` where there's more of it.
fn shown(code: &str, most: usize) -> String {
    match code.char_indices().nth(most) {
        Some((end, _)) => format!("{}…", &code[..end]),
        None => code.to_owned(),
    }
}

/// What's wrong with `row`, if anything, where its name is `name`.
fn wrong_with(row: &Long, name: &str) -> Option<String> {
    let named = |text: &str| text.replace('§', name);
    let input = named(row.text);
    let anchor = named(row.at);
    let start = input.find(&anchor).expect("the error's text");
    let [first, second] = row.advised.map(|code| shown(&named(code), 300));
    let help = row.message.help(&NoSource);
    // The ` { … }` behind a component stands in `advised`, since it's cut as one with the code before it.
    let help = help.replace("¤ { … }", "¤");
    let error = diag_in_full(
        row.message.code(),
        start..start + anchor.len(),
        &anchor,
        &row.message
            .text(&NoSource)
            .replace('¤', &shown(&named(row.quoted), 100)),
        &help.replace('¤', &first).replace('¢', &second),
    );
    let expected = match row.rewrite {
        Some([replaced, written]) => {
            let replaced = named(replaced);
            let from = input.find(&replaced).expect("the text that's replaced");
            let range = from..from + replaced.len();
            if range == error.at {
                error.safe(&named(written))
            } else {
                error.safe_over(range, &named(written))
            }
        }
        None => error,
    };
    let found = check(row.entry, &input).diags;
    (found != [expected]).then(|| {
        let length = name.chars().count();
        format!("{:?}, with a name of {length}\n  {found:?}", row.text)
    })
}

/// The lengths of a name that put `code` just below a limit, at it and above it, and far above.
fn lengths_around_the_limits(code: &str) -> impl Iterator<Item = usize> {
    let others = code.replace('§', "").chars().count();
    [99_usize, 100, 101, 299, 300, 301, 302, 2000]
        .into_iter()
        .filter_map(move |all| all.checked_sub(others).filter(|name| *name > 0))
}

#[test]
fn advised_code_is_whole_up_to_300_characters_and_quoted_code_up_to_100() {
    let mut wrong = Vec::new();
    let mut all = 0;
    for row in &rows() {
        for code in row.advised.into_iter().chain([row.quoted]) {
            if !code.contains('§') {
                continue;
            }
            for length in lengths_around_the_limits(code) {
                all += 1;
                wrong.extend(wrong_with(row, &"n".repeat(length)));
            }
        }
    }
    assert_none(&wrong, all);
}

/// The limits count characters, and a cut never falls inside one.
#[test]
fn a_character_of_many_bytes_counts_as_one() {
    let row = &rows()[1];
    let mut wrong = Vec::new();
    let mut all = 0;
    for letter in ["é", "名", "😀"] {
        for code in row.advised {
            for length in lengths_around_the_limits(code) {
                all += 1;
                wrong.extend(wrong_with(row, &letter.repeat(length)));
            }
        }
    }
    assert_none(&wrong, all);
}
