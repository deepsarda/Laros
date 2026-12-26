//! Two words TypeScript writes before a declaration. Laros has neither: a function that waits
//! needs no `async`, and a file shares each name by its own, never one as its `default`. Neither word
//! is a keyword, so anywhere else they're names (Language specification → Declarations → The order of
//! parts).

use laros_diagnostics::words::Place;
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_errors, assert_parse, at, of_word};

#[test]
fn async_is_a_name_anywhere_else() {
    assert_parse(
        "async_as_a_name",
        Entry::File,
        concat!(
            "function void async() { }\n",
            "record R { string async }\n",
            "function number f(R r, void done(number async)) {\n",
            "  number async = 1\n",
            "  async = async + r.async\n",
            "  async\n",
            "  function void g() { }\n",
            "  return async\n",
            "}\n",
        ),
        &[],
    );
}

/// A value alone declares nothing, whatever it's called.
#[test]
fn export_default_is_one_error_and_what_it_exports_stays() {
    let input = concat!(
        "export default function void a() { }\n",
        "export default async function void b() { }\n",
        "export default 3\n",
        "export default { c: 1 }\n",
        "export default d\n",
        "export default component\n",
        "export function void e() { }\n",
    );
    let expected: Vec<Diag> = [
        "export default",
        "export default async",
        "export default",
        "export default",
        "export default",
        "export default",
    ]
    .iter()
    .enumerate()
    .map(|(nth, words)| {
        let start = at(input, "export default", nth).start;
        Diag {
            text: (*words).to_owned(),
            ..of_word(
                "export default",
                Place::Declaration,
                start..start + words.len(),
            )
        }
    })
    .collect();
    assert_parse("export_default", Entry::File, input, &expected);
}

/// The words that start a declaration are names everywhere else (Lexical structure → Contextual keywords), so one
/// by itself is what's exported: `export default config` is the last line of many a JavaScript file.
#[test]
fn export_default_of_a_name_like_a_declaring_word_takes_nothing_from_the_lines_below() {
    let words = [
        "component",
        "page",
        "layout",
        "store",
        "record",
        "union",
        "newtype",
        "interface",
        "impl",
        "collection",
        "tag",
        "session",
        "cookie",
        "metric",
        "config",
        "tokens",
        "theme",
        "test",
        "messages",
    ];
    for word in words {
        for end in ["", ";"] {
            let input =
                format!("export default {word}{end}\nrecord R {{ string s }}\nnumber n = 1\n");
            let error = of_word(
                "export default",
                Place::Declaration,
                0.."export default".len(),
            );
            let checked = assert_errors(Entry::File, &input, &[error]);
            assert_eq!(
                checked.count(SyntaxKind::RECORD_DECL),
                1 + usize::from(word == "record"),
                "{input}"
            );
            assert_eq!(checked.count(SyntaxKind::VALUE_DECL), 1, "{input}");
        }
    }
}

#[test]
fn default_is_a_name_anywhere_else() {
    assert_parse(
        "default_as_a_name",
        Entry::File,
        concat!(
            "import { default as chart } from \"chart.js\"\n",
            "export number default = 1\n",
            "record R { string default }\n",
            "function void f(R r) { log.info(r.default); log.info(default) }\n",
        ),
        &[],
    );
}
