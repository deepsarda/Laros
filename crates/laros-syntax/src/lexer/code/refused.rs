//! The errors of the operators that JavaScript has and Laros doesn't, and what Laros writes for each
//! (Language specification → Lexical structure → Operators and punctuation).
//!
//! **The advice is written with the code's own names and values**: `flags & 4` is
//! `math.bitAnd(flags, 4)`. The lexer reads the operator alone, so in its error a `…` stands for each
//! side. The parser gives the error [the same](operator_message) again with both, once it has read them.
//! Where it never reads the operator as one, as in a broken line, the `…` stays.

use laros_diagnostics::{
    Arg, Code, Diagnostic, Message, NoteId,
    messages::{S014, S055, S056, S057, S058},
};

use crate::SyntaxKind;
use crate::lexer::Src;

/// Stands for a part that no advice can show, or that nothing is known of.
pub(crate) const LEFT_OUT: &str = "…";

/// The code of the error about the operator `op`, where that's one of JavaScript's alone.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "every other kind is one of Laros's, or no operator"
)]
pub(crate) const fn code_of(op: SyntaxKind) -> Option<Code> {
    Some(match op {
        SyntaxKind::REFUSED_EQ_EQ_EQ | SyntaxKind::REFUSED_BANG_EQ_EQ => Code::S014,
        SyntaxKind::REFUSED_PLUS_PLUS | SyntaxKind::REFUSED_MINUS_MINUS => Code::S055,
        SyntaxKind::REFUSED_STAR_STAR => Code::S056,
        SyntaxKind::REFUSED_BIT_XOR
        | SyntaxKind::REFUSED_BIT_NOT
        | SyntaxKind::REFUSED_SHL
        | SyntaxKind::REFUSED_SHR
        | SyntaxKind::REFUSED_USHR => Code::S057,
        // Between two values. Elsewhere the parser reads it as Laros's.
        SyntaxKind::REFUSED_BIT_AND | SyntaxKind::PIPE => Code::S058,
        _ => return None,
    })
}

/// The error of the operator of kind `op` that stands from byte `start` to byte `end`. `None` for one of
/// Laros's, and for a `|`, which only the parser can tell from Laros's own.
pub(super) fn error_of(
    src: Src<'_>,
    op: SyntaxKind,
    (start, end): (usize, usize),
) -> Option<Diagnostic> {
    let code = code_of(op).filter(|_| op != SyntaxKind::PIPE)?;
    let written = src.quote(start, end);
    if code == Code::S055 {
        let step = Step {
            op,
            is_before: false,
            target: LEFT_OUT,
            test: None,
            stands: StepUse::Statement,
            has_tight_neighbor: false,
        };
        return Some(src.error(step.message(written), start, end));
    }
    let missing = Operand::default();
    let message = operator_message(op, written, &in_laros(op, &missing, &missing));
    Some(match comparison(op) {
        Some((_, laros)) => src.fixable_error(message, (start, end), laros),
        None => src.error(message, start, end),
    })
}

/// What a value is, as far as the way it's written tells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Holds {
    /// A number: it's written out, or a function of `math` gives it.
    Number,
    /// A `boolean`, as `a == b` and `!a` are.
    Boolean,
    /// Any value.
    Unknown,
}

/// A value beside an operator, or what an operator gives, as advice shows it.
#[derive(Debug, Clone)]
pub(crate) struct Operand {
    pub(crate) code: String,
    /// Its code as a `boolean`, where that's another one: `a && b` for an `a & b`, which is
    /// `math.bitAnd(a, b)` as a number.
    pub(crate) as_test: Option<String>,
    pub(crate) holds: Holds,
}

impl Default for Operand {
    /// One that isn't there, or that nothing is known of.
    fn default() -> Self {
        Self::of(LEFT_OUT.to_owned(), Holds::Unknown)
    }
}

impl Operand {
    /// One that's `code`, whatever it's used for.
    pub(crate) const fn of(code: String, holds: Holds) -> Self {
        Self {
            code,
            as_test: None,
            holds,
        }
    }

    /// Its code as a `boolean`.
    pub(crate) fn test(&self) -> &str {
        self.as_test.as_deref().unwrap_or(&self.code)
    }
}

/// What the error of `op` says, an operator that's `written` so. `laros` is what it and the values beside
/// it are in Laros.
#[expect(clippy::wildcard_enum_match_arm, reason = "the others are the shifts")]
pub(crate) fn operator_message(op: SyntaxKind, sign: Arg, laros: &Operand) -> Message {
    let code = laros.code.as_str();
    if let Some((javascript, ours)) = comparison(op) {
        return S014 {
            sign: javascript,
            ours,
            fix: code,
        }
        .into();
    }
    let of_bits = |what| {
        S057 {
            sign: sign.clone(),
            what,
            instead: code,
        }
        .into()
    };
    let what = match op {
        SyntaxKind::REFUSED_STAR_STAR => return S056 { instead: code }.into(),
        SyntaxKind::REFUSED_BIT_XOR => return of_bits(NoteId::BitwiseXor),
        SyntaxKind::REFUSED_BIT_NOT => return of_bits(NoteId::BitwiseNot),
        SyntaxKind::REFUSED_BIT_AND => NoteId::And,
        SyntaxKind::PIPE => NoteId::Or,
        _ => return of_bits(NoteId::Shift),
    };
    S058 {
        sign,
        what,
        fix: either_way(laros),
    }
    .into()
}

/// The advice to write `laros`: both of its forms, where it has two.
pub(crate) fn either_way(laros: &Operand) -> Arg {
    let code = Arg::Text(laros.code.as_str().into());
    match &laros.as_test {
        Some(test) => {
            let ways = [code, Arg::Text(test.as_str().into())];
            Arg::Note(NoteId::WriteTheCallOrTheTest, ways.into())
        }
        None => Arg::Note(NoteId::WriteTheCode, [code].into()),
    }
}

/// Whether what one of the two values is tells that `op` is between two of `holds`.
fn are(holds: Holds, left: &Operand, right: &Operand) -> bool {
    left.holds == holds || right.holds == holds
}

/// The code `left op right` as Laros writes it, where that's an `&` or a `|` between two booleans.
fn test_in_laros(op: SyntaxKind, [left, right]: [&str; 2]) -> Option<String> {
    let and = (op == SyntaxKind::REFUSED_BIT_AND).then_some("&&");
    let sign = and.or((op == SyntaxKind::PIPE).then_some("||"))?;
    Some(format!("{left} {sign} {right}"))
}

/// `left op right` as Laros writes it. A `~` has only the right one.
pub(crate) fn in_laros(op: SyntaxKind, left: &Operand, right: &Operand) -> Operand {
    if let Some((_, comparison)) = comparison(op) {
        let code = format!("{} {comparison} {}", left.code, right.code);
        return Operand::of(code, Holds::Boolean);
    }
    // Between two values that may be either, `&&` may be what was meant.
    let as_test = test_in_laros(op, [left.test(), right.test()]);
    let as_test = as_test.filter(|_| !are(Holds::Number, left, right));
    if as_test.is_some() && are(Holds::Boolean, left, right) {
        // One that compares, like `math.bitAnd(a, b) == 0`, is a `boolean` in both of its forms.
        let of_side = |side: &'_ Operand| match side.holds {
            Holds::Boolean => side.code.clone(),
            Holds::Number | Holds::Unknown => side.test().to_owned(),
        };
        let [left_code, right_code] = [left, right].map(of_side);
        let code = test_in_laros(op, [&left_code, &right_code]).unwrap_or_default();
        return Operand {
            as_test: as_test.filter(|test| *test != code),
            code,
            holds: Holds::Boolean,
        };
    }
    let function = math_function(op).unwrap_or(LEFT_OUT);
    let code = if op == SyntaxKind::REFUSED_BIT_NOT {
        format!("{function}({})", right.code)
    } else {
        format!("{function}({}, {})", left.code, right.code)
    };
    let holds = if as_test.is_some() {
        Holds::Unknown
    } else {
        Holds::Number
    };
    Operand {
        code,
        as_test,
        holds,
    }
}

/// JavaScript's `===` or `!==`, however many `=` were typed for it, and Laros's operator for it.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "every other kind compares nothing"
)]
const fn comparison(op: SyntaxKind) -> Option<(&'static str, &'static str)> {
    match op {
        SyntaxKind::REFUSED_EQ_EQ_EQ => Some(("===", "==")),
        SyntaxKind::REFUSED_BANG_EQ_EQ => Some(("!==", "!=")),
        _ => None,
    }
}

/// The function that does what `op` does in JavaScript.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "no function does what every other kind does"
)]
pub(crate) const fn math_function(op: SyntaxKind) -> Option<&'static str> {
    Some(match op {
        SyntaxKind::REFUSED_STAR_STAR => "math.pow",
        SyntaxKind::REFUSED_BIT_AND => "math.bitAnd",
        SyntaxKind::PIPE => "math.bitOr",
        SyntaxKind::REFUSED_BIT_XOR => "math.bitXor",
        SyntaxKind::REFUSED_BIT_NOT => "math.bitNot",
        SyntaxKind::REFUSED_SHL => "math.shiftLeft",
        SyntaxKind::REFUSED_SHR => "math.shiftRight",
        SyntaxKind::REFUSED_USHR => "math.shiftRightUnsigned",
        _ => return None,
    })
}

/// Where the assignment goes that a `++` or a `--` has to become where its value is used.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum StepLine {
    /// On the line below, or above for `++i`: what's there runs next, or ran before.
    #[default]
    Beside,
    /// Above in any case: after a `return`, and in the header of an `if`, a `match` or a `for`, nothing
    /// below the line runs, or not each time.
    Above,
    /// In the loop: the header of a `while` is read again each time.
    InLoop,
    /// Somewhere else: markup only shows values.
    Elsewhere,
}

/// Where a `++` or a `--` stands, which tells what its assignment is written as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StepUse {
    /// `count++` is a statement.
    Statement,
    /// It's all that a lambda does.
    Body,
    /// It's all that an arm holds, and one holds a statement only in braces.
    Arm,
    /// It's all that a `while` tests, which for JavaScript is whether it's 0.
    Test,
    /// It's all that an `on:` attribute holds, which takes a function.
    Handler,
    /// Something uses its value.
    Value(StepLine),
}

/// A `++` or a `--` to write in Laros.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Step<'a> {
    pub(crate) op: SyntaxKind,
    /// It stands before what it changes, so its value is the new one.
    pub(crate) is_before: bool,
    /// The code that it changes.
    pub(crate) target: &'a str,
    /// What has to hold for a statement like `open && count++` to change it.
    pub(crate) test: Option<&'a str>,
    pub(crate) stands: StepUse,
    /// An operator beside it binds so tight that `i - 1` needs parentheses there.
    pub(crate) has_tight_neighbor: bool,
}

impl Step<'_> {
    const fn is_increment(self) -> bool {
        matches!(self.op, SyntaxKind::REFUSED_PLUS_PLUS)
    }

    /// The assignment that does what it does.
    fn assignment(self) -> String {
        let sign = if self.is_increment() { "+=" } else { "-=" };
        format!("{} {sign} 1", self.target)
    }

    /// [`Self::assignment`] where its test holds, if it has one.
    fn statement(self) -> String {
        match self.test {
            Some(test) => format!("if ({test}) {{ {} }}", self.assignment()),
            None => self.assignment(),
        }
    }

    /// Its value where the assignment ran before, or, with `is_ahead`, runs after.
    fn value(self, is_ahead: bool) -> String {
        if self.is_before != is_ahead {
            return self.target.to_owned();
        }
        // It's one step back from the new value, or one on from the old.
        let sign = if self.is_increment() == is_ahead {
            "+"
        } else {
            "-"
        };
        let value = format!("{} {sign} 1", self.target);
        if self.has_tight_neighbor {
            format!("({value})")
        } else {
            value
        }
    }

    /// What Laros has in its place where it `stands`.
    pub(crate) fn in_laros(self) -> String {
        match self.stands {
            StepUse::Statement => self.statement(),
            // Of the statements, only an assignment is a lambda's body without braces.
            StepUse::Body if self.test.is_none() => self.assignment(),
            StepUse::Body | StepUse::Arm => format!("{{ {} }}", self.statement()),
            StepUse::Handler => {
                let stands = StepUse::Body;
                format!("() => {}", Self { stands, ..self }.in_laros())
            }
            StepUse::Test => {
                let sign = if self.is_increment() { "!=" } else { ">" };
                format!("{} {sign} 0", self.value(true))
            }
            StepUse::Value(StepLine::Above) => self.value(false),
            StepUse::Value(StepLine::InLoop) => self.value(true),
            StepUse::Value(StepLine::Beside | StepLine::Elsewhere) => self.target.to_owned(),
        }
    }

    /// What the error of its `sign` says.
    pub(crate) fn message(self, sign: Arg) -> Message {
        let what = if self.is_increment() {
            NoteId::Increment
        } else {
            NoteId::Decrement
        };
        let [assignment, laros] =
            [self.assignment(), self.in_laros()].map(|code| Arg::Text(code.into()));
        let (advice, parts) = match self.stands {
            StepUse::Statement | StepUse::Body | StepUse::Arm | StepUse::Handler => {
                (NoteId::WriteTheCode, vec![laros])
            }
            StepUse::Test => (NoteId::WriteTheLoop, vec![laros, assignment]),
            StepUse::Value(StepLine::Elsewhere) => {
                (NoteId::AssignWhereItChanges, vec![laros, assignment])
            }
            StepUse::Value(StepLine::InLoop) => {
                (NoteId::AssignFirstInTheLoop, vec![assignment, laros])
            }
            StepUse::Value(StepLine::Beside) if !self.is_before => {
                (NoteId::AssignBelow, vec![assignment, laros])
            }
            StepUse::Value(StepLine::Beside | StepLine::Above) => {
                (NoteId::AssignOnTheLineAbove, vec![assignment, laros])
            }
        };
        let fix = advice.with(parts);
        S055 { sign, what, fix }.into()
    }
}
