//! An empty condition behind a word of another language, `unless () { … }`, is a mistake of its own beside the
//! word's (Language specification → Statements → Statements of other languages).

use laros_diagnostics::{
    NoteId,
    messages::{S020, S065},
};

use crate::around::assert_none;
use crate::{Entry, check, diag};

/// `else ()` lacks its `if` and its condition, and the `if` comes first.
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
        let found = [
            diag(
                S020::WithAdvice {
                    expected: NoteId::Quoted.with(["if"]),
                    found: NoteId::Quoted.with(["("]),
                    fix: NoteId::WriteIt.with(["else if (…) { … }"]),
                },
                open..open + 1,
                "(",
            ),
            diag(
                S065::Test {
                    word: "if",
                    example: "if (count > 1)",
                },
                21..21,
                "",
            ),
        ];
        let checked = check(Entry::Body, text);
        if checked.found != found || checked.diags != found[..1] {
            wrong.push(format!("{text:?}\n  {:?}", checked.found));
        }
    }
    assert_none(&wrong, texts.len());
}
