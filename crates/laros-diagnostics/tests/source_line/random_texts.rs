//! What's printed for random mistakes in random texts, against a second reading of the rules in
//! `docs/errors.md` (What an error looks like) that works on a whole line at a time.

use laros_test_support::fuzz::{Exercised, Failure, Fuzz, Input, Rng};

use crate::Mistake;

/// What the texts are made of. A mistake starts and ends between two of these, never between a
/// letter and its accent.
const PIECES: [&str; 26] = [
    "a",
    "b",
    "if",
    "(",
    "=",
    "\"",
    " ",
    " ",
    "\t",
    "é",
    "e\u{301}",
    "ñ",
    "字",
    "한",
    "Ａ",
    "ｶ",
    "😀",
    "✅",
    "स्",
    "क\u{94d}\u{200d}",
    "ی\u{200c}",
    "\u{1b}",
    "\0",
    "\u{a0}",
    "\u{202e}",
    "\u{61c}",
];

/// What a line ends with. A `\r` alone doesn't end it, so the next one follows on the same line.
const LINE_ENDS: [&str; 8] = ["\n", "\n", "\n", "\r\n", "\r\n", "\r", "  \n", "\t\r\n"];

/// How one character is printed, and how many columns that takes.
fn cell(ch: char) -> (char, usize) {
    match ch {
        '\0' | '\r' | '\u{1b}' | '\u{a0}' | '\u{202e}' | '\u{61c}' | '\u{feff}' => ('�', 1),
        '\u{301}' | '\u{94d}' | '\u{200c}' | '\u{200d}' => (ch, 0),
        '字' | '한' | 'Ａ' | '😀' | '✅' => (ch, 2),
        _ => (ch, 1),
    }
}

/// `characters` as they're printed, and the columns they take.
fn show(characters: &[char]) -> (String, usize) {
    let mut shown = String::new();
    let mut columns = 0;
    for &ch in characters {
        if ch == '\t' {
            shown.push_str("  ");
            columns += 2;
        } else {
            let (ch, width) = cell(ch);
            shown.push(ch);
            columns += width;
        }
    }
    (shown, columns)
}

/// One text with its mistake marked: one to four lines, of which half are short, and the others are
/// about as long as can be shown whole, or longer.
fn marked_text(rng: &mut Rng) -> Input {
    let mut pieces: Vec<&str> = Vec::new();
    if rng.one_in(6) {
        pieces.push("\u{feff}");
    }
    for _ in 0..rng.between(1, 4) {
        let length = match rng.below(6) {
            0 | 1 => rng.between(75, 105),
            2 => rng.between(105, 500),
            _ => rng.below(30),
        };
        // Some lines hold only a few characters, over and over.
        let few = [*rng.pick(&PIECES), *rng.pick(&PIECES), "a"];
        let is_plain = rng.one_in(3);
        for _ in 0..length {
            pieces.push(if is_plain {
                *rng.pick(&few)
            } else {
                *rng.pick(&PIECES)
            });
        }
        pieces.push(rng.pick::<&str>(&LINE_ENDS));
    }
    if rng.one_in(3) {
        pieces.pop();
    }
    let start = rng.below(pieces.len() + 1);
    let longest = pieces.len() - start;
    let length = match rng.below(4) {
        0 => 0,
        1 => rng.below(longest + 1),
        _ => rng.below(longest.min(8) + 1),
    };
    pieces.insert(start + length, "»");
    pieces.insert(start, "«");
    Input::one("routes/cart/page.lr", pieces.concat())
}

/// The marks' line as a list of characters, and where the mistake starts and ends on it.
struct Line {
    characters: Vec<char>,
    start: usize,
    end: usize,
}

impl Line {
    fn of(mistake: &Mistake) -> Self {
        let Mistake { text, range } = mistake;
        let start = usize::from(range.start());
        let from = text[..start].rfind('\n').map_or(0, |at| at + 1);
        let line = text[from..].split('\n').next().unwrap_or_default();
        let has_break = from + line.len() < text.len();
        let line = match line.strip_suffix('\r') {
            Some(line) if has_break => line,
            _ => line,
        };
        // How many of the line's characters start before a place in the text.
        let count = |place: usize| {
            line.char_indices()
                .take_while(|(at, _)| from + at < place)
                .count()
        };
        let (mut start, mut end) = (count(start), count(range.end().into()));
        let mut characters: Vec<char> = line.chars().collect();
        if from == 0 && characters.first() == Some(&'\u{feff}') {
            characters.remove(0);
            (start, end) = (start.saturating_sub(1), end.saturating_sub(1));
        }
        Self {
            characters,
            start,
            end,
        }
    }

    /// Where the shown part may start, if the line is longer than 100 characters: as much stands
    /// before the mistake as after it, unless one side has less. An odd one goes to either.
    fn cuts(&self) -> [usize; 2] {
        let length = self.end - self.start;
        let Some(room) = 100_usize.checked_sub(length) else {
            return [self.start; 2];
        };
        let (most_before, most_after) = (self.start, self.characters.len() - self.end);
        [room / 2, room.div_ceil(2)].map(|half| {
            let before = half.min(most_before);
            let after = (room - before).min(most_after);
            self.start - (room - after)
        })
    }

    /// The two rows that show this line from its character `from` on.
    fn rows(&self, from: usize) -> [String; 2] {
        let to = (from + 100).min(self.characters.len());
        let (end, is_cut) = (self.end.min(to), to < self.characters.len());
        let front = if from > 0 { "…" } else { "" };
        let (source, _) = show(&self.characters[from..to]);
        let source = source.trim_end_matches(' ');
        let (_, before) = show(&self.characters[from..self.start]);
        // Behind the last character that's printed, there's nothing left to mark.
        let blank = self.characters[from..to]
            .iter()
            .rev()
            .take_while(|ch| matches!(ch, ' ' | '\t'))
            .count();
        let (_, printed) = show(&self.characters[from..to - blank]);
        let last = end.min(to - blank);
        let marks = match self.characters.get(self.start..last) {
            Some(wrong) => show(wrong).1.max(1),
            None => 1,
        };
        let marks_at = front.chars().count() + before.min(printed);
        [
            format!("{front}{source}{}", if is_cut { "…" } else { "" }),
            format!("{}{}", " ".repeat(marks_at), "^".repeat(marks)),
        ]
    }

    /// All that may be printed for it.
    fn expected(&self) -> Vec<[String; 2]> {
        if self.characters.len() <= 100 {
            return vec![self.rows(0)];
        }
        self.cuts().map(|from| self.rows(from)).to_vec()
    }
}

fn check(input: &Input) -> Result<Exercised, Failure> {
    let marked = &input.files[0].1;
    let Some(mistake) = Mistake::read(marked) else {
        return Ok(vec![]);
    };
    let line = Line::of(&mistake);
    let text = &mistake.text;
    // No mistake is made to start between a letter and its accent, but a failure's input that's cut
    // down may. The document doesn't say where its marks stand.
    if line.start < line.end && cell(line.characters[line.start]).1 == 0 {
        return Ok(vec![]);
    }

    let printed = mistake.rows().map_err(|printed| {
        Failure::new(
            "an error prints as the document shows it",
            "a line is missing, or one too many",
            printed.escape_debug().to_string(),
        )
    })?;
    let expected = line.expected();
    if !expected.contains(&printed) {
        let signature = if printed[0] == expected[0][0] {
            "the marks stand somewhere else"
        } else {
            "the source line is another"
        };
        return Err(Failure::new(
            "the marks stand under the text of the range",
            signature,
            format!("printed {printed:#?}\nexpected one of {expected:#?}"),
        ));
    }

    let count = line.characters.len();
    let has = |part: &[char], ch: fn(char) -> bool| part.iter().any(|&it| ch(it));
    let (before, wrong) = (
        &line.characters[..line.start],
        &line.characters[line.start..line.end],
    );
    let exercised = [
        (
            "a line cut at both ends",
            printed[0].starts_with('…') && printed[0].ends_with('…'),
        ),
        (
            "a line of 95 to 105 characters",
            (95..=105).contains(&count),
        ),
        ("a mistake of more than 100", wrong.len() > 100),
        ("a mistake over several lines", {
            text[std::ops::Range::<usize>::from(mistake.range)].contains('\n')
        }),
        ("nothing to mark", wrong.is_empty()),
        (
            "a mistake at a line's end",
            line.start == count && count > 0,
        ),
        (
            "a tab or a wide letter before it",
            has(before, |ch| ch == '\t' || cell(ch).1 == 2),
        ),
        ("an accent before it", has(before, |ch| cell(ch).1 == 0)),
        (
            "a dangerous character in it",
            has(wrong, |ch| cell(ch).0 == '�'),
        ),
        ("a byte-order mark", text.starts_with('\u{feff}')),
    ];
    Ok(exercised
        .into_iter()
        .filter_map(|(what, is_so)| is_so.then_some(what))
        .collect())
}

/// For any text and any range of it, the source line is the range's first one, cut as the
/// document says, and the marks stand under the range's characters on it, or right behind it.
#[test]
fn any_mistake_in_any_text_is_shown_with_its_marks_below_it() {
    let summary = Fuzz::new("source lines", 3_000).run(marked_text, check);
    for (what, one_in) in [
        ("a line cut at both ends", 20),
        ("a line of 95 to 105 characters", 40),
        ("a mistake of more than 100", 50),
        ("a mistake over several lines", 15),
        ("nothing to mark", 10),
        ("a mistake at a line's end", 50),
        ("a tab or a wide letter before it", 5),
        ("an accent before it", 5),
        ("a dangerous character in it", 10),
        ("a byte-order mark", 10),
    ] {
        summary.assert_share(what, one_in);
    }
}
