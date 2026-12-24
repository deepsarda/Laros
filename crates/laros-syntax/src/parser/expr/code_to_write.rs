//! Code that was read, as the advice for a mistake around it writes it: on one line, and right. What
//! an error tells to write must have no error of its own once it stands there (Compiler → 12.
//! Diagnostics → How a message's text is put together).

use laros_base::TextRange;
use laros_diagnostics::{Code, enough_to_show};

use crate::SyntaxKind;
use crate::parser::ahead::code_at;
use crate::parser::parts::on_one_line;
use crate::parser::{Checkpoint, Parser};

/// Stands for a part that no advice can show, or that stays as it was written.
pub(super) const LEFT_OUT: &str = "…";

/// The code read since `before`. `None` where there's none, or where it has a mistake that it would
/// still have in the advice.
pub(super) fn code_since(p: &Parser<'_>, before: Checkpoint) -> Option<String> {
    code_of(p, p.span_since(before)?, before)
}

/// The code in `span`, a part of what was read since `before`. `None` where it has no form on one line,
/// or where anything read since then has a mistake.
pub(super) fn code_of(p: &Parser<'_>, span: TextRange, before: Checkpoint) -> Option<String> {
    let mut wrong_quotes = false;
    for code in p.codes_since(before.errors()) {
        // Those have an error of their own, and the advice writes them right.
        if code != Code::S006 {
            return None;
        }
        wrong_quotes = true;
    }
    if !wrong_quotes {
        return on_its_line(p, span);
    }
    let text = enough_to_show(&p.text()[span]);
    shown_on_its_line(&in_double_quotes(p, span.start().into(), text))
}

/// The code in `span` as it's written, or its form where it goes on over lines, `f( … )`. `None` where
/// it has none.
pub(super) fn on_its_line(p: &Parser<'_>, span: TextRange) -> Option<String> {
    shown_on_its_line(&p.text()[span])
}

/// [`on_its_line`] of code that isn't in the file like this.
pub(super) fn shown_on_its_line(code: &str) -> Option<String> {
    let code = on_one_line(enough_to_show(code));
    (!code.contains('\n')).then_some(code)
}

/// Whether the code in `span` goes on over lines, as far as a message may show it.
pub(super) fn is_over_lines(p: &Parser<'_>, span: TextRange) -> bool {
    enough_to_show(&p.text()[span]).contains('\n')
}

/// `text`, the code from byte `start` on, with double quotes around each string in single ones.
fn in_double_quotes(p: &Parser<'_>, start: usize, text: &str) -> String {
    let end = start + text.len();
    let mut code = String::with_capacity(text.len());
    let (mut at, mut copied) = (start, start);
    loop {
        let token = code_at(p, at);
        if token.start >= end || token.kind == SyntaxKind::EOF {
            code.push_str(&p.text()[copied..end]);
            return code;
        }
        let inside = p
            .text()
            .get(token.start..token.end.min(end))
            .and_then(|string| string.strip_prefix('\'')?.strip_suffix('\''));
        if let Some(inside) = inside.filter(|inside| !inside.contains(['"', '\\'])) {
            code.push_str(&p.text()[copied..token.start]);
            code.extend(["\"", inside, "\""]);
            copied = token.end.min(end);
        }
        at = token.end;
    }
}
