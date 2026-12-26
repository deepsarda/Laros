//! "Python's `if a:` and `if (a or b) and c:` above an indented block are the same one error" as `if a
//! { … }` and `if (a || b) && c { … }`, "and the block is read" (Language specification → Statements
//! → Statements of other languages). A second pair of parentheses goes around the whole test, so the error is
//! over all of it.

use laros_diagnostics::{messages::S194, words::Place::Statement};

use crate::around::{around, assert_none};
use crate::{Diag, Entry, assert_parse, at, check, diag, of_word};

/// Conditions that start with parentheses around a part of them.
pub(super) const CONDITIONS: [&str; 16] = [
    "(a or b) and c",
    "(a || b) && c",
    "(a and b) or not c",
    "(a) and (b)",
    "(a + 1) * 2 > b",
    "(a) == b",
    "(a).b",
    "(a) == \"?\"",
    "(a) == \"b: c\"",
    "(a) != \"{b}\"",
    "(a) and b != \"{\"",
    "(a) in xs",
    "(a) not in xs",
    "(a in xs or b) and c",
    "(a) in [1, 2]",
    "(a) not in \"yz\"",
];

/// The error over `condition`, which starts at `start` behind `word`.
fn partly(start: usize, word: &str, condition: &str) -> Diag {
    let message = S194::PartlyInParentheses { word };
    diag(message, start..start + condition.len(), condition)
}

/// Texts with `§` for the word and its condition, as Python writes them, and the same with braces.
const BLOCKS: [(Entry, &str, &str); 7] = [
    (Entry::Body, "§:\n  g()\ny = 2\n", "§ {\n  g()\n}\ny = 2\n"),
    (Entry::Body, "§:\n    g()", "§ {\n    g()\n}"),
    (
        Entry::Body,
        "b()\n§:\n    g()\n\n    <!-- a note -->\n    x = [\n  1\n    ]\n    h(1)\ny = 2\n",
        "b()\n§ {\n    g()\n\n    <!-- a note -->\n    x = [\n  1\n    ]\n    h(1)\n}\ny = 2\n",
    ),
    (
        Entry::Body,
        "§:\n  for (Todo t of ts) {\n    g(t)\n  }\n  h()\ny = 2\n",
        "§ {\n  for (Todo t of ts) {\n    g(t)\n  }\n  h()\n}\ny = 2\n",
    ),
    (
        Entry::Body,
        "if (z) {\n  §:\n    g()\n  h()\n}\ny = 2\n",
        "if (z) {\n  § {\n    g()\n  }\n  h()\n}\ny = 2\n",
    ),
    (
        Entry::Body,
        "f(() => {\n  b()\n  §:\n    g()\n  h()\n})\ny = 2\n",
        "f(() => {\n  b()\n  § {\n    g()\n  }\n  h()\n})\ny = 2\n",
    ),
    (
        Entry::File,
        "function void f() {\n  §:\n      g()\n  h()\n}\nrecord Below { string s }\n",
        "function void f() {\n  § {\n      g()\n  }\n  h()\n}\nrecord Below { string s }\n",
    ),
];

/// The tree around `§` in `text`, where `header` stands, but for what opens and closes a block: a
/// `:` that no production takes, or its braces.
fn blocks_around(entry: Entry, text: &str, header: &str) -> (Vec<Diag>, Vec<String>) {
    let start = text.find('§').expect("a place for the header");
    let checked = check(entry, &text.replace('§', header));
    let mut tree = around(&checked.root(), &(start..start + header.len()));
    tree.retain(|line| !["ERROR", "\":\"", "\"{\"", "\"}\""].contains(&line.trim_start()));
    (checked.diags, tree)
}

#[test]
fn a_part_in_parentheses_above_an_indented_block_is_one_error_and_the_block_is_read() {
    let mut wrong = Vec::new();
    for word in ["if", "while"] {
        for (entry, indented, braced) in BLOCKS {
            let (valid, meant) = blocks_around(entry, braced, &format!("{word} (c)"));
            assert_eq!(valid, [], "{braced:?}");
            for condition in CONDITIONS {
                let header = format!("{word} {condition}");
                let start = indented.find('§').expect("a header") + word.len() + 1;
                let error = partly(start, word, condition);
                // Before a `{` the quick fix writes the second pair.
                let braces_too = error.clone().safe(&format!("({condition})"));
                for (text, expected) in [(indented, error), (braced, braces_too)] {
                    let (diags, tree) = blocks_around(entry, text, &header);
                    if diags != [expected] || tree != meant {
                        wrong.push(format!(
                            "{:?}, same tree: {}\n  {diags:?}",
                            text.replace('§', &header),
                            tree == meant
                        ));
                    }
                }
            }
        }
    }
    assert_none(&wrong, 2 * 2 * BLOCKS.len() * CONDITIONS.len());
}

/// Each header of a chain, and of a block in another, is a mistake of its own.
#[test]
fn the_tree_of_a_chain_and_of_blocks_in_blocks() {
    let input = concat!(
        "if (a or b) and c:\n",
        "    g()\n",
        "    while (d) and e:\n",
        "        h()\n",
        "\n",
        "    k()\n",
        "elif (a) in xs:\n",
        "    m()\n",
        "elif (a or b) and c:\n",
        "    n()\n",
        "else:\n",
        "    o()\n",
        "y = 2\n",
    );
    let part = |word: &str, condition: &str| {
        let start = at(input, &format!("{word} {condition}"), 0).start;
        partly(start + word.len() + 1, word, condition)
    };
    let elif = |nth: usize| of_word("elif", Statement, at(input, "elif", nth));
    let checked = assert_parse(
        "parts_in_parentheses_above_indented_blocks",
        Entry::Body,
        input,
        &[
            part("if", "(a or b) and c"),
            part("while", "(d) and e"),
            elif(0),
            elif(1),
        ],
    );
    assert_eq!(checked.root().children().count(), 2);
}
