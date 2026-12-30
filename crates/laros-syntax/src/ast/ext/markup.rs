//! What a timer's word, an attribute's name and a piece of markup text say, read from their
//! tokens once here: they are contextual words and escapes, not token kinds of their own.

use crate::ast::support::token_of;
use crate::ast::{AstNode, EndTag, StartTag, TagAttribute, TimerExpr};
use crate::lexer::escape_len;
use crate::{SyntaxElement, SyntaxKind, SyntaxToken};

/// Which timer a `TIMER_EXPR` is, by the word it starts with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TimerKind {
    /// `after (d) { … }`: once, after `d`.
    After,
    /// `every (d) { … }`: every `d`.
    Every,
    /// `everyFrame (Duration dt) { … }`: on every frame.
    EveryFrame,
}

impl TimerExpr {
    /// The timer its word names. `None` only for a node whose first token is none of
    /// them, which the parser never builds.
    #[must_use]
    pub fn kind(&self) -> Option<TimerKind> {
        let word = self
            .syntax()
            .children_with_tokens()
            .filter_map(SyntaxElement::into_token)
            .find(|token| !token.kind().is_trivia())?;
        match word.text() {
            "after" => Some(TimerKind::After),
            "every" => Some(TimerKind::Every),
            "everyFrame" => Some(TimerKind::EveryFrame),
            _ => None,
        }
    }
}

/// What an attribute's name says before its `:`, when that's one of the prefixes
/// markup gives a meaning (Language specification → Markup).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttrPrefix {
    /// No prefix: `class`, `href`, `aria-label`.
    Plain,
    /// `on:click`: an event handler.
    On,
    /// `class:dark`: a class binding, set when its value is true.
    Class,
    /// `style:--level`: a style binding.
    Style,
}

/// Each prefix, and an attribute that has it.
const PREFIXES: [(&str, AttrPrefix, &str); 3] = [
    ("on:", AttrPrefix::On, "on:click=@{save}"),
    ("class:", AttrPrefix::Class, "class:open=@{isOpen}"),
    ("style:", AttrPrefix::Style, "style:--level=@{percent}"),
];

impl AttrPrefix {
    /// The prefix of `name` and what follows it: `on:click` is `On` and `click`; a name
    /// with no prefix markup knows is `Plain` and the whole name.
    #[must_use]
    pub fn split(name: &str) -> (Self, &str) {
        PREFIXES
            .into_iter()
            .find_map(|(prefix, kind, _)| name.strip_prefix(prefix).map(|rest| (kind, rest)))
            .unwrap_or((Self::Plain, name))
    }

    /// An attribute that has what `name` lacks, where `name` is only a prefix: `on:click=@{save}` for `on:`.
    pub(crate) fn example_for(name: &str) -> Option<&'static str> {
        let row = PREFIXES.into_iter().find(|(prefix, ..)| *prefix == name);
        row.map(|(_, _, example)| example)
    }
}

impl StartTag {
    /// The element's name, as written: `Card` in `<Card title="a">`.
    #[must_use]
    pub fn name_token(&self) -> Option<SyntaxToken> {
        token_of(self.syntax(), SyntaxKind::TAG_NAME)
    }
}

impl EndTag {
    /// The name it closes, as written: `Card` in `</Card>`.
    #[must_use]
    pub fn name_token(&self) -> Option<SyntaxToken> {
        token_of(self.syntax(), SyntaxKind::TAG_NAME)
    }
}

impl TagAttribute {
    /// The attribute's name token, `on:click` whole.
    #[must_use]
    pub fn name_token(&self) -> Option<SyntaxToken> {
        token_of(self.syntax(), SyntaxKind::ATTR_NAME)
    }

    /// Whether the attribute is written with `=`, a value missing after it included.
    #[must_use]
    pub fn has_eq(&self) -> bool {
        self.syntax()
            .children_with_tokens()
            .any(|element| element.kind() == SyntaxKind::EQ)
    }
}

/// A piece of an element's text or of a quoted attribute value. The lexer gives an [escape](escape_len),
/// like `\@` or `\{`, a token of its own, so a piece is either one or text with none in it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TextPiece(SyntaxToken);

impl TextPiece {
    /// The token as a piece of text, if it's `MARKUP_TEXT` or `ATTR_TEXT`.
    #[must_use]
    pub fn cast(token: SyntaxToken) -> Option<Self> {
        matches!(
            token.kind(),
            SyntaxKind::MARKUP_TEXT | SyntaxKind::ATTR_TEXT
        )
        .then_some(Self(token))
    }

    #[must_use]
    pub fn syntax(&self) -> &SyntaxToken {
        &self.0
    }

    /// The text the piece stands for: an escape's second half, and the piece's own text otherwise.
    #[must_use]
    pub fn value(&self) -> &str {
        let text = self.0.text();
        let is_row = text.bytes().all(|byte| byte == b'\\');
        let is_escape = if is_row {
            // The sign that makes a row of `\` an escape stands in the next piece, or starts a hole.
            let next = self.0.next_token();
            next.is_some_and(|next| next.text().starts_with(['@', '{', '}']))
        } else {
            escape_len(text, 0) == Some(text.len())
        };
        if is_escape {
            &text[text.len() / 2..]
        } else {
            text
        }
    }
}
