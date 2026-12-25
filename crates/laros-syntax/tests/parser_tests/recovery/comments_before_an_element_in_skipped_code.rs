//! A `//` or a `/* */` before an element, in code that an error skips. "In code … each is a compile
//! error, and `laros fix` turns it into `<!-- -->`" (Language specification → Lexical structure →
//! Comments, rule 4), there too. A `>` in the comment ends no tag, since none is open before the
//! element's `<`, so the error is over the whole comment and its fix writes the `-->` behind it.

use laros_diagnostics::Code;

use super::{mistakes, one_for_each_line};
use crate::around::assert_none;
use crate::reads_as::without_trivia;
use crate::{Diag, Entry, check, diag};

/// Code with one mistake before the `§`, where a comment and an element stand.
const SKIPPED: [&str; 5] = [
    "x = f(a b §, 2)\ny = 1\n",
    "x = f(a b ?? §, 2)\ny = 1\n",
    "x = f(a b, [§])\ny = 1\n",
    "x = [a b §]\ny = 1\n",
    "f(a if (c) § else 1, 2)\ny = 1\n",
];

const WORDS: [&str; 8] = [
    "c",
    "c > d",
    "c /> d",
    "c </i> d",
    "<b c",
    "it's > b",
    "c \"} > d",
    "http://x > y",
];

/// The errors of `meant`, whose comment `right` at byte `start` is `written` in `input`.
pub(super) fn moved(
    meant: Vec<Diag>,
    start: usize,
    (right, written): (&str, &str),
    input: &str,
) -> Vec<Diag> {
    let place = |at: usize| {
        if at <= start {
            at
        } else {
            at + written.len() - right.len()
        }
    };
    let moved = meant.into_iter().map(|error| {
        let at = place(error.at.start)..place(error.at.end);
        let over = error.over.as_ref();
        Diag {
            text: input[at.clone()].to_owned(),
            over: over.map(|over| place(over.start)..place(over.end)),
            at,
            ..error
        }
    });
    moved.collect()
}

#[test]
fn a_javascript_comment_before_an_element_in_skipped_code_is_an_error_over_all_of_it() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for code in SKIPPED {
        let start = code.find('§').expect("a place for the element");
        for words in WORDS {
            for (sign, end, gap) in [
                ("//", "", "\n  "),
                ("/*", " */", "\n  "),
                ("/*", " */", " "),
            ] {
                all += 1;
                let written = format!("{sign} {words}{end}");
                let right = format!("<!-- {words} -->");
                let with = |comment: &str| code.replace('§', &format!("{comment}{gap}<i>w</i>"));
                let (input, meant) = (with(&written), check(Entry::Body, &with(&right)));
                assert_eq!(mistakes(&meant).len(), 1, "{right:?} in {code:?}");
                let mut expected = moved(mistakes(&meant), start, (&right, &written), &input);
                expected.push(
                    diag(
                        Code::S003,
                        start..start + written.len(),
                        &written,
                        &format!(
                            "`{sign}` doesn't start a comment. A comment is written <!-- -->, \
                             in code, markup and styles alike"
                        ),
                        "Put the text between <!-- and -->. `laros fix` does this.",
                    )
                    .safe(&right),
                );
                expected.sort_by_key(|error| error.at.start);
                let checked = check(Entry::Body, &input);
                let same = without_trivia(&checked.root()) == without_trivia(&meant.root());
                let to_show = one_for_each_line(&input, expected.clone());
                if mistakes(&checked) != expected || checked.diags != to_show || !same {
                    wrong.push(format!(
                        "{input:?}, same tree: {same}\n  found {:?}\n  meant {expected:?}\n  \
                         shown {:?}",
                        mistakes(&checked),
                        checked.diags
                    ));
                }
            }
        }
    }
    assert_none(&wrong, all);
}
