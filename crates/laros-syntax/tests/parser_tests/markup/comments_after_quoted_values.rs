//! A comment straight after the `"` that closes an attribute's value. "A comment counts as a space, or
//! as a line break when it spans lines, so it can stand … between a tag's attributes" (Language
//! specification → Lexical structure → Comments, rule 1), and white space after the `"` is what tells
//! that it closes a value that ends in `=` or on a later line (Markup → Attributes). So the tag reads
//! as it does with a space there.

use crate::around::assert_none;
use crate::reads_as::without_trivia;
use crate::{Entry, check};

/// Values that are told from ones left open by what stands after their `"`, and two that aren't.
const VALUES: [&str; 8] = [
    "/s?q=", "a=", "a @{b}=", "a\n  b", "a\n  b=", "\n", "a", "a @{b}",
];

const COMMENTS: [&str; 7] = [
    "<!-- c -->",
    "<!-- c -->\n  ",
    "<!--\n  c\n-->",
    "<!-- a --><!-- b -->",
    "<!-- a <!-- b --> c -->",
    // What a comment holds is no attribute, no quote and no end of the tag.
    "<!-- id=\"d\" /> -->",
    "<!-- it's 5\" > -->",
];

/// Tags with `§` for the value and `¶` for what stands after its `"`.
const TAGS: [(Entry, &str); 6] = [
    (Entry::Content, "<a href=\"§\"¶id=\"b\">x</a>\n<i>z</i>\n"),
    (Entry::Content, "<a href=\"§\"¶ id=\"b\">x</a>\n<i>z</i>\n"),
    (Entry::Content, "<a href=\"§\"¶>x</a>\n<i>z</i>\n"),
    (Entry::Content, "<img src=\"§\"¶/>\n<i>z</i>\n"),
    (
        Entry::File,
        "component C() {\n  <a href=\"§\"¶title=\"§\"¶open>x</a>\n  <i>z</i>\n}\nrecord R { string s }\n",
    ),
    (Entry::Body, "x = <a href=\"§\"¶id=@{b}>x</a>\ny = 1\n"),
];

#[test]
fn a_comment_straight_after_a_quoted_value_reads_as_a_space() {
    let mut wrong = Vec::new();
    for (entry, tag) in TAGS {
        for value in VALUES {
            let with = |after: &str| tag.replace('§', value).replace('¶', after);
            let spaced = check(entry, &with(" "));
            assert_eq!(spaced.diags, [], "{value:?} in {tag:?}");
            let meant = without_trivia(&spaced.root());
            for comment in COMMENTS {
                let input = with(comment);
                let checked = check(entry, &input);
                if !checked.diags.is_empty() || without_trivia(&checked.root()) != meant {
                    wrong.push(format!("{input:?}\n  {:?}", checked.diags));
                }
            }
        }
    }
    assert_none(&wrong, TAGS.len() * VALUES.len() * COMMENTS.len());
}
