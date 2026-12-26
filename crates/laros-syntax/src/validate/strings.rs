//! The lines of a `"""` string (Language specification → Lexical structure → Literals → Strings → Multi-line
//! strings).

use laros_base::{TextRange, TextSize};
use laros_diagnostics::messages::{S030, S064};

use super::Errors;
use crate::SyntaxNode;
use crate::ast::{AstNode, MultilineStringError, StringExpr};

const QUOTES: &str = "\"\"\"";

/// Reports each mistake in how the text of the `"""` string `node` is laid out.
pub(super) fn validate_lines(node: &SyntaxNode, errors: &mut Errors<'_>) {
    let mistakes = StringExpr::cast(node.clone()).map(|string| string.value().errors);
    for mistake in mistakes.into_iter().flatten() {
        let written = node.text().to_string();
        match mistake {
            MultilineStringError::TextBesideQuotes => {
                report_text_beside_quotes(node, &written, errors);
            }
            MultilineStringError::MixedIndentation { line } => {
                let lines = written.split_inclusive('\n');
                let before: usize = lines.take(line).map(str::len).sum();
                let text = written[before..].trim_start_matches([' ', '\t']);
                let start = node.text_range().start();
                let indent = TextRange::new(
                    start + TextSize::of(&written[..before]),
                    start + TextSize::of(&*written) - TextSize::of(text),
                );
                errors.push(S064 {}, indent);
            }
        }
    }
}

/// Reports the text on the line of one of the two `"""` around `written`, at the first one that has some. `laros
/// fix` moves the text behind the first onto the line below, and the last one too, or writes a `"` for each
/// where both stand on one line.
fn report_text_beside_quotes(node: &SyntaxNode, written: &str, errors: &mut Errors<'_>) {
    let whole = node.text_range();
    let quotes = TextSize::of(QUOTES);
    let open = TextRange::at(whole.start(), quotes);
    let close = TextRange::at(whole.end() - quotes, quotes);
    let text = &written[QUOTES.len()..written.len() - QUOTES.len()];
    let (Some((first, _)), Some((_, last))) = (text.split_once('\n'), text.rsplit_once('\n'))
    else {
        errors.push(S030::OneLine {}, open);
        if !text.contains('"') {
            errors.mend_last_with([(open, "\"".to_owned()), (close, "\"".to_owned())]);
        }
        return;
    };
    let indent_of = |line: &str| {
        let indent = line.len() - line.trim_start_matches([' ', '\t']).len();
        format!("\n{}", &line[..indent])
    };
    let is_closing_alone = last.trim().is_empty();
    let mut changes = Vec::new();
    if !first.trim().is_empty() {
        let below = text.lines().nth(1).unwrap_or_default();
        let blanks = TextSize::of(first) - TextSize::of(first.trim_start());
        changes.push((TextRange::at(open.end(), blanks), indent_of(below)));
    }
    if !is_closing_alone {
        changes.push((TextRange::empty(close.start()), indent_of(last)));
    }
    let at = if first.trim().is_empty() { close } else { open };
    errors.push(S030::SeveralLines {}, at);
    errors.mend_last_with(changes);
}
