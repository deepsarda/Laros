//! The names that a file declares or imports at its top level. One of them is the file's own, whatever
//! another language has by that name (Language specification → Modules → Replaced JavaScript
//! built-ins, rule 2).
//!
//! A declaration may stand below the cursor, so the file's tokens are looked through, once, when a
//! name is asked for first. **What stands in brackets, in an element, in a string or in a comment
//! declares nothing there**, so a commented-out `record Date { … }` doesn't count. Only where nothing
//! closes a bracket is it read on inside.

use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::rc::Rc;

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
    /// A value or a function, which is no type.
    Value,
    /// A case of a union, which is no type either.
    Case,
    /// What React's package exports. Laros has its own for all of that.
    OfReact,
    /// Anything else, or what another file declares.
    Other,
}

/// The names found: none before one is asked for.
#[derive(Debug, Default)]
pub(in crate::parser) struct OwnNames<'a>(OnceCell<Rc<Names<'a>>>);

type Names<'a> = BTreeMap<&'a str, OwnName>;

/// What `name` stands for, if the file declares or imports it, or declares a union with a case
/// called so.
pub(super) fn own_name(p: &Parser<'_>, name: &str) -> Option<OwnName> {
    names_of(p).get(name).copied()
}

/// Whether the file declares or imports `name`.
pub(in crate::parser) fn is_name_of_file(p: &Parser<'_>, name: &str) -> bool {
    own_name(p, name).is_some()
}

/// Whether `name` may be a type of the program's own: the file declares it, or imports it from
/// anywhere but React.
pub(in crate::parser) fn is_type_of_file(p: &Parser<'_>, name: &str) -> bool {
    matches!(
        own_name(p, name),
        Some(OwnName::Record { .. } | OwnName::Other)
    )
}

impl<'a> OwnNames<'a> {
    /// The names of the file that `p` reads, for a parser of a part of its text alone.
    pub(in crate::parser) fn known_to<'p: 'a>(p: &Parser<'p>) -> Self {
        let names: Rc<Names<'a>> = Rc::clone(names_of(p));
        Self(names.into())
    }
}

fn names_of<'p, 'a>(p: &'p Parser<'a>) -> &'p Rc<Names<'a>> {
    p.own_names.0.get_or_init(|| {
        // One that starts over reads all of the text, wherever the cursor stands.
        let mut whole = Parser::new(p.file(), p.text(), false, None);
        Rc::new(names_of_file(&mut whole))
    })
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
    let is_value = matches!(word_text, "const" | "let" | "var");
    let declares = match word_text {
        // A type follows that's declared elsewhere: `cookie Currency currency`.
        "impl" | "session" | "cookie" | "metric" => false,
        "class" | "enum" | "type" => true,
        text => is_value || is_declaration_word(text),
    };
    let name = code_at(p, word.end);
    if !declares || name.kind != SyntaxKind::NAME {
        return None;
    }
    let kind = if word_text == "record" {
        OwnName::Record {
            has_fields: has_fields(p, name.end),
        }
    } else if is_value {
        // `const int a = 1` has a type there.
        OwnName::Value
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

/// Adds `name`. Of two types, which is an error, the first counts. A case may have a type's name,
/// and the type of a `const` stands where its name does in JavaScript.
fn add<'a>(names: &mut Names<'a>, name: &'a str, kind: OwnName) {
    let known = names.entry(name).or_insert(kind);
    if matches!(*known, OwnName::Case | OwnName::Value) {
        *known = kind;
    }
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
    let mut imported = Vec::new();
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
            imported.push(name);
        }
        if token.kind == SyntaxKind::R_BRACE {
            in_braces = false;
        }
        if !goes_on {
            let path = if text == "from" {
                code_at(p, token.end)
            } else {
                token
            };
            let kind = if is_react(text_of(p, path)) {
                OwnName::OfReact
            } else {
                OwnName::Other
            };
            for name in imported {
                add(names, name, kind);
            }
            return at;
        }
        at = token.end;
    }
}

/// Whether the import path `written`, in its quotes, is React's package or a part of it.
fn is_react(written: &str) -> bool {
    let path = written.trim_matches(['"', '\'', '`']);
    let package = path.split('/').next();
    matches!(package, Some("react" | "react-dom"))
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
                    add(names, name, OwnName::Value);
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
            return at;
        };
        at = end;
    }
}

/// Adds the names of the cases of a union whose name ends at byte `at`, and gives where they end:
/// `A` and `B` of `= A(string text) | B`.
fn add_cases<'a>(p: &mut Parser<'a>, at: usize, names: &mut Names<'a>) -> usize {
    let mut end = at;
    let mut next = after_type_args(p, at);
    let mut joins = SyntaxKind::EQ;
    while next.kind == joins {
        end = next.end;
        let mut case = code_at(p, end);
        if joins == SyntaxKind::EQ && case.kind == SyntaxKind::PIPE {
            end = case.end;
            case = code_at(p, end);
        }
        if case.kind != SyntaxKind::NAME {
            break;
        }
        add(names, text_of(p, case), OwnName::Case);
        end = case.end;
        next = code_at(p, end);
        if next.kind == SyntaxKind::L_PAREN && !next.break_before {
            let Some(close) = end_of_brackets(p, next.start) else {
                break;
            };
            end = close;
            next = code_at(p, end);
        }
        joins = SyntaxKind::PIPE;
    }
    end
}
