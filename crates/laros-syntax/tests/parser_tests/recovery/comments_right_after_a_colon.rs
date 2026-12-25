//! A `//` right after a name and its `:`. With "a space" or "the line's end behind that", it starts no
//! address, so it's the comment that it is with a space before it (Language specification → Lexical
//! structure → Comments, rule 4).

use std::ops::Range;

use laros_diagnostics::Code;

use super::mistakes;
use crate::reads_as::without_trivia;
use crate::{Diag, Entry, at, check, diag};

#[test]
fn a_comment_right_after_a_label_is_no_address() {
    for text in [
        "f(b:// c\n  1)\nz = 1\n",
        "f(b: // c\n  1)\nz = 1\n",
        "f(https:// c\n  1)\nz = 1\n",
        "x = Todo {\n  b:// c\n  1\n}\nz = 1\n",
        "x = { \"b\":// c\n  1 }\nz = 1\n",
        "x = b// c\nz = 1\n",
    ] {
        let expected = diag(
            Code::S003,
            at(text, "// c", 0),
            "// c",
            "`//` doesn't start a comment. A comment is written <!-- -->, in code, markup and styles alike",
            "Put the text between <!-- and -->. `laros fix` does this.",
        )
        .safe("<!-- c -->");
        let checked = check(Entry::Body, text);
        assert_eq!(checked.diags, [expected], "{text:?}");
        let meant = check(Entry::Body, &text.replace("// c", "<!-- c -->"));
        assert_eq!(meant.diags, [], "{text:?}");
        assert_eq!(
            without_trivia(&checked.root()),
            without_trivia(&meant.root()),
            "{text:?}"
        );
    }
}

/// `error`, in the text without the space at `space`.
fn without_the_space(error: Diag, space: usize) -> Diag {
    let place = |offset: usize| {
        if offset > space { offset - 1 } else { offset }
    };
    let moved = |range: Range<usize>| place(range.start)..place(range.end);
    Diag {
        at: moved(error.at),
        over: error.over.map(moved),
        ..error
    }
}

/// `https://` that's still being typed: the errors are those of `https: //`.
#[test]
fn an_address_with_nothing_behind_its_slashes_is_a_comment() {
    for text in [
        "f(https:§//\n  1)\nz = 1\n",
        "f(https:§//  \n  1)\nz = 1\n",
        "f(https:§//\r\n  1)\r\nz = 1\r\n",
        "x = https:§//\nz = 1\n",
        "x = https:§// example.com/a\nz = 1\n",
        "x = https:§//",
        "x = [\"b\", https:§//\n]\nz = 1\n",
    ] {
        let space = text.find('§').expect("a place for the space");
        let spaced = check(Entry::Body, &text.replace('§', " "));
        let as_without_it = |errors: &[Diag]| -> Vec<Diag> {
            let errors = errors.iter().cloned();
            errors
                .map(|error| without_the_space(error, space))
                .collect()
        };
        let expected = as_without_it(&mistakes(&spaced));
        let comments = expected
            .iter()
            .filter(|error| error.code == Code::S003 && error.at.start == space)
            .count();
        assert_eq!(comments, 1, "{text:?}\n{expected:?}");
        let checked = check(Entry::Body, &text.replace('§', ""));
        assert_eq!(mistakes(&checked), expected, "{text:?}");
        assert_eq!(checked.diags, as_without_it(&spaced.diags), "{text:?}");
        assert_eq!(
            without_trivia(&checked.root()),
            without_trivia(&spaced.root()),
            "{text:?}"
        );
    }
}
