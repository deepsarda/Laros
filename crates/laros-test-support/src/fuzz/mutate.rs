//! Mutations of real text: tokens or characters deleted, inserted, duplicated or swapped, words
//! misspelled, lines moved or cut short, line breaks changed, and the text cut short. Every
//! mutation keeps the text valid UTF-8: it cuts only at character boundaries.

use std::ops::Range;

use super::Rng;
use super::words::{KEYWORDS, SPICE};

/// `text` after `count` random mutations: never `text` itself, unless `count` is zero.
pub fn mutate(rng: &mut Rng, text: &str, count: usize) -> String {
    let mut out = text.to_owned();
    for _ in 0..count {
        out = mutate_once(rng, &out);
    }
    if count > 0 && out == text {
        // One mutation undid another.
        out = mutate_once(rng, &out);
    }
    out
}

/// A random number of mutations for one case: none for one text in ten, so the originals are
/// checked too, else one to four.
pub fn mutation_count(rng: &mut Rng) -> usize {
    if rng.one_in(10) { 0 } else { rng.between(1, 4) }
}

/// One kind of mutation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Edit {
    RemoveToken,
    /// Up to 16 characters gone, wherever they start.
    RemoveCharacters,
    /// A piece of spice or a keyword put in between two characters.
    Insert,
    /// A run of tokens written twice.
    DuplicateTokens,
    SwapTokens,
    /// One character of a word changed, added or removed.
    Misspell,
    /// A token in place of another.
    ReplaceToken,
    /// A copy of a token put after another.
    CopyToken,
    CutShort,
    /// The rest of a line gone, or a `;` in its place.
    CutLine,
    /// A line removed, written twice, or swapped with another.
    Lines,
    /// Every line break changed, or one.
    LineBreaks,
}

/// Every kind, as often as it's drawn.
const EDITS: [Edit; 16] = [
    Edit::RemoveToken,
    Edit::RemoveToken,
    Edit::RemoveCharacters,
    Edit::Insert,
    Edit::Insert,
    Edit::DuplicateTokens,
    Edit::SwapTokens,
    Edit::Misspell,
    Edit::Misspell,
    Edit::ReplaceToken,
    Edit::CopyToken,
    Edit::CutShort,
    Edit::CutLine,
    Edit::CutLine,
    Edit::Lines,
    Edit::LineBreaks,
];

/// `text` after one mutation that changes it. An edit that changes nothing, like two equal
/// tokens swapped, is drawn again; an insertion always changes the text, so one is found.
fn mutate_once(rng: &mut Rng, text: &str) -> String {
    loop {
        let edit = if text.is_empty() {
            Edit::Insert
        } else {
            *rng.pick(&EDITS)
        };
        let edited = apply(rng, edit, text);
        if edited != text {
            return edited;
        }
    }
}

/// `text` after a random edit of the kind `edit`; only [`Edit::Insert`] takes an empty text.
fn apply(rng: &mut Rng, edit: Edit, text: &str) -> String {
    let tokens = tokens(text);
    let token = |rng: &mut Rng| tokens[rng.below(tokens.len())].clone();
    match edit {
        Edit::RemoveToken => {
            let at = token(rng);
            remove(text, at)
        }
        Edit::RemoveCharacters => {
            let start = rng.char_boundary(text);
            let len = rng.between(1, 16);
            let end = text[start..]
                .char_indices()
                .nth(len)
                .map_or(text.len(), |(at, _)| start + at);
            remove(text, start..end)
        }
        Edit::Insert => {
            let at = rng.char_boundary(text);
            let piece = if rng.one_in(3) {
                rng.pick(KEYWORDS)
            } else {
                rng.pick(SPICE)
            };
            insert(text, at, piece)
        }
        Edit::DuplicateTokens => {
            let (a, b) = (token(rng), token(rng));
            let range = a.start.min(b.start)..a.end.max(b.end);
            let copy = text[range.clone()].to_owned();
            insert(text, range.end, &copy)
        }
        Edit::SwapTokens => {
            let (a, b) = (token(rng), token(rng));
            swap(text, a, b)
        }
        Edit::Misspell => misspell(rng, text, &tokens),
        Edit::ReplaceToken => {
            let (at, from) = (token(rng), token(rng));
            let piece = text[from].to_owned();
            let mut out = remove(text, at.clone());
            out.insert_str(at.start, &piece);
            out
        }
        Edit::CopyToken => {
            let at = token(rng).end;
            let from = token(rng);
            insert(text, at, &text[from])
        }
        Edit::CutShort => {
            let end = rng.char_boundary(text);
            text[..end].to_owned()
        }
        Edit::CutLine => {
            let start = rng.char_boundary(text);
            let rest = &text[start..];
            let len = rest.find(['\r', '\n']).unwrap_or(rest.len());
            let cut = remove(text, start..start + len);
            insert(&cut, start, rng.pick(&["", ";"]))
        }
        Edit::Lines => mutate_lines(rng, text),
        Edit::LineBreaks => mutate_line_breaks(rng, text),
    }
}

/// `text` with one character of a word among its `tokens` changed, added or removed: often an `_`,
/// which stands in names but in no keyword.
fn misspell(rng: &mut Rng, text: &str, tokens: &[Range<usize>]) -> String {
    const CHARACTERS: &[&str] = &["_", "_", "_", "a", "e", "n", "t", "A", "T", "0", "1"];
    let is_word = |token: &&Range<usize>| {
        text[(*token).clone()].starts_with(|c: char| c.is_alphanumeric() || c == '_')
    };
    let words: Vec<&Range<usize>> = tokens.iter().filter(is_word).collect();
    if words.is_empty() {
        return text.to_owned();
    }
    let word = *rng.pick(&words);
    let letters: Vec<(usize, char)> = text[word.clone()].char_indices().collect();
    let (at, letter) = *rng.pick(&letters);
    let start = word.start + at;
    let end = start + letter.len_utf8();
    let character = rng.pick(CHARACTERS);
    match rng.below(4) {
        0 => remove(text, start..end),
        1 => insert(&remove(text, start..end), start, character),
        2 => insert(text, start, character),
        _ => insert(text, end, character),
    }
}

fn mutate_line_breaks(rng: &mut Rng, text: &str) -> String {
    if rng.one_in(2) {
        return text.replace("\r\n", "\n").replace('\n', "\r\n");
    }
    let breaks: Vec<usize> = text.match_indices('\n').map(|(at, _)| at).collect();
    if breaks.is_empty() {
        return insert(text, rng.char_boundary(text), "\r");
    }
    let at = breaks[rng.below(breaks.len())];
    let with = rng.pick(&["\r", "\r\n", "\n\n", ""]);
    let mut out = remove(text, at..at + 1);
    out.insert_str(at, with);
    out
}

fn mutate_lines(rng: &mut Rng, text: &str) -> String {
    let mut lines: Vec<&str> = text.split_inclusive('\n').collect();
    let a = rng.below(lines.len());
    let b = rng.below(lines.len());
    match rng.below(3) {
        0 => {
            lines.remove(a);
        }
        1 => lines.insert(b, lines[a]),
        _ => lines.swap(a, b),
    }
    lines.concat()
}

fn insert(text: &str, at: usize, piece: &str) -> String {
    let mut out = String::with_capacity(text.len() + piece.len());
    out.push_str(&text[..at]);
    out.push_str(piece);
    out.push_str(&text[at..]);
    out
}

fn remove(text: &str, range: Range<usize>) -> String {
    let mut out = String::with_capacity(text.len());
    out.push_str(&text[..range.start]);
    out.push_str(&text[range.end..]);
    out
}

/// `text` with the tokens at `a` and `b` swapped; overlapping ones are left alone.
fn swap(text: &str, a: Range<usize>, b: Range<usize>) -> String {
    let (first, second) = if a.start <= b.start { (a, b) } else { (b, a) };
    if first.end > second.start {
        return text.to_owned();
    }
    let mut out = String::with_capacity(text.len());
    out.push_str(&text[..first.start]);
    out.push_str(&text[second.clone()]);
    out.push_str(&text[first.end..second.start]);
    out.push_str(&text[first]);
    out.push_str(&text[second.end..]);
    out
}

/// A rough split of `text` into tokens, by character class: a run of letters, digits and `_`,
/// a run of spaces, one line break, a comment's opening or closing, a `"""`, or any other
/// single character. Mutating tokens keeps most mutations close to an edit a person makes.
pub fn tokens(text: &str) -> Vec<Range<usize>> {
    const MULTI: &[&str] = &[
        "<!--", "-->", "\"\"\"", "\r\n", "@{", "${", "</", "/>", "=>",
    ];
    let mut out = Vec::new();
    let mut at = 0;
    while at < text.len() {
        let rest = &text[at..];
        let len = if let Some(multi) = MULTI.iter().find(|m| rest.starts_with(**m)) {
            multi.len()
        } else {
            let first = rest.chars().next().expect("not at the end");
            let class = |c: char| {
                if c.is_alphanumeric() || c == '_' {
                    1
                } else if c == ' ' || c == '\t' {
                    2
                } else {
                    0
                }
            };
            match class(first) {
                0 => first.len_utf8(),
                kind => rest
                    .char_indices()
                    .find(|&(_, c)| class(c) != kind)
                    .map_or(rest.len(), |(end, _)| end),
            }
        };
        out.push(at..at + len);
        at += len;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_cover_the_text_end_to_end_by_character_class() {
        let text = "mut n = 1 <!-- é --> \"\"\"\r\nnaïve_2";
        let pieces: Vec<&str> = tokens(text).into_iter().map(|r| &text[r]).collect();
        assert_eq!(
            pieces,
            [
                "mut", " ", "n", " ", "=", " ", "1", " ", "<!--", " ", "é", " ", "-->", " ",
                "\"\"\"", "\r\n", "naïve_2"
            ]
        );
        assert_eq!(pieces.concat(), text);
    }

    const THREE_LINES: &str = "mut n = 1\n<p>é 😀</p>\nadd(n, 22)\n";

    #[test]
    fn a_mutated_text_is_never_the_text_it_was_made_from() {
        let mut rng = Rng::new(5);
        for base in ["", "\n", "a", "a a a a", "\r\n\r\n", THREE_LINES] {
            for i in 0..500 {
                let count = 1 + i % 4;
                assert_ne!(mutate(&mut rng, base, count), base, "{count} mutations");
            }
            assert_eq!(mutate(&mut rng, base, 0), base);
        }
    }

    /// Each kind, three times on one text: the whole text it gives, so an edit that does
    /// something else, or nothing, shows.
    #[test]
    fn each_kind_of_edit_does_what_its_name_says() {
        // "mut n = 1\n<p>é 😀</p>\nadd(n, 22)\n"
        let expected: [(Edit, [&str; 3]); 12] = [
            (
                Edit::RemoveToken,
                [
                    "mut n = 1\n<p> 😀</p>\nadd(n, 22)\n",
                    "mut n = 1\n<p>é 😀</p>\nadd(n,22)\n",
                    "mut n = 1\n<p>é 😀</p>\nadd(n,22)\n",
                ],
            ),
            (
                Edit::RemoveCharacters,
                [
                    "mut n = 1\n<p>é 😀</p>\nadd",
                    ">é 😀</p>\nadd(n, 22)\n",
                    "mut n =\n<p>é 😀</p>\nadd(n, 22)\n",
                ],
            ),
            (
                Edit::Insert,
                [
                    "mut n = 1\n<p>é 😀</p>\naddnothing(n, 22)\n",
                    "<émut n = 1\n<p>é 😀</p>\nadd(n, 22)\n",
                    "mnullut n = 1\n<p>é 😀</p>\nadd(n, 22)\n",
                ],
            ),
            (
                Edit::DuplicateTokens,
                [
                    "mut n = 1\n<p>é 😀</p>\nadd(n, é 😀</p>\nadd(n, 22)\n",
                    "mut n = 1\n<p>é 😀</p>\nadd(n, , 22)\n",
                    "mut n = 1\n<p>é 😀</p>\nadd(>é 😀</p>\nadd(n, 22)\n",
                ],
            ),
            (
                Edit::SwapTokens,
                [
                    "mut n = 1\n<p>  😀</p>\nadd(n,é22)\n",
                    "mut n = 1\n<p>é 😀</p>\nadd(n ,22)\n",
                    "mut n = 1\n<p(é 😀</p>\nadd>n, 22)\n",
                ],
            ),
            (
                Edit::ReplaceToken,
                [
                    "mut n = 1\n<p>  😀</p>\nadd(n, 22)\n",
                    "mut n = 1\n<p>é 😀</p>\nadd(n,,22)\n",
                    "mut n = 1\n<p(é 😀</p>\nadd(n, 22)\n",
                ],
            ),
            (
                Edit::CopyToken,
                [
                    "mut n = 1\n<p>é  😀</p>\nadd(n, 22)\n",
                    "mut n = 1\n<p>é 😀</p>\nadd(n, ,22)\n",
                    "mut n = 1\n<p>(é 😀</p>\nadd(n, 22)\n",
                ],
            ),
            (
                Edit::Misspell,
                [
                    "mut n = 1\n<p_>é 😀</p>\nadd(n, 22)\n",
                    "mut n = 1\n<p>é 😀</p>\nadd(_n, 22)\n",
                    "mut n = 1\n<p>é 😀</p>\nadd(n, 2)\n",
                ],
            ),
            (Edit::CutShort, ["mut n = 1\n<p>é 😀</p>\nadd", "", ""]),
            (
                Edit::CutLine,
                [
                    "mut n = 1\n<p>é 😀</p>\nadd\n",
                    ";\n<p>é 😀</p>\nadd(n, 22)\n",
                    "mut n =;\n<p>é 😀</p>\nadd(n, 22)\n",
                ],
            ),
            (
                Edit::Lines,
                [
                    "<p>é 😀</p>\nadd(n, 22)\n",
                    "<p>é 😀</p>\nadd(n, 22)\n",
                    "<p>é 😀</p>\nmut n = 1\nadd(n, 22)\n",
                ],
            ),
            (
                Edit::LineBreaks,
                [
                    "mut n = 1\n\n<p>é 😀</p>\nadd(n, 22)\n",
                    "mut n = 1\n<p>é 😀</p>\r\nadd(n, 22)\n",
                    "mut n = 1\r\n<p>é 😀</p>\r\nadd(n, 22)\r\n",
                ],
            ),
        ];
        for (edit, texts) in expected {
            let mut rng = Rng::new(7);
            let made: Vec<String> = (0..3).map(|_| apply(&mut rng, edit, THREE_LINES)).collect();
            assert_eq!(made, texts, "{edit:?}");
        }
    }

    #[test]
    fn every_kind_of_edit_is_drawn() {
        let mut rng = Rng::new(9);
        let drawn: Vec<Edit> = (0..500).map(|_| *rng.pick(&EDITS)).collect();
        for edit in EDITS {
            assert!(drawn.contains(&edit), "{edit:?} is never drawn");
        }
    }

    #[test]
    fn every_mutation_keeps_valid_utf8_on_text_with_wide_characters() {
        let mut rng = Rng::new(3);
        let base = "component C() {\n  <é3x>名前 😀</é3x>\r\n}\n";
        for _ in 0..2_000 {
            let count = rng.between(1, 4);
            // A `String` can't hold anything else, so a split character would have panicked.
            let _ = mutate(&mut rng, base, count);
        }
    }
}
