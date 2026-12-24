//! JavaScript's `new` before a class that Laros has something else for, like `new Date()` or
//! `new Set(tags)` (API reference → 3.10 JavaScript globals and what replaces them). "Call the class's
//! name" would name a class that Laros has none of, or a call that means something else there:
//! `Set(tags)` is a set with one list in it. So the error says what to write for the class.
//!
//! **The class's name is part of that error**, in one error node with the `new`: no name is looked up
//! and no type is told from it, so it gives no second error. What's in its `( )` is read as in any
//! call. A name that the file declares or imports is the file's own (Language specification → Modules
//! → Replaced JavaScript built-ins, rule 2), and is called as any class is. **A record that the file
//! declares is never called**: it's written out as `Todo { … }`, or by its name alone when it has no
//! fields (Language specification → Expressions → Type names as values).

use laros_base::{TextRange, TextSize};
use laros_diagnostics::{Arg, Code, NoteId, enough_to_show};

use crate::SyntaxKind;
use crate::lexer::range_usize;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::expr::called_class::parse_uncalled_type_args;
use crate::parser::expr::foreign_infix::write_instead;
use crate::parser::expr::foreign_ops::{PrefixWord, prefix_word_at};
use crate::parser::expr::own_names::{OwnName, own_name};
use crate::parser::expr::postfix::parse_postfix_chain;
use crate::parser::expr::without_repeats::{is_operand, starts_set_at};
use crate::parser::foreign::close_of_type_args;
use crate::parser::parts::{end_of_brackets, end_of_unit, on_one_line};
use crate::parser::{CompletedMarker, Parser, note};
use crate::replaced_globals::{Replacement, replaced_js_global};

/// A class behind the `new` at the cursor that isn't called in Laros.
#[derive(Debug)]
pub(super) struct ReplacedClass {
    /// What to write instead.
    advice: Arg,
    /// The parameters of the function that a promise is made with. The function goes with the
    /// promise, so nothing is said of them.
    params: Option<TextRange>,
    /// Where the `...` of a list with nothing else in it starts: what to write has none.
    spread: Option<TextSize>,
}

/// The class behind the `new` at the cursor, if it's a record of the file's own, or if Laros has
/// something else for it and it isn't the file's own.
pub(super) fn replaced_class_at(p: &mut Parser<'_>) -> Option<ReplacedClass> {
    if prefix_word_at(p) != Some(PrefixWord::New) || p.nth(1) != SyntaxKind::NAME {
        return None;
    }
    let range = p.nth_range(1);
    let text = p.text();
    let name = &text[range];
    let end = usize::from(range.end());
    let member = member_at(p, end);
    let own = own_name(p, name);
    // `new Todo { title: "a" }` has its fields written out.
    if let Some(OwnName::Record { has_fields }) = own
        && member.is_none()
        && code_at(p, end).kind != SyntaxKind::L_BRACE
    {
        let fields = if has_fields { " { … }" } else { "" };
        return Some(ReplacedClass {
            advice: write_instead(&format!("{name}{fields}")),
            params: None,
            spread: None,
        });
    }
    let is_laros_class = matches!(name, "Map" | "Set");
    let replacement = replaced_js_global(name, member);
    // A class's name starts uppercase: `new fetch()` is no code of JavaScript's.
    if !(is_laros_class || replacement.is_some())
        || !name.starts_with(|c: char| c.is_ascii_uppercase())
        || own.is_some()
    {
        return None;
    }
    let made = Made::after_name(p, end);
    let params = made
        .as_ref()
        .filter(|_| name == "Promise")
        .and_then(|made| made.args.first().copied())
        .and_then(|function| params_of(p, function));
    let spread = made
        .as_ref()
        .filter(|_| is_laros_class)
        .and_then(|made| only_spread(p, made));
    let advice = match (code_instead(p, name, made.as_ref()), replacement) {
        (Some(code), _) => write_instead(&code),
        (None, Some(Replacement::Use(instead))) => use_instead(note(instead)),
        (None, Some(Replacement::UseMember(instead))) => {
            let member = Arg::Text(member.unwrap_or_default().into());
            use_instead(Arg::Note(instead, [member].into()))
        }
        (None, Some(Replacement::Nothing)) => {
            Arg::Note(NoteId::WriteItWithout, [Arg::Text(name.into())].into())
        }
        (None, None) => return None,
    };
    Some(ReplacedClass {
        advice,
        params,
        spread,
    })
}

fn use_instead(instead: Arg) -> Arg {
    Arg::Note(NoteId::UseInstead, [instead].into())
}

/// The name after the `.` at byte `at`, if one stands there: `NumberFormat` of `Intl.NumberFormat`.
fn member_at<'a>(p: &Parser<'a>, at: usize) -> Option<&'a str> {
    let dot = code_at(p, at);
    let name = code_at(p, dot.end);
    (dot.kind == SyntaxKind::DOT && name.kind == SyntaxKind::NAME)
        .then(|| &p.text()[name.start..name.end])
}

impl ReplacedClass {
    /// Reads the `new` at the cursor, the class's name, and what goes on after them.
    pub(super) fn parse(self, p: &mut Parser<'_>) -> CompletedMarker {
        let from = p.checkpoint();
        let word = p.current_range();
        let m = p.start();
        p.bump(); // `new`
        p.bump(); // the class's name
        let class = m.complete(p, SyntaxKind::ERROR);
        let class = parse_uncalled_type_args(p, class);
        let value = parse_postfix_chain(p, class);
        let args = [p.quote(word), self.advice];
        p.error_at(Code::S149, word, args);
        p.make_part_of_error(self.params);
        if let Some(dots) = self.spread {
            p.drop_as_said(from, Code::S068, dots);
        }
        value
    }
}

/// What an object is made with, behind its class's name.
#[derive(Debug)]
pub(super) struct Made<'a> {
    /// The type arguments with their brackets, `<string>`, or nothing.
    type_args: &'a str,
    pub(super) args: Vec<TextRange>,
    /// Where all of it ends.
    pub(super) end: usize,
}

impl<'a> Made<'a> {
    /// What stands behind the name that ends at byte `at`. `None` where nothing closes its `<` or its
    /// `(`.
    pub(super) fn after_name(p: &mut Parser<'a>, at: usize) -> Option<Self> {
        let mut open = code_at(p, at);
        let mut type_args = "";
        let mut end = at;
        if open.kind == SyntaxKind::LT {
            let close = close_of_type_args(p, open)?;
            type_args = &p.text()[open.start..close.end];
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
/// `None` where it can't be read.
fn code_instead(p: &mut Parser<'_>, name: &str, made: Option<&Made<'_>>) -> Option<String> {
    match name {
        "Map" => Some(map_instead(p, made)),
        "Set" => Some(set_instead(p, made)),
        "RegExp" => regex_instead(p, &made?.args),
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
        (Some(value), 1) if !value.is_empty() => Given::Whole(Some(value)),
        (Some(_), _) => Given::Whole(None),
    }
}

/// `Set.from(list)`, or `Map.from(list)`.
fn made_from(p: &Parser<'_>, class: &str, list: Option<TextRange>) -> String {
    let list = list.map_or_else(|| "…".to_owned(), |list| code_of(p, list));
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
        literal(p, *part).filter(|text| text.starts_with('"') && !text.contains("${"))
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
    let text = &p.text()[part];
    let is_literal = matches!(token.kind, SyntaxKind::STRING_CLOSE | SyntaxKind::NUMBER)
        && token.end == usize::from(part.end());
    if !is_literal {
        return None;
    }
    let is_laros = text.starts_with(|c: char| c == '"' || c.is_ascii_digit());
    in_double_quotes(text).or_else(|| is_laros.then(|| text.to_owned()))
}

/// The code of `parts`, with a `,` between two.
pub(super) fn joined(p: &Parser<'_>, parts: &[TextRange]) -> String {
    let parts: Vec<String> = parts.iter().map(|&part| code_of(p, part)).collect();
    parts.join(", ")
}

/// The code of `part` on one line, as far as a message shows it, with a string in Laros's quotes.
pub(super) fn code_of(p: &Parser<'_>, part: TextRange) -> String {
    let text = &p.text()[part];
    if let Some(string) = in_double_quotes(text) {
        return string;
    }
    let shown = on_one_line(enough_to_show(text));
    let lines: Vec<&str> = shown.lines().map(str::trim).collect();
    lines.join(" ")
}

/// `"a"` for `'a'` or `` `a` ``, where its text stays as it is. `None` for any other code.
fn in_double_quotes(text: &str) -> Option<String> {
    let quote = text.chars().next().filter(|c| matches!(c, '\'' | '`'))?;
    let inside = text.strip_prefix(quote)?.strip_suffix(quote)?;
    let stays = !inside.contains([quote, '"', '\n']) && !inside.contains("${");
    stays.then(|| format!("\"{inside}\""))
}

/// The parameters of `function`, a function that's all of an argument, with the word before them.
fn params_of(p: &mut Parser<'_>, function: TextRange) -> Option<TextRange> {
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
