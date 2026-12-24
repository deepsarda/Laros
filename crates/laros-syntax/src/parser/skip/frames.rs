//! What the skipper keeps of the constructs open in the region it skips: a frame for each, which says
//! how the lexer reads it and what ends it, and what a step decided about them.

use std::collections::BTreeMap;

use crate::SyntaxKind;
use crate::lexer::Mode;
use crate::parser::OuterEnd;
use crate::parser::markup::QuotedValue;

/// One construct open inside the skipped region.
#[derive(Debug)]
pub(super) enum Frame {
    /// Code inside brackets, ending at `close`.
    Code { close: SyntaxKind },
    /// The code of a one-line hole, a string's `${ }` or the `@{ }` of a quoted attribute
    /// value, ending at its `}` or with its line.
    Hole,
    /// The code of JSX's `{ }` in a tag, ending at its `}` or at a line break directly in it
    /// ([`Parser::finish_jsx_line`]): brackets inside, like a handler's body, may span lines.
    JsxBraces,
    /// What follows `@for`, `@match` or `@catch` in content: code up to and including its block.
    Control,
    /// What follows `@if` in content, or the `if` of an `else if`: code up to and including its
    /// block, and then, with `after_block`, the `else` that may continue it.
    If { after_block: bool },
    /// An `else` that continues an `@if`, or one more after the last, or the refused `@else` of
    /// content (`stray`): its block, or an `if`.
    Else { stray: bool },
    /// `style` in code, before its `{`.
    StyleHead,
    /// A style block's CSS, `depth` braces deep.
    Css { depth: usize },
    /// A string's contents.
    Str { multi: bool },
    /// A start tag's attributes; `name` is the tag's name once read.
    Tag { name: Option<String> },
    /// A quoted attribute value.
    AttrText(QuotedValue),
    /// An element's content, ending at `</name>`.
    Content { name: String },
    /// A list of type arguments or type parameters after its `<`, ending at `>`.
    Angle,
    /// A closing tag after its `</`.
    EndTag,
}

impl Frame {
    pub(super) const fn mode(&self) -> Mode {
        match self {
            Self::Code { .. }
            | Self::Hole
            | Self::JsxBraces
            | Self::Control
            | Self::If { .. }
            | Self::Else { .. }
            | Self::StyleHead
            | Self::Angle => Mode::Code,
            Self::Css { .. } => Mode::Css,
            Self::Str { multi: false } => Mode::StringSingle,
            Self::Str { multi: true } => Mode::StringMulti,
            Self::Tag { .. } | Self::EndTag => Mode::Tag,
            Self::AttrText(_) => Mode::AttrText,
            Self::Content { .. } => Mode::Content,
        }
    }

    /// The bracket that closes this frame's code, if it's code inside brackets.
    pub(super) const fn close(&self) -> Option<SyntaxKind> {
        match self {
            Self::Code { close } => Some(*close),
            Self::Hole | Self::JsxBraces => Some(SyntaxKind::R_BRACE),
            _ => None,
        }
    }

    /// The kind of the text around a one-line hole, in a string or a quoted value, and the
    /// quote that closes it.
    pub(super) const fn text_around_hole(&self) -> Option<(SyntaxKind, &'static str)> {
        match self {
            Self::Str { multi: false } => Some((SyntaxKind::STRING_TEXT, "\"")),
            Self::Str { multi: true } => Some((SyntaxKind::STRING_TEXT, "\"\"\"")),
            Self::AttrText(_) => Some((SyntaxKind::ATTR_TEXT, "\"")),
            _ => None,
        }
    }
}

/// The constructs open in the skipped region, innermost last, with where each starts, and where
/// the text around each one-line hole among them ends.
#[derive(Debug, Default)]
pub(super) struct Open {
    pub(super) frames: Vec<Frame>,
    pub(super) starts: Vec<usize>,
    pub(super) holes: Vec<OuterEnd>,
    /// How many of `frames` each bracket closes, and how many a closing tag of each name does.
    /// The skipper goes as deep as the text does, so a close that closes none of them must not
    /// walk them all.
    brackets: BTreeMap<SyntaxKind, usize>,
    elements: BTreeMap<String, usize>,
}

impl Open {
    pub(super) fn push(&mut self, frame: Frame, start: usize) {
        if let Some(close) = frame.close() {
            *self.brackets.entry(close).or_default() += 1;
        }
        if let Frame::Content { name } = &frame {
            *self.elements.entry(name.clone()).or_default() += 1;
        }
        self.frames.push(frame);
        self.starts.push(start);
    }

    /// Ends the innermost construct, and gives it back with where it starts.
    pub(super) fn pop(&mut self) -> Option<(Frame, usize)> {
        let (frame, start) = (self.frames.pop()?, self.starts.pop()?);
        if let Some(count) = frame.close().and_then(|c| self.brackets.get_mut(&c)) {
            *count -= 1;
        }
        if let Frame::Content { name } = &frame
            && let Some(count) = self.elements.get_mut(name)
        {
            *count -= 1;
        }
        Some((frame, start))
    }

    /// Whether the bracket `close` closes one of the constructs.
    pub(super) fn has_bracket(&self, close: SyntaxKind) -> bool {
        self.brackets.get(&close).is_some_and(|&count| count > 0)
    }

    /// Whether `</name>` closes one of the constructs.
    pub(super) fn has_element(&self, name: &str) -> bool {
        self.elements.get(name).is_some_and(|&count| count > 0)
    }
}

pub(super) const CODE_IN_PARENS: Frame = Frame::Code {
    close: SyntaxKind::R_PAREN,
};
pub(super) const CODE_IN_BRACKETS: Frame = Frame::Code {
    close: SyntaxKind::R_BRACKET,
};
pub(super) const CODE_IN_BRACES: Frame = Frame::Code {
    close: SyntaxKind::R_BRACE,
};

/// What one step of the skipper decided about the current token.
#[derive(Debug)]
pub(super) enum Step {
    /// Consume it.
    Consume,
    /// Consume the text of a quoted value from the cursor up to this byte.
    TextTo(usize),
    /// Consume it, inside a new frame.
    Push(Frame),
    /// Consume it, and replace the innermost frame.
    Replace(Frame),
    /// Replace the innermost frame without consuming it.
    ReplaceOnly(Frame),
    /// Consume it, closing the innermost frame.
    Pop,
    /// Close the innermost frame without consuming it.
    PopOnly,
    /// Stop skipping, leaving it for the code around the construct.
    Stop,
}
