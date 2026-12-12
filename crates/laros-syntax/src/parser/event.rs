//! Event list and `rowan` GreenNode replay builder (`docs/design.md:28372-28420`).
//!
//! Guarantees:
//! - Every byte of the source text is emitted in order (`lossless`).
//! - `forward_parent` chains from `precede` open outermost-first.
//! - Leading and trailing trivia are hoisted out of non-root nodes so no node
//!   starts or ends with trivia (while the root `SOURCE_FILE` keeps all file trivia).

use laros_base::TextSize;
use rowan::{GreenNode, GreenNodeBuilder, Language};

use crate::{LarosLanguage, SyntaxKind};

/// Flat parser event emitted during recursive descent before tree construction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Event {
    /// Opens a composite CST node. `forward_parent` is a relative offset forward
    /// in the event stream created by `CompletedMarker::precede`.
    Start {
        kind: SyntaxKind,
        forward_parent: Option<u32>,
    },
    /// Consumes a non-trivia leaf token of length `len` bytes.
    Token { kind: SyntaxKind, len: TextSize },
    /// Consumes a trivia leaf token of length `len` bytes.
    Trivia { kind: SyntaxKind, len: TextSize },
    /// Closes the innermost open composite node.
    Finish,
    /// Abandoned marker slot (skipped during replay).
    Tombstone,
}

/// Replays `events` over `text` into an immutable lossless `rowan::GreenNode`.
pub(crate) fn replay(text: &str, mut events: Vec<Event>) -> GreenNode {
    // Hoist leading trivia out of non-root Start nodes and trailing trivia out of
    // non-root Finish nodes so no inner CST node starts or ends with trivia.
    hoist_trivia(&mut events);

    let mut builder = GreenNodeBuilder::new();
    let mut cursor = 0usize;

    // `hoist_trivia` has already resolved all `forward_parent` chains and removed `Tombstone`/`EOF` starts.
    for ev in events {
        match ev {
            Event::Start { kind, .. } => {
                debug_assert_ne!(kind, SyntaxKind::EOF);
                builder.start_node(LarosLanguage::kind_to_raw(kind));
            }
            Event::Token { kind, len } | Event::Trivia { kind, len } => {
                let n = usize::from(len);
                let slice = &text[cursor..cursor + n];
                builder.token(LarosLanguage::kind_to_raw(kind), slice);
                cursor += n;
            }
            Event::Finish => {
                builder.finish_node();
            }
            Event::Tombstone => {}
        }
    }

    debug_assert_eq!(
        cursor,
        text.len(),
        "replay did not consume entire input (consumed {cursor} of {} bytes)",
        text.len()
    );

    builder.finish()
}

/// Moves trivia immediately after a non-root `Start` to just before that `Start`,
/// and trivia immediately before a non-root `Finish` to just after that `Finish`,
/// while keeping all `forward_parent` relative offsets intact!
///
/// Because `forward_parent` indices point forward across `Event` indices, we
/// perform trivia hoisting on a normalized stream *after* resolving `forward_parent`
/// chains into flat `Start`s.
fn hoist_trivia(events: &mut Vec<Event>) {
    // Pass 1: flatten `forward_parent` chains into explicit `Start` events so
    // subsequent trivia swaps cannot invalidate relative `forward_parent` offsets.
    let mut flat: Vec<Event> = Vec::with_capacity(events.len());
    let mut chain: Vec<SyntaxKind> = Vec::new();

    for i in 0..events.len() {
        match events[i] {
            Event::Start {
                kind,
                forward_parent,
            } => {
                if kind == SyntaxKind::EOF {
                    continue;
                }
                chain.clear();
                chain.push(kind);
                let mut idx = i;
                let mut fp = forward_parent;
                while let Some(delta) = fp {
                    idx += delta as usize;
                    if let Event::Start {
                        kind: pk,
                        forward_parent: nfp,
                    } = events[idx]
                    {
                        if pk != SyntaxKind::EOF {
                            chain.push(pk);
                        }
                        events[idx] = Event::Tombstone;
                        fp = nfp;
                    } else {
                        break;
                    }
                }
                for pk in chain.drain(..).rev() {
                    flat.push(Event::Start {
                        kind: pk,
                        forward_parent: None,
                    });
                }
            }
            Event::Tombstone => {}
            other => flat.push(other),
        }
    }

    // Pass 2: hoist leading trivia out of non-root `Start` events.
    // A `Start` at index 0 is the root node (keep its leading trivia inside the root).
    let mut depth = 0usize;
    let mut idx = 0usize;
    while idx < flat.len() {
        match flat[idx] {
            Event::Start { .. } => {
                depth += 1;
                idx += 1;
            }
            Event::Finish => {
                depth = depth.saturating_sub(1);
                idx += 1;
            }
            Event::Trivia { .. } if depth > 1 => {
                // If preceded immediately by one or more non-root `Start`s (depth > 1),
                // bubble this trivia backward past all contiguous non-root `Start`s.
                let mut j = idx;
                let mut cur_depth = depth;
                while j > 1 && cur_depth > 1 {
                    if matches!(flat[j - 1], Event::Start { .. }) {
                        flat.swap(j - 1, j);
                        j -= 1;
                        cur_depth -= 1;
                    } else {
                        break;
                    }
                }
                idx += 1;
            }
            Event::Trivia { .. } | Event::Token { .. } | Event::Tombstone => {
                idx += 1;
            }
        }
    }

    // Pass 3: push trailing trivia out of non-root `Finish` events (stop before final root Finish).
    let last_idx = flat.len().saturating_sub(1);
    let mut i = last_idx;
    while i > 0 {
        i -= 1;
        if matches!(flat[i], Event::Trivia { .. }) {
            let mut j = i;
            // Bubble trivia forward past any contiguous non-root `Finish` events.
            while j + 1 < last_idx && matches!(flat[j + 1], Event::Finish) {
                flat.swap(j, j + 1);
                j += 1;
            }
        }
    }

    *events = flat;
}
