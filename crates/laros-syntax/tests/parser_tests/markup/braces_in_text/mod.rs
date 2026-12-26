//! "A bare `{` or `}` in text is an error, since visitors would see it: a value goes in `@{name}`. For
//! a brace that's meant to be seen, write `\{` or `\}`" (Language specification → Markup → Text,
//! rule 1). Somebody who comes from React, Vue or Svelte writes the braces alone, and without the
//! error the page would show them to its visitors.
//!
//! Each text here is tried in every place where a page can show text, and with it the text that's
//! right instead. A text that only looks like such a mistake has no error ([`correct`]). What another
//! language writes in braces has a row of its own in the table of words ([`other_frameworks`]).

use std::ops::Range;

use laros_diagnostics::messages::{S191, S192};
use laros_diagnostics::{Message, words};
use laros_syntax::{SyntaxElement, SyntaxKind, SyntaxNode};

use crate::around::assert_none;
use crate::recovery::{mistakes, one_for_each_line};
use crate::value_signs::Sentence;
use crate::{Diag, Entry, check, diag};

mod attribute_values;
mod beside_other_mistakes;
mod blocks_of_svelte;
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
    /// What the quick fix of each mistake writes over it, if it has one. That of a word without its `@`
    /// and of a `}` alone is the same everywhere, so it isn't repeated here (see [`bare`]).
    writes: &'static [Option<&'static str>],
    /// The text that's right instead. Where every mistake has a quick fix, it's what they give.
    right: &'static str,
    /// The rows of the table of words that the mistakes have, in order. Each such mistake is marked over
    /// all of its braces.
    rows: &'static [&'static str],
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
        rows: &[],
        behind: None,
    }
}

/// A text with one mistake. What's in its braces is for the writer to say.
const fn told(marked: &'static str, right: &'static str) -> Row {
    fixed(marked, &[None], right)
}

/// A text with one mistake, which is the form of another language that has the row `row`, and no quick fix.
const fn form(row: &'static [&'static str; 1], marked: &'static str, right: &'static str) -> Row {
    forms(row, marked, &[None], right)
}

/// A text with forms of other languages, whose rows are `rows`, and maybe other mistakes beside them.
const fn forms(
    rows: &'static [&'static str],
    marked: &'static str,
    writes: &'static [Option<&'static str>],
    right: &'static str,
) -> Row {
    Row {
        marked,
        writes,
        right,
        rows,
        behind: None,
    }
}

/// A text where a keyword is written to be seen, as in `\@if`, and the braces behind it, up to the text's end,
/// aren't. The quick fix of these writes a `\` in front of both.
const fn behind(keyword: &'static str, marked: &'static str, right: &'static str) -> Row {
    Row {
        behind: Some(keyword),
        ..told(marked, right)
    }
}

/// Asserts that exactly the mistakes of each of `rows` are found in each place, that each line shows the
/// first of its own, that the page around it is read as it is around the right text, and that this one
/// has no error.
#[track_caller]
fn assert_in_every_place(rows: &[Row]) {
    assert_in(&PLACES, rows);
}

/// [`assert_in_every_place`] for texts whose first word is a keyword: only where that starts a line, or stands
/// straight behind a tag.
#[track_caller]
fn assert_where_a_keyword_can_stand(rows: &[Row]) {
    let is_first = |(_, page): &(Entry, &str)| {
        let (before, _) = page.split_once('§').expect("a place for the text");
        before.ends_with('>') || before.trim_end_matches(' ').ends_with('\n')
    };
    let places: Vec<_> = PLACES.into_iter().filter(is_first).collect();
    assert_in(&places, rows);
}

#[track_caller]
fn assert_in(places: &[(Entry, &str)], rows: &[Row]) {
    let mut wrong = Vec::new();
    for &place in places {
        for row in rows {
            wrong.extend(row.differs(place));
        }
    }
    assert_none(&wrong, places.len() * rows.len());
}

impl Row {
    fn differs(&self, (entry, page): (Entry, &str)) -> Option<String> {
        let start = page.find('§').expect("a place for the text");
        let (text, marks) = unmark(self.marked);
        assert_eq!(marks.len(), self.writes.len(), "{}", self.marked);
        let input = page.replace('§', &text);
        let mut rows = self.rows.iter();
        let expected: Vec<Diag> = marks
            .iter()
            .zip(self.writes)
            .map(|(mark, writes)| {
                let written = &text[mark.clone()];
                let mark = start + mark.start..start + mark.end;
                if is_a_form(written) {
                    let row = rows.next().expect("a row for each form");
                    let error = borrowed(row, &input, mark);
                    return match writes {
                        Some(writes) => error.safe(writes),
                        None => error,
                    };
                }
                if let Some(keyword) = self.behind {
                    let braces = mark.start..start + text.len();
                    let as_text = &self.right[mark.start - start..];
                    return bare_behind(keyword, mark).safe_over(braces, as_text);
                }
                let error = bare(&input, mark);
                match writes {
                    Some(writes) => error.not_safe(writes),
                    None => error,
                }
            })
            .collect();
        assert_eq!(rows.next(), None, "a row with no mark in {}", self.marked);
        if let Some(fixed) = with_every_quick_fix(&text, &marks, &expected) {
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
}

/// `text` once the quick fix of each of its `mistakes` is made at its mark, if they all have one.
fn with_every_quick_fix(text: &str, marks: &[Range<usize>], mistakes: &[Diag]) -> Option<String> {
    let mut fixed = text.to_owned();
    for (mark, mistake) in marks.iter().zip(mistakes).rev() {
        // That of the braces behind a `\@if` is over both, up to the text's end.
        let over = match &mistake.over {
            Some(over) => mark.start..mark.start + over.len(),
            None => mark.clone(),
        };
        fixed.replace_range(over, mistake.written()?);
    }
    Some(fixed)
}

/// Whether the marked text `marked` is a whole form of another language, and not a brace, a name in braces,
/// a sign or a word.
fn is_a_form(marked: &str) -> bool {
    let is_in_path = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '.');
    marked.starts_with('{') && marked.len() > 1 && !name_in(marked).chars().all(is_in_path)
}

/// What stands in the one or two pairs of `braces`.
fn name_in(braces: &str) -> &str {
    braces.trim_matches(['{', '}', ' ', '\t'])
}

/// The error over `at`, a form of another language in braces, whose row in the table of words is `row`.
pub(crate) fn borrowed(row: &str, input: &str, at: Range<usize>) -> Diag {
    let id = words::row(row, words::Place::PageText).unwrap_or_else(|| panic!("no row for {row}"));
    let written = &input[at.clone()];
    diag(Message::of_word(id, row), at, written)
}

/// The error at `at`: at `if`, `for` or `match`, that the word needs its `@`, at a `${`, that a value has
/// another sign, and at braces, that the page shows them. Their name's `@` is for the caller to add.
pub(crate) fn bare(input: &str, at: Range<usize>) -> Diag {
    let text = &input[at.clone()];
    if text.starts_with(char::is_alphabetic) {
        return diag(S192 { word: text }, at, text).not_safe(&format!("@{text}"));
    }
    if text == "${" {
        let sentence = if input[..at.start].ends_with('\\') {
            Sentence::DollarSignBehindABackslash
        } else {
            Sentence::DollarSign
        };
        return sentence.at(at.start);
    }
    match text {
        "{" => diag(S191::AnythingElse {}, at, text),
        // "If it's left over, take it out" comes first.
        "}" => diag(S191::ClosingBrace {}, at, text).not_safe(""),
        _ => {
            let name = name_in(text);
            diag(S191::Name { name }, at, text)
        }
    }
}

/// The error of the `{` at `at`, which stands behind a `\@` and the word `keyword`.
fn bare_behind(keyword: &str, at: Range<usize>) -> Diag {
    diag(S191::BehindAnEscapedWord { word: keyword }, at, "{")
}

/// `marked` without its marks, and what each of them holds, in the order that they start in. One may stand
/// in another.
pub(crate) fn unmark(marked: &str) -> (String, Vec<Range<usize>>) {
    let mut text = String::new();
    let mut marks = Vec::new();
    let mut open = Vec::new();
    for c in marked.chars() {
        match c {
            '«' => {
                open.push(marks.len());
                marks.push(text.len()..text.len());
            }
            '»' => {
                let nth: usize = open.pop().expect("a `«` in front of each `»`");
                marks[nth].end = text.len();
            }
            _ => text.push(c),
        }
    }
    assert!(open.is_empty(), "a `»` behind each `«` of {marked:?}");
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
