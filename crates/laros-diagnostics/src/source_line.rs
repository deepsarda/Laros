//! The source line under an error, with marks under the part that's wrong (`docs/errors.md`, What
//! an error looks like).

use laros_base::{TextRange, TextSize};

use crate::text::is_kept_from_terminal;

/// The most characters of a line that are shown: as many as `laros fmt` lets a line have.
const MOST_CHARS: usize = 100;

/// The first line of a mistake as the terminal shows it, and where its marks stand.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceLine {
    text: String,
    /// How many columns stand before the marks.
    marks_at: usize,
    /// How many marks there are: one at least, also where there's no character to mark.
    marks: usize,
}

impl SourceLine {
    /// The line of `text` that `range` starts on. A long one is cut to the part around the range.
    ///
    /// It reads no further from the range than it can show, so a file with many errors on one long
    /// line is still printed in linear time.
    pub(crate) fn new(text: &str, range: TextRange) -> Self {
        // A byte-order mark is no part of the first line.
        let (text, bom) = text
            .strip_prefix('\u{feff}')
            .map_or((text, 0), |rest| (rest, '\u{feff}'.len_utf8()));
        let at =
            |offset: TextSize| text.floor_char_boundary(usize::from(offset).saturating_sub(bom));
        let (mut start, end) = (at(range.start()), at(range.end()));
        // The `\r` of a CRLF is part of the line break, and one that stands alone is a character.
        if text[..start].ends_with('\r') && text[start..].starts_with('\n') {
            start -= 1;
        }
        let ends =
            |rest: &str| rest.is_empty() || rest.starts_with('\n') || rest.starts_with("\r\n");
        let (before, after) = text.split_at(start);

        let chars_before = before.chars().rev().take(MOST_CHARS);
        let chars_before = chars_before.take_while(|&ch| ch != '\n').count();
        let chars_after = after.char_indices().take(MOST_CHARS);
        let chars_after = chars_after
            .take_while(|&(at, _)| !ends(&after[at..]))
            .count();
        let marked = text[start..end].chars().take(chars_after).count();
        // What the marked part leaves is shared between both sides, and a side that needs less leaves
        // the rest to the other.
        let room_before = ((MOST_CHARS - marked) / 2).max(MOST_CHARS - chars_after);
        let lead = chars_before.min(room_before);
        let from = before.char_indices().rev().take(lead).last();
        let from = from.map_or(start, |(at, _)| at);
        let to = after.char_indices().nth(chars_after.min(MOST_CHARS - lead));
        let to = to.map_or(text.len(), |(at, _)| start + at);

        let is_cut_before = !(from == 0 || text[..from].ends_with('\n'));
        let is_cut_after = !ends(&text[to..]);
        let shown = text[from..to].trim_end_matches([' ', '\t']);
        let (before, after) = shown.split_at(shown.len().min(start - from));
        let (wrong, after) = after.split_at(after.len().min(end - start));

        let mut line = String::from(if is_cut_before { "…" } else { "" });
        let marks_at = usize::from(is_cut_before) + push_shown(&mut line, before);
        let marks = push_shown(&mut line, wrong).max(1);
        push_shown(&mut line, after);
        line.push_str(if is_cut_after { "…" } else { "" });
        Self {
            text: line,
            marks_at,
            marks,
        }
    }

    /// Prints it as line `number` and the marks below it. The `|` stands `indent` columns in.
    pub(crate) fn print(&self, out: &mut String, number: u32, indent: usize) {
        let line = format!("{number:>0$} | {1}", indent - 1, self.text);
        let (space, marks) = (" ".repeat(self.marks_at), "^".repeat(self.marks));
        out.push_str(&format!("{}\n", line.trim_end()));
        out.push_str(&format!("{:indent$}| {space}{marks}\n", ""));
    }
}

/// Adds `code` to `line` as the terminal shows it, and gives the number of columns it takes.
///
/// A tab is as wide as a level that `laros fmt` indents. What's kept from the terminal shows as a
/// `�`, so marks under it stand under something.
fn push_shown(line: &mut String, code: &str) -> usize {
    let mut columns = 0;
    for ch in code.chars() {
        columns += match ch {
            '\t' => {
                line.push_str("  ");
                2
            }
            _ if is_kept_from_terminal(ch) => {
                line.push('\u{fffd}');
                1
            }
            _ => {
                line.push(ch);
                width(ch)
            }
        };
    }
    columns
}

/// How many columns of a terminal the visible `ch` takes, close enough to put marks under it:
/// terminals differ on the rest.
pub(crate) fn width(ch: char) -> usize {
    /// The emoji that stand alone between narrow signs.
    const WIDE_SIGNS: &str = "⌚⌛⏩⏪⏫⏬⏰⏳◽◾☔☕♈♉♊♋♌♍♎♏♐♑♒♓♿⚓⚡⚪⚫⚽⚾⛄⛅⛎⛔⛪⛲⛳⛵⛺⛽✅✊✋✨❌❎❓❔❕❗➕➖➗➰➿⬛⬜⭐⭕🀄🃏🆎🆑🆒🆓🆔🆕🆖🆗🆘🆙🆚";
    if ch.is_ascii() {
        return 1;
    }
    // A mark on the character before it, like an accent, or a joiner. The standard library escapes
    // one that stands alone, and has no other way to ask.
    if ch.escape_debug().len() > 1 {
        return 0;
    }
    match ch {
        // The letters and signs of East Asia.
        '\u{1100}'..='\u{115f}'
        | '\u{2e80}'..='\u{303e}'
        | '\u{3041}'..='\u{4dbf}'
        | '\u{4e00}'..='\u{a4cf}'
        | '\u{a960}'..='\u{a97c}'
        | '\u{ac00}'..='\u{d7a3}'
        | '\u{f900}'..='\u{faff}'
        | '\u{fe30}'..='\u{fe6f}'
        | '\u{ff01}'..='\u{ff60}'
        | '\u{ffe0}'..='\u{ffe6}'
        | '\u{20000}'..='\u{3fffd}'
        // Emoji.
        | '\u{1f200}'..='\u{1f64f}'
        | '\u{1f680}'..='\u{1f6ff}'
        | '\u{1f7e0}'..='\u{1f7f0}'
        | '\u{1f900}'..='\u{1f9ff}'
        | '\u{1fa70}'..='\u{1faff}' => 2,
        _ if WIDE_SIGNS.contains(ch) => 2,
        _ => 1,
    }
}
