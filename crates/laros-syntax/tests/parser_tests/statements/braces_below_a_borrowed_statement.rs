//! "The block's `{` may stand on the next line, as in C# and PHP, with the same one error" (Language
//! specification → Statements → Statements of other languages): the advice is the one for a `{` on the
//! statement's own line, and the block is read.
//!
//! The last two tests are the other way round. Laros's own statements may have their `{` there too, since
//! "a break ends a statement only where the statement could be complete" (Lexical structure → Statements
//! and line breaks), and a function of your own with such a name is called above a line that starts with
//! the `{` of a map.

use laros_diagnostics::{NoteId, messages::S159};

use super::conditions_in_the_advice::{BODY, IFS_AND_LOOPS, OTHERS, Statement, same};
use crate::around::{assert_none, differs};
use crate::reads_as::without_trivia;
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// What stands between a statement's head and its `{`.
const BREAKS: [&str; 3] = ["\n", "\n  ", " <!-- why -->\n"];

const TRY: &str = "match (…) { Ok(value) => …; Err(error) => … }";

/// The statements that have no condition, or one of their own form.
const WITH_A_HEAD_OF_THEIR_OWN: [Statement; 6] = [
    same(
        BODY,
        "foreach",
        "foreach (Task t of l) { g() }",
        "for (Task t of l) { ¤ }",
        "g()",
    ),
    same(
        BODY,
        "foreach",
        "foreach (Task t in l) { g() }",
        "for (Task t of l) { ¤ }",
        "g()",
    ),
    same(
        BODY,
        "foreach",
        "foreach (tasks as task) { g() }",
        "for (Task task of tasks) { ¤ }",
        "g()",
    ),
    same(
        BODY,
        "foreach",
        "foreach ($tasks as $task) { g() }",
        "for (Task task of tasks) { ¤ }",
        "g()",
    ),
    same(BODY, "loop", "loop { g() }", "while (true) { ¤ }", "g()"),
    same(
        (Entry::Body, "if (z) { §\n}\ny = 2\n"),
        "loop",
        "loop { g() }",
        "while (true) { ¤ }",
        "g()",
    ),
];

#[test]
fn a_brace_on_the_next_line_is_the_same_one_error_as_on_the_statements_own() {
    // Only where one starts a statement: behind a `=`, the line above is whole.
    let starts_one = |statement: &&Statement| matches!(statement.place, (Entry::Body, text) if !text.contains("= §"));
    let mut wrong = Vec::new();
    let mut all = 0;
    for statement in IFS_AND_LOOPS
        .iter()
        .chain(&OTHERS)
        .chain(&WITH_A_HEAD_OF_THEIR_OWN)
        .filter(starts_one)
    {
        for (condition, right, turned) in [
            ("a", "a", "!a"),
            ("a == b", "a == b", "!(a == b)"),
            ("a and b", "a && b", "!(a && b)"),
        ] {
            let meant = if statement.opposite { turned } else { right };
            for line_break in BREAKS {
                let written = statement.written.replace('§', condition);
                let written = written.replacen(" {", &format!("{line_break}{{"), 1);
                wrong.extend(differs(
                    statement.place,
                    &written,
                    &statement.advice_filled_in(meant),
                    |start| statement.error(start, meant),
                ));
                all += 1;
            }
        }
    }
    assert_none(&wrong, all);
}

/// "A name with parentheses and a block after it is checked the same way" (Statements of other
/// languages), so a misspelled word of Laros's is told with its `{` there too.
#[test]
fn a_misspelled_word_with_its_brace_on_the_next_line_is_the_same_one_error() {
    let rows = [
        ("whlie", "while", "whlie (a) { g() }"),
        ("iff", "if", "iff (a) { g() }"),
        ("fro", "for", "fro (Task t of l) { g() }"),
        ("mtach", "match", "mtach (n) { 1 => g(); _ => h() }"),
        ("evry", "every", "evry(5s) { g() }"),
        ("esle", "else", "if (a) { g() }\nesle { h() }"),
        ("esle", "else", "if (a) { g() }\nesle if (b) { h() }"),
    ];
    let mut wrong = Vec::new();
    for (word, meant, statement) in rows {
        for line_break in BREAKS {
            let head = statement.rfind(" {").expect("its block");
            let (head, block) = statement.split_at(head);
            let written = format!("{head}{line_break}{}", block.trim_start());
            let at = written.find(word).expect("the word");
            let right = written.replacen(word, meant, 1);
            wrong.extend(differs(BODY, &written, &right, |start| {
                diag(
                    S159 {
                        word,
                        fix: NoteId::DidYouMeanTheKeyword.with([meant]),
                    },
                    start + at..start + at + word.len(),
                    word,
                )
            }));
        }
    }
    assert_none(&wrong, rows.len() * BREAKS.len());
}

/// As C# and PHP write a whole function, with each `{` on a line of its own.
#[test]
fn the_tree_of_borrowed_statements_with_each_brace_on_a_line_of_its_own() {
    let input = concat!(
        "if (a)\n{\n  f()\n}\nelseif (b)\n{\n  g()\n}\nelse\n{\n  h()\n}\n",
        "switch (n)\n{\n  case 1:\n    g()\n    break\n  default:\n    h()\n}\n",
        "foreach (Task t in l)\n{\n  g(t)\n}\n",
        "unless (a)\n{\n  g()\n}\n",
        "do\n{\n  g()\n}\nwhile (a)\n",
        "try\n{\n  g()\n}\ncatch (e)\n{\n  h(e)\n}\nfinally\n{\n  i()\n}\n",
        "j()\n",
    );
    let error = |word: &str, instead: &str| -> Diag {
        diag(
            S159 {
                word,
                fix: NoteId::WriteInstead.with([instead]),
            },
            at(input, word, 0),
            word,
        )
    };
    assert_parse(
        "borrowed_statements_with_each_brace_on_its_own_line",
        Entry::Body,
        input,
        &[
            error("elseif", "else if (b) { … }"),
            error("switch", "match (n) { … }"),
            error("foreach", "for (Task t of l) { … }"),
            error("unless", "if (!a) { … }"),
            error("do", "while (true) { …; if (!a) { break } }"),
            error("try", TRY),
        ],
    );
}

#[test]
fn laros_statements_with_their_brace_on_the_next_line_have_no_error() {
    let mut wrong = Vec::new();
    let statements = [
        "if (a) { g() }",
        "if (a) { g() } else { h() }",
        "if (a) { g() } else if (b) { h() } else { i() }",
        "while (a) { g() }",
        "while (true) { g(); if (!a) { break } }",
        "for (Task t of l) { g(t) }",
        "match (n) { 1 => g(); _ => h() }",
    ];
    for statement in statements {
        for line_break in BREAKS {
            let below = statement.replace(" {", &format!("{line_break}{{"));
            let input = format!("{below}\ny = 2\n");
            let checked = check(Entry::Body, &input);
            let kinds = |text: &str| -> Vec<String> {
                let root = check(Entry::Body, text).root();
                root.descendants()
                    .map(|node| format!("{:?}", node.kind()))
                    .collect()
            };
            let same = kinds(&input) == kinds(&format!("{statement}\ny = 2\n"));
            if !checked.diags.is_empty() || !same {
                wrong.push(format!("{input:?}, tree {same}\n  {:?}", checked.diags));
            }
        }
    }
    assert_none(&wrong, statements.len() * BREAKS.len());
}

/// "These words aren't keywords, so a function of yours may have one as its name", and a line that starts
/// with the `{` of a map is a statement of its own.
#[test]
fn a_call_of_your_own_function_with_such_a_name_above_a_map_has_no_error() {
    assert_parse(
        "calls_of_borrowed_words_above_a_map",
        Entry::Body,
        concat!(
            "unless(a)\n{ \"a\": 1 }\n",
            "until(a)\n{ \"a\": 1, \"b\": 2 }\n",
            "switch(a)\n{ \"a\": 1 }\n",
            "foreach(l)\n{ \"a\": 1 }\n",
            "loop()\n{ \"a\": 1 }\n",
            "if (a) { g() }\nelseif(b)\n{ \"a\": 1 }\n",
            "x = switch(a)\n{ \"a\": 1 }\n",
            "loop()\n",
        ),
        &[],
    );
}

/// Another language's words, and misspelled ones of Laros's.
const NAMES: [&str; 11] = [
    "switch", "swich", "unless", "until", "foreach", "elif", "elseif", "elsif", "whlie", "iff",
    "fro",
];

/// The errors and the tree of `text` with `name` for its `¤`. A name of the same length gives the same
/// places.
fn read_with(entry: Entry, text: &str, name: &str) -> (Vec<Diag>, Vec<String>) {
    let checked = check(entry, &text.replace('¤', name));
    let tree = without_trivia(&checked.root());
    let named = |line: String| line.replace(&format!("\"{name}\""), "\"¤\"");
    (checked.diags, tree.into_iter().map(named).collect())
}

/// Empty braces may be a map's too.
#[test]
fn a_call_with_such_a_name_above_any_map_is_read_as_one_with_another_name() {
    let maps = [
        "{ }",
        "{\n}",
        "{ <!-- why --> }",
        "{ \"a\": 1 }",
        "{ a: 1 }",
        "{ a: g(), b: h() }",
        "{\n  \"a\": 1,\n  \"b\": { \"c\": 2 }\n}",
        "{ [a]: 1 }",
        "{ default: g() }",
        "{ case: 1 }",
    ];
    let mut wrong = Vec::new();
    for name in NAMES {
        let other = "z".repeat(name.len());
        for map in maps {
            for line_break in BREAKS {
                let text = format!("¤(a){}{map}\ny = 2\n", line_break);
                let read = read_with(Entry::Body, &text, name);
                let meant = read_with(Entry::Body, &text, &other);
                assert_eq!(meant.0, [], "{text:?}");
                if read != meant {
                    wrong.push(format!("{name}: {text:?}\n  {:?}", read.0));
                }
            }
        }
    }
    assert_none(&wrong, NAMES.len() * maps.len() * BREAKS.len());
}

/// Whatever the braces hold: the function is there, so its call is one.
#[test]
fn a_function_that_the_file_has_is_called_above_a_block_too() {
    let files = [
        "function void ¤(boolean a) { g(a) }\nfunction void f() {\n  ¤(a)\n  { g() }\n}\n",
        "import { ¤ } from \"./b\"\nfunction void f() {\n  ¤(a)\n  { g() }\n}\n",
        "import { b as ¤ } from \"./b\"\nfunction void f() {\n  ¤(a)\n  { x = 1 }\n}\n",
    ];
    let mut wrong = Vec::new();
    for name in NAMES {
        let other = "z".repeat(name.len());
        for file in files {
            let read = read_with(Entry::File, file, name);
            if read != read_with(Entry::File, file, &other) {
                wrong.push(format!("{name}: {file:?}\n  {:?}", read.0));
            }
        }
    }
    assert_none(&wrong, NAMES.len() * files.len());
}
