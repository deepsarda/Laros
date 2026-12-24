//! The names that a file declares or imports at its top level. One of them is the file's own, whatever
//! another language has by that name (Language specification → Modules → Replaced JavaScript
//! built-ins, rule 2).
//!
//! A declaration may stand below the cursor, so the file's tokens are looked through, once, when a
//! name is asked for first. **What stands in brackets, in an element, in a string or in a comment
//! declares nothing there**, so a commented-out `record Date { … }` doesn't count. Only where nothing
//! closes a bracket is it read on inside.

use std::collections::BTreeMap;

use crate::SyntaxKind;
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::decls::is_declaration_word;
use crate::parser::foreign::close_of_type_args;
use crate::parser::parts::end_of_brackets;
use crate::parser::tag_starts::TagStarts;

/// What a name of the file stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum OwnName {
    /// A record, which is written out and never called.
    Record { has_fields: bool },
    /// Anything else, or what another file declares.
    Other,
}

/// The names found: `None` before one is asked for.
#[derive(Debug, Default)]
pub(in crate::parser) struct OwnNames<'a>(Option<Names<'a>>);

type Names<'a> = BTreeMap<&'a str, OwnName>;

/// What `name` stands for, if the file declares or imports it, or declares a union with a case
/// called so.
pub(super) fn own_name(p: &mut Parser<'_>, name: &str) -> Option<OwnName> {
    if p.own_names.0.is_none() {
        let names = p.with_whole_text(names_of_file);
        p.own_names.0 = Some(names);
    }
    p.own_names.0.as_ref()?.get(name).copied()
}

/// Whether the file declares or imports `name`.
pub(super) fn is_name_of_file(p: &mut Parser<'_>, name: &str) -> bool {
    own_name(p, name).is_some()
}

fn names_of_file<'a>(p: &mut Parser<'a>) -> Names<'a> {
    let mut names = Names::new();
    let mut tags = TagStarts::default();
    let mut at = 0;
    // Whether an item may start on the line of what stands before it.
    let mut may_start = true;
    loop {
        let token = code_at(p, at);
        if token.kind == SyntaxKind::EOF {
            return names;
        }
        if let Some(end) = p.end_of_element_in_code(token, &tags) {
            at = end;
            // Another may stand straight after it, as after a `;`.
            tags.pass(SyntaxKind::SEMI);
            continue;
        }
        if may_start || token.break_before {
            may_start = is_modifier(text_of(p, token));
            let item = if may_start {
                Some(token.end)
            } else {
                add_item(p, token, &mut names)
            };
            if let Some(end) = item {
                at = end;
                tags.pass(SyntaxKind::NAME);
                continue;
            }
        }
        let is_open = matches!(
            token.kind,
            SyntaxKind::L_PAREN
                | SyntaxKind::L_BRACKET
                | SyntaxKind::L_BRACE
                | SyntaxKind::AT_BRACE
        );
        let close = is_open.then(|| end_of_brackets(p, token.start)).flatten();
        at = close.unwrap_or(token.end);
        may_start = matches!(
            token.kind,
            SyntaxKind::SEMI | SyntaxKind::L_BRACE | SyntaxKind::R_BRACE
        );
        // Read whole, the brackets are what their close is.
        tags.pass(close.map_or(token.kind, |_| SyntaxKind::R_BRACE));
    }
}

/// Whether `word` may stand before the word of a declaration, here or in JavaScript.
fn is_modifier(word: &str) -> bool {
    matches!(
        word,
        "export" | "expose" | "default" | "async" | "declare" | "abstract"
    )
}

fn text_of<'a>(p: &Parser<'a>, token: Ahead) -> &'a str {
    &p.text()[token.start..token.end]
}

/// Adds what the item that starts with `word` declares or imports, and gives where it's read up to:
/// past its names, and not into its brackets. `None` where `word` starts none.
fn add_item<'a>(p: &mut Parser<'a>, word: Ahead, names: &mut Names<'a>) -> Option<usize> {
    match word.kind {
        SyntaxKind::KW_IMPORT => return Some(add_imported(p, word.end, names)),
        SyntaxKind::KW_FUNCTION => return Some(add_function(p, word.end, names)),
        SyntaxKind::NAME => {}
        _ => return None,
    }
    let word_text = text_of(p, word);
    let declares = match word_text {
        // What follows is an interface, which a type of the file gets the functions of.
        "impl" => false,
        "class" | "const" | "enum" | "let" | "type" | "var" => true,
        text => is_declaration_word(text),
    };
    let name = code_at(p, word.end);
    if !declares || name.kind != SyntaxKind::NAME {
        return None;
    }
    let kind = if word_text == "record" {
        OwnName::Record {
            has_fields: has_fields(p, name.end),
        }
    } else {
        OwnName::Other
    };
    add(names, text_of(p, name), kind);
    Some(if word_text == "union" {
        add_cases(p, name.end, names)
    } else {
        name.end
    })
}

/// Adds `name`. Of two declarations, which is an error, the first counts.
fn add<'a>(names: &mut Names<'a>, name: &'a str, kind: OwnName) {
    names.entry(name).or_insert(kind);
}

/// Whether the record whose name ends at byte `at` has a field: not with `{}` after it.
fn has_fields(p: &mut Parser<'_>, at: usize) -> bool {
    let open = after_type_args(p, at);
    let first = code_at(p, open.end);
    open.kind != SyntaxKind::L_BRACE || first.kind != SyntaxKind::R_BRACE
}

/// The first token at or after byte `at`, past the type parameters that may start there.
fn after_type_args(p: &mut Parser<'_>, at: usize) -> Ahead {
    let next = code_at(p, at);
    let close = (next.kind == SyntaxKind::LT)
        .then(|| close_of_type_args(p, next))
        .flatten();
    close.map_or(next, |close| code_at(p, close.end))
}

/// Adds the names of an import whose word ends at byte `at`, and gives where they end: `A` of
/// `A from "./a"`, and `A` and `C` of `{ A, B as C } from "./a"`.
fn add_imported<'a>(p: &mut Parser<'a>, mut at: usize, names: &mut Names<'a>) -> usize {
    // The name read last, which is the file's unless an `as` and another follow.
    let mut last = None;
    let mut in_braces = false;
    loop {
        let token = code_at(p, at);
        let text = text_of(p, token);
        let goes_on = match token.kind {
            SyntaxKind::NAME => {
                let is_from = text == "from" && last.is_some();
                in_braces || !(token.break_before || is_from)
            }
            SyntaxKind::L_BRACE => end_of_brackets(p, token.start).is_some(),
            SyntaxKind::COMMA | SyntaxKind::STAR => true,
            SyntaxKind::R_BRACE => in_braces,
            _ => false,
        };
        // A `{` follows the `type` of `import type { A }`, or a `,`.
        if token.kind == SyntaxKind::L_BRACE {
            last = None;
            in_braces = true;
        } else if token.kind == SyntaxKind::NAME && goes_on {
            last = Some(text);
        } else if let Some(name) = last.take() {
            add(names, name, OwnName::Other);
        }
        if token.kind == SyntaxKind::R_BRACE {
            in_braces = false;
        }
        if !goes_on {
            return token.start;
        }
        at = token.end;
    }
}

/// Adds the name of a function whose word ends at byte `at`, and gives where it ends. The type of what
/// it returns stands before it: `function List<T> firstN<T>(…)`.
fn add_function<'a>(p: &mut Parser<'a>, mut at: usize, names: &mut Names<'a>) -> usize {
    let mut name = None;
    loop {
        let token = code_at(p, at);
        let end = match token.kind {
            SyntaxKind::EOF
            | SyntaxKind::SEMI
            | SyntaxKind::EQ
            | SyntaxKind::L_BRACE
            | SyntaxKind::R_BRACE => None,
            _ if token.break_before => None,
            SyntaxKind::NAME => {
                name = Some(text_of(p, token));
                Some(token.end)
            }
            // The type's own, or the function's, behind its name.
            SyntaxKind::LT => close_of_type_args(p, token).map(|close| close.end),
            SyntaxKind::L_PAREN => {
                if let Some(name) = name {
                    add(names, name, OwnName::Other);
                    None
                } else {
                    end_of_brackets(p, token.start)
                }
            }
            _ => {
                name = None;
                Some(token.end)
            }
        };
        let Some(end) = end else {
            return token.start;
        };
        at = end;
    }
}

/// Adds the names of the cases of a union whose name ends at byte `at`, and gives where they end:
/// `A` and `B` of `= A(string text) | B`.
fn add_cases<'a>(p: &mut Parser<'a>, at: usize, names: &mut Names<'a>) -> usize {
    let equals = after_type_args(p, at);
    if equals.kind != SyntaxKind::EQ {
        return equals.start;
    }
    let mut case = code_at(p, equals.end);
    loop {
        if case.kind == SyntaxKind::PIPE {
            case = code_at(p, case.end);
        }
        if case.kind != SyntaxKind::NAME {
            return case.start;
        }
        add(names, text_of(p, case), OwnName::Other);
        let mut after = code_at(p, case.end);
        if after.kind == SyntaxKind::L_PAREN && !after.break_before {
            let Some(end) = end_of_brackets(p, after.start) else {
                return after.start;
            };
            after = code_at(p, end);
        }
        if after.kind != SyntaxKind::PIPE {
            return after.start;
        }
        case = after;
    }
}
