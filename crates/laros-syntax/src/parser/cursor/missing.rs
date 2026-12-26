//! What has to come next at the cursor and doesn't: it's missing, or another thing stands in its place
//! (docs/errors.md → What an error looks like).

use laros_base::TextRange;
use laros_diagnostics::{
    Arg, Code, Edit, Message, NoteId,
    messages::{S020, S065},
};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::Parser;
use crate::parser::closes::is_close;
use crate::parser::cursor::ErrorId;
use crate::parser::cursor::error_args::{is_junk, is_word_or_value, note, quoted};

/// What the grammar has next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Missing<'a> {
    /// A bracket, or a sign that has no message of its own.
    Sign(&'a str),
    /// The `,` between two items.
    Comma,
    /// The end between two fields, which may stand on lines of their own too.
    CommaOrNewLine,
    /// The `:` between a name and its value.
    Colon,
    /// The `=>` between a case of a `match` and what it gives back.
    Arrow,
    /// The `=>` between the types that a function is called with and the one it gives back.
    ArrowOfType,
    Word(&'a str),
    /// What the token before it needs behind it, like the value after a `+`.
    After(NoteId),
    /// The name after a word or a sign.
    Name,
    /// The name of this kind of thing, whose type stands before it.
    NameOf(&'a str),
    /// What an `import` takes its names from.
    Path,
    /// The files that a `collection` takes its entries from.
    ContentPath,
}

/// The words that declare something by a name of its own, each with how such a declaration starts.
const DECLARED: [(&str, &str); 15] = [
    ("collection", "collection Posts from \"posts/*.md\""),
    ("component", "component Card()"),
    ("cookie", "cookie string theme"),
    ("function", "function void save()"),
    ("interface", "interface Shape"),
    ("layout", "layout Main(Markup children)"),
    ("metric", "metric Counter orders"),
    ("newtype", "newtype UserId(string)"),
    ("page", "page Home()"),
    ("record", "record Todo { string title }"),
    ("store", "store Cart"),
    ("tag", "tag Posts"),
    ("test", "test \"adds two numbers\""),
    ("theme", "theme Dark"),
    ("union", "union Size = Small | Large"),
];

/// Whether `wrong` does in another language, or in another place, what `right` does here: then the right
/// one stands for it, and nothing else in the line changes.
fn stands_for(wrong: &str, right: &str) -> bool {
    match right {
        "of" => matches!(wrong, "in" | ":"),
        "from" => matches!(wrong, "of" | "in" | "=" | ":"),
        "=>" => matches!(wrong, ":" | "->" | "="),
        ":" => matches!(wrong, "=" | "=>"),
        ";" => matches!(wrong, "," | "."),
        "=" | "{" => wrong == ":",
        "," => wrong == ";",
        _ => false,
    }
}

impl<'a> Missing<'a> {
    /// The sign or the word `text`.
    fn token(text: &'a str) -> Self {
        if text.starts_with(|c: char| c.is_ascii_alphabetic()) {
            Self::Word(text)
        } else {
            Self::Sign(text)
        }
    }

    /// How it's written, for a sign or a word that's always the same.
    const fn written(self) -> Option<&'a str> {
        match self {
            Self::Sign(text) | Self::Word(text) => Some(text),
            Self::Comma | Self::CommaOrNewLine => Some(","),
            Self::Colon => Some(":"),
            Self::Arrow | Self::ArrowOfType => Some("=>"),
            Self::After(_) | Self::Name | Self::NameOf(_) | Self::Path | Self::ContentPath => None,
        }
    }

    /// Whether a token of `kind` that stands there on the line is what's wrong, since nothing can be
    /// missing before it.
    const fn is_wrong_at(self, kind: SyntaxKind) -> bool {
        let is_placeholder = matches!(kind, SyntaxKind::PLACEHOLDER);
        is_junk(kind)
            || match self {
                Self::Name | Self::NameOf(_) => is_placeholder,
                Self::After(_) | Self::Path | Self::ContentPath => {
                    is_placeholder || is_word_or_value(kind)
                }
                _ => matches!(
                    kind,
                    SyntaxKind::EQ | SyntaxKind::COLON | SyntaxKind::FAT_ARROW
                ),
            }
    }
}

impl Parser<'_> {
    /// Records that something is missing at the cursor, in its [place](Self::place_of_missing).
    pub(crate) fn error_missing_here(&mut self, message: impl Into<Message>) {
        let (token, place) = (self.current_range(), self.place_of_missing());
        self.error_said_at(message, token, place);
    }

    /// Where something is that's missing at the cursor: straight behind the token before it (docs/errors.md
    /// → What an error looks like). The next one may stand on another line, and is right.
    pub(crate) fn place_of_missing(&self) -> TextRange {
        let before = self.last_token_range();
        before.map_or_else(
            || range_usize(self.offset, self.offset),
            |before| TextRange::empty(before.end()),
        )
    }

    /// [`Self::error_expected_here`], unless a `)`, `]` or `}` stands at the cursor that closes nothing:
    /// that one mistake is reported as itself.
    pub(crate) fn error_expected(&mut self, missing: Missing<'_>) {
        if !self.report_stray_close() {
            self.error_expected_here(missing);
        }
    }

    /// Records that an item of a list starts at the cursor, whatever ended the one before it.
    pub(crate) fn note_item_start(&mut self) {
        self.item_start = Some(self.offset);
    }

    /// Whether an item starts at the cursor, and what stands there is none, like the `...` on a line of
    /// its own among a record's fields: nothing lacks anything before it. A word or an `@` on a new line may
    /// be right, and start what comes after a list that isn't closed.
    fn at_no_item(&mut self) -> bool {
        let current = self.current();
        let may_be_right = is_word_or_value(current) || current == SyntaxKind::AT;
        self.item_start == Some(self.offset)
            && !is_close(current)
            && !self.at_text_end()
            && !(self.current_break_before() && may_be_right)
    }

    /// Reports what isn't there at the cursor. It's [missing](Self::error_missing_here), or what stands in
    /// its place is wrong, and marked itself: the sign or the word that [stands for](stands_for) it, an
    /// operator between two values, a word or a value where another one goes, and what's no item where one
    /// starts.
    pub(crate) fn error_expected_here(&mut self, missing: Missing<'_>) {
        let on_line = !self.current_break_before();
        if on_line && self.report_other_for(missing) {
            return;
        }
        let current = self.current();
        if missing == Missing::Name && current == SyntaxKind::COLON && !self.after_declaring_word()
        {
            self.error_here(S020::NameInFrontOfAColon {});
            return;
        }
        let is_first = self.last_token_range().is_none() && !self.at_text_end();
        if (on_line && missing.is_wrong_at(current)) || is_first || self.at_no_item() {
            self.error_leftover_here();
        } else {
            self.error_missing_expected(missing);
        }
    }

    /// Reports the sign or the word at the cursor, if it [stands for](stands_for) the one that's `missing`.
    fn report_other_for(&mut self, missing: Missing<'_>) -> bool {
        let Some(right) = missing.written() else {
            return false;
        };
        let mut wrong = self.current_range();
        if self.at(SyntaxKind::MINUS)
            && self.nth(1) == SyntaxKind::GT
            && self.nth_is_contiguous_with_prev(1)
        {
            wrong = wrong.cover(self.nth_range(1));
        }
        let is_other = stands_for(&self.text()[wrong], right);
        if is_other {
            self.error_instead(right, wrong);
        }
        is_other
    }

    /// Reports that the sign or the word `right` belongs in the place of the one at `wrong`.
    pub(crate) fn error_instead(&mut self, right: &str, wrong: TextRange) {
        let wrong_sign = self.quote(wrong);
        self.error_at(
            S020::Instead {
                right,
                wrong: wrong_sign,
            },
            wrong,
        );
        // A `{` needs its `}` too.
        if right != "{" {
            let written = self.between_blanks(right, wrong);
            self.fix_last_error(Edit::safe_replace(self.anchor(wrong), written));
        }
    }

    /// [`Self::error_expected_here`] for what's missing whatever stands at the cursor, which is right. The
    /// quick fix writes it before a word or a value on its line, and a `,` before one on the next line too.
    pub(crate) fn error_missing_expected(&mut self, missing: Missing<'_>) {
        let message = self.message_of(missing);
        self.error_missing_here(message);
        let Some(written) = missing.written() else {
            self.fix_by_taking_out_joint();
            return;
        };
        let goes_on = !self.current_break_before() || missing == Missing::Comma;
        if goes_on && is_word_or_value(self.current()) {
            self.fix_last_error_by_adding(written);
        }
    }

    /// Has the quick fix of the error just reported write `text` where it's missing at the cursor.
    pub(crate) fn fix_last_error_by_adding(&mut self, text: &str) {
        let place = self.place_of_missing();
        if let Some(error) = self.last_error() {
            self.fix_error_by_adding(error, text, place);
        }
    }

    /// Has the quick fix of `error` write `text` at `place`, with a blank on each side where one belongs.
    pub(in crate::parser) fn fix_error_by_adding(
        &mut self,
        error: ErrorId,
        text: &str,
        place: TextRange,
    ) {
        let written = self.between_blanks(text, place);
        let edit = Edit::safe_replace(self.anchor(place), written);
        self.fix_error(error, edit);
    }

    /// The sign or the word `text` as it's written in `place`, with a blank on each side that needs one.
    fn between_blanks(&self, text: &str, place: TextRange) -> String {
        let is_blank = |c: Option<char>| c.is_none_or(char::is_whitespace);
        let before = self.text()[..place.start().into()].chars().next_back();
        let next = self.text()[place.end().into()..].chars().next();
        let touches_before = matches!(text, "," | ":" | ";" | ">" | "(" | ")") || is_blank(before);
        let touches_next = matches!(text, ">" | "(") || is_blank(next);
        let blank = |touches| if touches { "" } else { " " };
        format!("{}{text}{}", blank(touches_before), blank(touches_next))
    }

    /// What's said where `missing` isn't there.
    fn message_of(&self, missing: Missing<'_>) -> Message {
        let place = || self.behind(self.place_of_missing());
        match missing {
            Missing::Sign(missing) => S020::Bracket {
                missing,
                place: place(),
            }
            .into(),
            Missing::ArrowOfType => self.message_of(Missing::Sign("=>")),
            Missing::Comma => S020::Comma { place: place() }.into(),
            Missing::CommaOrNewLine => S020::CommaOrNewLine { place: place() }.into(),
            Missing::Colon => S020::Colon { place: place() }.into(),
            Missing::Arrow => S020::Arrow { place: place() }.into(),
            Missing::Word(word) => S020::Word {
                word,
                place: place(),
            }
            .into(),
            Missing::After(what) => self.message_after_last_token(what),
            Missing::Name => self.message_after_last_token(NoteId::MissingName),
            Missing::NameOf(kind) => self
                .message_of_declared(kind)
                .unwrap_or_else(|| S020::NameAfterAType { kind }.into()),
            Missing::Path => S020::Path {}.into(),
            Missing::ContentPath => S020::ContentPath {}.into(),
        }
    }

    /// Whether the token before the cursor is a [word that declares something](DECLARED).
    fn after_declaring_word(&self) -> bool {
        let last = self.last_token_range().unwrap_or_default();
        self.message_of_declared(&self.text()[last]).is_some()
    }

    /// That what `word` declares has no name, if it's [such a word](DECLARED).
    fn message_of_declared(&self, word: &str) -> Option<Message> {
        let (kind, example) = DECLARED.into_iter().find(|&(kind, _)| kind == word)?;
        Some(S020::Name { kind, example }.into())
    }

    /// The place of something missing at `gap`, in words: "after `Todo`".
    pub(in crate::parser) fn behind(&self, gap: TextRange) -> Arg {
        let Some(last) = self.token_before(gap) else {
            return note(NoteId::Here);
        };
        let text = &self.text()[last];
        if text.ends_with('"') {
            note(NoteId::AfterThisText)
        } else if is_one_word(text) {
            NoteId::AfterWord.with([self.quote(last)])
        } else {
            note(NoteId::Here)
        }
    }

    /// That `what` is missing after the token before the cursor. A word that declares something lacks the
    /// name of that, whatever comes first behind it.
    fn message_after_last_token(&self, what: NoteId) -> Message {
        let last = self.last_token_range().unwrap_or_default();
        self.message_of_declared(&self.text()[last])
            .unwrap_or_else(|| {
                let sign = self.quote(last);
                S065::Value { sign, what }.into()
            })
    }

    /// Reports what stands at the cursor as something that doesn't belong there. A `)`, `]` or `}` that
    /// closes nothing is reported as itself here too.
    pub(crate) fn error_leftover_here(&mut self) {
        if self.report_stray_close() {
            return;
        }
        let token = self.current_range();
        if self.at_code_tag_start() {
            let found = note(NoteId::ThisTag);
            let name = token.cover(self.nth_range(1));
            self.error_said_at(S020::Leftover { found }, token, name);
            return;
        }
        let whole = range_usize(token.start().into(), self.nth_end(0));
        let on_line = !self.text()[whole].contains('\n');
        let range = if on_line { whole } else { token };
        let found = self.leftover_in_words(range);
        self.error_said_at(S020::Leftover { found }, token, range);
    }

    /// Reports that the text at `range` doesn't belong where it stands.
    pub(crate) fn error_leftover(&mut self, range: TextRange) {
        let found = self.leftover_in_words(range);
        self.error_at(S020::Leftover { found }, range);
    }

    /// [`Self::error_leftover`] for text before the cursor, where the token at the cursor shows that nothing
    /// takes it.
    pub(crate) fn error_leftover_before_cursor(&mut self, range: TextRange) {
        let found = self.leftover_in_words(range);
        let token = self.current_range();
        self.error_said_at(S020::Leftover { found }, token, range);
    }

    /// [`Self::error_leftover`] for text that the line is right without: the quick fix takes it out.
    pub(crate) fn error_leftover_to_remove(&mut self, range: TextRange) {
        self.error_leftover(range);
        let removed = self.with_blanks_beside(range);
        self.fix_last_error(Edit::unsafe_replace(self.anchor(removed), ""));
    }

    /// `range` with the blanks that nothing needs once it's taken out: those before it at a line's end or
    /// where a sign touches it, and else those behind it, unless they keep apart what stands on both sides.
    pub(crate) fn with_blanks_beside(&self, range: TextRange) -> TextRange {
        let is_blank = |c: char| matches!(c, ' ' | '\t');
        let (from, to) = (usize::from(range.start()), usize::from(range.end()));
        let before = self.text()[..from].trim_end_matches(is_blank);
        let behind = self.text()[to..].trim_start_matches(is_blank);
        let starts_line = before.is_empty() || before.ends_with('\n');
        let ends_line = behind.is_empty() || behind.starts_with(['\n', '\r']);
        let is_touched = self.text()[to..].starts_with([';', ',', ')', ']', '}']);
        if (ends_line || is_touched) && !starts_line {
            range_usize(before.len(), to)
        } else if before.len() < from || starts_line || before.ends_with(['(', '[', '{']) {
            range_usize(from, self.text().len() - behind.len())
        } else {
            range
        }
    }

    /// How an error names the text at `range` that doesn't fit: a word, an attribute's name, a number or a sign quoted.
    pub(in crate::parser) fn leftover_in_words(&self, range: TextRange) -> Arg {
        let text = &self.text()[range];
        let is_sign = text.chars().all(|c| c.is_ascii_punctuation() && c != '"');
        let is_word = is_one_word(text.strip_prefix('@').unwrap_or(text));
        if is_word || is_sign {
            quoted(self.quote(range))
        } else if text.starts_with('"') {
            note(NoteId::ThisText)
        } else {
            note(NoteId::This)
        }
    }

    /// Reports that nothing follows the `.` or the `?.` before the cursor that it could read. The quick fix takes
    /// that out, unless a value is left behind it.
    pub(crate) fn error_nothing_after_dot(&mut self) {
        let dot = self.last_token_range().unwrap_or_default();
        let before = self.consumed_start(1).unwrap_or_default();
        let before = self.text()[before..dot.start().into()].trim_end();
        let before = if is_one_word(before) {
            quoted(Arg::Text(before.into()))
        } else {
            note(NoteId::ThisValue)
        };
        self.error_missing_here(S020::AfterADot { before });
        self.fix_by_taking_out(dot);
    }

    /// Eats a token of `kind`, or reports it missing, as `text`.
    pub(crate) fn expect(&mut self, kind: SyntaxKind, text: &str) -> bool {
        if self.eat(kind) {
            return true;
        }
        self.error_expected(Missing::token(text));
        false
    }

    /// Records that the line at the cursor is one of its own: the one above lacks what it needs, and
    /// this isn't it.
    pub(crate) fn note_own_line(&mut self) {
        self.own_line = Some(self.offset);
    }

    /// Whether the line at the cursor was told to be [one of its own](Self::note_own_line), so nothing
    /// in it goes on with the line above, a `-` neither.
    pub(crate) fn at_own_line(&self) -> bool {
        self.own_line == Some(self.offset)
    }

    /// Reports that `what` is missing at the cursor, after `after`.
    pub(crate) fn error_missing(&mut self, after: &str, what: NoteId) {
        let message = self.message_after(after, what);
        self.error_missing_here(message);
    }

    /// Reports that `what` is missing after `after` at the end of the line above the cursor: what stands at
    /// the cursor is a line of its own, which may have mistakes of its own.
    pub(crate) fn error_missing_above(&mut self, after: &str, what: NoteId) {
        let place = self.place_of_missing();
        let message = self.message_after(after, what);
        self.error_at(message, place);
    }

    /// That `what` is missing after `after`, the text before the cursor.
    fn message_after(&self, after: &str, what: NoteId) -> Message {
        match self.digits_of_percentage() {
            Some(digits) => S065::Percentage {
                digits: self.quote(digits),
            }
            .into(),
            None => S065::Value { sign: after, what }.into(),
        }
    }

    /// The number before the `%` before the cursor: `5%`, as other languages write a percentage.
    fn digits_of_percentage(&self) -> Option<TextRange> {
        let sign = self.last_token_range()?;
        let start = self.consumed_start(1)?;
        let digits = self.text()[start..sign.start().into()].trim_end();
        let is_percentage = &self.text()[sign] == "%" && digits.parse::<f64>().is_ok();
        is_percentage.then(|| range_usize(start, start + digits.len()))
    }

    /// The quick fix for the operator `op` before the cursor when no value follows it: it writes a percentage as
    /// Laros does, or takes the operator out. `>=` is two tokens, so `op` says where the operator starts.
    pub(crate) fn edit_of_operator_alone(&self, op: &str) -> Option<Edit> {
        let last = self.last_token_range()?;
        let before = self.text()[..last.end().into()].strip_suffix(op);
        let sign = before.map_or(last, |before| range_usize(before.len(), last.end().into()));
        Some(match self.digits_of_percentage() {
            Some(digits) => {
                let written = format!("{}pct", &self.text()[digits]);
                Edit::unsafe_replace(self.anchor(digits.cover(sign)), written)
            }
            None => Edit::unsafe_replace(self.anchor(self.with_blanks_beside(sign)), ""),
        })
    }

    /// [Gives](Self::fix_by_taking_out) the error just reported, that no type or no case follows the `is` or the
    /// `|` before the cursor, the quick fix that takes it out, where something stands before it that's right
    /// alone.
    pub(crate) fn fix_by_taking_out_joint(&mut self) {
        let (Some(sign), Some(before)) = (self.last_token_range(), self.consumed_start(1)) else {
            return;
        };
        let is_said = self.errors.list.last().map(|last| last.error.code()) == Some(Code::S065);
        let is_joint = is_said && matches!(&self.text()[sign], "|" | "is");
        if is_joint && !self.text()[before..].starts_with(['=', '|']) {
            self.fix_by_taking_out(sign);
        }
    }

    /// Gives the error just reported, that nothing follows the `sign` before the cursor, the quick fix that takes
    /// the sign out, unless a value is left behind it.
    pub(crate) fn fix_by_taking_out(&mut self, sign: TextRange) {
        if self.current_break_before() || !is_word_or_value(self.current()) {
            let removed = self.anchor(self.with_blanks_beside(sign));
            self.fix_last_error(Edit::unsafe_replace(removed, ""));
        }
    }
}

/// Whether `text` is one word or one number.
fn is_one_word(text: &str) -> bool {
    text.starts_with(|c: char| c.is_alphanumeric() || c == '_')
        && text
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '_' | '.'))
}
