//! The parser's step limit. Every loop of the parser takes a token or leaves (Compiler → 10. The front
//! end → What it takes, and what it gives, rule 3), so a parse that goes on without moving the cursor
//! has a bug, and left alone it would add nodes until the machine's memory is full. It stops here
//! instead, with a panic that says where it stood.
//!
//! What takes no token is counted from the cursor's last move: each token looked at, ahead of the
//! cursor or read again, each node opened or closed, and each error. That's measured by where the
//! cursor stands and never by the tokens taken, since one that a string left open swallowed is
//! taken where the cursor already is.

use std::cell::Cell;

use super::Parser;
use crate::SyntaxKind;
use crate::parser::event::Event;

/// Something the parser does that doesn't move the cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::parser) enum Step {
    /// Looking at a token.
    Look,
    /// Opening or closing a node.
    Node,
    /// Reporting an error.
    Error,
    /// Reading one more token ahead where the text has already ended.
    PastEnd,
}

impl Step {
    /// What the step counts for: one look, or more when it keeps something in memory.
    const fn cost(self) -> u64 {
        match self {
            Self::Look => 1,
            Self::Node => 16,
            Self::Error | Self::PastEnd => 64,
        }
    }
}

/// The steps since the cursor last moved, and how many there may be.
#[derive(Debug)]
pub(super) struct Steps {
    /// Where the cursor stood at the last step.
    at: Cell<usize>,
    cost: Cell<u64>,
    most: u64,
}

impl Steps {
    /// What the constructs around the cursor may cost, however long the text: up to 1,000 can end
    /// at one place, each with some looks, nodes and errors. The most known is less than a tenth.
    const AROUND_CURSOR: u64 = 2_000_000;

    /// What each byte of the text may cost. A token has at least one, and a look ahead may read all
    /// the tokens that are left, a few times over. The most known is a quarter.
    const PER_BYTE: u64 = 128;

    pub(super) const fn for_text(text: &str) -> Self {
        Self {
            at: Cell::new(0),
            cost: Cell::new(0),
            most: Self::AROUND_CURSOR + Self::PER_BYTE * text.len() as u64,
        }
    }
}

/// How much of the text on each side of the cursor the panic shows.
const SHOWN_CHARS: usize = 80;

/// Where the last `count` characters of `text` start.
fn last_chars(text: &str, count: usize) -> usize {
    let starts = text.char_indices().rev().map(|(at, _)| at);
    starts.take(count).last().unwrap_or(0)
}

impl Parser<'_> {
    /// Counts `step`.
    ///
    /// # Panics
    ///
    /// When the parser has gone on for so long without moving the cursor that it never will.
    #[inline]
    pub(in crate::parser) fn count_step(&self, step: Step) {
        let steps = &self.steps;
        if steps.at.get() != self.offset {
            steps.at.set(self.offset);
            steps.cost.set(0);
        }
        let cost = steps.cost.get() + step.cost();
        steps.cost.set(cost);
        if cost > steps.most {
            self.panic_stuck();
        }
    }

    /// Adds an event that opens or closes a node. The others come with text, which moves the cursor.
    pub(super) fn push_node_event(&mut self, event: Event) {
        self.count_step(Step::Node);
        self.events.push(event);
    }

    #[cold]
    #[inline(never)]
    fn panic_stuck(&self) -> ! {
        let (before, after) = self.text.split_at(self.offset);
        let line = before.matches('\n').count() + 1;
        let column = before.chars().rev().take_while(|&c| c != '\n').count() + 1;
        let around: Vec<_> = self
            .nest
            .iter()
            .rev()
            .map(|open| open.nest)
            .take(8)
            .collect();
        let last_node = self.events.iter().rev().find_map(|event| match event {
            Event::Start { kind, .. } if *kind != SyntaxKind::EOF => Some(*kind),
            _ => None,
        });
        panic!(
            "the parser is stuck, which is a bug in Laros. It stands at {file}:{line}:{column} \
             (byte {offset}), after {before:?} and before {after:?}. It reads {mode:?} in the \
             {pass} parse, inside {around:?} (innermost first), and the last node it finished is \
             {last_node:?}.",
            file = self.file,
            offset = self.offset,
            before = &before[last_chars(before, SHOWN_CHARS)..],
            after = after.chars().take(SHOWN_CHARS).collect::<String>(),
            mode = self.mode,
            pass = if self.indent_recovery.is_some() {
                "second"
            } else {
                "first"
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use std::panic::{AssertUnwindSafe, catch_unwind};

    use laros_base::FilePath;
    use laros_diagnostics::messages::S019;

    use super::*;
    use crate::parser::Nest;
    use crate::parser::decls::parse_source_file;
    use crate::parser::indent::IndentRecovery;

    fn file() -> FilePath {
        FilePath::new("routes/shop/page.lr").expect("the path is valid")
    }

    /// The message `parser` panics with when it does `again` over and over. The last round is the
    /// first that must be past the limit, each costing `cost`, so a parser with no limit ends too.
    fn stuck(parser: &mut Parser<'_>, cost: u64, mut again: impl FnMut(&mut Parser<'_>)) -> String {
        let rounds = parser.steps.most / cost + 1;
        let caught = catch_unwind(AssertUnwindSafe(|| {
            for _ in 0..rounds {
                again(parser);
            }
        }));
        let panic = caught.expect_err("the parser goes on past its limit");
        let message = panic.downcast::<String>();
        *message.expect("the panic's message is formatted")
    }

    #[test]
    fn looking_at_a_token_forever_stops_with_a_message_that_says_where() {
        // The cursor is past the `=`: on line 2, after 14 characters and 15 bytes of it, and after
        // 17 bytes of the text.
        let text = "a\nb <!-- é --> = c";
        let file = file();
        let mut p = Parser::new(&file, text, false, None);
        for _ in ["a", "b", "="] {
            p.bump();
        }
        assert_eq!(
            stuck(&mut p, Step::Look.cost(), |p| {
                p.current();
            }),
            "the parser is stuck, which is a bug in Laros. It stands at routes/shop/page.lr:2:15 \
             (byte 17), after \"a\\nb <!-- é --> =\" and before \" c\". It reads Code in the \
             first parse, inside [] (innermost first), and the last node it finished is None."
        );
    }

    #[test]
    fn opening_and_closing_nodes_forever_stops_before_it_fills_the_memory() {
        // Three characters of two bytes are among the last 80 before the cursor, and one is the
        // 80th after it.
        let before = format!("{}(\n[ééé{}", "x".repeat(200), "y".repeat(100));
        let text = format!("{before} {}éz", "w".repeat(78));
        let file = file();
        let second = IndentRecovery {
            suspects: Vec::new(),
        };
        let mut p = Parser::new(&file, &text, false, Some(second));
        p.bump();
        let message = p.nested(Nest::Paren, |p| {
            p.bump();
            let message = p.nested(Nest::Bracket, |p| {
                p.bump();
                while p.offset < before.len() {
                    p.bump();
                }
                // A node's start, and its end.
                let message = stuck(p, 2 * Step::Node.cost(), |p| {
                    let node = p.start();
                    node.complete(p, SyntaxKind::ARG_LIST);
                });
                let events = p.events.len() * size_of::<Event>();
                assert!(events < 8 << 20, "{events} bytes of events");
                message
            });
            message.expect("the brackets are read")
        });
        assert_eq!(
            message.expect("the parentheses are read"),
            format!(
                "the parser is stuck, which is a bug in Laros. It stands at \
                 routes/shop/page.lr:2:105 (byte {}), after {:?} and before {:?}. It reads Code in \
                 the second parse, inside [Bracket, Paren] (innermost first), and the last node \
                 it finished is Some(ARG_LIST).",
                before.len(),
                "y".repeat(80),
                format!(" {}é", "w".repeat(78)),
            )
        );
    }

    /// Everything else a loop may do without moving the cursor.
    #[test]
    fn reporting_errors_and_reading_past_the_end_forever_stop_too() {
        let file = file();
        let expected = |place: &str| {
            format!(
                "the parser is stuck, which is a bug in Laros. It stands at routes/shop/page.lr:\
                 {place}. It reads Code in the first parse, inside [] (innermost first), and the \
                 last node it finished is None."
            )
        };

        let mut p = Parser::new(&file, "a\nb", false, None);
        p.bump();
        let message = stuck(&mut p, Step::Error.cost(), |p| {
            let range = p.current_range();
            p.error_over(S019 {}, range);
        });
        assert_eq!(
            message,
            expected("1:2 (byte 1), after \"a\" and before \"\\nb\"")
        );

        let mut p = Parser::new(&file, "a\nb", false, None);
        p.bump();
        p.bump();
        let mut ahead = 0;
        let message = stuck(&mut p, Step::PastEnd.cost(), |p| {
            p.nth(ahead);
            ahead += 1;
        });
        assert_eq!(
            message,
            expected("2:2 (byte 3), after \"a\\nb\" and before \"\"")
        );
    }

    /// The limit is far from what valid text needs, whatever its shape: with a hundredth of it, a long
    /// one still parses to its end.
    #[test]
    fn a_long_valid_text_takes_less_than_a_hundredth_of_the_limit() {
        let component = "component C(string a, List<number> b) {\n  \
             <ul class=\"d e\" id=@{a}>@for (number n of b; key n) { <li>@{n} f</li> }</ul>\n  \
             string g = if (b.length > 1) a else \"h @{a}\"\n  \
             style { li { color: red } }\n}\n";
        let open_and_close = |open: &str, close: &str, count: usize| {
            format!("{}{}", open.repeat(count), close.repeat(count))
        };
        let texts = [
            component.repeat(2_000),
            format!("List<number> a = [{}]\n", "1, f(2), ".repeat(20_000)),
            format!("List<number> a = [\n{}]\n", "  [1, 2],\n".repeat(20_000)),
            format!("List<number> a = 1{}\n", " + b".repeat(20_000)),
            format!("List<number> a = b{}\n", "\n  .c(1)".repeat(20_000)),
            format!("List<number> a = {}\n", open_and_close("[", "]", 999)),
            format!("component C() {{\n{}}}\n", "  a = b < c\n".repeat(20_000)),
            format!(
                "component C() {{ {} }}\n",
                open_and_close("<b>", "</b>", 990)
            ),
        ];
        let file = file();
        for text in texts {
            let shown = &text[..60];
            let mut p = Parser::new(&file, &text, false, None);
            p.steps.most /= 100;
            parse_source_file(&mut p);
            assert_eq!(p.offset, text.len(), "{shown:?}");
            let (_, errors) = p.finish();
            assert_eq!(errors.first(), None, "{shown:?}");
        }
    }
}
