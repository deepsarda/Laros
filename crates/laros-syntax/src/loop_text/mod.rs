//! A loop of another language, as a message about it writes it in Laros (Language specification →
//! Statements → Statements of other languages). Both have one to write from the text alone: the
//! lexer of markup for an `@for`, and the parser for any loop.
//!
//! What Laros may write some other way is never written out: a fix shows only what compiles.

mod advice;
mod condition;
mod counter;
mod item;
mod list;
mod membership;
mod numbers;
mod operators;

use laros_diagnostics::MessageLine;

use crate::SyntaxKind;
use crate::name_case::{in_upper_camel_case, right_name};

pub(crate) use self::advice::{advice_for, loop_over_pairs};
pub(crate) use self::condition::{test_in_laros, while_instead};
pub(crate) use self::counter::count_instead;
use self::item::{type_and_name, without_parens, without_words};
use self::list::named_in;
pub(crate) use self::list::{list_in_laros, list_to_search};
pub(crate) use self::membership::{InLaros, header_in_laros, holds_condition, opposite_search};
pub(crate) use self::numbers::numbers_in_laros;
use self::numbers::positions_of;
pub(crate) use self::operators::operators_in_laros;

/// The most characters of the person's own list, type or test that a message writes out: as many as
/// it shows.
const MAX_LIST_CHARS: usize = MessageLine::Fix.most_chars();

/// The word a loop starts with, for what its errors write.
#[derive(Debug, Clone, Copy)]
pub(crate) struct LoopStart {
    word: &'static str,
    /// Its block shows markup, so its items need keys (Language specification → Statements → for,
    /// rule 3).
    shows: bool,
    /// The word is another language's: its own error stands for whatever is wrong in the header.
    said: bool,
}

impl LoopStart {
    /// The `@for` of markup.
    pub(crate) const MARKUP: Self = Self {
        word: "@for",
        shows: true,
        said: false,
    };

    /// The `for` of code, whose block `shows` markup or doesn't.
    pub(crate) const fn code(shows: bool) -> Self {
        Self {
            word: "for",
            shows,
            said: false,
        }
    }

    /// The same loop, when another language's word that starts it has had its error, if it `is_said`.
    pub(crate) const fn with_word_said(self, is_said: bool) -> Self {
        Self {
            said: is_said,
            ..self
        }
    }

    pub(crate) const fn word(self) -> &'static str {
        self.word
    }

    pub(crate) const fn is_said(self) -> bool {
        self.said
    }

    /// Whether an error before the `header` has said that its parentheses are missing, where they
    /// are: the word's own, or the lexer's at an `@for`. That one says nothing where a `(` stands,
    /// which may be the item's: `@for (a, b) in xs`.
    pub(crate) fn has_said_parens(self, header: &str) -> bool {
        self.said || (self.word.starts_with('@') && !header.starts_with('('))
    }

    /// The loop over `list` with that `item`, a type and a name, whose `key` is written where the
    /// items need one.
    pub(crate) fn line(self, item: &str, list: &str, key: &str) -> String {
        let word = self.word;
        let key = if self.shows {
            format!("; key {key}")
        } else {
            String::new()
        };
        format!("{word} ({item} of {list}{key}) {{ … }}")
    }

    /// The loop over the items of `list`, a value by its name: `for (Row row of rows)`.
    pub(crate) fn line_over(self, list: &str) -> String {
        let item = one_of(list);
        self.line_over_each(&type_of(item), item, list)
    }

    /// The loop over the items of `list`, each a `ty` called `item`.
    pub(crate) fn line_over_each(self, ty: &str, item: &str, list: &str) -> String {
        self.line(&format!("{ty} {item}"), list, &key_of(ty, item))
    }

    /// The loop to write in place of one with `header`, if that tells its list. One that's a name
    /// alone is a list too.
    pub(crate) fn line_instead(self, header: &str) -> Option<String> {
        if let Some(Header {
            ty,
            name,
            list,
            key,
        }) = Header::of(header)
        {
            return Some(self.line(&format!("{ty} {name}"), &list, &key));
        }
        let list = header.trim();
        let is_list = is_path(list) && list.starts_with(|c: char| c.is_ascii_lowercase());
        is_list.then(|| self.line_over(list))
    }

    /// The loop to write where the person's own tells nothing: the spec's.
    pub(crate) fn example(self) -> String {
        self.line_over("todos")
    }
}

/// The type to write for the item of the loop with this `header`, as [`LoopStart::line_instead`] writes
/// it: `Todo` for `const todo of todos`. `None` when the header doesn't tell one item and its list.
pub(crate) fn type_of_item(header: &str) -> Option<String> {
    Header::of(header).map(|header| header.ty)
}

/// The parts of a loop's header, as Laros writes them.
#[derive(Debug)]
struct Header {
    /// `Todo`
    ty: String,
    /// `todo`
    name: String,
    list: String,
    /// `todo.id`
    key: String,
}

/// How a header of another language joins its item and its list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Joined {
    /// `todo of todos`
    Of,
    /// `todo in todos`, or `todo : todos`
    In,
    /// Go's `todo := range todos`
    Range,
}

impl Header {
    /// The header meant by `written`, what a loop's parentheses hold or would: `todo in todos`,
    /// `const todo of todos`, `_, todo := range todos`, `i in 0..3` or `todos as todo`. `None` when
    /// it doesn't tell one item and its list.
    fn of(written: &str) -> Option<Self> {
        let written = without_marks(written);
        if written.contains(['\n', '\r']) {
            return None;
        }
        let (looped, key) = written.split_once(';').unwrap_or((&written, ""));
        let looped = format!("{} ", looped.trim());
        let (item, list, joined) = split_header(&looped)?;
        // Angular's `track todo.id`, whose `$index` Laros has no name for.
        let own_key = key.trim();
        let own_key = own_key
            .strip_prefix("key ")
            .or_else(|| own_key.strip_prefix("track "));
        let own_key = own_key.map(str::trim).filter(|key| *key != "index");
        let list = list.trim();

        let item = without_words(without_parens(item.trim()));
        let past_index = item.strip_prefix('_').map(str::trim_start);
        let past_index = past_index.and_then(|rest| rest.strip_prefix(','));
        let (ty, name) = type_and_name(past_index.unwrap_or(item))?;

        let numbers = match joined {
            Joined::Of if !list.contains("..") => None, // a `range(3)` is the person's own there
            Joined::Of | Joined::In => numbers_in_laros(list),
            // Without the index, Go's `range` gives each item, and alone each position.
            Joined::Range if past_index.is_some() => None,
            Joined::Range => Some(positions_of(list)),
        };
        if let Some(numbers) = numbers {
            let name = name.unwrap_or_else(|| "i".to_owned());
            return Some(Self {
                ty: "number".to_owned(),
                list: numbers,
                key: own_key.unwrap_or(&name).to_owned(),
                name,
            });
        }

        // The list that a `todos.filter(…)` starts with has the same items.
        let of = named_in(list);
        let list = list_in_laros(list);
        let name = match name {
            Some(name) => name,
            None if list.is_some() => one_of(of).to_owned(),
            None => return None,
        };
        // The name of `t of todos` tells less than its list's.
        let named = if name.len() > 1 {
            &name
        } else {
            one_of_known(of).unwrap_or_default()
        };
        let own_type = own_type_in(of).map(str::to_owned);
        let ty = ty.or(own_type).unwrap_or_else(|| type_of(named));
        // A `t.id` is no text's.
        let has_fields = own_key.is_some_and(|key| key.starts_with(&format!("{name}.")));
        let ty = if has_fields && ty == "string" {
            "Item".to_owned()
        } else {
            ty
        };
        let key = own_key.map_or_else(|| key_of(&ty, &name), str::to_owned);
        Some(Self {
            ty,
            list: list.unwrap_or_else(|| several(&name)),
            key,
            name,
        })
    }
}

/// `written` without the `$` before PHP's names, and with a `.` for the `->` before its fields and
/// C++'s. Java's lambda has a space before its own.
fn without_marks(written: &str) -> String {
    let written = written.replace('$', "");
    if written.contains(" ->") {
        written
    } else {
        written.replace("->", ".")
    }
}

/// The item and the list of a header, and what joins them. What Svelte and PHP write, `todos as
/// todo`, has the list first.
fn split_header(looped: &str) -> Option<(&str, &str, Joined)> {
    if let Some((item, list)) = looped.split_once(":= range ") {
        return Some((item, list, Joined::Range));
    }
    let of = looped.split_once(" of ").map(|(item, list)| {
        // The item of `let of of rows` is called `of`.
        let parts = match list.strip_prefix("of ") {
            Some(rest) => (&looped[..item.len() + " of".len()], rest),
            None => (item, list),
        };
        (parts, Joined::Of)
    });
    let r#in = looped.split_once(" in ").map(|parts| (parts, Joined::In));
    let first = [of, r#in]
        .into_iter()
        .flatten()
        .min_by_key(|((item, _), _)| item.len());
    if let Some(((item, list), joined)) = first {
        return Some((item, list, joined));
    }
    if let Some((list, item)) = looped.split_once(" as ") {
        return Some((item, list, Joined::In));
    }
    let (item, list) = looped.split_once(':')?;
    Some((item, list, Joined::In))
}

/// The type of Laros's own that the items of the list called `list` have by its name: `number` for
/// `numbers`.
fn own_type_in(list: &str) -> Option<&str> {
    let name = list.rsplit('.').next().unwrap_or(list);
    let one = name.strip_suffix('s')?;
    matches!(one, "string" | "number" | "boolean").then_some(one)
}

/// A type for an item called `name`: `Todo` for a `todo`. One letter tells none, and stands for a
/// text, as the words for one do.
fn type_of(name: &str) -> String {
    const TEXTS: [&str; 9] = [
        "id", "key", "line", "name", "path", "tag", "text", "title", "word",
    ];
    let is_named = name.len() > 1 && !TEXTS.contains(&name);
    let named = in_upper_camel_case(name).filter(|_| is_named);
    named.unwrap_or_else(|| "string".to_owned())
}

/// What tells apart the items of type `ty` called `name`: the item itself, or its `id`.
fn key_of(ty: &str, name: &str) -> String {
    if matches!(ty, "string" | "number" | "boolean") {
        name.to_owned()
    } else {
        format!("{name}.id")
    }
}

/// What to call an item of type `ty` in the list called `list`: `task` for a `Task`, or as the
/// [list](one_of) has it, where the type is no name alone, or its name is taken by the list.
pub(crate) fn one_of_type(ty: &str, list: &str) -> String {
    let name = ty.rsplit('.').next().unwrap_or(ty);
    right_name(name, false)
        .filter(|name| name != list && is_value_name(name))
        .unwrap_or_else(|| one_of(list).to_owned())
}

/// What a list of items called `name` may be called. `as` and `is` are the language's own words.
fn several(name: &str) -> String {
    if name.ends_with('s') || matches!(name, "a" | "i") {
        "items".to_owned()
    } else {
        format!("{name}s")
    }
}

/// What to call an item of the list called `list`: `row` for `rows` or `data.rows`. `item` where
/// that isn't its name without an `s`, or can't be a value's.
pub(crate) fn one_of(list: &str) -> &str {
    one_of_known(list).unwrap_or("item")
}

/// [`one_of`], where the list's name tells it.
fn one_of_known(list: &str) -> Option<&str> {
    /// Ends of a word that leaves none without its `s`: `boxes`, `categories`, `status`.
    const NO_PLURAL_S: &[&str] = &[
        "ss", "us", "is", "ies", "ses", "xes", "zes", "ches", "shes", "news",
    ];
    /// Types of Laros's own, which hold others.
    const HOLDS_OTHERS: &[&str] = &["list", "map", "set"];
    let name = list.rsplit('.').next().unwrap_or(list);
    let one = name
        .strip_suffix('s')
        .filter(|_| !NO_PLURAL_S.iter().any(|end| name.ends_with(end)))
        .filter(|one| one.starts_with(|c: char| c.is_ascii_lowercase()) && is_value_name(one));
    one.filter(|one| !HOLDS_OTHERS.contains(one))
}

/// What the two names of a loop, `i, todo`, are each time around.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PairOf {
    /// A position in a list, and the item there.
    List,
    /// A map's key, and its value.
    Map,
    /// Either of these: a list and a map may both have what's written.
    Either,
}

/// The calls of other languages that give the pairs of what they're called with.
const PAIR_CALLS: [(&str, PairOf); 2] = [
    ("enumerate(", PairOf::List),
    ("Object.entries(", PairOf::Map),
];

/// Whether `list` is such a call, by a name that Laros doesn't have.
pub(crate) fn is_call_for_pairs(list: &str) -> bool {
    PAIR_CALLS.iter().any(|(call, _)| list.starts_with(call))
}

/// What the pairs of `list` are, where that's written, and the list or map they're of: `todos` in
/// `todos.entries()`, `enumerate(todos)` or `todos.iter().enumerate()`.
pub(crate) fn pairs_of(list: &str) -> (Option<PairOf>, &str) {
    const ENDS: [(&str, PairOf); 6] = [
        (".iter().enumerate()", PairOf::List),
        (".enumerated()", PairOf::List),
        (".withIndex()", PairOf::List),
        (".entries()", PairOf::Either),
        (".items()", PairOf::Map),
        (".entries", PairOf::Map),
    ];
    let list = list.trim().trim_start_matches('&');
    let in_call = PAIR_CALLS.into_iter().find_map(|(call, of)| {
        let inside = list.strip_prefix(call)?.strip_suffix(')')?;
        Some((Some(of), inside.trim()))
    });
    let with_end = || {
        let mut ends = ENDS.into_iter();
        ends.find_map(|(end, of)| Some((Some(of), list.strip_suffix(end)?)))
    };
    in_call.or_else(with_end).unwrap_or((None, list))
}

/// Whether `text` is a value by its name, or a field of one: `todos` or `user.todos`. It runs no
/// code, however often it's read.
pub(crate) fn is_path(text: &str) -> bool {
    let fields = text.strip_prefix("self.").unwrap_or(text);
    fields.split('.').all(is_value_name)
}

fn is_value_name(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_alphabetic())
        && text.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        && SyntaxKind::from_keyword(text) == SyntaxKind::NAME
}
