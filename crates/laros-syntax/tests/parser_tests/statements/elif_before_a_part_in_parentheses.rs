//! `elif (a)` is `else if (a)`, and in Python only a part of its condition may have parentheses, as
//! in `elif (a) in xs`. It's "one compile error, and what the statement holds adds none" (Language
//! specification → Statements → Statements of other languages), so the advice has the condition whole
//! and in Laros. With no block behind it the same text is a call: "these words aren't keywords, so a
//! function of yours may have one as its name".

use laros_diagnostics::messages::S159;

use super::parts_in_parentheses_above_an_indented_block::CONDITIONS;
use crate::around::{assert_none, differs};
use crate::reads_as::without_trivia;
use crate::{Entry, check, diag};

/// Texts with `§` for `else if (c)`.
const CHAINS: [(Entry, &str); 7] = [
    (Entry::Body, "if (z) { g() } § { h() }\ny = 2\n"),
    (Entry::Body, "if (z) { g() }\n§ { h() }\ny = 2\n"),
    (
        Entry::Body,
        "if (z) {\n  g()\n} § {\n  h()\n} else {\n  k()\n}\ny = 2\n",
    ),
    (
        Entry::Body,
        "if (z) {\n  g()\n}\n§ {\n  h()\n}\nelse {\n  k()\n}\ny = 2\n",
    ),
    (
        Entry::Body,
        "if (z) { g() } else if (q) { h() } § { k() } else { m() }\ny = 2\n",
    ),
    (
        Entry::Body,
        "f(() => { if (z) { g() } § { h() } })\ny = 2\n",
    ),
    (
        Entry::File,
        "function void f() {\n  if (z) { g() }\n  § { h() }\n  k()\n}\nrecord Below { string s }\n",
    ),
];

#[test]
fn an_elif_whose_condition_has_a_part_in_parentheses_is_one_error_that_writes_it_whole() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for place in CHAINS {
        for word in ["elif", "elsif", "elseif"] {
            for condition in &CONDITIONS {
                all += 1;
                let written = format!("{word} {}", condition.written);
                wrong.extend(differs(place, &written, "else if (c)", |start| {
                    diag(
                        S159 {
                            word,
                            fix: condition.advice("else if"),
                        },
                        start..start + word.len(),
                        word,
                    )
                }));
            }
        }
    }
    assert_none(&wrong, all);
}

/// The words of other languages that parentheses follow.
const WORDS: [&str; 9] = [
    "elif", "elsif", "elseif", "switch", "unless", "until", "foreach", "loop", "do",
];

/// Calls of the function `¤`, alone and in a value. The `{` of a record's literal opens no block.
const CALLS: [&str; 13] = [
    "¤(a)",
    "¤ (a)",
    "¤(a) + b",
    "¤(a) && b",
    "¤(a).b",
    "¤(a).b(1)",
    "¤(a)\n  .b(1)",
    "¤(a) == Todo { a: 1 }",
    "¤(a) != Todo { a: 1 } && b",
    "¤(a) == [1]",
    "x = ¤(a) == Todo { a: 1 }",
    "g(¤(a) == Todo { a: 1 }, 1)",
    "return ¤(a) == Todo { a: 1 }",
];

/// Texts with `§` for a line of code.
const LINES: [(Entry, &str); 6] = [
    (Entry::Body, "§\ny = 2\n"),
    (Entry::Body, "if (z) { g() }\n§\ny = 2\n"),
    (
        Entry::Body,
        "if (z) {\n  g()\n} else {\n  h()\n}\n§\ny = 2\n",
    ),
    (Entry::Body, "while (z) { §; h() }\ny = 2\n"),
    (Entry::Body, "f(() => {\n  §\n})\ny = 2\n"),
    (
        Entry::File,
        "function void f() {\n  if (z) { g() }\n  §\n}\nrecord Below { string s }\n",
    ),
];

#[test]
fn a_call_of_a_function_with_another_languages_word_for_its_name_is_valid() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (entry, text) in LINES {
        for call in CALLS {
            let named = |name: &str| text.replace('§', &call.replace('¤', name));
            let meant = check(entry, &named("other"));
            assert_eq!(meant.diags, [], "{call:?} in {text:?}");
            for word in WORDS {
                all += 1;
                let input = named(word);
                let checked = check(entry, &input);
                let tree: Vec<String> = without_trivia(&checked.root())
                    .into_iter()
                    .map(|line| line.replace(&format!("\"{word}\""), "\"other\""))
                    .collect();
                let same = tree == without_trivia(&meant.root());
                if !checked.diags.is_empty() || !same {
                    wrong.push(format!(
                        "{input:?}, same tree: {same}\n  {:?}",
                        checked.diags
                    ));
                }
            }
        }
    }
    assert_none(&wrong, all);
}
