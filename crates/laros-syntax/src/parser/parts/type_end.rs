//! Where a type ends that's written as in TypeScript, `React.ComponentProps<typeof Button>`, read
//! ahead of the cursor.
//!
//! What takes a value apart has such a type after it, in a parameter, a declaration, a loop or
//! before a lambda's `=>`, and all of them ask here. **It tells where the type ends, and not
//! whether it's a right one**: it's part of a mistake already.
//!
//! - It's one loop over the tokens, with a stack for the `< >` and the `a extends b ? c : d` around
//!   them. Brackets are passed whole, whatever they hold.
//! - A type that's cut off, as while it's being written, ends at the next line that starts a
//!   declaration, so it never takes that one too.
//! - **No text is read twice.** A conditional type's last part, after its `:`, may be asked for on
//!   its own, since a type after a `:` is what's asked for here. So the end of each is kept.

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::foreign::laros_name_in_type;
use crate::parser::parts::ahead::{PartEnd, end_of_brackets, end_of_unit, end_or_stop};
use crate::parser::parts::declaring_lines::{next_declaring_line, starts_declaration};

/// The words that stand before a type and are part of it.
pub(super) const PREFIXES: &[&str] = &[
    "abstract", "asserts", "infer", "keyof", "new", "readonly", "typeof", "unique",
];

/// Where the type at byte `at` ends, with nothing of a lambda's after it: each `=>` is a function
/// type's.
pub(in crate::parser) fn end_of_type(p: &mut Parser<'_>, mut at: usize) -> PartEnd {
    loop {
        let end = read_type(p, at);
        if end.next.kind != SyntaxKind::FAT_ARROW {
            return end;
        }
        at = end.next.end;
    }
}

/// Where the type at byte `at` ends in a declaration that has no value yet, as while it's being typed.
/// The line below is another statement, so one that's cut off at its line's end, like `lib.`, `A |`
/// or `Props<`, ends there.
pub(super) fn end_of_type_without_value(p: &mut Parser<'_>, at: usize) -> usize {
    let end = end_of_type(p, at).last;
    let mut last = at;
    let mut angles = 0usize;
    // The end of the first line that a `<` is open at.
    let mut cut = None;
    while last < end {
        let token = code_at(p, last);
        if token.start >= end {
            break;
        }
        let goes_on = matches!(
            token.kind,
            SyntaxKind::PIPE | SyntaxKind::DOT | SyntaxKind::FAT_ARROW | SyntaxKind::QUESTION
        ) || &p.text()[token.start..token.end] == "&";
        if token.break_before && !goes_on {
            if angles == 0 {
                return last;
            }
            cut = cut.or(Some(last));
        }
        match token.kind {
            SyntaxKind::LT => angles += 1,
            SyntaxKind::GT => angles = angles.saturating_sub(1),
            _ => {}
        }
        last = end_of_unit(p, token);
    }
    cut.filter(|_| angles > 0).unwrap_or(end)
}

/// The first token after the type at byte `at` that a lambda or a function returns. The `=>` after
/// it is the lambda's, as in `(): (A | B) => a`, unless a function type's parameters stand before
/// it, as in `(): (a: A) => B => a`.
pub(in crate::parser) fn after_type(p: &mut Parser<'_>, at: usize) -> Ahead {
    read_type(p, at).next
}

/// Where the `=>` starts of a lambda with its return type at byte `at`, after the `:`, if one does.
/// A name alone that's no type's is a parameter instead, as in JavaScript's `a ? (b) : c => d`.
pub(in crate::parser) fn arrow_after_type(p: &mut Parser<'_>, at: usize) -> Option<usize> {
    let first = code_at(p, at);
    let after = after_type(p, at);
    let is_param = first.kind == SyntaxKind::NAME
        && code_at(p, first.end).start == after.start
        && !is_types_name(&p.text()[first.start..first.end]);
    (after.kind == SyntaxKind::FAT_ARROW && !is_param).then_some(after.start)
}

/// Reads the type at byte `at`, as [`after_type`] has it.
fn read_type(p: &mut Parser<'_>, at: usize) -> PartEnd {
    let mut token = code_at(p, at);
    let end = match p.bracket_scans.type_ends.get(&p.code_from(token.start)) {
        Some(&end) => end,
        None => {
            let mut reading = Reading::default();
            let end = loop {
                if reading.after == After::Colon {
                    reading.starts.push((token.start, reading.open.len()));
                }
                match reading.take(p, token) {
                    Taken::To(end) => reading.last = end,
                    Taken::Nothing => break reading.end_before(token),
                    Taken::CutAt(end) => break end,
                }
                token = code_at(p, reading.last);
            };
            reading.end_types(p, 0, end);
            end
        }
    };
    PartEnd {
        last: end.last.max(at),
        ..end
    }
}

/// What's open around a token of a type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Open {
    /// The arguments after a type's name: `<string, number>`.
    Args,
    /// The type parameters before a function type's own: `<T>(a: T) => T`.
    TypeParams,
    /// What follows an `extends`, up to the `?` of a conditional type. A type parameter's has none.
    Extends,
    /// What follows that `?`, up to the `:`.
    Then,
}

/// What a token of a type stands after, which tells whether it goes on with the type.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum After {
    /// The `:` before the whole type, or the one in a conditional type.
    #[default]
    Colon,
    /// What else a type has to follow, like a `|` or a `typeof`.
    Joint,
    /// `new`, or type parameters: a function type's parameters have to follow.
    BeforeParams,
    /// A name. It may have arguments, and it may be what an `is` tells of.
    Name,
    /// A function type's parameters: a `=>` goes on with it.
    Params,
    /// Any other type that's whole.
    Type,
}

/// What a reading takes at a token.
enum Taken {
    /// The type goes on up to this byte.
    To(usize),
    /// The type ends before the token.
    Nothing,
    /// The type is cut off inside brackets, and ends so.
    CutAt(PartEnd),
}

#[derive(Debug, Default)]
struct Reading {
    /// What's open, innermost last.
    open: Vec<Open>,
    after: After,
    /// The end of the last token taken.
    last: usize,
    /// The types whose end isn't known yet, by the start of each and how much was open there: the
    /// one asked for, and those after a `:`. One further on never has less open.
    starts: Vec<(usize, usize)>,
}

impl Reading {
    const fn end_before(&self, next: Ahead) -> PartEnd {
        PartEnd {
            last: self.last,
            next,
        }
    }

    /// Keeps `end` for the types that start where `open` or more is open.
    fn end_types(&mut self, p: &mut Parser<'_>, open: usize, end: PartEnd) {
        while let Some((start, _)) = self.starts.pop_if(|(_, around)| *around >= open) {
            let start = p.code_from(start);
            p.bracket_scans.type_ends.insert(start, end);
        }
    }

    /// Takes `token` and, where it opens brackets, what they hold.
    fn take(&mut self, p: &mut Parser<'_>, token: Ahead) -> Taken {
        let needs_more = matches!(
            self.after,
            After::Joint | After::Colon | After::BeforeParams
        );
        if needs_more && token.break_before && starts_declaration(p, token.start) {
            return Taken::Nothing;
        }
        let taken = if needs_more {
            self.take_start(p, token)
        } else {
            self.take_suffix(p, token)
        };
        match taken {
            Taken::Nothing => self.take_joint(p, token),
            taken => taken,
        }
    }

    /// Takes `token` where a type has to follow, if one may start with it.
    fn take_start(&mut self, p: &mut Parser<'_>, token: Ahead) -> Taken {
        self.after = match token.kind {
            SyntaxKind::L_PAREN => {
                let are_params = self.after == After::BeforeParams
                    || !self.open.is_empty()
                    || holds_params(p, token);
                let after = if are_params {
                    After::Params
                } else {
                    After::Type
                };
                return self.take_brackets(p, token, after);
            }
            SyntaxKind::L_BRACE | SyntaxKind::L_BRACKET => {
                return self.take_brackets(p, token, After::Type);
            }
            SyntaxKind::LT => {
                self.open.push(Open::TypeParams);
                After::Joint
            }
            SyntaxKind::MINUS => After::Joint, // `-1`
            SyntaxKind::NUMBER | SyntaxKind::STRING_CLOSE => After::Type,
            SyntaxKind::NAME => match &p.text()[token.start..token.end] {
                word if !PREFIXES.contains(&word) || !type_starts_at(p, token.end) => After::Name,
                "new" => After::BeforeParams,
                _ => After::Joint,
            },
            SyntaxKind::KW_IMPORT => {
                let open = code_at(p, token.end);
                if open.kind == SyntaxKind::L_PAREN {
                    return self.take_brackets(p, open, After::Name); // `import("react").FC`
                }
                After::Name
            }
            kind if kind.is_reserved_keyword() => After::Name,
            _ => return Taken::Nothing,
        };
        Taken::To(token.end)
    }

    /// Takes `token` after a whole type, if it goes on with that one.
    fn take_suffix(&mut self, p: &mut Parser<'_>, token: Ahead) -> Taken {
        let is_name = self.after == After::Name;
        self.after = match token.kind {
            SyntaxKind::DOT => After::Joint,
            // On a new line it's a tag's, below a declaration: `const a: Foo` and then `<p>`.
            SyntaxKind::LT if is_name && !(token.break_before && self.open.is_empty()) => {
                self.open.push(Open::Args);
                After::Joint
            }
            SyntaxKind::FAT_ARROW if self.after == After::Params => After::Joint,
            SyntaxKind::QUESTION => match self.open.last_mut() {
                Some(open @ Open::Extends) => {
                    *open = Open::Then;
                    After::Joint
                }
                _ => After::Type, // `string?`, as Laros writes it
            },
            // The rest go on with a type only on its line.
            _ if token.break_before => return Taken::Nothing,
            SyntaxKind::L_BRACKET => return self.take_brackets(p, token, After::Type),
            SyntaxKind::KW_IS if is_name => After::Joint,
            SyntaxKind::NAME if &p.text()[token.start..token.end] == "extends" => {
                self.open.push(Open::Extends);
                After::Joint
            }
            _ => return Taken::Nothing,
        };
        Taken::To(token.end)
    }

    /// Takes `token` if it joins types, or ends what's open around them.
    fn take_joint(&mut self, p: &mut Parser<'_>, token: Ahead) -> Taken {
        let is_and = &p.text()[token.start..token.end] == "&";
        if is_and || token.kind == SyntaxKind::PIPE {
            self.after = After::Joint;
            return Taken::To(token.end);
        }
        if token.kind == SyntaxKind::COLON {
            if self.open.last() != Some(&Open::Then) {
                return Taken::Nothing;
            }
            self.end_types(p, self.open.len(), self.end_before(token));
            self.open.pop();
            self.after = After::Colon;
            return Taken::To(token.end);
        }
        if !matches!(
            token.kind,
            SyntaxKind::COMMA | SyntaxKind::EQ | SyntaxKind::GT
        ) {
            return Taken::Nothing;
        }
        // Each ends the types in the `< >` around it, conditional ones and bounds among them.
        let is_list = |open: &Open| matches!(open, Open::Args | Open::TypeParams);
        let Some(list) = self.open.iter().rposition(is_list) else {
            return Taken::Nothing;
        };
        let has_defaults = self.open[list] == Open::TypeParams;
        if token.kind == SyntaxKind::EQ && !has_defaults {
            return Taken::Nothing;
        }
        self.open.truncate(list + 1);
        self.end_types(p, list + 1, self.end_before(token));
        self.after = if token.kind != SyntaxKind::GT {
            After::Joint
        } else {
            self.open.pop();
            if has_defaults {
                After::BeforeParams
            } else {
                After::Type
            }
        };
        Taken::To(token.end)
    }

    /// Takes the brackets that `open` opens, whole. `after` is what they are once they're closed.
    fn take_brackets(&mut self, p: &mut Parser<'_>, open: Ahead, after: After) -> Taken {
        match end_or_stop(p, open.start) {
            Ok(end) => {
                self.after = after;
                Taken::To(end)
            }
            Err(stop) => Taken::CutAt(cut_off(p, open.start, stop)),
        }
    }
}

/// The end of a type with brackets that open at byte `open` and never close: another bracket's
/// close stands at byte `stop`, or the end of the code. It ends at the next declaration above that.
fn cut_off(p: &mut Parser<'_>, open: usize, stop: usize) -> PartEnd {
    match next_declaring_line(p, open).filter(|&line| line < stop) {
        Some(line) => PartEnd {
            last: line,
            next: Ahead {
                break_before: true,
                ..code_at(p, line)
            },
        },
        None => PartEnd {
            last: stop,
            next: code_at(p, stop),
        },
    }
}

/// Whether a type may start with the token at byte `at`, so that the word before it is no type of
/// its own.
fn type_starts_at(p: &Parser<'_>, at: usize) -> bool {
    let next = code_at(p, at);
    matches!(
        next.kind,
        SyntaxKind::NAME
            | SyntaxKind::L_BRACE
            | SyntaxKind::L_BRACKET
            | SyntaxKind::L_PAREN
            | SyntaxKind::LT
            | SyntaxKind::NUMBER
            | SyntaxKind::STRING_CLOSE
    ) || next.kind.is_reserved_keyword()
}

/// Whether the name `word`, where a value's could stand too, is a type's: it starts uppercase, or a
/// language has it for one of its own.
pub(super) fn is_types_name(word: &str) -> bool {
    word.starts_with(|c: char| c.is_ascii_uppercase())
        || laros_name_in_type(word).is_some()
        || matches!(word, "bigint" | "symbol" | "this" | "undefined")
}

/// Whether the parentheses that `open` opens hold a function type's parameters, by what they start
/// with: nothing, `...rest`, or a name or what's taken apart, alone or with a type, a default or
/// another parameter after it. A type's name alone, `(A)`, is a type in parentheses.
fn holds_params(p: &mut Parser<'_>, open: Ahead) -> bool {
    let first = code_at(p, open.end);
    let is_type = first.kind.is_reserved_keyword()
        || (first.kind == SyntaxKind::NAME && is_types_name(&p.text()[first.start..first.end]));
    let first_end = match first.kind {
        SyntaxKind::R_PAREN | SyntaxKind::PLACEHOLDER => return true,
        SyntaxKind::L_BRACE | SyntaxKind::L_BRACKET => match end_of_brackets(p, first.start) {
            Some(end) => end,
            None => return false,
        },
        kind if kind == SyntaxKind::NAME || is_type => first.end,
        _ => return false,
    };
    let mut after = code_at(p, first_end);
    if after.kind == SyntaxKind::QUESTION {
        after = code_at(p, after.end); // `(id?: string) => void`
    }
    match after.kind {
        SyntaxKind::COLON | SyntaxKind::COMMA | SyntaxKind::EQ => true,
        SyntaxKind::R_PAREN => !is_type,
        _ => false,
    }
}
