//! How much of someone's code an error shows. "Any other quote stops after 100 characters and ends
//! with `…`", and in the fix line "code it tells you to write stands there whole, up to 300
//! characters, since people copy it; longer code is cut there with `…`". "An `Edit` is never cut"
//! (Compiler → 12. Diagnostics → How a message's text is put together, rules 1 and 4).

use laros_diagnostics::Code;

use crate::around::assert_none;
use crate::{Entry, check, diag};

/// A mistake with a long name in it, and its one error. `§` is the name everywhere, `¤` is the code
/// that a line shows, and `¢` a second piece of code there.
struct Long {
    entry: Entry,
    text: &'static str,
    code: Code,
    /// The error's own text, all of it.
    at: &'static str,
    message: &'static str,
    /// The code in the message, where there's some.
    quoted: &'static str,
    fix: &'static str,
    advised: [&'static str; 2],
    /// The text that's replaced, and what `laros fix` writes there.
    rewrite: Option<[&'static str; 2]>,
}

/// A row that quotes nothing, tells one piece of code to write, and has no automatic fix.
const PLAIN: Long = Long {
    entry: Entry::File,
    text: "",
    code: Code::S156,
    at: "",
    message: "",
    quoted: "",
    fix: "",
    advised: [""; 2],
    rewrite: None,
};

const ROWS: [Long; 13] = [
    Long {
        text: "import §, { b } from \"./a\"\n",
        code: Code::S181,
        at: "§, { b }",
        message: "an import has one form, and this has two at once",
        fix: "Write two imports: `¤` and `¢`.",
        advised: ["import § from \"./a\"", "import { b } from \"./a\""],
        rewrite: Some([
            "§, { b } from \"./a\"",
            "§ from \"./a\"\nimport { b } from \"./a\"",
        ]),
        ..PLAIN
    },
    // Each of the two is cut by itself.
    Long {
        text: "import a, { b } from \"./§\"\n",
        code: Code::S181,
        at: "a, { b }",
        message: "an import has one form, and this has two at once",
        fix: "Write two imports: `¤` and `¢`.",
        advised: ["import a from \"./§\"", "import { b } from \"./§\""],
        rewrite: Some([
            "a, { b } from \"./§\"",
            "a from \"./§\"\nimport { b } from \"./§\"",
        ]),
        ..PLAIN
    },
    Long {
        entry: Entry::Body,
        text: "let § = 1, b = 2\n",
        at: "let § = 1, b = 2",
        message: "Laros has no `let`",
        fix: "Write a declaration for each: `¤` and `¢`.",
        advised: ["mut number § = 1", "mut number b = 2"],
        ..PLAIN
    },
    Long {
        entry: Entry::Body,
        text: "const § = 1\n",
        at: "const",
        message: "Laros has no `const`",
        fix: "Write a type, like ¤.",
        advised: ["number § = 1", ""],
        ..PLAIN
    },
    Long {
        text: "const § = (a: number) => a\n",
        at: "const § = (a: number) =>",
        message: "Laros has no `const`",
        fix: "Write a function, like ¤.",
        advised: ["function number §(number a) { … }", ""],
        ..PLAIN
    },
    Long {
        entry: Entry::Body,
        text: "§: string = \"\"\n",
        code: Code::S104,
        at: "§: string",
        message: "`¤` is in TypeScript's order: in Laros the type comes first",
        quoted: "§: string",
        fix: "Write `¤`.",
        advised: ["string §", ""],
        ..PLAIN
    },
    Long {
        text: "component Card({ § }) { <p>a</p> }\n",
        code: Code::S108,
        at: "{ § }",
        message: "`¤` can't stand in for a parameter, which is a type and a name",
        quoted: "{ § }",
        fix: "Write a parameter for each prop, like `¤`.",
        advised: ["component Card(string §)", ""],
        ..PLAIN
    },
    Long {
        text: "const Card = ({ § }) => <p>a</p>\n",
        code: Code::S179,
        at: "const Card = ({ § }) =>",
        message: "`¤` is a component, written as in React",
        quoted: "Card",
        fix: "Write `¤`, with its markup in the body and no `return`.",
        advised: ["component Card(string §) { … }", ""],
        ..PLAIN
    },
    Long {
        text: "function void f(...§: string[]) { g() }\n",
        code: Code::S068,
        at: "...§: string[]",
        message: "`...` isn't valid Laros code",
        fix: "Take a list instead, like: ¤",
        advised: ["List<string> §", ""],
        ..PLAIN
    },
    Long {
        text: "newtype Id = §\n",
        code: Code::S178,
        at: "newtype Id = §",
        message: "a newtype's base type goes in parentheses",
        fix: "Write `¤`.",
        advised: ["newtype Id(§)", ""],
        rewrite: Some(["newtype Id = §", "newtype Id(§)"]),
        ..PLAIN
    },
    Long {
        text: "interface User { §: string }\n",
        code: Code::S175,
        at: "interface User { §: string }",
        message: "an interface holds only functions, and `¤` is a field",
        quoted: "§: string",
        fix: "Write `¤`.",
        advised: ["record User { string § }", ""],
        ..PLAIN
    },
    Long {
        entry: Entry::Body,
        text: "for (let i = 0; i < §; i++) { g(i) }\n",
        code: Code::S159,
        at: "let i = 0; i < §; i++",
        message: "Laros has no `for (…; …; …)`",
        fix: "Write `¤` instead.",
        advised: ["for (number i of List.range(0, §)) { … }", ""],
        ..PLAIN
    },
    Long {
        entry: Entry::Content,
        text: "<ul>@for (Row r of §) { <li>a</li> }</ul>\n",
        code: Code::S126,
        at: "@for",
        message: "this @for shows a row per item, and it has no key",
        fix: "Add one, like: ¤.",
        advised: ["@for (Row r of §; key r.id) { … }", ""],
        ..PLAIN
    },
];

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
    let error = diag(
        row.code,
        start..start + anchor.len(),
        &anchor,
        &row.message.replace('¤', &shown(&named(row.quoted), 100)),
        &row.fix.replace('¤', &first).replace('¢', &second),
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
    for row in &ROWS {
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
    let row = &ROWS[1];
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
