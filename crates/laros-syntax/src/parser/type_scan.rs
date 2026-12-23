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
use crate::parser::ahead::code_at;
use crate::parser::foreign::{TypeInLaros, laros_name_in_type, type_in_laros};
use crate::parser::{CodeFrom, Parser};

/// The names a scan takes for types. One that isn't Laros's own is an error wherever it's read, so
/// only a place where nothing else can be meant asks for more than those.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum TypeNames {
    /// The ones that start uppercase, as every type of Laros's does.
    Laros,
    /// Those, and the lowercase ones of other languages: `int`, `any`. A type may be written as
    /// TypeScript writes one too: `string[]`, `string | null`, `{ id: string }`.
    Foreign,
    /// Any name, and what TypeScript writes for a type.
    Any,
}

impl TypeNames {
    /// Whether a type may be written as TypeScript writes it.
    fn with_typescript(self) -> bool {
        self != Self::Laros
    }
}

/// What a `<` on the line below a type's name is, outside the brackets of the type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum LtBelow {
    /// The start of its type arguments, which is an error of its own where the type is read.
    TypeArgs,
    /// The start of an element, after the statement that ends with the type.
    Element,
}

/// What a scan is asked to read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Asked {
    names: TypeNames,
    lt_below: LtBelow,
}

/// A type read ahead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Scanned {
    /// The lookahead index after it.
    pub(super) end: usize,
    /// Whether it's written as only TypeScript writes it, not counting what's inside its brackets:
    /// `string[]` is, and `List<string[]>` holds one that is.
    pub(super) typescript: bool,
}

/// The scans kept, by where each started and what it was asked.
#[derive(Debug, Default)]
pub(super) struct TypeScans(BTreeMap<(CodeFrom, Asked), Scan>);

/// What a scan found.
#[derive(Debug, Clone, Copy)]
struct Scan {
    /// The byte offset of the token after the type, or `None` when no type starts there.
    end: Option<usize>,
    /// See [`Scanned::typescript`].
    typescript: bool,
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
    /// Whether that type is written as only TypeScript writes one.
    typescript: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PartKind {
    /// The `< >` after a type's name.
    TypeArgs,
    /// The one after `Pick` and its like, which make a type out of another's fields: it holds their
    /// names too, in quotes.
    FieldNames,
    /// The `< >` of a call, which is all that's asked for.
    CallTypeArgs,
    /// `( )`: around a type, or a function type's parameters, which `several` types must be.
    Parens { several: bool },
    /// After the `=>` of a function type.
    Result,
    /// TypeScript's `{ id: string; name: string }`.
    Fields,
    /// TypeScript's `[string, number]`.
    Tuple,
}

/// Where a scan is.
#[derive(Debug)]
struct Reading {
    asked: Asked,
    /// What it's inside, innermost last.
    parts: Vec<Part>,
    /// Whether the type outside every part is written as only TypeScript writes one.
    typescript: bool,
}

impl Reading {
    /// Notes that the type at hand is written as only TypeScript writes one.
    fn note_typescript(&mut self) {
        self.typescript |= self.parts.is_empty();
    }

    /// Whether the type may end with its line here, for an element below it.
    fn may_end_with_line(&self) -> bool {
        self.asked.lt_below == LtBelow::Element
            && self.parts.iter().all(|part| part.kind == PartKind::Result)
    }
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
    pub(super) fn scan_type_args_lookahead(&mut self, i: usize, names: TypeNames) -> Option<usize> {
        if self.nth(i) != SyntaxKind::LT {
            return None;
        }
        let list = Part {
            start: i,
            kind: PartKind::CallTypeArgs,
            typescript: false,
        };
        let asked = Asked {
            names,
            lt_below: LtBelow::TypeArgs,
        };
        let scanned = self.scan(i + 1, asked, vec![list])?;
        Some(scanned.end)
    }

    /// Scans a syntactic `Type` starting at lookahead index `i`: the index after it, or `None`.
    /// Never crosses mode switches.
    pub(crate) fn scan_type_lookahead(&mut self, i: usize) -> Option<usize> {
        self.scan_type_named(i, TypeNames::Laros, LtBelow::TypeArgs)
            .map(|scanned| scanned.end)
    }

    /// [`Self::scan_type_lookahead`] that takes `names` for types, and a `<` on the line below one
    /// for `lt_below`.
    pub(super) fn scan_type_named(
        &mut self,
        i: usize,
        names: TypeNames,
        lt_below: LtBelow,
    ) -> Option<Scanned> {
        self.scan(i, Asked { names, lt_below }, Vec::new())
    }

    /// Reads on from lookahead index `i`, where a type starts inside `parts`, to the end of the
    /// outermost one.
    fn scan(&mut self, mut i: usize, asked: Asked, parts: Vec<Part>) -> Option<Scanned> {
        let mut reading = Reading {
            asked,
            parts,
            typescript: false,
        };
        let mut step = Step::Type;
        loop {
            let next = match step {
                Step::Type => self.scan_type_start(i, &mut reading),
                Step::Suffixes => Some(self.scan_suffixes(i, &mut reading)),
                Step::Ended if reading.parts.is_empty() => {
                    return Some(Scanned {
                        end: i,
                        typescript: reading.typescript,
                    });
                }
                Step::Ended => self.scan_after_type(i, &mut reading),
            };
            let Some((next_i, next_step)) = next else {
                for part in reading.parts {
                    self.keep_scan(part, asked, i, None);
                }
                return None;
            };
            (i, step) = (next_i, next_step);
        }
    }

    /// Reads a type at `i` up to its end, or up to the first type inside it.
    fn scan_type_start(&mut self, i: usize, reading: &mut Reading) -> Option<(usize, Step)> {
        let start = i;
        let names = reading.asked.names;
        if names.with_typescript() {
            let around = reading.parts.last_mut();
            let around = around.filter(|part| part.kind == PartKind::FieldNames);
            if let Some(end) = self.past_joined_value(i, around.is_some()) {
                if let Some(part) = around {
                    part.typescript = true;
                }
                return Some((end, Step::Suffixes));
            }
        }
        match self.nth(i) {
            SyntaxKind::KW_STRING
            | SyntaxKind::KW_NUMBER
            | SyntaxKind::KW_BOOLEAN
            | SyntaxKind::KW_NEVER
            | SyntaxKind::KW_SELF_TYPE => Some((i + 1, Step::Suffixes)),
            // `void` is no type of a value: only a function's result and a type argument.
            SyntaxKind::KW_VOID => match reading.parts.last()?.kind {
                PartKind::Parens { .. } | PartKind::Fields | PartKind::Tuple => None,
                PartKind::TypeArgs
                | PartKind::FieldNames
                | PartKind::CallTypeArgs
                | PartKind::Result => Some((i + 1, Step::Ended)),
            },
            SyntaxKind::NAME => {
                let mut i = i;
                while self.nth(i + 1) == SyntaxKind::DOT && self.nth(i + 2) == SyntaxKind::NAME {
                    i += 2;
                }
                let takes_args = self.nth(i + 1) == SyntaxKind::LT
                    && !(self.nth_break_before(i + 1) && reading.may_end_with_line());
                let name = self.nth_text(i);
                let is_type = name.starts_with(|c: char| c.is_ascii_uppercase())
                    || match names {
                        TypeNames::Laros => false,
                        TypeNames::Foreign => {
                            i == start && !takes_args && laros_name_in_type(name).is_some()
                        }
                        TypeNames::Any => true,
                    };
                if !is_type {
                    return None;
                }
                if !takes_args {
                    return Some((i + 1, Step::Suffixes));
                }
                let kind = match type_in_laros(name) {
                    Some(TypeInLaros::MadeOfAnother) => PartKind::FieldNames,
                    _ => PartKind::TypeArgs,
                };
                self.enter(reading, start, i + 2, kind, false)
            }
            SyntaxKind::L_PAREN if self.nth(i + 1) == SyntaxKind::R_PAREN => {
                if self.nth(i + 2) != SyntaxKind::FAT_ARROW {
                    return None;
                }
                self.enter(reading, start, i + 3, PartKind::Result, false)
            }
            SyntaxKind::L_PAREN => {
                let (inside, named) = self.past_label(i + 1, names);
                let kind = PartKind::Parens { several: named };
                self.enter(reading, start, inside, kind, named)
            }
            SyntaxKind::L_BRACE if names.with_typescript() => {
                let inside = self.past_field_name(i + 1)?;
                self.enter(reading, start, inside, PartKind::Fields, true)
            }
            SyntaxKind::L_BRACKET if names.with_typescript() => {
                let (inside, _) = self.past_label(i + 1, names);
                self.enter(reading, start, inside, PartKind::Tuple, true)
            }
            _ => None,
        }
    }

    /// The index after the value at `i` that TypeScript joins with a type as if it were one:
    /// `null`, `undefined`, `"draft"` or `1`, with a `|` before it or after it, or `alone`.
    fn past_joined_value(&mut self, i: usize, alone: bool) -> Option<usize> {
        let after = match self.nth(i) {
            SyntaxKind::KW_NULL | SyntaxKind::NUMBER => i + 1,
            SyntaxKind::NAME if self.nth_text(i) == "undefined" => i + 1,
            SyntaxKind::STRING_OPEN | SyntaxKind::BAD_STRING => {
                let start = self.nth_offset(i);
                let string = code_at(self, start);
                let is_closed = string.kind == SyntaxKind::STRING_CLOSE;
                if !is_closed || self.text()[string.start..string.end].contains("${") {
                    return None;
                }
                // Read as code, its text may take more than the string.
                let after = self.nth_at_offset(string.end);
                let last_end = usize::from(self.nth_range(after - 1).end());
                if last_end > string.end {
                    return None;
                }
                after
            }
            _ => return None,
        };
        let is_joined = alone
            || self.nth(after) == SyntaxKind::PIPE
            || (i > 0 && self.nth(i - 1) == SyntaxKind::PIPE);
        is_joined.then_some(after)
    }

    /// The index after the `name:` or `name?:` that TypeScript writes at `i` before the type of a
    /// function's parameter, and whether one stands there.
    fn past_label(&mut self, i: usize, names: TypeNames) -> (usize, bool) {
        if !names.with_typescript() || self.nth(i) != SyntaxKind::NAME {
            return (i, false);
        }
        let colon = i + 1 + usize::from(self.nth(i + 1) == SyntaxKind::QUESTION);
        if self.nth(colon) == SyntaxKind::COLON {
            (colon + 1, true)
        } else {
            (i, false)
        }
    }

    /// The index after the `name:` of a field of TypeScript's `{ name: Type }`, at `i`.
    fn past_field_name(&mut self, i: usize) -> Option<usize> {
        let is_readonly =
            self.nth_is_contextual_kw(i, "readonly") && self.nth(i + 1) == SyntaxKind::NAME;
        let (ty, named) = self.past_label(i + usize::from(is_readonly), TypeNames::Foreign);
        named.then_some(ty)
    }

    /// Goes on at `inside`, the first type inside the one at `start`, unless a scan that was kept
    /// tells where that one ends. `typescript` if only TypeScript has a type like that.
    fn enter(
        &mut self,
        reading: &mut Reading,
        start: usize,
        inside: usize,
        kind: PartKind,
        typescript: bool,
    ) -> Option<(usize, Step)> {
        if let Some(kept) = self.kept_scan(start, reading.asked) {
            let kept = kept?;
            if kept.typescript {
                reading.note_typescript();
            }
            return Some((kept.end, Step::Suffixes));
        }
        reading.parts.push(Part {
            start,
            kind,
            typescript,
        });
        Some((inside, Step::Type))
    }

    /// Goes on at `i`, after a whole type inside the last of the parts.
    fn scan_after_type(&mut self, i: usize, reading: &mut Reading) -> Option<(usize, Step)> {
        let asked = reading.asked;
        let names = asked.names;
        let part = reading.parts.last_mut()?;
        let after = match part.kind {
            PartKind::Result => i,
            PartKind::TypeArgs | PartKind::FieldNames | PartKind::CallTypeArgs => match self.nth(i)
            {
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
                            let (ty, named) = self.past_label(i + 1, names);
                            part.typescript |= named;
                            return Some((ty, Step::Type));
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
            PartKind::Fields => {
                let has_end = matches!(self.nth(i), SyntaxKind::SEMI | SyntaxKind::COMMA);
                let next = i + usize::from(has_end);
                if self.nth(next) != SyntaxKind::R_BRACE {
                    if !has_end && !self.nth_break_before(next) {
                        return None;
                    }
                    return Some((self.past_field_name(next)?, Step::Type));
                }
                next + 1
            }
            PartKind::Tuple => match self.nth(i) {
                SyntaxKind::R_BRACKET => i + 1,
                SyntaxKind::COMMA if self.nth(i + 1) == SyntaxKind::R_BRACKET => i + 2,
                SyntaxKind::COMMA => {
                    let (ty, _) = self.past_label(i + 1, names);
                    return Some((ty, Step::Type));
                }
                _ => return None,
            },
        };
        let part = reading.parts.pop()?;
        if part.kind == PartKind::CallTypeArgs {
            return Some((after, Step::Ended));
        }
        self.keep_scan(part, asked, after, Some(after));
        if part.typescript {
            reading.note_typescript();
        }
        Some((after, Step::Suffixes))
    }

    /// The index after the `?` that may stand at `i`, and, where TypeScript's types are read too,
    /// after what it writes there, on the type's line: `[]`, or a `|`, which goes on with another
    /// type.
    fn scan_suffixes(&mut self, i: usize, reading: &mut Reading) -> (usize, Step) {
        // A type's own `?` may stand on the next line.
        let question = self.nth(i) == SyntaxKind::QUESTION;
        let mut end = i + usize::from(question);
        if !reading.asked.names.with_typescript() {
            return (end, Step::Ended);
        }
        let (mut takes_question, mut after_list) = (!question, false);
        while !self.nth_break_before(end) {
            match self.nth(end) {
                SyntaxKind::QUESTION if takes_question => {
                    takes_question = false;
                    end += 1;
                }
                // No value ends in a `[]`, so this is no operator of two.
                SyntaxKind::QUESTION | SyntaxKind::QUESTION_QUESTION if after_list => end += 1,
                SyntaxKind::L_BRACKET
                    if self.nth(end + 1) == SyntaxKind::R_BRACKET
                        && !self.nth_break_before(end + 1) =>
                {
                    reading.note_typescript();
                    (takes_question, after_list) = (true, true);
                    end += 2;
                }
                SyntaxKind::PIPE if !self.nth_break_before(end + 1) => {
                    reading.note_typescript();
                    return (end + 1, Step::Type);
                }
                _ => break,
            }
        }
        (end, Step::Ended)
    }

    /// Keeps the scan of the type that `part` is of, which read up to `read_to` and found its end
    /// at `end`, before what may follow it.
    fn keep_scan(&mut self, part: Part, asked: Asked, read_to: usize, end: Option<usize>) {
        if read_to - part.start < TOKENS_WORTH_KEEPING {
            return;
        }
        let from = self.nth_offset(part.start);
        let from = self.code_from(from);
        let read_to = self.nth_offset(read_to);
        let scan = Scan {
            end: end.map(|end| self.nth_offset(end)),
            typescript: part.typescript,
            read_to,
            cut_at: self.suspect_end_up_to(read_to),
        };
        self.type_scans.0.insert((from, asked), scan);
    }

    /// The scan kept of the type at lookahead index `i`, read as `asked`, or `None` in it when no
    /// type is there.
    fn kept_scan(&mut self, i: usize, asked: Asked) -> Option<Option<Scanned>> {
        if self.type_scans.0.is_empty() {
            return None;
        }
        let from = self.nth_offset(i);
        let from = self.code_from(from);
        let scan = *self.type_scans.0.get(&(from, asked))?;
        self.nth_at_offset(scan.read_to); // so the lines up to there are known
        if self.suspect_end_up_to(scan.read_to) != scan.cut_at {
            return None;
        }
        Some(scan.end.map(|end| Scanned {
            end: self.nth_at_offset(end),
            typescript: scan.typescript,
        }))
    }
}
