//! Event list and `rowan` GreenNode replay builder (Compiler → 10. The front end → The parser → Its
//! method).
//!
//! Guarantees:
//! - Every byte of the source text is emitted in order (`lossless`).
//! - `forward_parent` chains from `precede` open outermost-first.
//! - Leading and trailing trivia are hoisted out of non-root nodes so no node
//!   starts or ends with trivia (while the root `SOURCE_FILE` keeps all file trivia).
//! - An `ERROR` node that no token went into isn't in the tree, wherever the parser completed it.

use laros_base::TextSize;
use rowan::GreenNode;

use crate::SyntaxKind;
use crate::parser::green::TreeBuilder;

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
    let mut tree = Replay::new(text);
    let mut chain: Vec<SyntaxKind> = Vec::new();
    for i in 0..events.len() {
        match events[i] {
            // A marker that never completed opens nothing.
            Event::Start {
                kind: SyntaxKind::EOF,
                ..
            }
            | Event::Tombstone => {}
            Event::Start {
                kind,
                forward_parent,
            } => {
                chain.push(kind);
                let mut at = i;
                let mut parent = forward_parent;
                while let Some(delta) = parent {
                    at += delta as usize;
                    let Event::Start {
                        kind,
                        forward_parent,
                    } = events[at]
                    else {
                        break;
                    };
                    if kind != SyntaxKind::EOF {
                        chain.push(kind);
                    }
                    events[at] = Event::Tombstone;
                    parent = forward_parent;
                }
                for kind in chain.drain(..).rev() {
                    tree.start(kind);
                }
            }
            Event::Token { kind, len } => tree.token(kind, len),
            Event::Trivia { kind, len } => tree.trivia.push((kind, len)),
            Event::Finish => tree.finish(),
        }
    }
    debug_assert_eq!(
        tree.cursor,
        text.len(),
        "replay did not consume entire input (consumed {} of {} bytes)",
        tree.cursor,
        text.len()
    );
    tree.builder.finish()
}

/// The tree as far as the events were replayed. Trivia goes to the outermost place it can stand at,
/// so no node but the root starts or ends with some: it waits until a token or a node's end tells
/// that the nodes just opened aren't empty, and stands before all of those, and after every node
/// that ends while it waits. Each event is put in its place once, so the time doesn't grow with how
/// many nodes start or end where trivia stands.
struct Replay<'a> {
    text: &'a str,
    /// Where the next token's text starts.
    cursor: usize,
    builder: TreeBuilder<'a>,
    /// How many nodes were opened and not yet closed, `starts` among them.
    depth: usize,
    /// The trivia since the last token, not in the tree yet.
    trivia: Vec<(SyntaxKind, TextSize)>,
    /// The nodes opened since the last token or end of a node, not in the tree yet.
    starts: Vec<SyntaxKind>,
}

impl<'a> Replay<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            text,
            cursor: 0,
            builder: TreeBuilder::default(),
            depth: 0,
            trivia: Vec::new(),
            starts: Vec::new(),
        }
    }

    fn start(&mut self, kind: SyntaxKind) {
        self.depth += 1;
        if self.depth == 1 {
            self.builder.start_node(kind); // the root keeps all of the file's trivia
        } else {
            self.starts.push(kind);
        }
    }

    fn token(&mut self, kind: SyntaxKind, len: TextSize) {
        self.open_starts();
        self.put_trivia();
        self.leaf(kind, len);
    }

    fn finish(&mut self) {
        // The node still waits, so nothing went into it.
        if self.starts.last() == Some(&SyntaxKind::ERROR) {
            self.starts.pop();
            self.depth -= 1;
            return;
        }
        self.open_starts();
        self.depth = self.depth.saturating_sub(1);
        if self.depth == 0 {
            self.put_trivia();
        }
        self.builder.finish_node();
    }

    /// Opens the nodes that wait, after the trivia.
    fn open_starts(&mut self) {
        if self.starts.is_empty() {
            return;
        }
        self.put_trivia();
        for kind in self.starts.drain(..) {
            self.builder.start_node(kind);
        }
    }

    fn put_trivia(&mut self) {
        let mut trivia = std::mem::take(&mut self.trivia);
        for (kind, len) in trivia.drain(..) {
            self.leaf(kind, len);
        }
        self.trivia = trivia; // for its room
    }

    fn leaf(&mut self, kind: SyntaxKind, len: TextSize) {
        let end = self.cursor + usize::from(len);
        self.builder.token(kind, &self.text[self.cursor..end]);
        self.cursor = end;
    }
}
