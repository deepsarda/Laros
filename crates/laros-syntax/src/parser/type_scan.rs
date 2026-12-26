//! Reading a type ahead of the cursor, without writing events: what tells a declaration from an
//! expression, a lambda from a value in parentheses and type arguments from less-than (Compiler →
//! 10. The front end → The parser → Where the grammar alone can't choose).
//!
//! **Its cost is in line with the text, whatever the text is.** Nothing limits how long or how
//! deep a type it recognizes is, since a limit would refuse code that is right. So:
//!
//! - It's a loop with a stack of its own, never a recursion.
//! - **No stretch of text is read again and again.** Every `(` that may start a lambda and every
//!   name that may start a record is asked about on its own, so in `((((…` each would read all
//!   the rest. A long scan is kept, with the types inside it, by where each starts, and asking
//!   again there gives the answer.

use std::collections::BTreeMap;

use crate::SyntaxKind;
use crate::parser::{CodeFrom, Parser};

/// The scans kept, by where each started.
#[derive(Debug, Default)]
pub(super) struct TypeScans(BTreeMap<CodeFrom, Scan>);

/// What a scan found.
#[derive(Debug, Clone, Copy)]
struct Scan {
    /// The byte offset of the token after the type, or `None` when no type starts there.
    end: Option<usize>,
    /// The byte offset of the last token it read.
    read_to: usize,
    /// In the second parse, the line up to there that read as the end of the text. An opening
    /// read since may have changed which line that is, and then the scan holds no more.
    cut_at: Option<usize>,
}

/// A scan that read fewer tokens than this costs less to repeat than to keep, and nearly every
/// type is shorter.
const TOKENS_WORTH_KEEPING: usize = 8;

/// A part of a type the scan is inside.
#[derive(Debug, Clone, Copy)]
struct Part {
    /// The lookahead index of the type it's part of.
    start: usize,
    kind: PartKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PartKind {
    /// The `< >` after a type's name.
    TypeArgs,
    /// The `< >` of a call, which is all that's asked for.
    CallTypeArgs,
    /// `( )`: around a type, or a function type's parameters, which `several` types must be.
    Parens { several: bool },
    /// After the `=>` of a function type.
    Result,
}

/// What the scan does at the token it's at.
#[derive(Debug, Clone, Copy)]
enum Step {
    /// Read a type.
    Type,
    /// Read what may stand after the type that was read, like its `?`.
    Suffixes,
    /// Go on after a whole type.
    Ended,
}

impl Parser<'_> {
    /// Scans `< TypeArg (, TypeArg)* >` starting at lookahead index `i`.
    /// Returns the index immediately after the matching `>`, or `None`.
    pub(super) fn scan_type_args_lookahead(&mut self, i: usize) -> Option<usize> {
        if self.nth(i) != SyntaxKind::LT {
            return None;
        }
        let list = Part {
            start: i,
            kind: PartKind::CallTypeArgs,
        };
        self.scan(i + 1, vec![list])
    }

    /// Scans a syntactic `Type` starting at lookahead index `i`: the index after it, or `None`.
    /// Never crosses mode switches.
    pub(crate) fn scan_type_lookahead(&mut self, i: usize) -> Option<usize> {
        self.scan(i, Vec::new())
    }

    /// Reads on from lookahead index `i`, where a type starts inside `parts`, innermost last, to the
    /// end of the outermost one.
    fn scan(&mut self, mut i: usize, mut parts: Vec<Part>) -> Option<usize> {
        let mut step = Step::Type;
        loop {
            let next = match step {
                Step::Type => self.scan_type_start(i, &mut parts),
                // A type's own `?` may stand on the next line.
                Step::Suffixes => {
                    let question = self.nth(i) == SyntaxKind::QUESTION;
                    Some((i + usize::from(question), Step::Ended))
                }
                Step::Ended if parts.is_empty() => return Some(i),
                Step::Ended => self.scan_after_type(i, &mut parts),
            };
            let Some((next_i, next_step)) = next else {
                for part in parts {
                    self.keep_scan(part, i, None);
                }
                return None;
            };
            (i, step) = (next_i, next_step);
        }
    }

    /// Reads a type at `i` up to its end, or up to the first type inside it.
    fn scan_type_start(&mut self, i: usize, parts: &mut Vec<Part>) -> Option<(usize, Step)> {
        let start = i;
        match self.nth(i) {
            SyntaxKind::KW_STRING
            | SyntaxKind::KW_NUMBER
            | SyntaxKind::KW_BOOLEAN
            | SyntaxKind::KW_NEVER
            | SyntaxKind::KW_SELF_TYPE => Some((i + 1, Step::Suffixes)),
            // `void` is no type of a value: only a function's result and a type argument.
            SyntaxKind::KW_VOID => match parts.last()?.kind {
                PartKind::Parens { .. } => None,
                PartKind::TypeArgs | PartKind::CallTypeArgs | PartKind::Result => {
                    Some((i + 1, Step::Ended))
                }
            },
            SyntaxKind::NAME => {
                let mut i = i;
                while self.nth(i + 1) == SyntaxKind::DOT && self.nth(i + 2) == SyntaxKind::NAME {
                    i += 2;
                }
                if !self
                    .nth_text(i)
                    .starts_with(|c: char| c.is_ascii_uppercase())
                {
                    return None;
                }
                if self.nth(i + 1) != SyntaxKind::LT {
                    return Some((i + 1, Step::Suffixes));
                }
                self.enter(parts, start, i + 2, PartKind::TypeArgs)
            }
            SyntaxKind::L_PAREN if self.nth(i + 1) == SyntaxKind::R_PAREN => {
                if self.nth(i + 2) != SyntaxKind::FAT_ARROW {
                    return None;
                }
                self.enter(parts, start, i + 3, PartKind::Result)
            }
            SyntaxKind::L_PAREN => {
                let several = false;
                self.enter(parts, start, i + 1, PartKind::Parens { several })
            }
            _ => None,
        }
    }

    /// Goes on at `inside`, the first type inside the one at `start`, unless a scan that was kept
    /// tells where that one ends.
    fn enter(
        &mut self,
        parts: &mut Vec<Part>,
        start: usize,
        inside: usize,
        kind: PartKind,
    ) -> Option<(usize, Step)> {
        if let Some(end) = self.kept_scan(start) {
            return Some((end?, Step::Suffixes));
        }
        parts.push(Part { start, kind });
        Some((inside, Step::Type))
    }

    /// Goes on at `i`, after a whole type inside the last of the parts.
    fn scan_after_type(&mut self, i: usize, parts: &mut Vec<Part>) -> Option<(usize, Step)> {
        let part = parts.last_mut()?;
        let after = match part.kind {
            PartKind::Result => i,
            PartKind::TypeArgs | PartKind::CallTypeArgs => match self.nth(i) {
                SyntaxKind::GT => i + 1,
                SyntaxKind::COMMA => {
                    // Two in a row are a mistake, which the list's own reading reports.
                    let mut next = i + 1;
                    while self.nth(next) == SyntaxKind::COMMA {
                        next += 1;
                    }
                    if self.nth(next) != SyntaxKind::GT {
                        return Some((next, Step::Type));
                    }
                    next + 1
                }
                _ => return None,
            },
            PartKind::Parens { several } => {
                let close = match self.nth(i) {
                    SyntaxKind::R_PAREN => i,
                    SyntaxKind::COMMA => {
                        part.kind = PartKind::Parens { several: true };
                        if self.nth(i + 1) != SyntaxKind::R_PAREN {
                            return Some((i + 1, Step::Type));
                        }
                        i + 1
                    }
                    _ => return None,
                };
                if self.nth(close + 1) == SyntaxKind::FAT_ARROW {
                    part.kind = PartKind::Result;
                    return Some((close + 2, Step::Type));
                }
                if several || close != i {
                    return None;
                }
                close + 1
            }
        };
        let part = parts.pop()?;
        if part.kind == PartKind::CallTypeArgs {
            return Some((after, Step::Ended));
        }
        self.keep_scan(part, after, Some(after));
        Some((after, Step::Suffixes))
    }

    /// Keeps the scan of the type that `part` is of, which read up to `read_to` and found its end
    /// at `end`, before what may follow it.
    fn keep_scan(&mut self, part: Part, read_to: usize, end: Option<usize>) {
        if read_to - part.start < TOKENS_WORTH_KEEPING {
            return;
        }
        let from = self.nth_offset(part.start);
        let from = self.code_from(from);
        let read_to = self.nth_offset(read_to);
        let scan = Scan {
            end: end.map(|end| self.nth_offset(end)),
            read_to,
            cut_at: self.suspect_end_up_to(read_to),
        };
        self.type_scans.0.insert(from, scan);
    }

    /// The scan kept of the type at lookahead index `i`, or `None` in it when no type is there.
    fn kept_scan(&mut self, i: usize) -> Option<Option<usize>> {
        if self.type_scans.0.is_empty() {
            return None;
        }
        let from = self.nth_offset(i);
        let from = self.code_from(from);
        let scan = *self.type_scans.0.get(&from)?;
        self.nth_at_offset(scan.read_to); // so the lines up to there are known
        if self.suspect_end_up_to(scan.read_to) != scan.cut_at {
            return None;
        }
        Some(scan.end.map(|end| self.nth_at_offset(end)))
    }
}
