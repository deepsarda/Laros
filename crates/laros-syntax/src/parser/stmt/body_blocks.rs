//! A body's `head { … }` and `style { … }` blocks (Language specification → Declarations →
//! Components, pages and layouts → The body; Language specification → Styles).

use laros_base::TextRange;
use laros_diagnostics::{
    Message, NoteId,
    messages::{S021, S097},
};

use crate::SyntaxKind;
use crate::lexer::{Mode, tag_name_len};
use crate::parser::{Nest, Parser, decls, expr, note};

pub(super) fn parse_head_block(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump(); // `head`
    let _ = p.nested(Nest::Block, |p| {
        p.bump(); // `{`
        decls::parse_fields(p, SyntaxKind::R_BRACE, NoteId::AHeadEntry, |p| {
            parse_head_entry(p);
            p.eat_swallowed_block();
        });
        p.expect_close();
    });
    m.complete(p, SyntaxKind::HEAD_BLOCK);
}

/// One entry of `head`: a field, or a line that calls a name.
fn parse_head_entry(p: &mut Parser<'_>) {
    if p.at(SyntaxKind::NAME) && p.nth(1) == SyntaxKind::COLON {
        let entry = p.start();
        decls::parse_name_ref(p);
        p.bump(); // `:`
        expr::expect_expr_after(p, ":");
        entry.complete(p, SyntaxKind::HEAD_ENTRY);
    } else if at_head_line(p) {
        parse_head_line(p);
    } else if expr::at_expr_start(p) {
        parse_value_that_is_no_head_entry(p);
    } else {
        p.error_in_place_of(note(NoteId::AHeadEntry));
    }
}

/// A `meta(…)` or `link(…)` line starts here: a name, then `(` on its line
/// (`HeadEntry = FieldInit | identifier Call`).
fn at_head_line(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::NAME) && p.nth(1) == SyntaxKind::L_PAREN && !p.nth_break_before(1)
}

/// A line of `head`: the name it calls and its arguments, a `CALL_EXPR` in a `HEAD_ENTRY`.
/// Whatever follows the call on its line is the list's to report, as after a field's value.
fn parse_head_line(p: &mut Parser<'_>) {
    let entry = p.start();
    let call = expr::parse_path_expr(p).precede(p);
    expr::parse_arg_list(p);
    call.complete(p, SyntaxKind::CALL_EXPR);
    entry.complete(p, SyntaxKind::HEAD_ENTRY);
}

/// A value where a head entry goes that is neither a field nor a name's call, like `title`,
/// `1 + 2` or `page.meta(…)`: the value and the rest of its line are one error node, with one
/// error over them unless the value has a mistake of its own (Compiler → 10. The front end → The
/// parser → Recovery, rule 1). It's no entry, so nothing of it reaches the body's `head`.
fn parse_value_that_is_no_head_entry(p: &mut Parser<'_>) {
    let m = p.start();
    let from = p.checkpoint();
    if expr::parse_expr_or_target(p).is_none() {
        m.abandon(p);
        p.error_in_place_of(note(NoteId::AHeadEntry));
        return;
    }
    // What's skipped after the value is part of the one error, whatever is wrong in it.
    let said = p.found_mistake_since(from);
    p.skip_rest_of_field_item();
    if !said && let Some(range) = m.span(p) {
        let message = message_for_head(&p.text()[range]);
        p.error_over(message, range);
    }
    m.complete(p, SyntaxKind::ERROR);
}

/// The error of `written`, which is no entry of a `head`: by what a tag of HTML's or a name shows.
fn message_for_head(written: &str) -> Message {
    let (name, rest) = {
        let tag = written.trim_start_matches('<');
        tag.split_at(tag_name_len(tag, 0))
    };
    match name {
        "title" => S097::Title {}.into(),
        "description" => S097::Description {}.into(),
        "meta" if rest.contains("name=\"description\"") => S097::Description {}.into(),
        _ => S097::AnythingElse {}.into(),
    }
}

/// `style { … }`: its contents are CSS, read in `Mode::Css` up to the matching `}`.
///
/// When something in the file is left open and this block's `}` stands at another indentation
/// than the block, a rule in it is likely missing its own: the second parse ends the block by
/// its lines (Compiler → 10. The front end → The parser → Recovery, rule 4), and the one error is
/// at the brace left open.
pub(super) fn parse_style_block(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump(); // `style`
    let _ = p.nested(Nest::Block, |p| {
        let open = p.current_range();
        let start = usize::from(open.start());
        p.bump(); // `{`
        p.switch_mode(Mode::Css);
        // The braces of rules open around the cursor, innermost last.
        let mut rules: Vec<TextRange> = Vec::new();
        let mut closed = false;
        while !p.at(SyntaxKind::EOF)
            && !p.should_close_suspect_by_indent(start, SyntaxKind::CSS_R_BRACE)
        {
            match p.current() {
                SyntaxKind::CSS_L_BRACE => rules.push(p.current_range()),
                SyntaxKind::CSS_R_BRACE
                    if rules.is_empty() || p.closes_suspect_at_its_indent(start) =>
                {
                    let close = p.current_token_start();
                    p.note_close(start, close);
                    p.bump_remap(Some(SyntaxKind::R_BRACE));
                    closed = true;
                    break;
                }
                SyntaxKind::CSS_R_BRACE => {
                    rules.pop();
                }
                _ => {}
            }
            p.bump();
        }
        if closed && let Some(&rule) = rules.first() {
            let opener = p.quote(rule);
            p.error_at(
                S021 {
                    open: opener,
                    close: NoteId::CloseBlock,
                },
                rule,
            );
        } else if !closed {
            let opener = p.quote(open);
            let closer = note(NoteId::CloseCss);
            p.report_unclosed(
                S021 {
                    open: opener,
                    close: closer,
                },
                open,
            );
        }
        p.switch_mode(Mode::Code);
    });
    m.complete(p, SyntaxKind::STYLE_BLOCK);
}
