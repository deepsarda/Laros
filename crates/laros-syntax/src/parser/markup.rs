//! Markup element, attribute, insertion (`@{ }`), and `@if`/`@for`/`@match`/`@catch`
//! parsers (`docs/design.md:10751-11160, 28478-28481`).

use laros_diagnostics::{Arg, Code};

use crate::SyntaxKind;
use crate::lexer::Mode;
use crate::parser::{BracketKind, CompletedMarker, Parser, decls, expr, stmt};

/// The 13 HTML void elements (`docs/design.md:10845`).
const VOID_ELEMENTS: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr",
];

fn is_void_element(name: &str) -> bool {
    VOID_ELEMENTS.contains(&name)
}

/// Parses an HTML/component element `<tag ...>...</tag>` or `<tag ... />`.
/// Restores the caller's lexer [`Mode`] before returning.
pub(crate) fn parse_element(p: &mut Parser<'_>) -> CompletedMarker {
    laros_base::maybe_grow(|| parse_element_inner(p))
}

fn parse_element_inner(p: &mut Parser<'_>) -> CompletedMarker {
    let caller_mode = p.mode();
    let elem = p.start();

    if p.nesting_depth >= crate::parser::MAX_NESTING_DEPTH {
        p.error_here(Code::S019, []);
        p.switch_mode(Mode::Tag);
        while !p.at(SyntaxKind::EOF) && !p.at(SyntaxKind::GT) && !p.at(SyntaxKind::SLASH_GT) {
            p.bump();
        }
        p.eat(SyntaxKind::GT);
        p.eat(SyntaxKind::SLASH_GT);
        p.switch_mode(caller_mode);
        return elem.complete(p, SyntaxKind::ERROR);
    }

    p.switch_mode(Mode::Tag);
    let open_offset = p.current_token_start();

    // Parse START_TAG: `<` TAG_NAME TagAttribute* (`>` | `/>`)
    let start_tag = p.start();
    p.bump(); // `<`
    let tag_name = if p.at(SyntaxKind::ATTR_NAME) {
        let name = p.current_text().to_owned();
        p.bump_remap(Some(SyntaxKind::TAG_NAME));
        name
    } else {
        p.error_here(
            Code::S020,
            [
                Arg::Text("expected tag name after `<`".into()),
                Arg::Text("Write an element or component name after `<`.".into()),
            ],
        );
        String::new()
    };

    while !p.at(SyntaxKind::GT) && !p.at(SyntaxKind::SLASH_GT) && !p.at(SyntaxKind::EOF) {
        if p.at(SyntaxKind::ATTR_NAME) {
            parse_tag_attribute(p);
        } else {
            // Stray token inside tag attributes (e.g. `<li class:done=@{x} <>`):
            // wrap broken rest of attributes on this line into ONE error node (`docs/design.md:28999`).
            let err_m = p.start();
            let found = p.current_text();
            p.error_here(
                Code::S020,
                [
                    Arg::Text(format!("unexpected `{found}` in tag attributes").into()),
                    Arg::Text(
                        "Write `name=\"value\"`, `name=@{expr}`, or close the tag with `>`.".into(),
                    ),
                ],
            );
            p.bump();
            while !p.at(SyntaxKind::GT)
                && !p.at(SyntaxKind::SLASH_GT)
                && !p.at(SyntaxKind::ATTR_NAME)
                && !p.at(SyntaxKind::EOF)
            {
                p.bump();
            }
            err_m.complete(p, SyntaxKind::ERROR);
        }
    }

    let self_closing = if p.eat(SyntaxKind::SLASH_GT) {
        true
    } else if p.eat(SyntaxKind::GT) {
        false
    } else {
        p.has_unclosed_construct = true;
        p.error_at(
            Code::S021,
            crate::lexer::range_usize(open_offset, (open_offset + 1).min(p.text().len())),
            [
                Arg::Text(format!("`<{tag_name}`").into()),
                Arg::Text(String::new().into()),
                Arg::Text("Close the start tag with `>` or `/>`.".into()),
            ],
        );
        true
    };
    start_tag.complete(p, SyntaxKind::START_TAG);

    if self_closing || is_void_element(&tag_name) {
        p.switch_mode(caller_mode);
        p.last_token_can_end_stmt = true;
        return elem.complete(p, SyntaxKind::ELEMENT);
    }

    // Parse element content until matching `</tag_name>` (or outer closing tag / EOF).
    p.nesting_depth += 1;
    p.open_elements.push(tag_name.clone());
    p.switch_mode(Mode::Content);

    let content = p.start();
    let closed_normally = parse_content_until(p, Some((&tag_name, open_offset)));
    content.complete(p, SyntaxKind::CONTENT);

    if closed_normally {
        let end_tag = p.start();
        p.bump(); // `</`
        if p.at(SyntaxKind::ATTR_NAME) {
            p.bump_remap(Some(SyntaxKind::TAG_NAME));
        }
        p.expect(SyntaxKind::GT, "`>`");
        end_tag.complete(p, SyntaxKind::END_TAG);
    }

    p.open_elements.pop();
    p.nesting_depth -= 1;

    if !closed_normally {
        p.has_unclosed_construct = true;
        p.suspects.push(open_offset);
        p.error_at(
            Code::S021,
            crate::lexer::range_usize(
                open_offset,
                (open_offset + 1 + tag_name.len()).min(p.text().len()),
            ),
            [
                Arg::Text(format!("<{tag_name}>").into()),
                Arg::Text(String::new().into()),
                Arg::Text(format!("Close it with `</{tag_name}>`.").into()),
            ],
        );
    }

    p.switch_mode(caller_mode);
    p.last_token_can_end_stmt = true;
    elem.complete(p, SyntaxKind::ELEMENT)
}

/// Parses element content children until EOF, matching closing tag, or an enclosing
/// element's closing tag.
///
/// Returns `true` if `expected_close` was matched, leaving the parser in `Mode::Tag`
/// positioned at `</` so the caller emits `END_TAG` as a direct child of `ELEMENT`.
pub(crate) fn parse_content_until(
    p: &mut Parser<'_>,
    expected_close: Option<(&str, usize)>,
) -> bool {
    loop {
        p.switch_mode(Mode::Content);

        if let Some((_, open_off)) = expected_close
            && p.should_close_suspect_by_indent(open_off, SyntaxKind::LT_SLASH)
        {
            return false;
        }

        match p.current() {
            SyntaxKind::EOF => {
                // Content mode returns EOF either at true EOF OR at `<tag` / `</tag`.
                // First flush any leading comments before switching to Tag mode.
                p.bump();
                if p.offset() >= p.text().len() {
                    return false;
                }

                // Peek in Tag mode to see if `<` is a child element or a closing tag `</`.
                p.switch_mode(Mode::Tag);
                if p.at(SyntaxKind::LT_SLASH) {
                    let close_name = if p.nth(1) == SyntaxKind::ATTR_NAME {
                        p.nth_text(1).to_owned()
                    } else {
                        String::new()
                    };

                    if let Some((expected, _)) = expected_close
                        && close_name == expected
                    {
                        return true;
                    }

                    // Does this closing tag match an *enclosing* open element further out?
                    // If so, return `false` without consuming it so the outer element closes!
                    let matches_outer = p
                        .open_elements
                        .iter()
                        .rev()
                        .skip(1)
                        .any(|open| open == &close_name);
                    if matches_outer {
                        return false;
                    }

                    // Otherwise, this closing tag matches NO open element: emit S022 error node
                    // and continue reading content (`docs/design.md:28481`: `<li>x</ul></li>`).
                    let err_m = p.start();
                    let err_start = p.current_token_start();
                    p.bump(); // `</`
                    if p.at(SyntaxKind::ATTR_NAME) {
                        p.bump_remap(Some(SyntaxKind::TAG_NAME));
                    }
                    p.eat(SyntaxKind::GT);
                    let err_end = p.offset();
                    p.error_at(
                        Code::S022,
                        crate::lexer::range_usize(err_start, err_end),
                        [
                            Arg::Text(format!("</{close_name}>").into()),
                            Arg::Text(format!(": no <{close_name}> is open here").into()),
                            Arg::Text(format!("Remove `</{close_name}>`, or add the `<{close_name}>` it was meant to close.").into()),
                        ],
                    );
                    err_m.complete(p, SyntaxKind::ERROR);
                } else if p.at(SyntaxKind::LT) {
                    let _ = parse_element(p);
                } else {
                    // Defensive fallback: consume unexpected token so we never loop infinitely.
                    p.error_bump("unexpected token in markup", "Remove or fix this token.");
                }
            }
            SyntaxKind::MARKUP_TEXT => {
                if let Some((expected_tag, open_off)) = expected_close
                    && p.try_split_markup_text_for_suspect(open_off, expected_tag)
                {
                    return false;
                }
                p.bump();
            }
            SyntaxKind::AT_BRACE => {
                parse_insertion(p);
            }
            SyntaxKind::AT_IF => {
                parse_markup_if(p);
            }
            SyntaxKind::AT_ELSE => {
                // Stray `@else` not attached to an `@if` (`S026`).
                let err_m = p.start();
                p.error_here(Code::S026, []);
                p.bump();
                p.switch_mode(Mode::Code);
                if p.at(SyntaxKind::L_BRACE) {
                    stmt::parse_block(p);
                }
                err_m.complete(p, SyntaxKind::ERROR);
            }
            SyntaxKind::AT_FOR => {
                parse_markup_for(p);
            }
            SyntaxKind::AT_MATCH => {
                parse_markup_match(p);
            }
            SyntaxKind::AT_CATCH => {
                parse_markup_catch(p);
            }
            _ => {
                p.bump();
            }
        }
    }
}

fn parse_tag_attribute(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump(); // ATTR_NAME

    if p.eat(SyntaxKind::EQ) {
        if p.at(SyntaxKind::STRING_OPEN) {
            let val = p.start();
            let open_range = p.current_range();
            p.bump(); // `"`
            p.switch_mode(Mode::AttrText);
            loop {
                match p.current() {
                    SyntaxKind::STRING_CLOSE => {
                        p.bump();
                        break;
                    }
                    SyntaxKind::EOF => {
                        p.error_at(
                            Code::S007,
                            open_range,
                            [
                                Arg::Text(
                                    "this attribute value isn't closed before the end of its line"
                                        .into(),
                                ),
                                Arg::Text("Close it with `\"` on the same line.".into()),
                            ],
                        );
                        break;
                    }
                    SyntaxKind::ATTR_TEXT => {
                        p.bump();
                    }
                    SyntaxKind::AT_BRACE => {
                        parse_insertion(p);
                        p.switch_mode(Mode::AttrText);
                    }
                    _ => p.bump(),
                }
            }
            p.switch_mode(Mode::Tag);
            val.complete(p, SyntaxKind::ATTR_VALUE_STR);
        } else if p.at(SyntaxKind::AT_BRACE) {
            let val = p.start();
            parse_insertion(p);
            p.switch_mode(Mode::Tag);
            val.complete(p, SyntaxKind::ATTR_VALUE_HOLE);
        } else {
            p.error_here(
                Code::S020,
                [
                    Arg::Text("a value is missing after `=`".into()),
                    Arg::Text("Write `=\"...\"` or `=@{expr}`.".into()),
                ],
            );
        }
    }

    m.complete(p, SyntaxKind::TAG_ATTRIBUTE);
}

/// Parses `@{ ... }` insertion, switching to `Mode::Code` inside and restoring
/// the caller's mode afterward.
pub(crate) fn parse_insertion(p: &mut Parser<'_>) {
    let caller_mode = p.mode();
    if p.check_and_skip_excess_nesting(SyntaxKind::AT_BRACE, SyntaxKind::R_BRACE) {
        p.switch_mode(caller_mode);
        return;
    }
    let m = p.start();
    let open_range = p.current_range();
    p.bump(); // `@{`

    p.switch_mode(Mode::Code);
    p.nesting_depth += 1;
    p.bracket_stack.push(BracketKind::BlockBrace);

    // `@{ }` can hold zero or more statements followed by a final value expression.
    stmt::parse_stmt_list(p, SyntaxKind::R_BRACE, false);

    p.bracket_stack.pop();
    p.nesting_depth -= 1;
    if !p.eat(SyntaxKind::R_BRACE) {
        p.error_at(
            Code::S021,
            open_range,
            [
                Arg::Text("this `@{`".into()),
                Arg::Text(String::new().into()),
                Arg::Text("Close the insertion with `}`.".into()),
            ],
        );
    }

    p.switch_mode(caller_mode);
    m.complete(p, SyntaxKind::INSERTION_EXPR);
}

fn parse_markup_if(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump(); // `@if`
    p.switch_mode(Mode::Code);
    if p.expect(SyntaxKind::L_PAREN, "`(`") {
        p.bracket_stack.push(BracketKind::Paren);
        let _ = expr::parse_expr(p);
        p.bracket_stack.pop();
        p.expect(SyntaxKind::R_PAREN, "`)`");
    }
    stmt::parse_ui_body(p);

    loop {
        // Skip whitespace-only `MARKUP_TEXT` in Content mode before checking `@else`.
        p.switch_mode(Mode::Content);
        let has_else = if p.at(SyntaxKind::AT_ELSE) {
            true
        } else if p.at(SyntaxKind::MARKUP_TEXT)
            && p.current_text()
                .bytes()
                .all(|b| matches!(b, b' ' | b'\t' | b'\n' | b'\r'))
            && p.nth(1) == SyntaxKind::AT_ELSE
        {
            p.bump(); // whitespace between `}` and `@else`
            true
        } else {
            false
        };

        if !has_else {
            break;
        }

        p.bump(); // `@else`
        p.switch_mode(Mode::Code);
        if p.eat(SyntaxKind::KW_IF) {
            if p.expect(SyntaxKind::L_PAREN, "`(`") {
                p.bracket_stack.push(BracketKind::Paren);
                let _ = expr::parse_expr(p);
                p.bracket_stack.pop();
                p.expect(SyntaxKind::R_PAREN, "`)`");
            }
            stmt::parse_ui_body(p);
        } else {
            stmt::parse_ui_body(p);
            break;
        }
    }

    p.switch_mode(Mode::Content);
    m.complete(p, SyntaxKind::MARKUP_IF);
}

fn parse_markup_for(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump(); // `@for`
    p.switch_mode(Mode::Code);
    if p.expect(SyntaxKind::L_PAREN, "`(`") {
        p.bracket_stack.push(BracketKind::Paren);
        decls::parse_type(p);
        decls::parse_name_def(p);
        if !p.eat_contextual_kw("of") {
            p.error_here(
                Code::S020,
                [
                    Arg::Text("expected `of` in `@for` header".into()),
                    Arg::Text("Write `@for (Type item of list; key item.id) { ... }`.".into()),
                ],
            );
        }
        let _ = expr::parse_expr(p);
        if p.eat(SyntaxKind::SEMI) {
            if !p.eat_contextual_kw("key") {
                p.error_here(
                    Code::S020,
                    [
                        Arg::Text("expected `key` after `;` in `@for` header".into()),
                        Arg::Text("Write `; key item.id`.".into()),
                    ],
                );
            }
            let _ = expr::parse_expr(p);
        }
        p.bracket_stack.pop();
        p.expect(SyntaxKind::R_PAREN, "`)`");
    }
    stmt::parse_ui_body(p);
    p.switch_mode(Mode::Content);
    m.complete(p, SyntaxKind::MARKUP_FOR);
}

fn parse_markup_match(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump(); // `@match`
    p.switch_mode(Mode::Code);
    if p.expect(SyntaxKind::L_PAREN, "`(`") {
        p.bracket_stack.push(BracketKind::Paren);
        let _ = expr::parse_expr(p);
        p.bracket_stack.pop();
        p.expect(SyntaxKind::R_PAREN, "`)`");
    }
    if p.expect(SyntaxKind::L_BRACE, "`{`") {
        p.bracket_stack.push(BracketKind::BlockBrace);
        while !p.at(SyntaxKind::R_BRACE) && !p.at(SyntaxKind::EOF) {
            if p.eat(SyntaxKind::SEMI) {
                continue;
            }
            let before = p.offset();
            expr::parse_match_arm(p);
            p.eat(SyntaxKind::COMMA);
            p.eat(SyntaxKind::SEMI);
            if p.offset() == before && !p.at(SyntaxKind::EOF) {
                p.error_bump(
                    "unexpected token in `@match` arm",
                    "Write `Pattern => value`.",
                );
            }
        }
        p.bracket_stack.pop();
        p.expect(SyntaxKind::R_BRACE, "`}`");
    }
    p.switch_mode(Mode::Content);
    m.complete(p, SyntaxKind::MARKUP_MATCH);
}

fn parse_markup_catch(p: &mut Parser<'_>) {
    let m = p.start();
    p.bump(); // `@catch`
    p.switch_mode(Mode::Code);
    if p.expect(SyntaxKind::L_PAREN, "`(`") {
        p.bracket_stack.push(BracketKind::Paren);
        decls::parse_name_def(p);
        if p.eat(SyntaxKind::COMMA) {
            decls::parse_name_def(p);
        }
        p.bracket_stack.pop();
        p.expect(SyntaxKind::R_PAREN, "`)`");
    }
    stmt::parse_ui_body(p);
    p.switch_mode(Mode::Content);
    m.complete(p, SyntaxKind::MARKUP_CATCH);
}
