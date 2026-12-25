//! `1 => if (a) { b } else if (c) { d }.trim()`: "an `if`, a `match`, a `raise` or a `notFound` is an operand
//! like any other", so with a `.b()`, a `?.b`, a `[0]` or a `(1)` behind its `}`, an `if` is a value wherever
//! it stands, and "`if` used as a value needs `else`" (Language specification → Expressions → Precedence;
//! if and match as values). One without it is one error at its last `if`. "A branch extends as far as an
//! expression can", so what stands behind an `else if` belongs to that `if` alone.
//!
//! An `if` with its `else` and a `match` are the same values with no error. The loop or the block of an arm,
//! and the block of a lambda, are none, so nothing goes on from their `}`.
//!
//! Each tree is written out: a node is `KIND[…]`, a token its text.

use laros_diagnostics::{
    Code, NoteId,
    messages::{S020, S077, S094, S147, S191},
};

use crate::around::assert_none;
use crate::reads_as::shape;
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// Texts with `§` for a value, and whether it stands in brackets, where a line break ends nothing.
const VALUES: [(Entry, &str, bool); 14] = [
    (Entry::Body, "match (s) { 1 => § }", false),
    (
        Entry::Body,
        "match (s) {\n  1 => §\n  _ => g()\n}\nend()\n",
        false,
    ),
    (
        Entry::Body,
        "x = match (s) { 1 => §; _ => 2 }\nend()\n",
        false,
    ),
    (Entry::MatchArms, "1 => §\n_ => 2\n", false),
    (Entry::Body, "x = () => §\nend()\n", false),
    (Entry::Body, "l.map((T t) => §)\nend()\n", true),
    (Entry::Body, "g(§)\nend()\n", true),
    (Entry::Body, "g(1, name: §, 2)\nend()\n", true),
    (Entry::Body, "x = §\nend()\n", false),
    (Entry::Body, "T x = §\nend()\n", false),
    (Entry::Body, "x = [1, §]\nend()\n", true),
    (
        Entry::File,
        "function T f() {\n  return §\n}\nrecord Below { string s }\n",
        false,
    ),
    (Entry::Content, "<p>@{§}</p>", false),
    (Entry::Content, "<p title=@{§}>a</p>", false),
];

/// What stands behind a value, and the tree of both with `§` for the value's own.
const BEHIND: [(&str, &str); 6] = [
    (".b()", "CALL_EXPR[FIELD_EXPR[§ . b] ARG_LIST[( )]]"),
    ("?.b", "FIELD_EXPR[§ ?. b]"),
    (
        ".b().c",
        "FIELD_EXPR[CALL_EXPR[FIELD_EXPR[§ . b] ARG_LIST[( )]] . c]",
    ),
    (
        ".b()\n    .c",
        "FIELD_EXPR[CALL_EXPR[FIELD_EXPR[§ . b] ARG_LIST[( )]] . c]",
    ),
    ("[0]", "INDEX_EXPR[§ [ LITERAL_EXPR[0] ]]"),
    ("(1)", "CALL_EXPR[§ ARG_LIST[( ARG[LITERAL_EXPR[1]] )]]"),
];

/// What may stand between a value and what goes on with it.
const LINES: [&str; 4] = ["", " ", "\n", " <!-- it's } \" -->\n    "];

/// The tree of an `if` with the condition `a` and the block `{ b }`, and of its `rest`.
fn if_tree(condition: char, value: char, rest: &str) -> String {
    format!(
        "IF_EXPR[if CONDITION[( PATH_EXPR[{condition}] )] BLOCK[{{ EXPR_STMT[PATH_EXPR[{value}]] }}]{rest}]"
    )
}

/// The tree of an `else` and its branch.
fn else_tree(branch: &str) -> String {
    format!(" ELSE_BRANCH[else {branch}]")
}

/// A value, and its tree with something behind it, whose own is given with `§` for the value's.
type Value = (&'static str, fn(&str) -> String);

const NO_ELSE: [Value; 3] = [
    ("if (a) { b }", |behind| {
        behind.replace('§', &if_tree('a', 'b', ""))
    }),
    ("if (a) { b } else if (c) { d }", |behind| {
        let last = behind.replace('§', &if_tree('c', 'd', ""));
        if_tree('a', 'b', &else_tree(&last))
    }),
    (
        "if (a) { b } else if (c) { d } else if (e) { f }",
        |behind| {
            let last = behind.replace('§', &if_tree('e', 'f', ""));
            let second = if_tree('c', 'd', &else_tree(&last));
            if_tree('a', 'b', &else_tree(&second))
        },
    ),
];

const WHOLE: [Value; 5] = [
    ("if (a) { b } else { c }", |behind| {
        let block = "BLOCK[{ EXPR_STMT[PATH_EXPR[c]] }]";
        behind.replace('§', &if_tree('a', 'b', &else_tree(block)))
    }),
    ("if (a) { b } else if (c) { d } else { e }", |behind| {
        let block = "BLOCK[{ EXPR_STMT[PATH_EXPR[e]] }]";
        let last = behind.replace('§', &if_tree('c', 'd', &else_tree(block)));
        if_tree('a', 'b', &else_tree(&last))
    }),
    ("if (a) { b } else c", |behind| {
        if_tree('a', 'b', &else_tree(&behind.replace('§', "PATH_EXPR[c]")))
    }),
    ("(if (a) { b } else { c })", |behind| {
        let block = "BLOCK[{ EXPR_STMT[PATH_EXPR[c]] }]";
        let whole = if_tree('a', 'b', &else_tree(block));
        behind.replace('§', &format!("PAREN_EXPR[( {whole} )]"))
    }),
    ("match (a) { 1 => b }", |behind| {
        let arm = "MATCH_ARM[LITERAL_PAT[1] => PATH_EXPR[b]]";
        behind.replace(
            '§',
            &format!("MATCH_EXPR[match ( PATH_EXPR[a] ) {{ {arm} }}]"),
        )
    }),
];

fn needs_an_else(start: usize) -> Diag {
    diag(
        S094 {
            fix: NoteId::LikeAnEmptyElse,
        },
        start..start + "if".len(),
        "if",
    )
}

/// What's wrong, if anything, with one of `values` with something behind it, in each place: its errors
/// aren't those that `expected` gives for where the value starts, or the tree of the whole text isn't the
/// one that it has around a name, with the value's in the name's place.
fn wrong_with(
    values: &[Value],
    expected: impl Fn(usize, &str) -> Vec<Diag>,
) -> (Vec<String>, usize) {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (entry, text, in_brackets) in VALUES {
        let start = text.find('§').expect("a place for the value");
        let around = check(entry, &text.replace('§', "v"));
        assert_eq!(around.diags, [], "{text:?}");
        let around = shape(&around.root());
        for (value, tree) in values {
            for (behind, tree_behind) in BEHIND {
                for line in LINES {
                    let starts_a_statement = line.contains('\n') && behind.starts_with(['[', '(']);
                    if starts_a_statement && !in_brackets {
                        continue;
                    }
                    all += 1;
                    let input = text.replace('§', &format!("{value}{line}{behind}"));
                    let checked = check(entry, &input);
                    let meant = around.replace("PATH_EXPR[v]", &tree(tree_behind));
                    if checked.found != expected(start, value) {
                        wrong.push(format!("{input:?}\n  {:?}", checked.found));
                    } else if shape(&checked.root()) != meant {
                        let read = shape(&checked.root());
                        wrong.push(format!("{input:?}\n  read  {read}\n  meant {meant}"));
                    }
                }
            }
        }
    }
    (wrong, all)
}

#[test]
fn an_if_without_its_else_is_one_error_wherever_something_stands_behind_it() {
    let (wrong, all) = wrong_with(&NO_ELSE, |start, value| {
        let last = value.rfind("if (").expect("an `if`");
        vec![needs_an_else(start + last)]
    });
    assert_none(&wrong, all);
}

/// An `if` with its `else`, one in parentheses, one whose last branch has no braces, and a `match`.
#[test]
fn a_whole_if_and_a_match_go_on_with_what_stands_behind_them() {
    let (wrong, all) = wrong_with(&WHOLE, |_, _| Vec::new());
    assert_none(&wrong, all);
}

/// A loop, or the braces of a block, that hold a call.
const FOR: &str = "for (T t of ts) { b() }";
const WHILE: &str = "while (a) { b() }";
const BLOCK: &str = "{ b() }";

/// Where neither a loop nor a block can stand, that's the one error, whatever stands behind it.
#[test]
fn a_loop_or_a_block_that_is_no_value_is_one_error_with_something_behind_it_too() {
    let mut wrong = Vec::new();
    let mut all = 0;
    for (entry, text, written, code) in [
        (
            Entry::Body,
            "match (s) { 1 => §; _ => 2 }",
            WHILE,
            Code::S146,
        ),
        (Entry::Body, "x = () => §\nend()\n", FOR, Code::S065),
        (Entry::Body, "x = () => §\nend()\n", WHILE, Code::S065),
        (Entry::Body, "g(§)\nend()\n", FOR, Code::S020),
        (Entry::Body, "g(§)\nend()\n", WHILE, Code::S020),
        (Entry::Body, "g(§)\nend()\n", BLOCK, Code::S020),
        (Entry::Body, "x = §\nend()\n", FOR, Code::S065),
        (Entry::Body, "x = §\nend()\n", WHILE, Code::S065),
        (Entry::Body, "x = §\nend()\n", BLOCK, Code::S020),
        (Entry::Body, "return §\n", FOR, Code::S065),
        (Entry::Body, "return §\n", WHILE, Code::S065),
        (Entry::Body, "return §\n", BLOCK, Code::S020),
        (Entry::Content, "<p>@{§}</p>", FOR, Code::S031),
        (Entry::Content, "<p>@{§}</p>", WHILE, Code::S031),
    ] {
        let alone = check(entry, &text.replace('§', written)).diags;
        assert_eq!(alone.len(), 1, "{written:?} in {text:?}: {alone:?}");
        assert_eq!(alone[0].code, code, "{written:?} in {text:?}");
        for (behind, _) in BEHIND
            .into_iter()
            .filter(|(behind, _)| !behind.contains('\n'))
        {
            all += 1;
            let input = text.replace('§', &format!("{written}{behind}"));
            let found = check(entry, &input).diags;
            if found != alone {
                wrong.push(format!("{input:?}\n  {found:?}\n  alone {alone:?}"));
            }
        }
    }
    assert_none(&wrong, all);
}

/// In a text's `@{ }`, the braces around a call are ones too many, as in Vue's `{{ b() }}`. With something
/// behind them they're read as a map, as they are everywhere else.
#[test]
fn a_call_in_braces_in_a_text_is_read_as_a_map_only_with_something_behind_it() {
    let alone = diag(
        S191::TwoPairs { value: "b()" },
        "<p>@{".len().."<p>@{{ b() }".len(),
        BLOCK,
    )
    .not_safe("b()");
    let input = format!("<p>@{{{BLOCK}}}</p>");
    assert_eq!(check(Entry::Content, &input).diags, [alone]);
    for (behind, _) in BEHIND {
        let as_a_map = diag(
            S020 {
                expected: NoteId::Quoted.with([":"]),
                found: NoteId::Quoted.with(["}"]),
                fix: NoteId::AddHere.with([NoteId::Quoted.with([":"])]),
            },
            "<p>@{{ b()".len().."<p>@{{ b()".len(),
            "",
        );
        let input = format!("<p>@{{{BLOCK}{behind}}}</p>");
        assert_eq!(check(Entry::Content, &input).diags, [as_a_map], "{input:?}");
    }
}

/// An arm's `for` and its block are statements, so what stands behind one is left over on its line, and is
/// no arm below it.
#[test]
fn nothing_goes_on_from_the_loop_or_the_block_of_an_arm() {
    let mut wrong = Vec::new();
    let mut all = 0;
    for written in [FOR, BLOCK, "{ b }"] {
        for (behind, _) in BEHIND
            .into_iter()
            .filter(|(behind, _)| !behind.contains('\n'))
        {
            let end = "match (s) {\n  1 => ".len() + written.len();
            let left_over = diag(
                S147 {
                    found: behind,
                    fix: NoteId::RemoveItOrPutAllInBraces,
                },
                end..end + behind.len(),
                behind,
            );
            let sign = if behind.starts_with("?.") {
                "?."
            } else {
                &behind[..1]
            };
            let below = end + "\n    ".len();
            let no_pattern = diag(
                S020 {
                    expected: NoteId::APattern,
                    found: NoteId::Quoted.with([sign]),
                    fix: NoteId::AddHere.with([NoteId::APattern]),
                },
                below..below + sign.len(),
                sign,
            );
            for (line, expected) in [("", left_over), ("\n    ", no_pattern)] {
                all += 1;
                let input =
                    format!("match (s) {{\n  1 => {written}{line}{behind}\n  _ => 2\n}}\nend()\n");
                let found = check(Entry::Body, &input).diags;
                if found != [expected] {
                    wrong.push(format!("{input:?}\n  {found:?}"));
                }
            }
        }
    }
    assert_none(&wrong, all);
}

/// Nor from the block of a lambda: a `.` there has no value, and what may start a statement does so on
/// a line of its own.
#[test]
fn nothing_goes_on_from_the_block_of_a_lambda() {
    let start = "x = () => { b() }".len();
    for line in ["", "\n"] {
        for behind in [".b()", "?.b"] {
            let input = format!("x = () => {{ b() }}{line}{behind}\nend()\n");
            let at = start + line.len();
            let expected = diag(S077 { found: behind }, at..at + behind.len(), behind);
            assert_eq!(check(Entry::Body, &input).diags, [expected], "{input:?}");
        }
    }
    for behind in ["[0]", "(1)"] {
        let input = format!("x = () => {{ b() }}\n{behind}\nend()\n");
        assert_eq!(check(Entry::Body, &input).diags, [], "{input:?}");
        let input = format!("x = () => {{ b() }}{behind}\nend()\n");
        let found = check(Entry::Body, &input).diags;
        assert_eq!(found.len(), 1, "{input:?}: {found:?}");
        assert_eq!(found[0].code, Code::S067, "{input:?}");
        assert_eq!(found[0].at, start..start + behind.len(), "{input:?}");
    }
}

/// One tree for each way that the parser goes on.
#[test]
fn the_trees_of_what_stands_behind_a_brace() {
    let input = "match (s) { 1=>if(a){\"\"}else if(b){\"\"}.b() }";
    let last_if = at(input, "if", 1).start;
    assert_parse(
        "call_behind_an_else_if_of_an_arm_with_no_else",
        Entry::Body,
        input,
        &[needs_an_else(last_if)],
    );
    let input = "x = match (s) {\n  1 => if (a) { b } else if (c) { d } else { e }\n    .trim()\n  _ => 2\n}\n";
    assert_parse(
        "call_below_a_whole_else_if_of_an_arm",
        Entry::Body,
        input,
        &[],
    );
    let input = "match (s) {\n  1 => for (T t of ts) { b() }.c()\n  2 => { b() }\n    .c()\n  _ => 2\n}\nend()\n";
    assert_parse(
        "calls_behind_the_statements_of_arms",
        Entry::Body,
        input,
        &[
            diag(
                S147 {
                    found: ".c()",
                    fix: NoteId::RemoveItOrPutAllInBraces,
                },
                at(input, ".c()", 0),
                ".c()",
            ),
            diag(
                S020 {
                    expected: NoteId::APattern,
                    found: NoteId::Quoted.with(["."]),
                    fix: NoteId::AddHere.with([NoteId::APattern]),
                },
                at(input, ".", 1),
                ".",
            ),
        ],
    );
}
