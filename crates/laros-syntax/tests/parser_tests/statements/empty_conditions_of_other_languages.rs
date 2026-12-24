//! An empty condition behind a word of another language, `unless () { … }`, is a mistake of its own: "The
//! advice … shows `…` for one that has another mistake, which keeps its own error" (Language specification
//! → Statements → Statements of other languages). So the advice names nothing that the file doesn't have.

use laros_diagnostics::Code;

use super::conditions_in_the_advice::{IFS_AND_LOOPS, OTHERS};
use crate::around::assert_none;
use crate::{Diag, Entry, check, diag};

/// The error at the `)` of a header with nothing in it, where Laros has `word`.
fn nothing_between(close: usize, word: &str) -> Diag {
    let (code, tested, like) = match word {
        "match" | "@match" => (Code::S087, "value", "status"),
        _ => (Code::S066, "condition", "done"),
    };
    diag(
        code,
        close..close + 1,
        ")",
        &format!("a value is missing: `{word}` tests a {tested}, and there's none here"),
        &format!("Write the {tested} between the parentheses, like `{word} ({like})`."),
    )
}

#[test]
fn an_empty_condition_is_dots_in_the_advice_and_keeps_its_own_error() {
    let mut wrong = Vec::new();
    for statement in IFS_AND_LOOPS.iter().chain(&OTHERS) {
        let word = ["while", "match", "@if", "@match"]
            .into_iter()
            .find(|word| statement.right.starts_with(word));
        let dots = if statement.opposite { "!(…)" } else { "…" };
        for empty in ["", " "] {
            let (entry, text) = statement.place;
            let written = statement.written.replace('§', empty);
            let input = text.replace('§', &written);
            let start = text.find('§').expect("a place for the statement");
            let open = statement.written.find("(§)").expect("its parentheses");
            let close = start + open + 1 + empty.len();
            let expected = [
                statement.error(start, dots),
                nothing_between(close, word.unwrap_or("if")),
            ];
            let diags = check(entry, &input).diags;
            if diags != expected {
                wrong.push(format!("{input:?}\n  {diags:?}"));
            }
        }
    }
    assert_none(&wrong, (IFS_AND_LOOPS.len() + OTHERS.len()) * 2);
}

/// `else ()` lacks its `if` and its condition.
#[test]
fn an_else_with_empty_parentheses_and_a_block_is_dots_in_the_advice_too() {
    let mut wrong = Vec::new();
    let texts = [
        "if (a) { g() } else () { h() }\nz = 1\n",
        "if (a) { g() } else () { h() } else { i() }\nz = 1\n",
        "if (a) { g() } else ()\n{ h() }\nz = 1\n",
    ];
    for text in texts {
        let open = text.find("()").expect("the empty parentheses");
        let open = open + text[open + 1..].find("()").expect("the ones of the `else`") + 1;
        let expected = [
            diag(
                Code::S020,
                open..open + 1,
                "(",
                "expected `if`, found `(`",
                "Write `else if (…) { … }`.",
            ),
            nothing_between(open + 1, "if"),
        ];
        let diags = check(Entry::Body, text).diags;
        if diags != expected {
            wrong.push(format!("{text:?}\n  {diags:?}"));
        }
    }
    assert_none(&wrong, texts.len());
}
