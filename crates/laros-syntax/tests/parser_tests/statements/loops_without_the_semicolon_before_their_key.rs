//! `for (Todo t of todos, key t.id)`, with a `,` or nothing where the `;` before the key goes: `ForStmt =
//! "for" "(" Type identifier "of" Expression [ ";" "key" Expression ] ")" Block` (Language
//! specification → Statements → Grammar). It's one error that writes the `;`, and the key is read, so
//! nothing says that the loop has none.

use crate::Entry;
use crate::around::{advises, assert_none};

/// Loops that show markup, with `§` for what stands in their parentheses.
const PLACES: [(&str, Entry, &str); 4] = [
    (
        "@for",
        Entry::Content,
        "<ul>@for (§) { <li>a</li> }</ul>\n<b>c</b>\n",
    ),
    (
        "@for",
        Entry::File,
        "component A() {\n  <ul>\n    @for (§) {\n      <li>a</li>\n    }\n  </ul>\n}\nnumber n = 1\n",
    ),
    (
        "for",
        Entry::File,
        "component A() {\n  for (§) { <li>a</li> }\n  <b>c</b>\n}\nnumber n = 1\n",
    ),
    (
        "for",
        Entry::File,
        "component A() {\n  if (b) {\n    for (§) {\n      <li>a</li>\n    }\n  }\n}\nnumber n = 1\n",
    ),
];

#[test]
fn a_comma_or_nothing_before_the_key_is_one_error_that_writes_the_semicolon() {
    let lists = [
        "todos",
        "user.todos",
        "load(1, 2)",
        "[a, b]",
        "todos.filter((Todo t) => t.done)",
        "todos ?? more",
        // What the header is told by is text in a string.
        "find(\", key a; key b\")",
    ];
    let keys = ["t.id", "t", "f(t, 1)", "\"${t.id}, key\""];
    let between = [", ", " , ", ",", " ", "\n    ", ",\n    "];
    let mut wrong = Vec::new();
    for (word, entry, text) in PLACES {
        for list in lists {
            for key in keys {
                let right = format!("Todo t of {list}; key {key}");
                let whole = format!("{word} ({right}) {{ … }}");
                for between in between {
                    let written = format!("Todo t of {list}{between}key {key}");
                    let advices = [";", &whole];
                    wrong.extend(advises((entry, text), &written, &right, &advices));
                }
            }
        }
    }
    let all = PLACES.len() * lists.len() * keys.len() * between.len();
    assert_none(&wrong, all);
}
