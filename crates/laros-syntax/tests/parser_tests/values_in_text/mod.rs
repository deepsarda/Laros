//! The two rules of each text that inserts values: `@{name}` inserts a value, and a `\` in front of `@`,
//! `{` or `}` writes the sign itself. They hold in a page's text, in an attribute's value in quotes and in
//! every string, so what's copied from one to another shows the same there.

mod by_hand;
mod every_short_text;
mod model;

use laros_diagnostics::Code;
use laros_syntax::ast::{AstNode, StringExpr, StringPart, TextPiece};
use laros_syntax::{SyntaxElement, SyntaxKind, SyntaxNode};

use crate::{Diag, Entry, check};
use model::{Kind, Shown, show};

/// A place for a text that inserts values, with `§` for the text.
struct Place {
    kind: Kind,
    entry: Entry,
    code: &'static str,
}

const PLACES: [Place; 5] = [
    Place {
        kind: Kind::Page,
        entry: Entry::Content,
        code: "<p>§</p>\n",
    },
    Place {
        kind: Kind::Quoted,
        entry: Entry::Content,
        code: "<p title=\"§\">z</p>\n",
    },
    Place {
        kind: Kind::String,
        entry: Entry::Body,
        code: "x = \"§\"\n",
    },
    Place {
        kind: Kind::String,
        entry: Entry::Body,
        code: "x = \"\"\"\n  §\n  \"\"\"\n",
    },
    Place {
        kind: Kind::String,
        entry: Entry::Body,
        code: "x = sql\"§\"\n",
    },
];

/// What the compiler reads in one place, where bytes count from the start of the text there.
struct Seen {
    kind: Kind,
    input: String,
    /// Where the text starts in `input`.
    start: usize,
    shown: Vec<Shown>,
    diags: Vec<Diag>,
}

impl Seen {
    /// The error that starts before all others.
    fn first(&self) -> Option<&Diag> {
        self.diags.iter().min_by_key(|diag| diag.at.start)
    }

    /// Whether `error` is `code`, and starts at byte `at` of the text.
    fn is_at(&self, error: &Diag, code: Code, at: usize) -> bool {
        let at = self.start + at;
        (error.code, error.at.start) == (code, at)
    }
}

impl Place {
    fn see(&self, text: &str) -> Seen {
        let input = self.code.replace('§', text);
        let checked = check(self.entry, &input);
        Seen {
            kind: self.kind,
            start: self.code.find('§').expect("a place for the text"),
            shown: self.shown(&checked.root()),
            diags: checked.diags,
            input,
        }
    }

    /// What the first text of this kind in `root` shows.
    fn shown(&self, root: &SyntaxNode) -> Vec<Shown> {
        let mut shown = Vec::new();
        let first = |kind| root.descendants().find(|node| node.kind() == kind);
        let parts = match self.kind {
            Kind::Page => first(SyntaxKind::ELEMENT)
                .and_then(|p| p.children().find(|node| node.kind() == SyntaxKind::CONTENT)),
            Kind::Quoted => first(SyntaxKind::ATTR_VALUE_STR),
            Kind::String => {
                let string = first(SyntaxKind::STRING_EXPR).and_then(StringExpr::cast);
                for part in string.map(|it| it.value().parts).unwrap_or_default() {
                    match part {
                        StringPart::Text(text) => show(&mut shown, &text),
                        StringPart::Hole(hole) => shown.push(value_of(hole.syntax())),
                    }
                }
                None
            }
        };
        for part in parts.iter().flat_map(SyntaxNode::children_with_tokens) {
            match part {
                SyntaxElement::Node(node) => shown.push(value_of(&node)),
                SyntaxElement::Token(token) => {
                    if matches!(token.kind(), SyntaxKind::WHITESPACE | SyntaxKind::NEWLINE) {
                        show(&mut shown, token.text());
                    } else if let Some(piece) = TextPiece::cast(token) {
                        show(&mut shown, piece.value());
                    }
                }
            }
        }
        shown
    }
}

/// The value that `node` inserts: the code between its braces.
fn value_of(node: &SyntaxNode) -> Shown {
    let text = node.text().to_string();
    let code = text
        .strip_prefix("@{")
        .and_then(|rest| rest.strip_suffix('}'));
    Shown::Value(code.map_or(text.as_str(), str::trim).to_owned())
}
