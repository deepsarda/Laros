//! A list, a set or a map that C# and Java make with `new` and their items in braces (`S149`): `new
//! List<string> { "a", "b" }`, with a `( )` before the braces or without, `new[] { 1, 2 }`, `new string[] {
//! "a" }`, `new HashSet<string> { "a" }` and `new Dictionary<string, int> { ["a"] = 1 }`. Laros writes a list
//! and [a map](super::new_map) out, `["a", "b"]` and `{ "a": 1 }`, and makes a set with a call, `Set("a", "b")`
//! (Language specification → Expressions → Literals).
//!
//! **All that stands before the braces is one error**, in one error node: the `new`, the class with its
//! type arguments, its `[ ]` and its `( )`. The braces are read as the list's or the call's brackets, so
//! an item's own mistake is told as anywhere. A `List` that the file declares or imports is its own.
//!
//! The same classes with no items are called, and [so are read as other classes](super::new_class).

use laros_base::TextRange;
use laros_diagnostics::messages::S149;

use crate::SyntaxKind;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::expr::called_class::{after_type_args, end_of_class_name, is_in_a_value};
use crate::parser::expr::code_to_write::code_since;
use crate::parser::expr::foreign_infix::{starts_right_side, write_instead};
use crate::parser::expr::new_by_target::{Declared, type_declared_before};
use crate::parser::expr::new_map::{at_entries_of_csharp, holds_entries, parse_entry};
use crate::parser::expr::own_names::is_name_of_file;
use crate::parser::expr::postfix::parse_postfix_chain;
use crate::parser::expr::record_map::{parse_brace_expr, parse_list_items};
use crate::parser::expr::{parse_arg_list, parse_expr};
use crate::parser::foreign::{TypeInLaros, type_in_laros};
use crate::parser::parts::{end_of_brackets, end_of_unit};
use crate::parser::{CompletedMarker, Nest, Parser};

/// What Laros has for a class that holds items.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Collection {
    List,
    Set,
    Map,
}

impl Collection {
    /// What the class `name` is in Laros, if it's one of these and not the file's own.
    pub(super) fn of_class(p: &mut Parser<'_>, name: &str) -> Option<Self> {
        let laros = match type_in_laros(name) {
            Some(TypeInLaros::Named { name, .. }) => name,
            _ => name,
        };
        let collection = match laros {
            "List" => Self::List,
            "Set" => Self::Set,
            "Map" => Self::Map,
            _ => return None,
        };
        (!is_name_of_file(p, name)).then_some(collection)
    }

    /// What's written before its items, their brackets, and all of it with the items left out.
    const fn written(self) -> (&'static str, [&'static str; 2], &'static str) {
        match self {
            Self::List => ("", ["[", "]"], "[ … ]"),
            Self::Set => ("Set", ["(", ")"], "Set( … )"),
            Self::Map => ("", ["{ ", " }"], "{ … }"),
        }
    }
}

/// A list, a set or a map at a `new`, with its items.
#[derive(Debug)]
pub(super) struct NewList {
    makes: Collection,
    /// Whether it's an array, whose items in braces are arrays themselves.
    is_array: bool,
    /// Where the braces with its items open.
    open: usize,
    /// Whether its `( )` holds another that's copied first, and not just how many items it has room for.
    copies: bool,
}

/// The list, the set or the map that the `new` at the cursor makes, if its items stand in braces.
pub(super) fn new_list_at(p: &mut Parser<'_>) -> Option<NewList> {
    let new = p.nth_range(0);
    let first = code_at(p, new.end().into());
    if first.break_before {
        return None;
    }
    let text = p.text();
    let (class, mut makes, mut behind) = match first.kind {
        SyntaxKind::L_BRACKET => (None, None, first),
        // `new() { … }` makes what's declared.
        SyntaxKind::L_PAREN => {
            let declared = type_declared_before(p);
            let makes = declared.and_then(|declared| declared.collection(p));
            (declared.map(Declared::class), makes, first)
        }
        SyntaxKind::NAME
        | SyntaxKind::KW_STRING
        | SyntaxKind::KW_NUMBER
        | SyntaxKind::KW_BOOLEAN => {
            let name = end_of_class_name(p, first.start);
            let class = &text[first.start..name];
            let makes = Collection::of_class(p, class);
            (Some(class), makes, after_type_args(p, name))
        }
        _ => return None,
    };
    let is_nullable = behind.kind == SyntaxKind::QUESTION;
    if is_nullable {
        behind = code_at(p, behind.end);
    }
    let mut is_array = false;
    while behind.kind == SyntaxKind::L_BRACKET && !behind.break_before {
        let end = end_of_brackets(p, behind.start)?;
        behind = code_at(p, end);
        (is_array, makes) = (true, Some(Collection::List));
    }
    let mut copies = false;
    if behind.kind == SyntaxKind::L_PAREN && !behind.break_before && !is_array {
        let end = end_of_brackets(p, behind.start)?;
        let given = code_at(p, behind.end);
        copies = !matches!(given.kind, SyntaxKind::R_PAREN | SyntaxKind::NUMBER);
        behind = code_at(p, end);
    }
    if behind.kind != SyntaxKind::L_BRACE || (is_nullable && !is_array) {
        return None;
    }
    let makes = match makes {
        Some(Collection::Map) if holds_entries(p, behind, true) => Collection::Map,
        Some(items @ (Collection::List | Collection::Set))
            if holds_items(p, behind, is_array, true) =>
        {
            items
        }
        // What's in them tells what a class makes that isn't known, or that isn't written there.
        None if class.is_none_or(|class| !is_name_of_file(p, class)) => {
            if holds_items(p, behind, false, false) {
                Collection::List
            } else if holds_entries(p, behind, false) {
                Collection::Map
            } else {
                return None;
            }
        }
        _ => return None,
    };
    is_in_a_value(p, behind).then_some(NewList {
        makes,
        is_array,
        open: behind.start,
        copies,
    })
}

/// Whether the braces that `open` opens hold items, and no fields, no entries of a map and no statements.
/// An array's items may be in braces of their own. Where nothing told that it's a list, `is_told`, its
/// first item has to be written out: names alone may be fields.
fn holds_items(p: &mut Parser<'_>, open: Ahead, is_array: bool, is_told: bool) -> bool {
    let first = code_at(p, open.end);
    let may_be_item = match first.kind {
        // On the next line, nothing in them tells whose they are.
        SyntaxKind::R_BRACE => return is_told && !open.break_before,
        SyntaxKind::L_BRACE => is_array,
        SyntaxKind::KW_IF | SyntaxKind::KW_MATCH | SyntaxKind::KW_RAISE => !open.break_before,
        SyntaxKind::NAME => is_told,
        // A whole string, or one left open.
        SyntaxKind::STRING_CLOSE | SyntaxKind::STRING_OPEN => true,
        kind => starts_right_side(kind),
    };
    if !may_be_item {
        return false;
    }
    let mut end = end_of_unit(p, first);
    // `a: 1`, and C#'s `["a"] = 1`.
    if code_at(p, end).kind == SyntaxKind::COLON {
        return false;
    }
    loop {
        let token = code_at(p, end);
        match token.kind {
            SyntaxKind::COMMA | SyntaxKind::R_BRACE => return true,
            SyntaxKind::EQ | SyntaxKind::SEMI | SyntaxKind::EOF => return false,
            _ => end = end_of_unit(p, token),
        }
    }
}

impl NewList {
    /// Reads the `new` at the cursor, what it makes, and what goes on after it.
    pub(super) fn parse(self, p: &mut Parser<'_>) -> CompletedMarker {
        let (class, [open, close], left_out) = self.makes.written();
        let before = p.checkpoint();
        let word = p.current_range();
        let value = p.start();
        self.parse_head(p);
        if let Some(head) = p.span_since(before) {
            // Up to the brackets that follow it.
            let head = TextRange::new(head.start(), p.current_range().start());
            p.write_in_advice(head, class);
        }
        let value = match self.makes {
            Collection::List => {
                parse_items(p, [open, close], |p| parse_item(p, self.is_array));
                value.complete(p, SyntaxKind::LIST_EXPR)
            }
            Collection::Set => {
                let args = p.start();
                parse_items(p, [open, close], |p| {
                    let arg = p.start();
                    let is_there = parse_expr(p).is_some();
                    if is_there {
                        arg.complete(p, SyntaxKind::ARG);
                    } else {
                        arg.abandon(p);
                    }
                    is_there
                });
                args.complete(p, SyntaxKind::ARG_LIST);
                value.complete(p, SyntaxKind::CALL_EXPR)
            }
            Collection::Map if at_entries_of_csharp(p) => {
                parse_items(p, [open, close], parse_entry);
                value.complete(p, SyntaxKind::MAP_EXPR)
            }
            // They're written as in Laros, with no entry or with a `:` in each.
            Collection::Map => {
                value.abandon(p);
                let braces = p.checkpoint();
                let map = parse_brace_expr(p);
                if map.kind(p) == SyntaxKind::EMPTY_BRACES_EXPR
                    && let Some(braces) = p.span_since(braces)
                {
                    p.write_in_advice(braces, "{}");
                }
                map
            }
        };
        let made = code_since(p, before);
        let value = parse_postfix_chain(p, value);
        let laros = code_since(p, before).or(made).filter(|_| !self.copies);
        let advice = write_instead(laros.as_deref().unwrap_or(left_out));
        p.error_at(
            S149 {
                word: p.quote(word),
                fix: advice,
            },
            word,
        );
        value
    }

    /// Reads all that stands before the braces. What a `( )` holds is read as in any call.
    fn parse_head(&self, p: &mut Parser<'_>) {
        let head = p.start();
        while p.current_token_start() < self.open && !p.at(SyntaxKind::EOF) {
            match p.current() {
                SyntaxKind::LT => p.skip_type_args(),
                SyntaxKind::L_PAREN => parse_arg_list(p),
                _ => p.skip_construct(),
            }
        }
        head.complete(p, SyntaxKind::ERROR);
    }
}

/// Reads an item of a list, or of an array, whose item in braces is an array itself.
fn parse_item(p: &mut Parser<'_>, is_array: bool) -> bool {
    if !is_array || !p.at(SyntaxKind::L_BRACE) {
        return parse_expr(p).is_some();
    }
    let list = p.start();
    let brackets = Collection::List.written().1;
    parse_items(p, brackets, |p| parse_item(p, is_array));
    list.complete(p, SyntaxKind::LIST_EXPR);
    true
}

/// Reads the braces at the cursor with their items, each by `read`. Advice has `brackets` for them, and
/// no `,` behind the last item.
fn parse_items(
    p: &mut Parser<'_>,
    [open, close]: [&str; 2],
    mut read: impl FnMut(&mut Parser<'_>) -> bool,
) {
    let _ = p.nested(Nest::Map, |p| {
        let start = p.current_range().start();
        p.bump(); // `{`
        let first = p.current_range().start();
        p.write_in_advice(TextRange::new(start, first), open);
        let mut end = first;
        parse_list_items(p, SyntaxKind::R_BRACE, |p| {
            let is_there = read(p);
            if is_there && let Some(last) = p.last_token_range() {
                end = last.end();
            }
            is_there
        });
        if let Some(last) = p.last_token_range().filter(|last| last.start() >= end) {
            p.write_in_advice(TextRange::new(end, last.end()), close);
        }
    });
}
