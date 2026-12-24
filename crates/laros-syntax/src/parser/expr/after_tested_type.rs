//! What other languages write behind the type that `is` tests for, and Laros has none of (Language
//! specification → Expressions → is, rule 1).
//!
//! - **What only a pattern has**: the fields of a case, `is Circle(r)`, and a name for the value,
//!   `is Circle c`. Each is one error that names `match` (`S170`).
//! - **More types to test for**: `is Circle | Square` and `is Circle or Square`. Read as an operator,
//!   the `|` would lead to `s is Circle || Square`, which tests nothing for `Square`. So the whole is
//!   one error that writes the tests out (`S149`).
//!
//! All of it stands in one error node behind the type, where the names in it are declared for whoever
//! reads the tree: a `c` in the lines after `is Circle c` is no second mistake.

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, NoteId, enough_to_show};

use crate::SyntaxKind;
use crate::parser::ahead::code_at;
use crate::parser::cursor::ErrorId;
use crate::parser::expr::args::parse_arg_list;
use crate::parser::expr::atoms::parse_primary;
use crate::parser::expr::code_to_write::{LEFT_OUT, code_since, on_its_line, write_form_in_advice};
use crate::parser::expr::foreign_infix::{
    ForeignInfix, ends_value, foreign_infix_at, is_infix_word,
};
use crate::parser::expr::null_signs::is_path;
use crate::parser::expr::operators::{binding_power, is_infix_op, peek_infix_op};
use crate::parser::expr::pratt::ReadExpr;
use crate::parser::expr::{at_cleanup, record_map, write_instead};
use crate::parser::parts::end_of_unit;
use crate::parser::{Checkpoint, Nest, Parser, decls};

/// What stands behind a tested type.
#[derive(Debug)]
pub(super) struct AfterType {
    /// Where the first fields or the first name of a pattern stand.
    pattern: Option<TextRange>,
    /// The test for each type, the first one's too, as Laros writes it behind the value: `is Square`.
    tests: Vec<String>,
}

impl AfterType {
    /// Whether the value is tested for more than one type.
    pub(super) fn has_more_types(&self) -> bool {
        self.tests.len() > 1
    }
}

/// What a value is tested for, behind a `|`.
#[derive(Debug, Clone, Copy)]
enum Target {
    Type,
    /// A value, which Laros compares with.
    Literal,
    /// Another language's name for `null`.
    Null,
}

/// Takes [what stands behind the tested type](AfterType) at the cursor, if anything does. `first` gives
/// the test for that type. The caller reports what's taken.
pub(super) fn read_after_type(
    p: &mut Parser<'_>,
    first: impl FnOnce(&Parser<'_>) -> String,
) -> Option<AfterType> {
    if !at_fields(p) && !at_name(p) && !at_further_type(p) {
        return None;
    }
    let mut tests = vec![first(p)];
    let node = p.start();
    let mut pattern = read_pattern(p);
    while let Some(target) = further_target_at(p) {
        p.bump(); // `|`
        tests.push(read_target(p, target));
        let its_pattern = read_pattern(p);
        pattern = pattern.or(its_pattern);
    }
    node.complete(p, SyntaxKind::ERROR);
    Some(AfterType { pattern, tests })
}

/// Whether a `|` or an `or` with one more type to test for stands at the cursor.
pub(super) fn at_further_type(p: &mut Parser<'_>) -> bool {
    further_target_at(p).is_some()
}

/// Reads the fields and the name of a pattern at the cursor, and gives back where they stand.
fn read_pattern(p: &mut Parser<'_>) -> Option<TextRange> {
    let before = p.checkpoint();
    if at_fields(p) {
        // What's wrong in them is part of the one mistake.
        let ((), swallowed) = p.quietly(|p| {
            if p.at(SyntaxKind::L_PAREN) {
                parse_arg_list(p);
            } else {
                record_map::parse_brace_expr(p);
            }
        });
        p.report_unless_said(swallowed, p.consumed_since(before));
    }
    if at_name(p) {
        decls::parse_name_def(p);
    }
    p.span_since(before)
}

/// Whether the fields of a case stand at the cursor: `(r)`, or C#'s `{ r: 1 }`, whose line goes on
/// after the `}` with what holds the test.
fn at_fields(p: &mut Parser<'_>) -> bool {
    if p.current_break_before() {
        return false;
    }
    match p.current() {
        SyntaxKind::L_PAREN => true,
        SyntaxKind::L_BRACE => {
            // Behind it a header's body starts, or another statement.
            if !matches!(p.innermost_bracket(), Some(Nest::Paren | Nest::Header)) {
                return false;
            }
            let open = p.current_token_start();
            let open = code_at(p, open);
            let end = end_of_unit(p, open);
            let next = code_at(p, end);
            !next.break_before
                && matches!(
                    next.kind,
                    SyntaxKind::R_PAREN
                        | SyntaxKind::COMMA
                        | SyntaxKind::AMP_AMP
                        | SyntaxKind::PIPE_PIPE
                        | SyntaxKind::NAME
                )
        }
        _ => false,
    }
}

/// Whether a name for the tested value stands at the cursor, on the line of its type, as C# and Java
/// declare one there. No valid code has a name behind a value, but for the word of `cleanup { … }`.
/// Another language's word there, like `and` or `then`, goes on with the value.
fn at_name(p: &mut Parser<'_>) -> bool {
    if !p.at(SyntaxKind::NAME)
        || p.current_break_before()
        || starts_uppercase(p.current_text())
        || matches!(p.current_text(), "then" | "do")
        || foreign_infix_at(p).is_some()
        || at_cleanup(p, 0)
    {
        return false;
    }
    let next = p.nth(1);
    p.nth_break_before(1)
        || ends_value(next)
        || is_infix_op(next)
        || matches!(
            next,
            SyntaxKind::PIPE | SyntaxKind::QUESTION | SyntaxKind::COLON
        )
        || (next == SyntaxKind::L_BRACE && p.in_bare_header())
        || is_infix_word(p, 1)
}

/// What the value is tested for too, behind the `|` or the `or` at the cursor. `None` where that's an
/// operator between two values, as in `a is Admin | flags`.
fn further_target_at(p: &mut Parser<'_>) -> Option<Target> {
    if p.statement_ends_at_line_break(false) {
        return None;
    }
    let joins = matches!(
        foreign_infix_at(p),
        Some(ForeignInfix::Bitwise(1) | ForeignInfix::Word(SyntaxKind::PIPE_PIPE))
    );
    if !joins {
        return None;
    }
    let mut ends_with_question = false;
    let (target, end) = match p.nth(1) {
        SyntaxKind::NAME if matches!(p.nth_text(1), "undefined" | "nil") => {
            (Target::Null, p.nth_offset(2))
        }
        SyntaxKind::NAME
        | SyntaxKind::KW_STRING
        | SyntaxKind::KW_NUMBER
        | SyntaxKind::KW_BOOLEAN => {
            let end = end_of_type(p)?;
            ends_with_question = p.nth(end - 1) == SyntaxKind::QUESTION;
            (Target::Type, p.nth_offset(end))
        }
        SyntaxKind::KW_NULL
        | SyntaxKind::NUMBER
        | SyntaxKind::DURATION_LIT
        | SyntaxKind::SIZE_LIT
        | SyntaxKind::PERCENT_LIT
        | SyntaxKind::STRING_OPEN
        | SyntaxKind::BAD_STRING => {
            let literal = p.nth_offset(1);
            (Target::Literal, code_at(p, literal).end)
        }
        _ => return None,
    };
    let next = code_at(p, end);
    // On a line of its own below, it's all that stands there: `Todo t = a` is a declaration.
    if p.nth_break_before(1)
        && !p.goes_on_over_lines()
        && !next.break_before
        && !ends_value(next.kind)
    {
        return None;
    }
    // In `a is Admin | Plan.Free == plan` it's the operand of another operator. What follows a `?` is
    // what JavaScript's chooses: `a is Circle | Square ? <p>Hi</p> : null`.
    let is_operand = next.kind == SyntaxKind::DOT
        || (!next.break_before
            && !ends_with_question
            && binding_power(next.kind) > binding_power(SyntaxKind::AMP_AMP));
    (!is_operand).then_some(target)
}

/// The lookahead token behind the type at token 1. `None` for the name of a value, which starts
/// lowercase.
fn end_of_type(p: &mut Parser<'_>) -> Option<usize> {
    let mut name = 1;
    while p.nth(name) == SyntaxKind::NAME && p.nth(name + 1) == SyntaxKind::DOT {
        name += 2;
    }
    if p.nth(name) == SyntaxKind::NAME && !starts_uppercase(p.nth_text(name)) {
        return None;
    }
    p.scan_type_lookahead(1)
}

fn starts_uppercase(name: &str) -> bool {
    name.starts_with(char::is_uppercase)
}

/// Reads the `target` at the cursor, and gives back the test for it.
fn read_target(p: &mut Parser<'_>, target: Target) -> String {
    let before = p.checkpoint();
    match target {
        Target::Type => {
            decls::parse_tested_type(p);
            test_for_type(p, before)
        }
        Target::Literal => {
            let _ = parse_primary(p);
            test_for_value(p, before)
        }
        Target::Null => {
            let null = p.start();
            p.bump_remap(Some(SyntaxKind::KW_NULL));
            null.complete(p, SyntaxKind::NULL_EXPR);
            "== null".to_owned()
        }
    }
}

/// The test for the type read since `before`.
pub(super) fn test_for_type(p: &Parser<'_>, before: Checkpoint) -> String {
    format!("is {}", shown_since(p, before))
}

/// The test for the value read since `before`.
pub(super) fn test_for_value(p: &Parser<'_>, before: Checkpoint) -> String {
    format!("== {}", shown_since(p, before))
}

fn shown_since(p: &Parser<'_>, before: Checkpoint) -> String {
    code_since(p, before).unwrap_or_else(|| LEFT_OUT.to_owned())
}

/// A value that's tested, as the advice repeats it.
#[derive(Debug, Clone, Copy)]
pub(super) struct Tested {
    at: Option<TextRange>,
    /// How tight the operator before it binds, or 0.
    min_bp: u8,
}

impl Tested {
    /// `value`, which was just read behind an operator that binds as tight as `min_bp`.
    pub(super) fn new(p: &Parser<'_>, value: ReadExpr, min_bp: u8) -> Self {
        Self {
            at: value.whole.span(p),
            min_bp,
        }
    }

    /// Reports what stands `after` the type that this value is tested for, once it's read. `written` is
    /// the test as it stands there, from its `is`, and `of_word` the error of the word in place of that.
    pub(super) fn report(
        self,
        p: &mut Parser<'_>,
        after: &AfterType,
        negated: bool,
        written: TextRange,
        of_word: Option<ErrorId>,
    ) {
        if let Some(pattern) = after.pattern.filter(|_| !negated) {
            p.error_at(Code::S170, pattern, []);
            return;
        }
        let (code, repeats) = self.write_out(p, &after.tests, negated);
        let whole = self.at.map_or(written, |value| value.cover(written));
        write_form_in_advice(p, whole, written, |_| repeats.then(|| code.clone()));
        let advice = if repeats {
            write_instead(&code)
        } else {
            Arg::Note(NoteId::NameAndWrite, [Arg::Text(code.into())].into())
        };
        let args = [p.quote(written), advice];
        if let Some(word) = of_word {
            p.widen_error(word, written, args);
        } else {
            p.error_at(Code::S149, written, args);
        }
    }

    /// The `tests` written out, each of this value, and whether it's this value that they repeat, or a
    /// name to give it first. The cursor is behind the last one.
    fn write_out(self, p: &mut Parser<'_>, tests: &[String], negated: bool) -> (String, bool) {
        // Any other value than a name or a path of fields would run once for each test.
        let path = self.at.and_then(|at| on_its_line(p, at));
        let path = path.filter(|code| is_path(code));
        let value = path.as_deref().unwrap_or("value");
        let mut code = String::new();
        for test in tests {
            if !code.is_empty() {
                code.push_str(" || ");
            }
            if enough_to_show(&code).len() < code.len() {
                code.push_str(LEFT_OUT);
                break;
            }
            code.extend([value, " ", test]);
        }
        if negated {
            code = format!("!({code})");
        } else if self.is_beside_operator(p) {
            code = format!("({code})");
        }
        (code, path.is_some())
    }

    /// Whether an operator on either side would take one of several tests joined by `||`, or doesn't
    /// mix with that, as `??` doesn't.
    fn is_beside_operator(self, p: &mut Parser<'_>) -> bool {
        let or = SyntaxKind::PIPE_PIPE;
        let is_behind_one = self.min_bp > 0 && Some(self.min_bp) != binding_power(or);
        is_behind_one
            || (!p.statement_ends_at_line_break(false)
                && peek_infix_op(p).is_some_and(|(next, _)| next != or))
    }
}
