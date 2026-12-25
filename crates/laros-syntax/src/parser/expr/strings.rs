//! String literals: one-line `"…"`, multi-line `"""…"""`, recovered `'…'` and `` `…` ``,
//! and their `${ }` holes (Language specification → Lexical structure → Literals → Strings).

use laros_base::TextRange;
use laros_diagnostics::{Code, NoteId};

use crate::SyntaxKind;
use crate::lexer::Mode;
use crate::parser::ahead::is_left_open;
use crate::parser::expr::expect_expr_after;
use crate::parser::{Checkpoint, CompletedMarker, HoleEnd, Nest, Parser, note, token};

/// Parses a single-line `"..."`, multi-line `"""..."""`, or recovered `'...'`/`` `...` `` string.
pub(crate) fn parse_string_expr(p: &mut Parser<'_>) -> CompletedMarker {
    parse_string(p).0
}

/// [`parse_string_expr`], with the text of the string's first `${ }`, if it holds one.
pub(crate) fn parse_string(p: &mut Parser<'_>) -> (CompletedMarker, Option<TextRange>) {
    let m = p.start();
    let open_range = p.current_range();
    if p.at(SyntaxKind::BAD_STRING) {
        let left_open = is_left_open(p.current_text());
        p.bump();
        if left_open {
            p.note_broken_string(open_range);
        }
        return (m.complete(p, SyntaxKind::STRING_EXPR), None);
    }

    let is_multi = p.at(SyntaxKind::MULTILINE_STRING_OPEN);
    p.bump(); // `"` or `"""`

    let (str_mode, close_kind, quote) = if is_multi {
        let close = SyntaxKind::MULTILINE_STRING_CLOSE;
        (Mode::StringMulti, close, "\"\"\"")
    } else {
        (Mode::StringSingle, SyntaxKind::STRING_CLOSE, "\"")
    };

    let mut first_hole = None;
    p.switch_mode(str_mode);
    loop {
        match p.current() {
            k if k == close_kind => {
                p.bump();
                break;
            }
            SyntaxKind::EOF => {
                if !is_multi {
                    p.error_at(Code::S007, open_range, []);
                    p.note_broken_string(open_range);
                } else if !p.ends_with_its_hole() {
                    let opener = p.quote(open_range);
                    let closer = note(NoteId::CloseMultilineString);
                    p.error_at(Code::S021, open_range, [opener, closer]);
                }
                break;
            }
            SyntaxKind::DOLLAR_L_BRACE => {
                let before = p.checkpoint();
                let hole = p.nested(Nest::Block, |p| parse_hole(p, is_multi));
                first_hole = first_hole.or_else(|| p.span_since(before));
                p.switch_mode(str_mode);
                if matches!(hole, Ok(HoleEnd::CutAtLine))
                    && !p.bump_text_after_cut_hole(SyntaxKind::STRING_TEXT, quote)
                    && !is_multi
                {
                    // The string ends with its hole's line, a value all the same, and the
                    // hole's error is the one.
                    p.note_broken_string(open_range);
                    break;
                }
            }
            _ => p.bump(),
        }
    }

    p.switch_mode(Mode::Code);
    (m.complete(p, SyntaxKind::STRING_EXPR), first_hole)
}

/// `${ … }`, starting at `${`, leaving the cursor in `Mode::Code`. A hole ends at its
/// line, like the string around it (Language specification → Lexical structure → Literals →
/// Strings), and one cut there has its one error, so the string it cuts short gets none of its
/// own (Compiler → 10. The front end → The lexers → How one mode is built; Compiler → 10. The
/// front end → The parser → Recovery). In a one-line string, one whose `}` stands on a later line
/// with the string's quote after it takes the lines between, and the string goes on there. After one
/// [left open](Parser::end_of_hole_left_open), it goes on where the hole's value ends.
fn parse_hole(p: &mut Parser<'_>, in_multi: bool) -> HoleEnd {
    let interp = p.start();
    let hole_range = p.current_range();
    let (around, before) = (p.mode(), p.checkpoint());
    p.bump(); // `${`
    let end = p.end_of_hole_left_open(p.offset(), around);
    let code = |p: &mut Parser<'_>| {
        p.switch_mode(Mode::Code);
        expect_expr_after(p, "${");
        if !p.at(SyntaxKind::EOF) && !p.at(SyntaxKind::R_BRACE) {
            skip_to_hole_close(p, before);
        }
        p.eat(SyntaxKind::R_BRACE)
    };
    let closed = match end {
        Some(end) => {
            p.hole_left_open(end, |p| {
                code(p);
            });
            false
        }
        None if in_multi => p.one_line_hole(code),
        None => p.string_hole(code),
    };
    let mut closed_late = false;
    if closed {
        p.report_hole_over_lines(hole_range, around, before);
    } else {
        p.report_cut_hole(hole_range, around, before);
        let code = usize::from(hole_range.end());
        if !in_multi
            && end.is_none()
            && let Some(close) = p.late_hole_close(code)
        {
            p.skip_to_late_close(close);
            closed_late = p.eat(SyntaxKind::R_BRACE);
        }
    }
    interp.complete(p, SyntaxKind::STRING_INTERP);
    if closed || closed_late {
        HoleEnd::Closed
    } else if end.is_some() {
        HoleEnd::Open
    } else {
        HoleEnd::CutAtLine
    }
}

/// The tokens between a hole's value and its `}` on the same line, as one error node with
/// one error, so the hole still ends at its own `}` and the text after it is read as the
/// string's (Compiler → 10. The front end → The parser → Recovery). A stray `)` or `]` is reported
/// as that; anything else as the `}` the hole expected, unless the hole, begun at `hole`, has had its error already.
fn skip_to_hole_close(p: &mut Parser<'_>, hole: Checkpoint) {
    if !p.found_mistake_since(hole) {
        p.error_expected(token("}"));
    }
    let junk = p.start();
    let mut depth = 0usize;
    while !p.at(SyntaxKind::EOF) {
        match p.current() {
            SyntaxKind::R_BRACE if depth == 0 => break,
            SyntaxKind::R_BRACE => {
                depth -= 1;
                p.bump();
            }
            SyntaxKind::L_BRACE => {
                depth += 1;
                p.bump();
            }
            _ => p.bump_unit(),
        }
    }
    junk.complete(p, SyntaxKind::ERROR);
}
