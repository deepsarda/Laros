//! How much of the code a message shows. A quote of the file's code "stops after 100 characters
//! and ends with `…`. Code can nest as deep as you like, and an error at each level would
//! otherwise repeat all of it". The code a fix line tells you to write "stands there whole, up to
//! 300 characters", since people copy it (Compiler → 12. Diagnostics → How a message's text is
//! put together, steps 1 and 4).
//!
//! [`limit`] checks where a quote stops. The other modules hold the table of every code that
//! quotes the source, each with a very long piece of code in the quote. [`assert_has_a_row`]
//! keeps the table whole: every test that parses goes through it, so an error that quotes code
//! and has no row here fails the first test that meets it.

mod declarations;
mod expressions;
mod limit;
mod literals;
mod markup;
mod types;

use std::collections::BTreeSet;
use std::ops::Range;
use std::sync::LazyLock;

use laros_diagnostics::{Arg, Code, Message, MessageLine, NoSource};
use laros_syntax::Parse;

use super::{Diag, Entry, check, diag_in_full};

/// The most characters of the file's code a quote shows.
const MOST: usize = 100;

/// The most characters a fix line has of one piece of code that it tells you to write.
const MOST_WRITTEN: usize = 300;

/// The most characters of a message or its help that are no part of the code: its own words, with a line
/// of the help for each thing that the reader could have meant.
const LONGEST_SENTENCES: usize = 600;

/// The most characters that the quote of a code in [`QUOTES_A_WORD`] has.
const LONGEST_WORD: usize = 40;

/// The codes that quote one sign or one word of the language, or a short piece they pick
/// themselves, whatever stands around it. No code makes these long, so they need no row.
const QUOTES_A_WORD: &[Code] = &[
    Code::S002,
    Code::S003,
    Code::S009,
    Code::S017,
    Code::S018,
    Code::S021,
    Code::S022,
    Code::S034,
    Code::S035,
    Code::S037,
    Code::S046,
    Code::S048,
    Code::S065,
    Code::S095,
    Code::S118,
    Code::S141,
    Code::S144,
    Code::S148,
    Code::S151,
    Code::S157,
    Code::S189,
    Code::S196,
    Code::S204,
];

/// One error whose message or fix line has a very long piece of code in it.
///
/// The words in capitals that [`written_out`] knows stand for long names, types, calls and
/// numbers. In `text`, `«…»` is the code quoted, `‹…›` a second piece quoted, and `⟦…⟧` where the
/// error is, when that isn't all of `«…»`. In the words of what's expected, `QUOTE` and `OTHER` are those
/// two pieces as that line shows them, up to [`MOST`] characters in the message and [`MOST_WRITTEN`] in
/// the fix, and a word in capitals is the whole of what it stands for.
struct Row {
    message: Message,
    entry: Entry,
    text: &'static str,
    safe: Option<&'static str>,
    not_safe: Option<&'static str>,
    writes: Writes,
}

/// Where a row's replacement goes.
#[derive(Clone, Copy)]
enum Writes {
    OverThePlace,
    OverThePlaceAndTheSpaceBefore,
    BehindThePlace,
}

fn row(message: impl Into<Message>, entry: Entry, text: &'static str) -> Row {
    Row {
        message: message.into(),
        entry,
        text,
        safe: None,
        not_safe: None,
        writes: Writes::OverThePlace,
    }
}

impl Row {
    /// The same row, with a safe replacement that takes the error's place out, and the space before it.
    fn taken_out_with_the_space_before(mut self) -> Self {
        self.writes = Writes::OverThePlaceAndTheSpaceBefore;
        self.safe("")
    }

    /// The same row, with the safe replacement `laros fix` writes over the error's place.
    fn safe(mut self, replacement: &'static str) -> Self {
        self.safe = Some(replacement);
        self
    }

    /// The same row, with a replacement over the error's place that changes what the program does.
    fn not_safe(mut self, replacement: &'static str) -> Self {
        self.not_safe = Some(replacement);
        self
    }

    /// The same row, with a replacement right behind the error's place that changes what the program does.
    fn not_safe_behind(mut self, replacement: &'static str) -> Self {
        self.writes = Writes::BehindThePlace;
        self.not_safe(replacement)
    }

    /// How what the row's text gives differs from the row, if it does.
    fn wrong(&self) -> Option<String> {
        let (input, [quote, other, place]) = marked(&written_out(self.text));
        let quote = quote.expect("the code quoted is marked");
        let place = place.unwrap_or_else(|| quote.clone());
        let expected = |text: &str, most: usize| {
            let text = written_out(text).replace("QUOTE", &shown(&input[quote.clone()], most));
            match &other {
                Some(other) => text.replace("OTHER", &shown(&input[other.clone()], most)),
                None => text,
            }
        };
        let expected = Diag {
            safe: self.safe.map(written_out),
            not_safe: self.not_safe.map(written_out),
            over: match self.writes {
                Writes::OverThePlace => None,
                Writes::OverThePlaceAndTheSpaceBefore => Some(place.start - 1..place.end),
                Writes::BehindThePlace => Some(place.end..place.end),
            },
            ..diag_in_full(
                self.message.code(),
                place.clone(),
                &input[place],
                &expected(&self.message.text(&NoSource), MOST),
                &expected(&self.message.help(&NoSource), MOST_WRITTEN),
            )
        };
        let found = check(self.entry, &input).diags;
        (found != [expected.clone()])
            .then(|| format!("{:?}\n  found {found:#?}\n  not {expected:#?}", self.text))
    }
}

/// Asserts every row, and names each one that's wrong.
fn assert_rows(rows: &[Row]) {
    let wrong: Vec<String> = rows.iter().filter_map(Row::wrong).collect();
    super::around::assert_none(&wrong, rows.len());
}

/// `text` with each word in capitals written out: a name, a type's name, a type and a call that
/// nest, and a number, each longer than a quote can be. `NAMETWICE` is a name that a fix line has twice in one
/// piece, which it still shows whole.
fn written_out(text: &str) -> String {
    written_out_times(text, 1)
}

/// The same, each `times` as long.
fn written_out_times(text: &str, times: usize) -> String {
    let long = "Long".repeat(36 * times);
    let shorter = "Long".repeat(25 * times);
    text.replace("TYPENAME", &format!("Very{long}Type"))
        .replace("NAMETWICE", &format!("very{shorter}Name"))
        .replace("NAME", &format!("very{long}Name"))
        .replace("TYPE", &nested("List<", 30 * times, "string", ">"))
        .replace("CALLS", &nested("f(", 60 * times, "1", ")"))
        .replace("DIGITS", &"1234567890".repeat(15 * times))
}

fn nested(open: &str, levels: usize, inside: &str, close: &str) -> String {
    format!("{}{inside}{}", open.repeat(levels), close.repeat(levels))
}

/// `text` without its marks, and the ranges between `«»`, `‹›` and `⟦⟧`.
fn marked(text: &str) -> (String, [Option<Range<usize>>; 3]) {
    const MARKS: [(char, char); 3] = [('«', '»'), ('‹', '›'), ('⟦', '⟧')];
    let mut input = String::new();
    let mut starts = [None; 3];
    let mut ranges = [None, None, None];
    for ch in text.chars() {
        if let Some(mark) = MARKS.iter().position(|&(open, _)| open == ch) {
            starts[mark] = Some(input.len());
        } else if let Some(mark) = MARKS.iter().position(|&(_, close)| close == ch) {
            let start = starts[mark].expect("a mark opens before it closes");
            ranges[mark] = Some(start..input.len());
        } else {
            input.push(ch);
        }
    }
    (input, ranges)
}

/// How a line shows `code`, which has no line break and no comment in it: whole up to `most`
/// characters, and otherwise as many of them, then `…`.
fn shown(code: &str, most: usize) -> String {
    match code.char_indices().nth(most) {
        Some((end, _)) => format!("{}…", &code[..end]),
        None => code.to_owned(),
    }
}

/// The whole table.
fn rows() -> impl Iterator<Item = Row> {
    [
        declarations::rows(),
        expressions::rows(),
        literals::rows(),
        markup::rows(),
        types::rows(),
    ]
    .into_iter()
    .flatten()
}

/// The codes with a row.
static IN_THE_TABLE: LazyLock<BTreeSet<Code>> =
    LazyLock::new(|| rows().map(|row| row.message.code()).collect());

/// Asserts that an error of `code` which quotes the source has a row in the table, or quotes
/// only a word.
pub(crate) fn assert_has_a_row(code: Code, args: &[Arg], parse: &Parse) {
    for arg in args {
        match arg {
            Arg::Note(_, args) => assert_has_a_row(code, args, parse),
            Arg::Quote(_) if QUOTES_A_WORD.contains(&code) => {
                let quote = arg.print(parse, MessageLine::First);
                assert!(
                    quote.chars().count() <= LONGEST_WORD,
                    "{code:?} quotes more than a word: {quote:?}. Give it a row in long_quotes, \
                     with a very long piece of code, and take it off QUOTES_A_WORD"
                );
            }
            Arg::Quote(_) => assert!(
                IN_THE_TABLE.contains(&code),
                "{code:?} quotes the source. Give it a row in long_quotes, with a very long \
                 piece of code"
            ),
            Arg::Name(_)
            | Arg::Ty(_)
            | Arg::Count(_)
            | Arg::Duration(_)
            | Arg::Text(_)
            | Arg::At(_)
            | Arg::Line(_) => {}
        }
    }
}

/// Every row again, with each long piece of its code fifteen times as long: over 2,000 characters.
/// The message keeps to 100 characters of each piece, a fix line to 300, and an edit has it all.
#[test]
fn no_message_and_no_fix_line_grows_with_the_code() {
    let mut wrong = Vec::new();
    for row in rows() {
        let (input, _) = marked(&written_out_times(row.text, 15));
        let diags = check(row.entry, &input).diags;
        assert!(!diags.is_empty(), "{:?} has no error", row.text);
        for diag in &diags {
            for (line, most) in [(&diag.message, MOST), (&diag.fix, MOST_WRITTEN)] {
                let pieces = line.matches('…').count();
                let chars = line.chars().count();
                if chars > LONGEST_SENTENCES + pieces * (most + 1) {
                    wrong.push(format!("{:?}: {chars} characters in {line:?}", row.text));
                }
            }
        }
        if let Some(safe) = row.safe {
            let safe = written_out_times(safe, 15);
            assert_eq!(diags[0].safe.as_ref(), Some(&safe), "{:?}", row.text);
        }
        if let Some(edit) = row.not_safe {
            let edit = written_out_times(edit, 15);
            assert_eq!(diags[0].not_safe.as_ref(), Some(&edit), "{:?}", row.text);
        }
    }
    super::around::assert_none(&wrong, rows().count());
}

#[test]
fn a_code_has_a_row_or_quotes_a_word_never_both() {
    let both: Vec<&Code> = QUOTES_A_WORD
        .iter()
        .filter(|code| IN_THE_TABLE.contains(code))
        .collect();
    assert_eq!(both, Vec::<&Code>::new());
}
