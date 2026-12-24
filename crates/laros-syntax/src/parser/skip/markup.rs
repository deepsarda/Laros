//! The skipper's steps in tags and content, which end where the parser ends them, so the skipped
//! text is the same as the read text would be.

use crate::SyntaxKind;
use crate::lexer::{Mode, quoted_word_end, starts_at_keyword, tag_name_len};
use crate::parser::Parser;
use crate::parser::markup::{
    BareValue, QuotedValue, TagEnd, at_root_path, closing_name, is_void_element, misspells,
    unfinished_at,
};

use super::{CODE_IN_BRACES, Frame, Open, Step};

impl Parser<'_> {
    /// Consumes one piece of a start tag that belongs to none of its attributes: a whole `{…}`,
    /// `@{…}`, `"…"` or `@if (…) { … }`, or one token. Returns `false` when a `{` or a `"` it
    /// opens broke off at its line's end, and so took the tag's `>` with it.
    pub(crate) fn skip_tag_unit(&mut self) -> bool {
        let at = self.current_token_start();
        let frame = match self.current() {
            SyntaxKind::L_BRACE | SyntaxKind::AT_BRACE => Frame::JsxBraces,
            SyntaxKind::STRING_OPEN => self.quoted_value_frame(),
            SyntaxKind::ATTR_TEXT if starts_at_keyword(self.text(), at) => {
                self.bump_trivia();
                self.switch_mode(Mode::Content);
                if self.at(SyntaxKind::AT) {
                    self.skip_from(Frame::Else { stray: true }, Mode::Tag);
                } else {
                    self.skip_construct();
                    self.switch_mode(Mode::Tag);
                }
                return true;
            }
            _ => {
                self.skip_token();
                return true;
            }
        };
        self.skip_from(frame, Mode::Tag)
    }

    /// Whether nothing is left on the cursor's line of the code in JSX's braces.
    ///
    /// A `//` or a `/*` that runs on to the line's end is the last of that code, and taken with it,
    /// as text. Left to the markup around the braces, it would be text there too, where each tag in
    /// it opens braces and a comment of its own, which hide the rest of the line once more: in
    /// `<b { /* <b { /* <b { /*`, each `{` would have it read again.
    pub(super) fn finish_jsx_line(&mut self) -> bool {
        let line_end = self.end_of_line().min(self.text_end());
        let mut at = self.offset();
        loop {
            at = self.blanks_end(at);
            if at >= line_end {
                return true;
            }
            let rest = &self.text()[at..line_end];
            let close = match rest.strip_prefix("/*") {
                Some(body) => body.find("*/"),
                None if rest.starts_with("//") => None,
                None => return false,
            };
            match close {
                Some(close) => at += "/*".len() + close + "*/".len(),
                None => break,
            }
        }
        self.bump_text_to(SyntaxKind::ATTR_TEXT, line_end);
        true
    }

    /// The frame of the quoted value whose `"` is at the cursor.
    pub(super) fn quoted_value_frame(&mut self) -> Frame {
        let quote = self.current_token_start();
        Frame::AttrText(QuotedValue::opened_at(self, quote))
    }

    /// One step in a start tag, whose name is `name` once read.
    pub(super) fn skip_tag_step(
        &mut self,
        kind: SyntaxKind,
        name: Option<String>,
        open: &mut Open,
    ) -> Step {
        let content = |name: Option<String>| Frame::Content {
            name: name.unwrap_or_default(),
        };
        let is_void = name.as_deref().is_some_and(is_void_element);
        let kind = match name.as_deref() {
            Some(name)
                if matches!(kind, SyntaxKind::ATTR_NAME | SyntaxKind::ATTR_TEXT)
                    || at_root_path(self, name) =>
            {
                self.skip_bare_value(name);
                self.current()
            }
            _ => kind,
        };
        match kind {
            SyntaxKind::ATTR_NAME if name.is_none() => {
                let start = self.current_token_start();
                let len = tag_name_len(self.text(), start);
                let read = self.text()[start..start + len].to_owned();
                if let Some(Frame::Tag { name }) = open.frames.last_mut() {
                    *name = Some(read);
                }
                Step::Consume
            }
            SyntaxKind::STRING_OPEN => Step::Push(self.quoted_value_frame()),
            SyntaxKind::AT_BRACE => Step::Push(CODE_IN_BRACES),
            SyntaxKind::L_BRACE => Step::Push(Frame::JsxBraces),
            SyntaxKind::SLASH_GT => Step::Pop,
            SyntaxKind::GT if is_void => Step::Pop,
            SyntaxKind::GT => Step::Replace(content(name)),
            // Without its `>`, it ends where the parser ends one.
            _ => match unfinished_at(self, open.has_bracket(SyntaxKind::R_BRACE)) {
                Some(TagEnd::Unfinished) if !is_void => Step::ReplaceOnly(content(name)),
                Some(_) => Step::PopOnly,
                None => Step::Consume,
            },
        }
    }

    /// Consumes the attribute's value at the current token, a word in the tag named `tag`, when
    /// it's one with no quotes: up to a `{` in it, or to where the parser ends it, so that a `/>`
    /// after it closes the tag here when it does there.
    fn skip_bare_value(&mut self, tag: &str) {
        let start = self.current_token_start();
        if self.text()[..self.offset()].ends_with('=')
            && !self.current_break_before()
            && quoted_word_end(self.text(), start).is_none()
        {
            self.bump_trivia();
            let end = BareValue::new(tag, start).part_end(self, start);
            self.bump_text_to(SyntaxKind::ATTR_TEXT, end);
        }
    }

    /// One step in the content of the element `name`.
    pub(super) fn skip_content_step(&mut self, kind: SyntaxKind, name: &str, open: &Open) -> Step {
        match kind {
            SyntaxKind::AT_BRACE => Step::Push(CODE_IN_BRACES),
            SyntaxKind::AT_IF => Step::Push(Frame::If { after_block: false }),
            // The `@` of an `@else`.
            SyntaxKind::AT => Step::Push(Frame::Else { stray: true }),
            SyntaxKind::AT_FOR | SyntaxKind::AT_MATCH | SyntaxKind::AT_CATCH => {
                Step::Push(Frame::Control)
            }
            SyntaxKind::EOF => {
                // Content stops before a `<`: write the comments before it, then read
                // the tag in `Mode::Tag`.
                self.bump();
                self.switch_mode(Mode::Tag);
                match self.current() {
                    SyntaxKind::LT_SLASH => {
                        let close = closing_name(self);
                        if close == name {
                            Step::Replace(Frame::EndTag)
                        } else if open.has_element(close) {
                            // It closes an element further out in the skipped region.
                            Step::PopOnly
                        } else if self
                            .open_elements
                            .iter()
                            .any(|open| open.is_closed_by(close))
                        {
                            // It closes an element open around the construct: leave it.
                            Step::Stop
                        } else if misspells(close, name) {
                            Step::Replace(Frame::EndTag)
                        } else {
                            // It closes nothing: part of the skipped text.
                            Step::Push(Frame::EndTag)
                        }
                    }
                    SyntaxKind::LT => Step::Push(Frame::Tag { name: None }),
                    _ => Step::Consume,
                }
            }
            _ => Step::Consume,
        }
    }
}
