//! `newtype Email(string)`, and one written another way: with an `=`, as TypeScript gives a type another
//! name, or with fields, as in a class's header (Language specification → Types → Newtypes).

use laros_base::TextRange;
use laros_diagnostics::{NoteId, messages::S178};

use crate::SyntaxKind;
use crate::parser::decls::heritage::refuse_heritage;
use crate::parser::decls::items::parse_name_alone;
use crate::parser::decls::strings::skip_string_left_open;
use crate::parser::decls::{dispatch, parse_type_node};
use crate::parser::stmt::ends_line;
use crate::parser::{Checkpoint, Parser};

pub(super) fn parse_newtype_decl(p: &mut Parser<'_>) -> SyntaxKind {
    let from = p.checkpoint();
    p.bump(); // `newtype`
    let name = parse_name_alone(p, NoteId::ANewtype);
    let builds_on = !p.at(SyntaxKind::COLON) && refuse_heritage(p, SyntaxKind::L_PAREN);
    if p.at(SyntaxKind::L_PAREN) {
        parse_in_parens(p, from);
    } else if !builds_on && !skip_string_left_open(p) {
        parse_without_parens(p, from, name);
    }
    SyntaxKind::NEWTYPE_DECL
}

/// Reads the parentheses at the cursor of the newtype that starts at `from`. They hold one type, and no
/// name behind it.
fn parse_in_parens(p: &mut Parser<'_>, from: Checkpoint) {
    let mut has_several = false;
    let _ = p.paren_header(|p| {
        let _ = parse_type_node(p);
        if skip_string_left_open(p) {
            return;
        }
        if p.at(SyntaxKind::NAME) && p.nth(1) == SyntaxKind::R_PAREN {
            refuse_name(p);
            return;
        }
        let comma = usize::from(p.at(SyntaxKind::NAME));
        has_several = p.nth(comma) == SyntaxKind::COMMA && p.nth(comma + 1) != SyntaxKind::R_PAREN;
        if has_several {
            let err = p.start();
            while !(p.at_enclosing_close_bracket()
                || matches!(p.current(), SyntaxKind::EOF | SyntaxKind::SEMI)
                || (p.current_break_before() && dispatch::at_top_level_recovery(p)))
            {
                p.skip_construct();
            }
            err.complete(p, SyntaxKind::ERROR);
        }
    });
    if has_several {
        report_several(p, from);
    }
}

/// Refuses the name at the cursor, behind a newtype's type.
fn refuse_name(p: &mut Parser<'_>) {
    let name = p.current_range();
    let start = p.last_token_range().map_or(name.start(), TextRange::end);
    let err = p.start();
    p.bump();
    err.complete(p, SyntaxKind::ERROR);
    p.error_with_wider_fix(S178::Name {}, name, TextRange::new(start, name.end()), "");
}

/// Reports the newtype from `from` on, which has several types. That stands for how each is written.
fn report_several(p: &mut Parser<'_>, from: Checkpoint) {
    p.repeat_errors_since(from);
    if let Some(whole) = p.span_since(from) {
        p.error_at(S178::SeveralTypes {}, whole);
    }
}

/// Reads what the newtype called `name` that starts at `from` is made of at the cursor, with no `(` in
/// front of it.
fn parse_without_parens(p: &mut Parser<'_>, from: Checkpoint, name: Option<TextRange>) {
    let has_sign = matches!(p.current(), SyntaxKind::EQ | SyntaxKind::COLON);
    if has_sign {
        let err = p.start();
        p.bump();
        err.complete(p, SyntaxKind::ERROR);
    }
    let is_below = p.current_break_before() && !(has_sign && !dispatch::at_top_level_recovery(p));
    let has_type = !(is_below || p.at_line_item_end());
    let has_several = has_type && at_several_types(p);
    let ty = if has_type && !has_several {
        let start = p.checkpoint();
        let _ = parse_type_node(p);
        p.span_since(start)
    } else {
        None
    };
    let err = p.start();
    if p.at(SyntaxKind::R_PAREN) && ends_line(p, 1) {
        p.bump(); // `newtype Id string)`
    }
    let is_all = p.at_line_item_end();
    if has_type {
        p.skip_rest_of_line();
    }
    err.complete_unless_empty(p, SyntaxKind::ERROR);
    // A name that's missing is the one error.
    let (Some(name), Some(whole)) = (name, p.span_since(from)) else {
        return;
    };
    if has_several {
        report_several(p, from);
        return;
    }
    let is_told = is_all && !p.found_mistake_since(from);
    p.repeat_errors_since(from);
    let before = |ty: TextRange| TextRange::new(name.end(), ty.start());
    match ty {
        // A comment between them would be lost.
        Some(ty) if is_told && matches!(p.text()[before(ty)].trim(), "" | "=" | ":") => {
            let after = TextRange::new(ty.end(), whole.end());
            let changes = [(before(ty), "(".to_owned()), (after, ")".to_owned())];
            p.error_with_changes(S178::Parentheses {}, whole, changes);
        }
        _ => p.error_at(S178::Parentheses {}, whole),
    }
}

/// Whether several types stand from the cursor to its line's end, or what's a declaration of its own:
/// `string | number`, `"small" | "large"`, `{ name: string }`.
fn at_several_types(p: &mut Parser<'_>) -> bool {
    if matches!(p.current(), SyntaxKind::L_BRACE | SyntaxKind::STRING_OPEN) {
        return true;
    }
    let mut depth = 0usize;
    let mut n = 0;
    while depth > 0 || n == 0 || !ends_line(p, n) {
        if n > 0 && p.nth_break_before(n) && dispatch::decl_word_at(p, n).is_some() {
            return false; // a bracket left open
        }
        match p.nth(n) {
            SyntaxKind::EOF => return false,
            _ if depth == 0 && matches!(p.nth_text(n), "|" | "&") => return true,
            SyntaxKind::L_PAREN | SyntaxKind::L_BRACE | SyntaxKind::LT => depth += 1,
            SyntaxKind::R_PAREN | SyntaxKind::R_BRACE | SyntaxKind::GT => {
                depth = depth.saturating_sub(1);
            }
            _ => {}
        }
        n += 1;
    }
    false
}
