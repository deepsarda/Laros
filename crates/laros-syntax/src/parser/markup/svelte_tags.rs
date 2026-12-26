//! Svelte's `{:else}`, `{/if}` and `{/each}` in the block of Laros's own `@if (…) {` or `@for (…) {`: whoever
//! writes the opening right may still go on as in Svelte. Each is one error, with its row in the table of
//! words (`rows/markup.rs`). Behind an `{#if}` they're page text, and part of
//! [that mistake](super::forms_in_braces).

use laros_base::TextRange;
use laros_diagnostics::{Diagnostic, Edit, words::Place};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::cursor::MarkupBlock;
use crate::parser::{Parser, stmt};

/// Reads the block of an `@if`, of its `else` or of an `@for`.
pub(super) fn parse_block(p: &mut Parser<'_>, block: MarkupBlock) {
    let ctx = p.ctx().in_markup_block(p.nest.len() + 1, block);
    p.with_ctx(ctx, stmt::parse_ui_body);
}

/// The tag at the cursor, among the statements of a block of markup, by its row, and where it stands.
fn tag_at(p: &mut Parser<'_>) -> Option<(&'static str, TextRange)> {
    if !p.at(SyntaxKind::L_BRACE) || p.markup_block().is_none() {
        return None;
    }
    let start = p.current_token_start();
    let line = p.rest_in_reach(start).lines().next()?;
    let (inside, _) = line[1..].split_once('}')?;
    let row = match inside.trim() {
        "/if" => "{/if}",
        "/each" => "{/each}",
        ":else" => "{:else}",
        tag if tag.starts_with(":else if") => "{:else if}",
        _ => return None,
    };
    Some((row, range_usize(start, start + inside.len() + "{}".len())))
}

/// Whether an `{/if}` or an `{/each}` stands at the cursor, in place of the block's `}`.
pub(in crate::parser) fn at_svelte_close(p: &mut Parser<'_>) -> bool {
    tag_at(p).is_some_and(|(row, _)| row.starts_with("{/"))
}

/// Reads the [`at_svelte_close`] at the cursor as the end of its block. Returns whether there was one.
pub(in crate::parser) fn eat_svelte_close(p: &mut Parser<'_>) -> bool {
    let is_close = at_svelte_close(p);
    if is_close {
        eat_tag(p);
    }
    is_close
}

/// Reads the `{:else}` or `{:else if …}` at the cursor, if there's one. What stands below it is read as
/// more of the same block.
pub(in crate::parser) fn eat_svelte_else(p: &mut Parser<'_>) -> bool {
    let is_else = tag_at(p).is_some_and(|(row, _)| row.starts_with("{:"));
    if is_else {
        eat_tag(p);
    }
    is_else
}

/// Takes the tag at the cursor as one error node with its error.
fn eat_tag(p: &mut Parser<'_>) {
    let Some((row, at)) = tag_at(p) else {
        return;
    };
    let mut error = Diagnostic::of_known_word(row, Place::PageText, p.anchor(at));
    // An `@for` has no `else`.
    if row == "{:else}" && p.markup_block() == Some(MarkupBlock::If) {
        error = error.with_edit(Edit::unsafe_replace(p.anchor(at), "} else {"));
    }
    p.bump_trivia();
    p.record(error, at);
    let err = p.start();
    p.bump_text_to(SyntaxKind::MARKUP_TEXT, at.end().into());
    err.complete(p, SyntaxKind::ERROR);
}
