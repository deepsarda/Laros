//! "Python's `if a:` and `if (a or b) and c:` above an indented block are the same one error" as `if a
//! { … }` and `if (a || b) && c { … }`, "and the block is read" (Language specification → Statements
//! → Statements of other languages). The parentheses go around the whole condition, so the error is
//! at what follows the part that has them, and the advice is the condition in Laros.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S020, S159},
};

use crate::around::{around, assert_none};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// A condition that starts with parentheses around a part of it.
pub(super) struct Condition {
    pub(super) written: &'static str,
    pub(super) laros: &'static str,
    /// What stands after the part.
    next: &'static str,
    /// The same test in a text, where the advice names that too.
    in_a_text: &'static str,
}

const fn condition(
    written: &'static str,
    laros: &'static str,
    next: &'static str,
    in_a_text: &'static str,
) -> Condition {
    Condition {
        written,
        laros,
        next,
        in_a_text,
    }
}

pub(super) const CONDITIONS: [Condition; 16] = [
    condition("(a or b) and c", "(a || b) && c", "and", ""),
    condition("(a || b) && c", "(a || b) && c", "&&", ""),
    condition("(a and b) or not c", "(a && b) || !c", "or", ""),
    condition("(a) and (b)", "(a) && (b)", "and", ""),
    condition("(a + 1) * 2 > b", "(a + 1) * 2 > b", "*", ""),
    condition("(a) == b", "(a) == b", "==", ""),
    condition("(a).b", "(a).b", ".", ""),
    condition("(a) == \"?\"", "(a) == \"?\"", "==", ""),
    condition("(a) == \"b: c\"", "(a) == \"b: c\"", "==", ""),
    condition("(a) != \"{b}\"", "(a) != \"{b}\"", "!=", ""),
    condition("(a) and b != \"{\"", "(a) && b != \"{\"", "and", ""),
    condition("(a) in xs", "xs.has(a)", "in", "xs.includes(a)"),
    condition("(a) not in xs", "!xs.has(a)", "not in", "!xs.includes(a)"),
    condition(
        "(a in xs or b) and c",
        "(xs.has(a) || b) && c",
        "and",
        "xs.includes(a)",
    ),
    condition("(a) in [1, 2]", "[1, 2].has(a)", "in", ""),
    condition("(a) not in \"yz\"", "!\"yz\".includes(a)", "not in", ""),
];

impl Condition {
    /// The advice that writes `word (…) { … }`.
    pub(super) fn advice(&self, word: &str) -> String {
        let in_a_text = match self.in_a_text {
            "" => String::new(),
            test => format!(" In a text, write {test}."),
        };
        format!(
            "Write `{word} ({}) {{ … }}` instead.{in_a_text}",
            self.laros
        )
    }

    /// The error after `word`, which starts at `start`.
    fn error(&self, start: usize, word: &str) -> Diag {
        let part = self.written.find(')').expect("the part's `)`") + 1;
        let next = part + self.written[part..].find(self.next).expect("what follows");
        let start = start + word.len() + 1 + next;
        diag(
            S020 {
                expected: NoteId::Quoted.with(["{"]),
                found: NoteId::Quoted.with([self.next]),
                fix: self.advice(word),
            },
            start..start + self.next.len(),
            self.next,
        )
    }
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
            for condition in &CONDITIONS {
                let header = format!("{word} {}", condition.written);
                let expected = [condition.error(indented.find('§').expect("a header"), word)];
                for text in [indented, braced] {
                    let (diags, tree) = blocks_around(entry, text, &header);
                    if diags != expected || tree != meant {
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
    let part = |line: &str, next: &str, fix: Arg| {
        let start = at(input, line, 0).start + line.find(next).expect("what follows");
        diag(
            S020 {
                expected: NoteId::Quoted.with(["{"]),
                found: NoteId::Quoted.with([next]),
                fix,
            },
            start..start + next.len(),
            next,
        )
    };
    let elif =
        |nth: usize, fix: Arg| diag(S159 { word: "elif", fix }, at(input, "elif", nth), "elif");
    let checked = assert_parse(
        "parts_in_parentheses_above_indented_blocks",
        Entry::Body,
        input,
        &[
            part(
                "if (a or b) and",
                "and",
                NoteId::WriteInstead.with(["if ((a || b) && c) { … }"]),
            ),
            part(
                "while (d) and",
                "and",
                NoteId::WriteInstead.with(["while ((d) && e) { … }"]),
            ),
            elif(
                0,
                NoteId::WriteInsteadOrInAText.with([
                    Arg::from("else if (xs.has(a)) { … }"),
                    NoteId::BareNames.with(["xs.includes(a)"]),
                ]),
            ),
            elif(
                1,
                NoteId::WriteInstead.with(["else if ((a || b) && c) { … }"]),
            ),
        ],
    );
    assert_eq!(checked.root().children().count(), 2);
}
