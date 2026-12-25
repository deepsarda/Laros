//! "A bare `{` or `}` in text is an error, since visitors would see it: a value goes in `@{name}`. For
//! a brace that's meant to be seen, write `\{` or `\}`" (Language specification → Markup → Text,
//! rule 1). Somebody who comes from React, Vue or Svelte writes the braces alone, and without the
//! error the page would show them to its visitors.
//!
//! Each text here is tried in every place where a page can show text, and with it the text that's
//! right instead. A text that only looks like such a mistake has no error ([`correct`]).

use std::ops::Range;

use laros_diagnostics::Code;
use laros_syntax::{SyntaxElement, SyntaxKind, SyntaxNode};

use crate::around::assert_none;
use crate::recovery::{mistakes, one_for_each_line};
use crate::value_signs::Sentence;
use crate::{Diag, Entry, check, diag};

mod attribute_values;
mod beside_other_mistakes;
mod correct;
mod every_short_text;
mod keywords_without_their_at;
mod other_frameworks;
mod values;
mod values_in_other_quotes;

/// Where a page can show text, with `§` for it.
pub(crate) const PLACES: [(Entry, &str); 16] = [
    (Entry::Content, "<p>§</p>\n<i>z</i>\n"),
    (Entry::Content, "<p>Hello, § and more</p>\n<i>z</i>\n"),
    (Entry::Content, "<p>@{a} § @{b}</p>\n<i>z</i>\n"),
    (Entry::Content, "<div><b>a</b>§<b>c</b></div>\n<i>z</i>\n"),
    (
        Entry::Content,
        "<div>\n  <b>a</b>\n  §\n  <b>c</b>\n</div>\n<i>z</i>\n",
    ),
    (Entry::Content, "<div>\r\n  words\r\n  §\r\n</div>\r\n"),
    (Entry::Content, "<pre>\n§\n</pre>\n<i>z</i>\n"),
    (Entry::Content, "<!-- a { b --><p>§</p><!-- c } -->\n"),
    (Entry::Content, "<div>@if (c) { <b>a</b> } then §</div>\n"),
    (
        Entry::Content,
        "<ul>@for (string t of ts; key t) { <li>§</li> }</ul>\n<i>z</i>\n",
    ),
    (
        Entry::Content,
        "<div>@match (s) { A => <p>§</p>; _ => <b>a</b> }</div>\n<i>z</i>\n",
    ),
    (
        Entry::Content,
        "<Rows row=@{(Row r) => <li>§</li>} />\n<i>z</i>\n",
    ),
    (
        Entry::File,
        "component C(boolean c) {\n  if (c) { <p>§</p> } else { <b>a</b> }\n  <i>z</i>\n}\nrecord Below { string s }\n",
    ),
    (
        Entry::File,
        "page P() {\n  <div>@if (c) { <p>§</p> } else { <b>a</b> }</div>\n}\nrecord Below { string s }\n",
    ),
    (
        Entry::File,
        "layout L(Markup children) {\n  <Boundary>\n    @{children}\n    @catch (err, ctx) { <p>§</p> }\n  </Boundary>\n}\nrecord Below { string s }\n",
    ),
    (Entry::Body, "Markup m = <p>§</p>\nnumber n = 1\n"),
];

/// One text of a page, and what it should have been.
struct Row {
    /// The text, with each of its mistakes between `«` and `»`.
    marked: &'static str,
    /// What the quick fix of each mistake writes over it, if it has one.
    writes: &'static [Option<&'static str>],
    /// The text that's right instead. Where every mistake has a quick fix, it's what they give.
    right: &'static str,
    /// The keyword with a `\@` that the braces stand behind, if there's one.
    behind: Option<&'static str>,
}

/// A text, what the quick fix of each of its mistakes writes, and what's right instead.
const fn fixed(
    marked: &'static str,
    writes: &'static [Option<&'static str>],
    right: &'static str,
) -> Row {
    Row {
        marked,
        writes,
        right,
        behind: None,
    }
}

/// A text with one mistake that has no quick fix: what's in its braces is for the writer to say.
const fn told(marked: &'static str, right: &'static str) -> Row {
    Row {
        marked,
        writes: &[None],
        right,
        behind: None,
    }
}

/// A text where a keyword is written to be seen, as in `\@if`, and the braces behind it aren't.
const fn behind(keyword: &'static str, marked: &'static str, right: &'static str) -> Row {
    Row {
        marked,
        writes: &[None],
        right,
        behind: Some(keyword),
    }
}

/// Asserts that exactly the mistakes of each of `rows` are found in each place, that each line shows the
/// first of its own, that the page around it is read as it is around the right text, and that this one
/// has no error.
#[track_caller]
fn assert_in_every_place(rows: &[Row]) {
    let mut wrong = Vec::new();
    for place in PLACES {
        for row in rows {
            wrong.extend(row.differs(place));
        }
    }
    assert_none(&wrong, PLACES.len() * rows.len());
}

impl Row {
    fn differs(&self, (entry, page): (Entry, &str)) -> Option<String> {
        let start = page.find('§').expect("a place for the text");
        let (text, marks) = unmark(self.marked);
        assert_eq!(marks.len(), self.writes.len(), "{}", self.marked);
        let input = page.replace('§', &text);
        let expected: Vec<Diag> = marks
            .iter()
            .zip(self.writes)
            .map(|(mark, writes)| {
                let mark = start + mark.start..start + mark.end;
                let error = match self.behind {
                    Some(keyword) => bare_behind(keyword, mark),
                    None => bare(&input, mark),
                };
                match writes {
                    Some(writes) => error.not_safe(writes),
                    None => error,
                }
            })
            .collect();
        if let Some(fixed) = self.with_every_quick_fix(&text, &marks) {
            assert_eq!(fixed, self.right, "the quick fixes of {text:?}");
        }
        let checked = check(entry, &input);
        let meant = check(entry, &page.replace('§', self.right));
        let same = around(&checked.root(), &(start..start + text.len()))
            == around(&meant.root(), &(start..start + self.right.len()));
        let shown = one_for_each_line(&input, expected.clone());
        let are_right = mistakes(&checked) == expected && checked.diags == shown;
        if are_right && meant.diags.is_empty() && same {
            return None;
        }
        let tree = if same {
            ""
        } else {
            "\n  another tree around it"
        };
        Some(format!(
            "{input:?}{tree}\n  found {:?}\n  not {expected:?}\n  shown {:?}\n  and with {:?} instead: \
             {:?}",
            mistakes(&checked),
            checked.diags,
            self.right,
            meant.diags
        ))
    }

    /// The text once each of its quick fixes is made, if every mistake has one.
    fn with_every_quick_fix(&self, text: &str, marks: &[Range<usize>]) -> Option<String> {
        let mut fixed = text.to_owned();
        for (mark, writes) in marks.iter().zip(self.writes).rev() {
            fixed.replace_range(mark.clone(), (*writes)?);
        }
        Some(fixed)
    }
}

/// The error at `at`: at `if`, `for` or `match`, that the word needs its `@`, at a `${`, that a value has
/// another sign, and at a brace, that the page shows it.
pub(crate) fn bare(input: &str, at: Range<usize>) -> Diag {
    let text = &input[at.clone()];
    if text.starts_with(char::is_alphabetic) {
        return diag(
            Code::S192,
            at,
            text,
            &format!("`{text}` in page text needs an @"),
            &format!("Write @{text} (…) {{ … }}."),
        );
    }
    if text == "${" {
        let sentence = if input[..at.start].ends_with('\\') {
            Sentence::DollarSignBehindABackslash
        } else {
            Sentence::DollarSign
        };
        return sentence.at(at.start);
    }
    let brace = if text == "}" { "\\}" } else { "\\{" };
    diag(
        Code::S191,
        at,
        text,
        "braces in page text show up on the page as written",
        &format!("Write @{{name}} for a value, or {brace} for a real brace."),
    )
}

/// The error of the `{` at `at`, which stands behind a `\@` and the word `keyword`.
fn bare_behind(keyword: &str, at: Range<usize>) -> Diag {
    diag(
        Code::S191,
        at,
        "{",
        &format!("Behind `\\@{keyword}`, the braces need a `\\` too"),
        "Put one in front of each: `\\{` and `\\}`.",
    )
}

/// `marked` without its marks, and what each of them holds, in order.
pub(crate) fn unmark(marked: &str) -> (String, Vec<Range<usize>>) {
    let mut text = String::new();
    let mut marks = Vec::new();
    for (nth, piece) in marked.split(['«', '»']).enumerate() {
        let start = text.len();
        text.push_str(piece);
        if nth % 2 == 1 {
            marks.push(start..text.len());
        }
    }
    (text, marks)
}

/// Every node and token of the tree that isn't inside `hole`, one line each, but for the words of the
/// page that go on into it.
fn around(root: &SyntaxNode, hole: &Range<usize>) -> Vec<String> {
    root.descendants_with_tokens()
        .filter_map(|element| {
            let range = element.text_range();
            let (start, end) = (usize::from(range.start()), usize::from(range.end()));
            if hole.start <= start && end <= hole.end {
                return None;
            }
            match element {
                SyntaxElement::Node(node) => {
                    let depth = node.ancestors().count();
                    Some(format!("{:depth$}{:?}", "", node.kind()))
                }
                SyntaxElement::Token(token) => {
                    let goes_on = start <= hole.end && hole.start <= end;
                    let is_word = token.kind() == SyntaxKind::MARKUP_TEXT;
                    (!token.kind().is_trivia() && !(is_word && goes_on))
                        .then(|| format!("{:?}", token.text()))
                }
            }
        })
        .collect()
}
