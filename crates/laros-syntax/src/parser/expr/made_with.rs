//! What an object is made with behind a `new` and its class's name, and the code that makes the same in
//! Laros (API reference → 3.10 JavaScript globals and what replaces them): `Set("a")` for JavaScript's
//! `new Set(["a"])`, and `[]` for the `new ArrayList<>()` of Java.

use std::borrow::Cow;

use laros_base::{TextRange, TextSize};

use crate::SyntaxKind;
use crate::lexer::{holds_hole, range_usize};
use crate::parser::Parser;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::expr::code_to_write::{LEFT_OUT, code_in, literal_in_laros};
use crate::parser::expr::without_repeats::{is_operand, starts_set_at};
use crate::parser::foreign::{close_of_type_args, in_laros};
use crate::parser::parts::{end_of_brackets, end_of_unit};

/// What an object is made with, behind its class's name.
#[derive(Debug)]
pub(super) struct Made<'a> {
    /// The type arguments with their brackets, `<string>`, or nothing.
    type_args: Cow<'a, str>,
    pub(super) args: Vec<TextRange>,
    /// Where all of it ends.
    pub(super) end: usize,
}

impl<'a> Made<'a> {
    /// Whether it's made with nothing, or with how many items it has room for, as in C# and Java.
    pub(super) fn is_empty(&self, p: &Parser<'_>) -> bool {
        match *self.args.as_slice() {
            [] => true,
            [size] => literal(p, size).is_some_and(|size| !size.starts_with('"')),
            _ => false,
        }
    }

    /// What stands behind the name that ends at byte `at`. `None` where nothing closes its `<` or its
    /// `(`.
    pub(super) fn after_name(p: &mut Parser<'a>, at: usize) -> Option<Self> {
        let mut open = code_at(p, at);
        let mut type_args = Cow::Borrowed("");
        let mut end = at;
        if open.kind == SyntaxKind::LT {
            let close = close_of_type_args(p, open)?;
            type_args = Cow::Borrowed(&p.text()[open.start..close.end]);
            end = close.end;
            open = code_at(p, end);
        }
        let mut args = Vec::new();
        if open.kind == SyntaxKind::L_PAREN && !open.break_before {
            end = end_of_brackets(p, open.start)?;
            args = parts_in(p, open)?;
        }
        Some(Self {
            type_args,
            args,
            end,
        })
    }

    /// Has the type arguments behind `class`, another language's, as Laros writes them: `<number>` for
    /// `<int>`. There are none for Java's `<>`, nor for a type of any value, which Laros has none of.
    pub(super) fn write_types_in_laros(&mut self, p: &Parser<'_>, class: TextRange) {
        let written = self.type_args.trim_matches(['<', '>']);
        if written.trim().is_empty() {
            self.type_args = Cow::Borrowed("");
            return;
        }
        let end = class.end() + TextSize::of(&*self.type_args);
        let ty = in_laros(p, TextRange::new(class.start(), end));
        let args = ty.text.find('<').filter(|_| !ty.holds_anything);
        self.type_args = Cow::Owned(args.map_or("", |open| &ty.text[open..]).to_owned());
    }
}

/// What the commas separate in the brackets that `open` opens. `None` where nothing closes them.
fn parts_in(p: &mut Parser<'_>, open: Ahead) -> Option<Vec<TextRange>> {
    let close = end_of_brackets(p, open.start)? - 1;
    let mut parts = Vec::new();
    let mut start = None;
    let mut at = open.end;
    loop {
        let token = code_at(p, at);
        let is_close = token.start >= close || token.kind == SyntaxKind::EOF;
        if is_close || token.kind == SyntaxKind::COMMA {
            parts.extend(start.take().map(|start| range_usize(start, at)));
        }
        if is_close {
            return Some(parts);
        }
        if token.kind == SyntaxKind::COMMA {
            at = token.end;
        } else {
            start.get_or_insert(token.start);
            // The `,` in `new Map<string, number>()` separates none of them.
            let type_args = end_of_type_args(p, token);
            at = type_args
                .unwrap_or_else(|| end_of_unit(p, token))
                .min(close);
        }
    }
}

/// Where the type arguments of a call end that `open` starts, if it does.
fn end_of_type_args(p: &mut Parser<'_>, open: Ahead) -> Option<usize> {
    if open.kind != SyntaxKind::LT {
        return None;
    }
    let close = close_of_type_args(p, open)?;
    (code_at(p, close.end).kind == SyntaxKind::L_PAREN).then_some(close.end)
}

/// The items of the list that is all of `part`, if it's a list written out.
fn items_of(p: &mut Parser<'_>, part: TextRange) -> Option<Vec<TextRange>> {
    let open = code_at(p, part.start().into());
    let is_list = open.kind == SyntaxKind::L_BRACKET
        && end_of_brackets(p, open.start) == Some(usize::from(part.end()));
    if is_list { parts_in(p, open) } else { None }
}

/// The code that makes in Laros what `new name` makes with `made`, where that can be told. `made` is
/// `None` where it can't be read. Before `made` was read, it only tells whether there's such code.
pub(super) fn code_instead(
    p: &mut Parser<'_>,
    name: &str,
    made: Option<&Made<'_>>,
) -> Option<String> {
    match name {
        "Map" => Some(map_instead(p, made)),
        "Set" => Some(set_instead(p, made)),
        "RegExp" => regex_instead(p, &made?.args),
        // A number is how many items it has room for. Any other argument is a list to copy.
        "List" => made?.is_empty(p).then(|| "[]".to_owned()),
        // One argument is how many items it has room for.
        "Array" => match made?.args.as_slice() {
            [_] => None,
            items => Some(format!("[{}]", joined(p, items))),
        },
        "Object" if made.is_some_and(|made| made.args.is_empty()) => Some("{}".to_owned()),
        _ => None,
    }
}

/// The list that a set or a map is made from.
#[derive(Debug)]
pub(super) enum Given {
    /// Written out, item by item.
    Items(Vec<TextRange>),
    /// Any other, where its code stands: `a` for `a`, and for `[...a]`. `None` for one with a `...`
    /// among other items: Laros has no `...`, whose own error says how to join two lists.
    Whole(Option<TextRange>),
}

/// Where the `...` starts of the list that a set or a map is `made` from, when it holds nothing else:
/// then [its value stands for the list](Given::Whole). Not one before another `new Set`, which that
/// `...` has the error for.
pub(super) fn only_spread(p: &mut Parser<'_>, made: &Made<'_>) -> Option<TextSize> {
    let &list = made.args.first()?;
    let &[item] = items_of(p, list)?.as_slice() else {
        return None;
    };
    let value = spread_in(p, item).filter(|value| !value.is_empty())?;
    (!starts_set_at(p, value.start().into())).then_some(item.start())
}

/// How `list` is given.
pub(super) fn given_as(p: &mut Parser<'_>, list: TextRange) -> Given {
    let Some(items) = items_of(p, list) else {
        return Given::Whole(Some(list));
    };
    let spread = items.iter().find_map(|&item| spread_in(p, item));
    match (spread, items.len()) {
        (None, _) => Given::Items(items),
        // All of `[...new Set(a)]` is `a.distinct()`.
        (Some(value), 1) if starts_set_at(p, value.start().into()) => Given::Whole(Some(list)),
        (Some(value), 1) if !value.is_empty() => Given::Whole(Some(value)),
        (Some(_), _) => Given::Whole(None),
    }
}

/// `Set.from(list)`, or `Map.from(list)`.
fn made_from(p: &Parser<'_>, class: &str, list: Option<TextRange>) -> String {
    let list = list.map_or_else(|| LEFT_OUT.to_owned(), |list| code_of(p, list));
    format!("{class}.from({list})")
}

/// What `item` spreads, `a` of `...a`, if it does.
fn spread_in(p: &Parser<'_>, item: TextRange) -> Option<TextRange> {
    let token = code_at(p, item.start().into());
    (token.kind == SyntaxKind::PLACEHOLDER).then(|| range_usize(token.end, item.end().into()))
}

/// `Set()`, `Set(a, b)` for a list written out, and `Set.from(tags)` for any other.
fn set_instead(p: &mut Parser<'_>, made: Option<&Made<'_>>) -> String {
    let Some(made) = made else {
        return made_from(p, "Set", None);
    };
    let items = match made.args.first().map(|&list| given_as(p, list)) {
        Some(Given::Whole(list)) => return made_from(p, "Set", list),
        Some(Given::Items(items)) => items,
        None => Vec::new(),
    };
    if items.is_empty() {
        format!("Set{}()", made.type_args)
    } else {
        format!("Set({})", joined(p, &items))
    }
}

/// `{}`, `{ "a": 1 }` for a list of pairs written out, `xs.indexedBy((x) => x.id)` for one that pairs
/// each item with its key, and `Map.from(entries)` for any other.
fn map_instead(p: &mut Parser<'_>, made: Option<&Made<'_>>) -> String {
    let Some(made) = made else {
        return made_from(p, "Map", None);
    };
    let pairs = match made.args.first().map(|&list| given_as(p, list)) {
        Some(Given::Whole(Some(list))) => {
            return match Pairs::of(p, list) {
                None => made_from(p, "Map", Some(list)),
                // `Map.from` takes no list of pairs.
                Some(pairs) => pairs
                    .indexed_by_key(p)
                    .unwrap_or_else(|| made_from(p, "Map", None)),
            };
        }
        Some(Given::Whole(None)) => return made_from(p, "Map", None),
        Some(Given::Items(pairs)) => pairs,
        None => Vec::new(),
    };
    let entries: Option<Vec<String>> = pairs.iter().map(|&pair| entry_of(p, pair)).collect();
    match entries.as_deref() {
        Some([]) => "{}".to_owned(),
        Some(entries) => format!("{{ {} }}", entries.join(", ")),
        // `Map.from` takes no list of pairs.
        None => made_from(p, "Map", None),
    }
}

/// A list of pairs that a function makes: `xs.map((x) => [x.id, x])`.
#[derive(Debug)]
struct Pairs {
    /// The list it's made from, `xs`.
    list: TextRange,
    /// The function's parameters with their parentheses, if they have any: `(x)`.
    params: TextRange,
    /// What each pair holds.
    key_and_value: [TextRange; 2],
}

impl Pairs {
    /// The pairs that `list` is.
    fn of(p: &mut Parser<'_>, list: TextRange) -> Option<Self> {
        let end = usize::from(list.end());
        let mut at = usize::from(list.start());
        // The `.map(` that the list ends with.
        let (dot, open) = loop {
            let token = code_at(p, at);
            if token.start >= end || token.kind == SyntaxKind::EOF {
                return None;
            }
            if token.kind == SyntaxKind::DOT {
                let name = code_at(p, token.end);
                let open = code_at(p, name.end);
                if &p.text()[name.start..name.end] == "map"
                    && open.kind == SyntaxKind::L_PAREN
                    && end_of_brackets(p, open.start) == Some(end)
                {
                    break (token, open);
                }
            }
            at = end_of_unit(p, token);
        };
        let &[function] = parts_in(p, open)?.as_slice() else {
            return None;
        };
        let params = params_of(p, function)?;
        let arrow = code_at(p, params.end().into());
        let pair = code_at(p, arrow.end);
        let ends = usize::from(function.end());
        if arrow.kind != SyntaxKind::FAT_ARROW || pair.start >= ends {
            return None;
        }
        let pair = items_of(p, range_usize(pair.start, ends))?;
        Some(Self {
            list: range_usize(list.start().into(), dot.start),
            params,
            key_and_value: <[TextRange; 2]>::try_from(pair).ok()?,
        })
    }

    /// `xs.indexedBy((x) => x.id)`, where each item is the value of its key.
    fn indexed_by_key(&self, p: &mut Parser<'_>) -> Option<String> {
        let [key, value] = self.key_and_value;
        let open = code_at(p, self.params.start().into());
        // An arrow's one name needs no parentheses in JavaScript.
        let param = if open.kind == SyntaxKind::L_PAREN {
            let &[param] = parts_in(p, open)?.as_slice() else {
                return None;
            };
            param
        } else {
            self.params
        };
        let is_whole = is_operand(p, self.list);
        let text = p.text();
        // `x`, or `Item x` with its type.
        let name = text[param].split_whitespace().last()?;
        if !is_whole || name != &text[value] || spread_in(p, key).is_some() {
            return None;
        }
        let [list, param, key] = [self.list, param, key].map(|part| code_of(p, part));
        Some(format!("{list}.indexedBy(({param}) => {key})"))
    }
}

/// `"a": 1` for the pair `["a", 1]`.
fn entry_of(p: &mut Parser<'_>, pair: TextRange) -> Option<String> {
    let [key, value] = <[TextRange; 2]>::try_from(items_of(p, pair)?).ok()?;
    let key = literal(p, key)?;
    Some(format!("{key}: {}", code_of(p, value)))
}

/// `regex("a", ignoreCase: true)` for the pattern and the flags in `args`, which are strings written
/// out. A pattern made while the program runs has no form in Laros.
fn regex_instead(p: &Parser<'_>, args: &[TextRange]) -> Option<String> {
    let string = |part: &TextRange| {
        literal(p, *part).filter(|text| text.starts_with('"') && !holds_hole(text))
    };
    let mut code = format!("regex({}", string(args.first()?)?);
    if let Some(flags) = args.get(1) {
        let flags = string(flags)?;
        // The others have no form, and most need none.
        for (flag, name) in [('i', "ignoreCase"), ('m', "multiline"), ('s', "dotAll")] {
            if flags.contains(flag) {
                code.push_str(", ");
                code.push_str(name);
                code.push_str(": true");
            }
        }
    }
    code.push(')');
    Some(code)
}

/// The string or the number that is all of `part`, as Laros writes it.
fn literal(p: &Parser<'_>, part: TextRange) -> Option<String> {
    let token = code_at(p, part.start().into());
    let is_literal = matches!(token.kind, SyntaxKind::STRING_CLOSE | SyntaxKind::NUMBER)
        && token.end == usize::from(part.end());
    is_literal.then(|| literal_in_laros(p, part)).flatten()
}

/// The code of `parts`, with a `,` between two.
pub(super) fn joined(p: &Parser<'_>, parts: &[TextRange]) -> String {
    let parts: Vec<String> = parts.iter().map(|&part| code_of(p, part)).collect();
    parts.join(", ")
}

/// The code of `part` on one line, as far as a message shows it. `…` for one that isn't read yet: only
/// then is it known how Laros writes it.
pub(super) fn code_of(p: &Parser<'_>, part: TextRange) -> String {
    let is_read = p
        .last_token_range()
        .is_some_and(|last| last.end() >= part.end());
    if is_read {
        code_in(p, part)
    } else {
        LEFT_OUT.to_owned()
    }
}

/// The parameters of `function`, a function that's all of an argument, with the word before them.
pub(super) fn params_of(p: &mut Parser<'_>, function: TextRange) -> Option<TextRange> {
    let start = usize::from(function.start());
    let mut first = code_at(p, start);
    let after = code_at(p, first.end);
    if &p.text()[first.start..first.end] == "async" && after.kind != SyntaxKind::FAT_ARROW {
        first = after;
    }
    let end = match first.kind {
        SyntaxKind::KW_FUNCTION => {
            let mut open = code_at(p, first.end);
            if open.kind == SyntaxKind::NAME {
                open = code_at(p, open.end);
            }
            if open.kind != SyntaxKind::L_PAREN {
                return None;
            }
            return end_of_brackets(p, open.start).map(|end| range_usize(start, end));
        }
        SyntaxKind::L_PAREN => end_of_brackets(p, first.start)?,
        SyntaxKind::NAME => first.end,
        _ => return None,
    };
    (code_at(p, end).kind == SyntaxKind::FAT_ARROW).then(|| range_usize(start, end))
}
