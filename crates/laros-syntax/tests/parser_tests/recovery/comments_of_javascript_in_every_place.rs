//! `//` and `/* */` "are comments nowhere: in code and in a `style` block, each is a compile error,
//! and `laros fix` turns it into `<!-- -->`" (Language specification → Lexical structure → Comments,
//! rule 4). So each is that one error wherever `<!-- -->` may stand, and the rest is read as it is
//! around `<!-- -->`, whatever the comment says: an address in it is no error of its own.

use laros_diagnostics::Code;

use crate::around::assert_none;
use crate::reads_as::without_trivia;
use crate::{Entry, check, diag};

/// Texts with `§` for a comment at a line's end.
const PLACES: [(Entry, &str); 26] = [
    (Entry::Body, "§\nx = 1\n"),
    (Entry::Body, "x = 1 §\ny = 2\n"),
    (Entry::Body, "x = 1\n§"),
    (Entry::Body, "x = a + §\n  b\n"),
    (Entry::Body, "f(1, §\n  2)\n"),
    (Entry::Body, "x = [1, §\n  2]\n"),
    (Entry::Body, "x = { \"a\": 1, §\n  \"b\": 2 }\n"),
    (Entry::Body, "x = Todo {\n  a: 1 §\n  b: 2\n}\n"),
    (Entry::Body, "if (a) { §\n  f()\n}\n"),
    (Entry::Body, "x = match (a) {\n  1 => 2 §\n  _ => 3\n}\n"),
    (Entry::Body, "f(() => { §\n  a()\n})\n"),
    (Entry::MatchArms, "§\n1 => 2\n_ => 3\n"),
    (Entry::Config, "§\ntarget: Node() §\n"),
    (Entry::File, "§\nrecord R { string s }\n"),
    (Entry::File, "record R { string s } §\nnumber n = 1\n"),
    (Entry::File, "record R {\n  string s §\n  number n\n}\n"),
    (
        Entry::File,
        "store S {\n  §\n  mut number n = 1 §\n  mut string s = \"\"\n}\n",
    ),
    (
        Entry::File,
        "function void f(number a, §\n  number b) { }\n",
    ),
    (Entry::File, "component C() {\n  §\n  <p>x</p>\n}\n"),
    (Entry::File, "component C() {\n  <p>x</p>\n  §\n}\n"),
    (
        Entry::File,
        "component C() {\n  <p>x</p>\n  style {\n    §\n    p { color: red; }\n  }\n}\n",
    ),
    (
        Entry::File,
        "component C() {\n  <p>x</p>\n  style {\n    p {\n      color: red; §\n      top: 0;\n    }\n  }\n}\n",
    ),
    (Entry::Content, "<p\n  §\n  class=\"a\">x</p>\n"),
    (Entry::Content, "<p class=\"a\" §\n>x</p>\n"),
    (Entry::Content, "<p>@{a §\n}</p>\n"),
    (Entry::Content, "@if (a §\n) { <p>x</p> }\n"),
];

const WORDS: [&str; 5] = [
    "a comment",
    "https://example.com/a",
    "see https://example.com/a, b",
    "a:// b",
    "f(\"a\") }",
];

#[test]
fn a_javascript_comment_is_one_error_in_every_place_of_a_comment() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (entry, text) in PLACES {
        for words in WORDS {
            let right = format!("<!-- {words} -->");
            let meant = check(entry, &text.replace('§', &right));
            assert_eq!(meant.diags, [], "{words:?} in {text:?}");
            for (sign, comment) in [
                ("//", format!("// {words}")),
                ("/*", format!("/* {words} */")),
            ] {
                all += 1;
                let input = text.replace('§', &comment);
                let expected: Vec<_> = input
                    .match_indices(&comment)
                    .map(|(start, _)| {
                        diag(
                            Code::S003,
                            start..start + comment.len(),
                            &comment,
                            &format!(
                                "`{sign}` doesn't start a comment. A comment is written <!-- -->, \
                                 in code, markup and styles alike"
                            ),
                            "Put the text between <!-- and -->. `laros fix` does this.",
                        )
                        .safe(&right)
                    })
                    .collect();
                let checked = check(entry, &input);
                let same = without_trivia(&checked.root()) == without_trivia(&meant.root());
                if checked.diags != expected || !same {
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
