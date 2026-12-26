//! `//` and `/* */` "are comments nowhere: in code and in a `style` block, each is a compile error,
//! and `laros fix` turns it into `<!-- -->`" (Language specification → Lexical structure → Comments,
//! rule 4). So each is that one error wherever `<!-- -->` may stand, and the rest is read as it is
//! around `<!-- -->`, whatever the comment says: an address in it is no error of its own.

use crate::around::assert_none;
use crate::reads_as::without_trivia;
use crate::{Entry, check, mended_comment};

/// Texts with `§` for a comment at a line's end, one for each kind of place.
const PLACES: [(Entry, &str); 9] = [
    (Entry::Body, "§\nx = a + §\n  b\ny = 2 §\n"),
    (Entry::Body, "x = [1, §\n  2]\n"),
    (Entry::Body, "x = match (a) {\n  1 => 2 §\n  _ => 3\n}\n"),
    (Entry::Body, "f(() => { §\n  a()\n})\n"),
    (Entry::File, "§\nrecord R {\n  string s §\n  number n\n}\n"),
    (Entry::File, "component C() {\n  §\n  <p>x</p>\n}\n"),
    (
        Entry::File,
        "component C() {\n  <p>x</p>\n  style {\n    §\n    p { color: red; }\n  }\n}\n",
    ),
    (Entry::Content, "<p\n  §\n  class=\"a\">x</p>\n"),
    (Entry::Content, "<p>@{a §\n}</p>\n"),
];

const WORDS: [&str; 3] = ["a comment", "see https://example.com/a, b", "f(\"a\") }"];

#[test]
fn a_javascript_comment_is_one_error_in_every_place_of_a_comment() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (entry, text) in PLACES {
        for words in WORDS {
            let right = format!("<!-- {words} -->");
            let meant = check(entry, &text.replace('§', &right));
            assert_eq!(meant.diags, [], "{words:?} in {text:?}");
            for comment in [format!("// {words}"), format!("/* {words} */")] {
                all += 1;
                let input = text.replace('§', &comment);
                let expected: Vec<_> = input
                    .match_indices(&comment)
                    .map(|(start, _)| mended_comment(start, &comment, &right))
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
