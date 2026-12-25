//! A call with a block after it, as Kotlin and Ruby pass one: `retry(3) { save() }` (Language
//! specification → Statements → Statements of other languages). A function takes a block as a
//! lambda, between its parentheses, so it's one error up to the `{`, which writes that. What the block
//! holds is still read.

use std::ops::Range;

use laros_base::TextRange;
use laros_diagnostics::{Arg, NoteId, messages::S159};

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::code_at;
use crate::parser::cursor::Call;
use crate::parser::decls::skip_with_lines_that_go_on;
use crate::parser::stmt::parse_block;
use crate::parser::tag_starts::TagStarts;

/// The longest piece of the code that the advice writes out, in bytes.
const LONGEST_PIECE: usize = 48;

/// Parses the block at the cursor, straight after a statement that ends in a call and on its line,
/// if one stands there. `is_clean` is whether nothing in the statement is wrong: a mistake in it
/// stands for this one too.
pub(super) fn parse_trailing_block(p: &mut Parser<'_>, is_clean: bool) -> bool {
    if !p.at(SyntaxKind::L_BRACE) || p.current_break_before() {
        return false;
    }
    let Some(call) = p.call_before_cursor() else {
        return false;
    };
    if starts_with_key(p) {
        return false;
    }
    let brace = p.current_range();
    let err = p.start();
    let from = p.checkpoint();
    parse_block(p);
    let block = p.span_since(from).filter(|_| !p.found_mistake_since(from));
    // What goes on from the block, like `.then(…)`, is part of the mistake.
    if p.at(SyntaxKind::KW_ELSE) || p.continues_value_at(0) {
        skip_with_lines_that_go_on(p, Parser::skip_rest_of_line);
    }
    err.complete(p, SyntaxKind::ERROR);
    if is_clean {
        let callee = callee_of(p, call);
        let args = &p.text()[inside(call)];
        let args = if args.trim().is_empty() { "" } else { "…" };
        let written = format!("{callee}({args}) {{ … }}");
        let instead = with_lambda(p, call, &callee, block);
        let advice = Arg::Note(
            NoteId::PassTheBlockAsALambda,
            [Arg::Text(instead.into())].into(),
        );
        let whole = call.callee.cover(brace);
        p.error_at(
            S159 {
                word: written,
                fix: advice,
            },
            whole,
        );
    }
    true
}

/// Whether the braces at the cursor start with a key and its `:`, as a map's or a record's do and no
/// block's.
fn starts_with_key(p: &mut Parser<'_>) -> bool {
    let open = p.current_range();
    let key = code_at(p, open.end().into());
    key.kind != SyntaxKind::EOF && code_at(p, key.end).kind == SyntaxKind::COLON
}

/// The text between the parentheses of `call`, by its bytes.
fn inside(call: Call) -> Range<usize> {
    usize::from(call.args.start()) + "(".len()..usize::from(call.args.end()) - ")".len()
}

/// Whether a message writes `piece` out: it's short, and on one line.
fn is_short(piece: &str) -> bool {
    piece.len() <= LONGEST_PIECE && !piece.contains(['\n', '\r'])
}

/// What `call` calls, as a message shows it: of a long chain, the last name.
fn callee_of(p: &Parser<'_>, call: Call) -> String {
    let callee = p.text()[call.callee].trim_end();
    if is_short(callee) {
        return callee.to_owned();
    }
    match callee.rsplit_once('.') {
        Some((_, name)) if is_short(name) => format!("….{name}"),
        _ => "…".to_owned(),
    }
}

/// The call of `callee` that `call` is meant to be, with its `block` as a lambda. That one is passed
/// by its position, so it stands after the arguments that are too, and before the named ones.
fn with_lambda(p: &mut Parser<'_>, call: Call, callee: &str, block: Option<TextRange>) -> String {
    let block = block
        .map(|block| &p.text()[block])
        .filter(|block| is_short(block))
        .unwrap_or("{ … }");
    let lambda = format!("() => {block}");
    let args = inside(call);
    let args = if is_short(p.text()[args.clone()].trim()) {
        let named = first_named(p, args.clone());
        let (by_position, by_name) = (args.start..named, named..args.end);
        [&p.text()[by_position], lambda.as_str(), &p.text()[by_name]]
    } else {
        ["…", lambda.as_str(), ""]
    };
    let args: Vec<&str> = args
        .into_iter()
        .map(str::trim)
        .map(|arg| arg.strip_suffix(',').map_or(arg, str::trim_end))
        .filter(|arg| !arg.is_empty())
        .collect();
    format!("{callee}({})", args.join(", "))
}

/// Where the first argument passed by name starts in `args`, the bytes between a call's
/// parentheses: their end when none is.
fn first_named(p: &mut Parser<'_>, args: Range<usize>) -> usize {
    let mut open = 0usize;
    let mut before = SyntaxKind::COMMA;
    let mut tags = TagStarts::after(before);
    let mut token = code_at(p, args.start);
    while token.start < args.end && token.kind != SyntaxKind::EOF {
        // An element's text names no argument: `<p>Hi, name: Ada</p>`.
        if let Some(end) = p.end_of_element_in_code(token, &tags) {
            token = code_at(p, end);
            before = SyntaxKind::SEMI;
            tags.pass(before);
            continue;
        }
        let next = code_at(p, token.end);
        let starts_argument = open == 0 && before == SyntaxKind::COMMA;
        if starts_argument && token.kind == SyntaxKind::NAME && next.kind == SyntaxKind::COLON {
            return token.start;
        }
        match token.kind {
            SyntaxKind::L_PAREN | SyntaxKind::L_BRACKET | SyntaxKind::L_BRACE => open += 1,
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACKET | SyntaxKind::R_BRACE => {
                open = open.saturating_sub(1);
            }
            _ => {}
        }
        before = token.kind;
        tags.pass(before);
        token = next;
    }
    args.end
}
