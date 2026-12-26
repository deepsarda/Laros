//! How much code a message shows (Compiler → 12. Diagnostics → How a message's text is put
//! together, rules 1 and 4). Code can nest as deep as you like, and an error at each level would
//! otherwise repeat all of it.

use std::ops::ControlFlow;

/// A line of a message. It decides how much of a piece of code stands in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageLine {
    /// The first, which quotes the code it's about. So does a line of a chain.
    First,
    /// The fix, whose code people copy.
    Fix,
}

impl MessageLine {
    /// The most characters of one piece of code that the line shows.
    #[must_use]
    pub const fn most_chars(self) -> usize {
        match self {
            Self::First => 100,
            Self::Fix => 300,
        }
    }
}

/// As much of `code` as any line of a message may show, and one character more, so that one that
/// shows less than all of it ends in a `…`.
///
/// It's for an error that puts someone's code into a text of its own, where there may be one at every
/// level of that code: then none of them holds all of it. An [`Edit`](crate::Edit) needs all of it.
#[must_use]
pub fn enough_to_show(code: &str) -> &str {
    let end = code.char_indices().nth(MessageLine::Fix.most_chars() + 1);
    end.map_or(code, |(end, _)| &code[..end])
}

/// Code as a line of a message shows it: whole up to the line's limit, and cut there with a `…`.
///
/// Everything a message says about someone's code goes through one, whoever wrote its text.
/// **Only this crate reads the text**: what was cut must never get into an [`Edit`](crate::Edit),
/// which would then delete the rest of the code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShownCode {
    text: String,
    /// How many more characters there's room for.
    room: usize,
    is_cut: bool,
}

impl ShownCode {
    /// No code yet, for `line`.
    #[must_use]
    pub const fn new(line: MessageLine) -> Self {
        Self {
            text: String::new(),
            room: line.most_chars(),
            is_cut: false,
        }
    }

    /// Adds `code`, as far as there's room for it. Breaks once something had none: nothing pushed
    /// after that shows, so the caller needn't read on.
    pub fn push(&mut self, code: &str) -> ControlFlow<()> {
        for ch in code.chars() {
            if self.room == 0 {
                self.is_cut = true;
                return ControlFlow::Break(());
            }
            self.text.push(ch);
            self.room -= 1;
        }
        ControlFlow::Continue(())
    }

    /// All of `code`, for `line`.
    #[must_use]
    pub fn of(code: &str, line: MessageLine) -> Self {
        let mut shown = Self::new(line);
        let _ = shown.push(code);
        shown
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub(crate) fn into_text(mut self) -> String {
        if self.is_cut {
            self.text.push('…');
        }
        self.text
    }

    /// [`Self::into_text`] on one line, so that nothing of the reader's code looks like a line of the
    /// message. A `…` stands for all from the code's first line break to its last, and for the rest of it
    /// where it's cut after one. The blanks beside those breaks go too, so no line's indent is left over. A
    /// `…` that would touch it is the same one.
    pub(crate) fn into_one_line(self) -> String {
        const BREAKS: [char; 2] = ['\r', '\n'];
        let Some((before, rest)) = self.text.split_once(BREAKS) else {
            return self.into_text();
        };
        let after = match rest.rsplit_once(BREAKS) {
            _ if self.is_cut => "",
            Some((_, after)) => after,
            None => rest,
        };
        let before = before.trim_end().trim_end_matches('…');
        let after = after.trim_start().trim_start_matches('…');
        format!("{before}…{after}")
    }
}

/// Whether it reads as `text`, its `…` included: for a test.
impl PartialEq<str> for ShownCode {
    fn eq(&self, text: &str) -> bool {
        let shown = text.strip_prefix(self.text.as_str());
        shown == Some(if self.is_cut { "…" } else { "" })
    }
}

impl PartialEq<&str> for ShownCode {
    fn eq(&self, text: &&str) -> bool {
        *self == **text
    }
}
