//! What to write instead of a value taken apart, with the names in the code where it has them.

use laros_base::TextRange;
use laros_diagnostics::{Arg, NoteId};

use crate::SyntaxKind;
use crate::parser::ahead::{Ahead, code_at};
use crate::parser::foreign::in_upper_camel_case;
use crate::parser::{Parser, note};

/// `text`, the code of some parts, as a message shows it: written over lines, its form alone.
pub(in crate::parser) fn on_one_line(text: &str) -> String {
    let bracket = text.find(['{', '[', '(']).filter(|_| text.contains('\n'));
    let Some(open) = bracket else {
        return text.to_owned();
    };
    let form = match text.as_bytes()[open] {
        b'{' => "{ … }",
        b'[' => "[ … ]",
        _ => "( … )",
    };
    format!("{}{form}", &text[..open])
}

/// The advice for `const { id, title } = t` or `const [a, b] = t`, whose brackets open at byte
/// `open`, and whose value starts at byte `value`. A value that runs code gets a name of its own
/// first: read part by part, it would run once for each.
pub(in crate::parser) fn read_each_on_its_own(p: &Parser<'_>, open: usize, value: usize) -> Arg {
    let is_list = is_list_at(p, open);
    let Some(from) = path_at(p, value) else {
        return note(if is_list {
            NoteId::NameTheListFirst
        } else {
            NoteId::NameTheRecordFirst
        });
    };
    let first = first_read(p, open).unwrap_or(FirstRead {
        name: if is_list { "first" } else { "id" },
        read: if is_list { "[0]" } else { ".id" }.to_owned(),
        may_lack: is_list,
    });
    let FirstRead { name, read, .. } = &first;
    let ty = if first.may_lack { "string?" } else { "string" };
    let example = Arg::Text(format!("{ty} {name} = {from}{read}").into());
    let advice = if is_list {
        NoteId::ReadEachItemOnItsOwn
    } else {
        NoteId::ReadEachFieldOnItsOwn
    };
    Arg::Note(advice, [example].into())
}

/// The advice for a loop of `keyword` whose item is taken apart into `parts`. Braces name an item's
/// fields, `{ id, title }`, and brackets what an entry of a map holds, `[name, age]`. In
/// parentheses, `(todo, i)`, or with their types, `Todo todo, number i`, they're an item and its
/// index.
pub(in crate::parser) fn loop_instead(p: &Parser<'_>, keyword: &str, parts: TextRange) -> Arg {
    let first = code_at(p, parts.start().into());
    let is_word = matches!(&p.text()[first.start..first.end], "let" | "const" | "var");
    let open = if is_word {
        code_at(p, first.end)
    } else {
        first
    };
    let of = code_at(p, parts.end().into()); // or `in`
    let list = path_at(p, of.end);
    match open.kind {
        SyntaxKind::L_BRACE => {
            let list = list.unwrap_or("rows");
            loop_over_items(keyword, list, first_read(p, open.start))
        }
        SyntaxKind::L_BRACKET => loop_over_entries(keyword, list.unwrap_or("ages")),
        _ => {
            let list = list.unwrap_or("todos");
            let indexes = format!("List.range(0, {list}.length)");
            let instead = written_loop(keyword, "number i", &indexes, "i");
            let args = [instead, format!("{list}[i]")].map(|code| Arg::Text(code.into()));
            Arg::Note(NoteId::ReadItemsByIndex, args.into())
        }
    }
}

/// A loop over the items of `list`, `Row row of rows`, whose block reads the field that `first` has
/// named.
fn loop_over_items(keyword: &str, list: &str, first: Option<FirstRead<'_>>) -> Arg {
    let name = list.rsplit('.').next().unwrap_or(list);
    if name == "entries" {
        return loop_over_entries(keyword, list);
    }
    let item = one_of(name);
    let ty = in_upper_camel_case(item).unwrap_or_else(|| "Item".to_owned());
    let instead = written_loop(
        keyword,
        &format!("{ty} {item}"),
        list,
        &format!("{item}.id"),
    );
    let read = first.map_or_else(|| ".id".to_owned(), |first| first.read);
    let args = [instead, format!("{item}{read}")].map(|code| Arg::Text(code.into()));
    Arg::Note(NoteId::ReadFieldsInTheBlock, args.into())
}

/// A loop over the entries of the map `map`, or of the entries of one.
fn loop_over_entries(keyword: &str, map: &str) -> Arg {
    let map = map.strip_suffix(".entries").unwrap_or(map);
    let entries = format!("{map}.entries");
    let instead = written_loop(keyword, "MapEntry<string, number> e", &entries, "e.key");
    Arg::Note(
        NoteId::ReadEntryInTheBlock,
        [Arg::Text(instead.into())].into(),
    )
}

/// The loop over `list` with that `item`. One in markup has a `key`.
fn written_loop(keyword: &str, item: &str, list: &str, key: &str) -> String {
    if keyword.starts_with('@') {
        format!("{keyword} ({item} of {list}; key {key}) {{ … }}")
    } else {
        format!("{keyword} ({item} of {list}) {{ … }}")
    }
}

/// What to call an item of the list called `list`: `row` for `rows`. `item` where that isn't its
/// name without an `s`, or can't be a value's.
fn one_of(list: &str) -> &str {
    /// Ends of a word that leaves none without its `s`: `boxes`, `categories`, `status`.
    const NO_PLURAL_S: &[&str] = &[
        "ss", "us", "is", "ies", "ses", "xes", "zes", "ches", "shes", "news",
    ];
    /// Types of Laros's own, which hold others.
    const HOLDS_OTHERS: &[&str] = &["list", "map", "set"];
    let one = list
        .strip_suffix('s')
        .filter(|_| !NO_PLURAL_S.iter().any(|end| list.ends_with(end)))
        .filter(|one| one.starts_with(|c: char| c.is_ascii_lowercase()))
        .filter(|one| SyntaxKind::from_keyword(one) == SyntaxKind::NAME);
    one.filter(|one| !HOLDS_OTHERS.contains(one))
        .unwrap_or("item")
}

/// How the first name in some parts is read from the value they take apart.
#[derive(Debug)]
struct FirstRead<'a> {
    name: &'a str,
    /// What follows the value: `.user.name`, or `[0]`.
    read: String,
    /// Whether nothing may be there, as at a list's index.
    may_lack: bool,
}

/// The first name that the brackets at byte `open` declare. `None` where they start with none, or
/// with one that no field or index leads to.
fn first_read<'a>(p: &Parser<'a>, open: usize) -> Option<FirstRead<'a>> {
    let written = |token: Ahead| &p.text()[token.start..token.end];
    let mut bracket = code_at(p, open);
    let mut read = String::new();
    let mut may_lack = false;
    loop {
        let mut part = code_at(p, bracket.end);
        if bracket.kind == SyntaxKind::L_BRACKET {
            if may_lack {
                return None; // what may be missing has no index
            }
            let mut index = 0;
            while part.kind == SyntaxKind::COMMA {
                index += 1;
                part = code_at(p, part.end);
            }
            read.push_str(&format!("[{index}]"));
            may_lack = true;
        } else {
            if part.kind != SyntaxKind::NAME {
                return None;
            }
            read.push_str(if may_lack { "?." } else { "." });
            read.push_str(written(part));
            let colon = code_at(p, part.end);
            let named = code_at(p, colon.end);
            if colon.kind == SyntaxKind::COLON && is_name_or_opening(named.kind) {
                part = named;
            }
        }
        if part.kind != SyntaxKind::NAME {
            if !is_name_or_opening(part.kind) {
                return None;
            }
            bracket = part;
            continue;
        }
        let name = written(part);
        let is_values = name.starts_with(|c: char| c.is_ascii_lowercase());
        return is_values.then_some(FirstRead {
            name,
            read,
            may_lack,
        });
    }
}

/// Whether a token of `kind` is a name, or opens more parts.
const fn is_name_or_opening(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::NAME | SyntaxKind::L_BRACE | SyntaxKind::L_BRACKET
    )
}

/// The value at byte `at`, when it's a name alone or a field of one, `rows` or `props.rows`, which
/// runs no code however often it's read.
fn path_at<'a>(p: &Parser<'a>, at: usize) -> Option<&'a str> {
    let first = code_at(p, at);
    if first.kind != SyntaxKind::NAME {
        return None;
    }
    let mut end = first.end;
    let after = loop {
        let after = code_at(p, end);
        if after.kind != SyntaxKind::DOT {
            break after;
        }
        let field = code_at(p, after.end);
        if field.kind != SyntaxKind::NAME {
            return None;
        }
        end = field.end;
    };
    let ends = after.break_before
        || matches!(
            after.kind,
            SyntaxKind::SEMI | SyntaxKind::R_PAREN | SyntaxKind::R_BRACE | SyntaxKind::EOF
        );
    let path = &p.text()[first.start..end];
    (ends && !path.contains(char::is_whitespace)).then_some(path)
}

fn is_list_at(p: &Parser<'_>, open: usize) -> bool {
    code_at(p, open).kind == SyntaxKind::L_BRACKET
}
