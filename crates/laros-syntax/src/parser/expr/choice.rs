//! Another language's choice between two values, JavaScript's `a ? b : c` or Python's `b if a else c`, as
//! an error writes it in Laros: `if (a) b else c`, with the code's own values (Language specification →
//! Lexical structure → Operators and punctuation).
//!
//! **As a statement its branches need braces**, and it may lack its `else`: `if (a) { b() }`. Markup has
//! braces wherever it stands. Where the value is used, each of them needs one: `if (a) { <b>x</b> } else {
//! null }`.

use laros_base::{TextRange, TextSize};
use laros_diagnostics::enough_to_show;

use crate::SyntaxKind;
use crate::lexer::refused::LEFT_OUT;
use crate::parser::expr::code_to_write::part_in;
use crate::parser::expr::refused::null_for_undefined;
use crate::parser::{Checkpoint, CompletedMarker, Parser};

/// A test or a value of a choice.
#[derive(Debug, Clone, Copy)]
pub(super) struct Part {
    /// Without the parentheses around it: the `if` has its own, and a branch needs none.
    text: TextRange,
    in_parens: bool,
}

impl Part {
    /// `read`, straight after it was read.
    pub(super) fn of(p: &mut Parser<'_>, read: CompletedMarker) -> Option<Self> {
        let span = read.span(p)?;
        let in_parens = read.kind(p) == SyntaxKind::PAREN_EXPR && p.text()[span].ends_with(')');
        Some(if in_parens {
            let paren = TextSize::of(')');
            let inside = TextRange::new(span.start() + paren, span.end() - paren);
            Self {
                in_parens,
                ..Self::in_range(p, inside)
            }
        } else {
            Self::in_range(p, span)
        })
    }

    /// The code in `range`, which was read, without the blanks around it.
    pub(super) fn in_range(p: &mut Parser<'_>, range: TextRange) -> Self {
        let code = &p.text()[range];
        let blanks = TextSize::of(code) - TextSize::of(code.trim_start());
        let text = TextRange::at(range.start() + blanks, TextSize::of(code.trim()));
        null_for_undefined(p, text);
        Self {
            text,
            in_parens: false,
        }
    }

    /// Whether it shows nothing, and does nothing.
    fn is_null(self, p: &Parser<'_>) -> bool {
        matches!(&p.text()[self.text], "null" | "undefined")
    }
}

/// One test, and the value where it holds. `None` for what's missing.
#[derive(Debug, Clone, Copy)]
pub(super) struct Case {
    pub(super) test: Option<Part>,
    pub(super) value: Option<Part>,
}

/// How the `if` is written where the choice stands.
#[derive(Debug, Clone, Copy)]
pub(super) struct Form {
    is_statement: bool,
    has_braces: bool,
}

impl Form {
    /// For a choice whose values were read since `after`.
    pub(super) fn of(p: &Parser<'_>, after: Checkpoint, is_statement: bool) -> Self {
        Self {
            is_statement,
            has_braces: is_statement || p.read_element_since(after),
        }
    }

    fn branch(self, p: &Parser<'_>, value: Option<Part>) -> String {
        let code = value.map_or_else(|| LEFT_OUT.to_owned(), |value| part_in(p, value.text));
        if !self.has_braces {
            code
        } else if self.is_statement && value.is_some_and(|value| value.is_null(p)) {
            "{ }".to_owned()
        } else if value.is_some_and(|value| value.in_parens) && code.starts_with("if ") {
            // A choice in parentheses is a value. As a statement it would need braces too.
            format!("{{ ({code}) }}")
        } else {
            format!("{{ {code} }}")
        }
    }
}

/// The `if` for the `cases`, each tested where the one before it doesn't hold, and the `last` value. It
/// ends early where it's longer than a message shows.
pub(super) fn if_in_laros(
    p: &Parser<'_>,
    cases: &[Case],
    last: Option<Part>,
    form: Form,
) -> String {
    let mut code = String::new();
    for (nth, case) in cases.iter().enumerate() {
        if nth > 0 {
            code.push_str(" else ");
        }
        let test = case.test.map(|test| part_in(p, test.text));
        let test = test.as_deref().unwrap_or(LEFT_OUT);
        let value = form.branch(p, case.value);
        code.push_str(&format!("if ({test}) {value}"));
        if enough_to_show(&code).len() < code.len() {
            return code;
        }
    }
    let needs_no_else = form.is_statement && last.is_some_and(|last| last.is_null(p));
    if !needs_no_else {
        code.push_str(" else ");
        code.push_str(&form.branch(p, last));
    }
    code
}
