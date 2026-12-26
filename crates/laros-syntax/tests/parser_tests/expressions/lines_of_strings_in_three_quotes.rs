//! How the text of a `"""` string is laid out: each `"""` stands on a line without text, and the lines are all
//! indented with tabs or all with spaces (Language specification → Lexical structure → Literals → Strings →
//! Multi-line strings, rules 1, 2 and 4).

use laros_diagnostics::{
    Message,
    messages::{S030, S064},
};

use crate::around::{assert_none, differs};
use crate::{Entry, diag};

/// Texts with `§` where a string stands: a value, one in brackets, a pattern, and one inside a pattern.
const PLACES: [(Entry, &str); 4] = [
    (Entry::File, "string a = §\nstring b = \"x\"\n"),
    (Entry::Body, "log.info(f(§, 1))\nlog.info(b)\n"),
    (Entry::Body, "match (a) {\n  § => b()\n  _ => c()\n}\n"),
    (
        Entry::Body,
        "match (a) {\n  \"c\" | Some(§) => b()\n  _ => c()\n}\n",
    ),
];

#[test]
fn each_mistake_in_how_a_text_over_lines_is_laid_out_is_one_error() {
    let one_line = || Message::from(S030::OneLine {});
    let lines = || Message::from(S030::SeveralLines {});
    let mixed = || Message::from(S064 {});
    // A string, its error and what that marks, and what the quick fix writes in place of what.
    let rows = [
        ("\"\"\"a\"\"\"", one_line(), 0..3, Some((0..7, "\"a\""))),
        // Two `"` around this one would end the text at the first `"` in it.
        ("\"\"\"a \"b\" c\"\"\"", one_line(), 0..3, None),
        (
            "\"\"\"a\n  b\n  \"\"\"",
            lines(),
            0..3,
            Some((3..3, "\n  ")),
        ),
        (
            "\"\"\"\n  a\n  b\"\"\"",
            lines(),
            11..14,
            Some((11..11, "\n  ")),
        ),
        (
            "\"\"\" a\n  b\"\"\"",
            lines(),
            0..3,
            Some((3..9, "\n  a\n  b\n  ")),
        ),
        ("\"\"\"\n  a\n\tb\n  \"\"\"", mixed(), 8..9, None),
        ("\"\"\"\n\t\ta\n  \"\"\"", mixed(), 8..10, None),
    ];
    let mut wrong = Vec::new();
    for place in PLACES {
        for (string, message, marked, fix) in &rows {
            let right = "\"\"\"\n  a\n  b\n  \"\"\"";
            wrong.extend(differs(place, string, right, |start| {
                let behind =
                    |range: &std::ops::Range<usize>| start + range.start..start + range.end;
                let error = diag(message.clone(), behind(marked), &string[marked.clone()]);
                match fix {
                    Some((over, written)) => error.safe_over(behind(over), written),
                    None => error,
                }
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * rows.len());
}
