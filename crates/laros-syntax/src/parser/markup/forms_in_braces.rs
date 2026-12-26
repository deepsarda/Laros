//! What React and Svelte write in braces in page text, beside a value: `{open && <p>Hi</p>}`, `{#if open}`,
//! `{/* a note */}`. Laros has a form of its own for each, so each has a row in the table of words
//! (`rows/markup.rs`), which is asked for only where [the braces](super::braces) are a mistake already.
//!
//! **Svelte's blocks are made of several tags, and are one mistake**, said at the one that opens them.

use crate::lexer::starts_tag;

/// A form that has its row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Form {
    /// One that stands by itself, with its row.
    Alone(&'static str),
    /// Svelte's `{#if open}`, which opens a block, with its row.
    Opens(&'static str),
    /// Svelte's `{:else}`, which goes on with a block.
    GoesOn,
    /// Svelte's `{/if}`, which closes one.
    Closes,
}

impl Form {
    /// The form that `inside` is, all that a pair of braces holds.
    pub(super) fn of(inside: &str) -> Option<Self> {
        let inside = inside.trim();
        let sign = inside.chars().next()?;
        let word = inside[sign.len_utf8()..]
            .split(|c: char| !c.is_ascii_alphabetic())
            .next();
        match (sign, word?) {
            ('#', "if") => Some(Self::Opens("{#if}")),
            ('#', "each") => Some(Self::Opens("{#each}")),
            (':', "else") => Some(Self::GoesOn),
            ('/', "if" | "each") => Some(Self::Closes),
            ('@', "html") => Some(Self::Alone("{@html}")),
            _ if inside.starts_with("/*") => None,
            _ => Self::of_code(inside),
        }
    }

    /// The form of `code` that shows one of two things, or one only sometimes, or one for each item of a
    /// list, `items.map(…)`. It's told by what stands before the first tag, behind which it's page text.
    /// With no tag, an `&&` or a `.map(…)` may just as well be part of a value.
    fn of_code(code: &str) -> Option<Self> {
        let tag = code
            .match_indices('<')
            .find(|&(at, _)| starts_tag(code, at));
        let head = tag.map_or(code, |(at, _)| &code[..at]);
        if head.split_whitespace().any(|word| word == "?") {
            Some(Self::Alone("{… ? … : …}"))
        } else if tag.is_some() && (head.contains("&&") || head.contains(".map(")) {
            Some(Self::Alone("{… && …}"))
        } else {
            None
        }
    }
}

/// Where the name that the first `{#each names as name}` in `text` gives to each item starts. Behind an `@`
/// that's written to be seen, the braces are text.
pub(super) fn name_of_each(text: &str) -> Option<usize> {
    let start = text.find("{#each ")?;
    let (each, _) = text[start..].split_once('}')?;
    let name = start + each.rfind(" as ")? + " as ".len();
    let is_name = text[name..].starts_with(|c: char| c.is_ascii_alphabetic());
    (is_name && !text[..start].ends_with('@')).then_some(name)
}

/// What the comment in `braces` holds, when that's all that stands in them: ` a note ` for
/// `{/* a note */}`.
pub(super) fn comment_in(braces: &str) -> Option<&str> {
    let inside = braces.strip_prefix('{')?.strip_suffix('}')?.trim();
    let comment = inside.strip_prefix("/*")?.strip_suffix("*/")?;
    (!comment.contains("*/")).then_some(comment)
}
