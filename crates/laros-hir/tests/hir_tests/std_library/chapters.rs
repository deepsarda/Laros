//! The functions and facts that the tables of the API reference's chapters write down, read from
//! `docs/design.md` itself (API reference → How to read an entry).

use super::declared::default_value;
use super::entry::{Entry, Param};

/// How a table says that something has to be `Comparable`.
const COMPARES: [&str; 3] = [
    "`Comparable` items",
    "`Comparable` values",
    "by a `Comparable`",
];

/// How a table says that a type's name around a text is how a literal of the type is written.
const A_LITERAL: &str = "A literal, checked when you compile";

/// What the tables call a value of some types, and what a library file calls its type: `void form.reset()`. A type
/// that's any, or that no code can write, has no other name there: `value.asOwner(string reason)`.
const CALLED: [(&str, &str); 11] = [
    ("value", "T"),
    ("content.<Collection>", "Collection<C>"),
    ("ctx", "BoundaryContext"),
    ("d", "Draft<T>"),
    ("entry", "Entry"),
    ("form", "Form<I, T, E>"),
    ("http.browser", "BrowserHttp"),
    ("prompt", "InstallPrompt"),
    ("req", "Request"),
    ("run", "Run"),
    ("timer", "Timer"),
];

/// How the signature of a function says that any number of values may follow, each with a name of its own. A library file
/// has no words for them, so the checker reads them itself: `log.info("saved", id: id)`.
const NAMED_VALUES: &str = "name: value, …)";

/// The same for the `name` in `cookie T name` and in `metric Counter<L> name`.
fn declared_value(code: &str) -> Option<(&str, String)> {
    match split(code, " ")[..] {
        ["cookie", ty, name] => Some((name, format!("Cookie<{ty}>"))),
        ["metric", ty, name] => Some((name, ty.to_owned())),
        _ => None,
    }
}

/// The chapter `number` of the API `reference`, like `1.4`, or `8`, which goes up to its first part if it has any.
pub(super) fn chapter<'a>(reference: &'a str, number: &str) -> &'a str {
    let start = reference
        .find(&format!("\n### {number} "))
        .or_else(|| reference.find(&format!("\n## {number}. ")));
    let text = &reference[start.unwrap_or_else(|| panic!("no chapter {number}")) + 1..];
    let end = ["\n### ", "\n## "].iter().filter_map(|it| text.find(it));
    &text[..end.min().unwrap_or(text.len())]
}

/// The numbers of the chapters that a library file's `comment` names, like `1.4`. One without a dot counts only right
/// behind the arrow, as in "(API reference → 8)": the `400` of a status is none.
pub(super) fn named(comment: &str) -> impl Iterator<Item = &str> {
    let numbers = |text| str::split(text, |c: char| !c.is_ascii_digit() && c != '.');
    let behind = comment.split_once("API reference → ");
    let first = behind.and_then(|(_, it)| numbers(it).next());
    let with_a_dot = numbers(comment).map(|it| it.trim_matches('.'));
    let with_a_dot = with_a_dot.filter(|it| it.contains('.'));
    with_a_dot.chain(first.filter(|it| !it.is_empty()))
}

/// The pieces of `text` in backticks.
pub(super) fn code(text: &str) -> impl Iterator<Item = &str> {
    text.split('`').skip(1).step_by(2)
}

/// Everything that the chapter `number` says, once for each form that a function has.
pub(super) fn entries(reference: &str, number: &str) -> Vec<Entry> {
    let text = chapter(reference, number);
    // "The callbacks of `map`, `filter` … may take a second parameter, the position".
    let with_position = text.split_once(" may take a second parameter, the position");
    let with_position = with_position.and_then(|(before, _)| before.lines().last());
    let with_position: Vec<&str> = with_position.into_iter().flat_map(code).collect();

    let mut all = Vec::new();
    // "7.2 `http.browser`": a value of the module `http`.
    let title = text.lines().next().and_then(|it| code(it).next());
    let title = title.and_then(|it| Some((it, read(it)?)));
    let title = title.filter(|(_, it)| !it.owner.is_empty() && it.params.is_none());
    all.extend(title.map(|(said, it)| Entry {
        row: format!("{number} `{said}`"),
        ..it
    }));
    let (mut heading, mut header, mut above) = ("", None, Vec::new());
    // Under "A form's members", the table has a row for `Form<I, T, E>` itself, and those of its members below it.
    let (mut are_members, mut whose) = (false, None);
    let (mut start, mut takes_named_values) = (all.len(), false);
    for line in text.lines() {
        if line.starts_with('#') {
            heading = code(line).next().unwrap_or(heading);
            (are_members, whose) = (line.ends_with("'s members"), None);
            (start, takes_named_values) = (all.len(), false);
        }
        if let Some(facts) = line.strip_prefix("**Properties:** ") {
            for fact in code(facts.split(". ").next().unwrap_or(facts)) {
                let row = format!("{number} `{fact}`");
                all.extend(read(fact).map(|fact| on(heading, Entry { row, ..fact })));
            }
        }
        let Some(mut cells) = cells(line) else {
            header = None;
            continue;
        };
        for (cell, above) in cells.iter_mut().zip(&above) {
            if cell == "as above" {
                cell.clone_from(above);
            }
        }
        let header: &Vec<String> = header.get_or_insert_with(|| cells.clone());
        match cells[0].as_str() {
            "**Signature**" => takes_named_values = cells[1].contains(NAMED_VALUES),
            "**Runs**" => {
                for entry in &mut all[start..] {
                    entry.is_for_servers = cells[1] == "server";
                    entry.is_for_tests = cells[1] == "tooling";
                }
            }
            _ => {}
        }
        let is_whose = Some(cells[0].trim_matches('`')).filter(|it| are_members && is_a_type(it));
        whose = is_whose.map(str::to_owned).or(whose);
        let entries = entries_of_a_row(heading, whose.as_deref(), header, &cells);
        for mut entry in entries {
            entry.row = format!("{number} {}", entry.row);
            let many = entry.takes_many.take();
            entry.takes_many = many.filter(|it| !takes_named_values || it.name != "…");
            all.extend(forms(entry.clone()));
            if let Some((other, ty)) = type_taken_too(&cells) {
                all.extend(forms(with_another_type(entry.clone(), ty, other)));
            }
            if with_position.contains(&entry.name.as_str()) {
                let callback = entry.params.iter_mut().flatten().last();
                callback.expect("a callback").takes_the_position = true;
                all.push(entry);
            }
        }
        above = cells;
    }
    all
}

/// Whether `code` is a type alone, like `Form<I, T, E>` or the `Stream<C, E>?` beside `Async<T, E, S>? status`.
fn is_a_type(code: &str) -> bool {
    code.starts_with(char::is_uppercase)
        && !code.contains(['.', '('])
        && split(code, " ").len() == 1
}

/// What the row `cells` of the table `header` has in the column `name`.
fn column<'a>(header: &[String], cells: &'a [String], name: &str) -> &'a str {
    let at = header.iter().position(|it| it == name);
    at.and_then(|at| cells.get(at)).map_or("", String::as_str)
}

/// The functions and facts in the row `cells` of the table `header`, under a `heading` that names a type,
/// like "1.4 `List<T>`", or in a table that says `whose` members it has.
fn entries_of_a_row(
    heading: &str,
    whose: Option<&str>,
    header: &[String],
    cells: &[String],
) -> Vec<Entry> {
    if column(header, cells, "Status") == "later" {
        return Vec::new();
    }
    // The types of the values that they're on: "On a `Screen`, a `BrowserTab` or a `Locator`: finds …".
    let said = column(header, cells, "Does").strip_prefix("On a");
    let said = said.and_then(|it| it.split_once(':'));
    let said: Vec<&str> = said.into_iter().flat_map(|it| code(it.0)).collect();
    let on_a = column(header, cells, "On");
    let values = match header[0].as_str() {
        // "A newtype" is said in words, and has no functions of its own.
        "Member" if !on_a.is_empty() && !on_a.contains('`') => return Vec::new(),
        "Member" if !on_a.is_empty() => code(on_a).collect(),
        "Member" | "Copy" | "API" if !said.is_empty() => said,
        "Member" | "Copy" => vec![heading],
        "API" => Vec::from_iter(whose),
        "Declaration" | "Source" => Vec::new(),
        // `serverFiles.path(name)`, among the settings of the same name.
        "Setting" if cells[0].contains('(') => Vec::new(),
        _ if cells[0] == "**Signature**" => Vec::new(),
        _ => return Vec::new(),
    };
    let on = |value: Option<&str>| entries_on(value, heading, header, cells);
    if values.is_empty() {
        return on(None);
    }
    values.into_iter().flat_map(|it| on(Some(it))).collect()
}

/// Those of the row `cells` that a `value` of one type has, or that are on no value.
fn entries_on(
    value: Option<&str>,
    heading: &str,
    header: &[String],
    cells: &[String],
) -> Vec<Entry> {
    let mut all: Vec<Entry> = Vec::new();
    let column = |name: &str| column(header, cells, name);
    let (does, options) = (column("Does"), column("Options · default"));
    let signatures: Vec<&str> = match cells[0].as_str() {
        // The first, and the `Form<I, T, E> form.optimistic(…)` behind it: one with an owner and all its types. Or the
        // `http.delete<T>(…)` behind `http.get<T>(…)`: one of the same module.
        "**Signature**" => {
            let is_whole =
                |it: &Entry| it.params.is_some() && it.returns.is_some() && !it.owner.is_empty();
            let module = |it: &str| -> Option<String> {
                let (name, _) = it.split_once(['<', '('])?;
                Some(name.rsplit_once('.')?.0.to_owned())
            };
            let first = code(&cells[1]).next().and_then(module);
            let is_beside = |it: &str| first.is_some() && module(it) == first;
            let said = code(&cells[1]).enumerate();
            let said = said.filter(|(at, it)| {
                *at == 0 || is_beside(it) || read(it).is_some_and(|it| is_whole(&it))
            });
            said.map(|(_, it)| it).collect()
        }
        signatures => code(signatures).filter(|it| !is_a_type(it)).collect(),
    };
    let updates = code(column("Updates a `mut`")).next().and_then(read);
    let mut called: Vec<(&str, String)> = CALLED.map(|(it, ty)| (it, ty.to_owned())).into();
    called.extend(declared_value(heading));
    // Other tables describe in words what's given.
    let types = column(if header[0] == "Source" {
        "Gives"
    } else {
        "Type"
    });
    let types: Vec<String> = code(types).map(type_given).collect();
    let signatures: Vec<String> = signatures.into_iter().map(without_a_variable).collect();
    for (at, text) in signatures.iter().map(String::as_str).enumerate() {
        // `Url(string literal)` is how the type's literal is written, and no function like `Password(string literal)`.
        if text.ends_with("(string literal)") && does.starts_with(A_LITERAL) {
            continue;
        }
        called.extend(declared_value(text));
        let on_a_value = called.iter().find_map(|(name, ty)| {
            let (returns, member) = text.split_once(&format!("{name}."))?;
            let is_whole = !returns.contains('(') && (returns.is_empty() || returns.ends_with(' '));
            let entry = is_whole.then(|| read(&format!("{returns}{member}")))??;
            Some(on(ty, entry))
        });
        let Some(mut entry) = on_a_value.or_else(|| read(text)) else {
            continue;
        };
        // `req.text()`, `req.bytes()` beside `string`, `Bytes`
        let ty = types.get(at).or(types.last());
        entry.returns = entry.returns.or_else(|| ty.cloned());
        entry.is_for_servers = column("Runs") == "server";
        entry.is_for_tests = column("Runs") == "tooling";
        // `T? T.parse(string text)` and `T plus(…)`, on a `PlainDate`. The `T` of `T orBug(…)`, on a `T?`, stays.
        if let Some(ty) = value.filter(|_| !column("On").is_empty()) {
            let ty = ty.trim_end_matches('?');
            if entry.owner == "T" {
                ty.clone_into(&mut entry.owner);
            }
            entry = entry.with_type("T", ty);
        }
        // `math.sin`, `cos`
        let before = all.last();
        if let Some(before) = before.filter(|_| value.is_none() && entry.owner.is_empty()) {
            entry.owner.clone_from(&before.owner);
        }
        // `number? indexOf(string part, from: number = 0)`, `lastIndexOf(…)`
        if let Some(before) = before.filter(|it| it.params.is_some() == entry.params.is_some()) {
            entry.returns = entry.returns.or_else(|| before.returns.clone());
            if names(&entry) == ["…"] {
                entry.params.clone_from(&before.params);
            }
            // `http.get<T>(Url url, query: Map<string, string> = {})`, `http.post<T>(Url url, query:)`
            for param in entry.params.iter_mut().flatten() {
                let mut same = before.params.iter().flatten();
                let same = same.find(|it| it.name == param.name);
                if let Some(same) = same.filter(|_| param.ty.is_none() && param.default.is_none()) {
                    param.clone_from(same);
                }
            }
        }
        if header[0] == "Copy" {
            entry.returns = Some(heading.to_owned());
        }
        if let Some(updates) = &updates {
            let same = names(updates) == ["…"] || names(updates) == names(&entry);
            assert!(same, "`{text}` and `{}` take the same", updates.name);
            entry.updates = Some(updates.name.clone());
        }
        for param in entry.params.iter_mut().flatten() {
            let beside = || type_beside(&param.name, does, options);
            param.ty = param.ty.take().or_else(beside);
        }
        if COMPARES.iter().any(|it| does.contains(it)) {
            // The tables write `K` for what a callback `by` gives: `Map<K, List<T>> groupedBy(by)`.
            let by = names(&entry).contains(&"by");
            entry.asks = Some(format!("{} is Comparable", if by { "K" } else { "T" }));
        }
        entry.row = format!("`{text}`");
        // `Set(T items…)` makes a `Set<T>`, so it's on the name of the type and on no value.
        let is_of_a_type = entry.name.starts_with(char::is_uppercase) && entry.params.is_some();
        if is_of_a_type && entry.owner.is_empty() {
            entry.name.clone_into(&mut entry.owner);
            let makes = value.filter(|it| it.split('<').next() == Some(&entry.name));
            entry.returns = entry.returns.or_else(|| makes.map(str::to_owned));
        }
        match value {
            Some(ty) if entry.owner.is_empty() => all.push(on(ty, entry)),
            // `never notFound` is a value of the language, and no function.
            None if entry.owner.is_empty() && entry.params.is_none() => {}
            _ => all.push(entry),
        }
    }
    all
}

/// The type that `code` gives. One that's declared on the way, like `record PageWait { … }?`, has its name.
fn type_given(code: &str) -> String {
    let Some((name, _)) = code
        .strip_prefix("record ")
        .and_then(|it| it.split_once(' '))
    else {
        return code.to_owned();
    };
    let question = if code.ends_with('?') { "?" } else { "" };
    format!("{name}{question}")
}

/// The types in "Each takes a `Link` in place of the `Url`, too", behind the signatures of a table.
fn type_taken_too(cells: &[String]) -> Option<(&str, &str)> {
    let (_, said) = cells.get(1)?.split_once("Each takes a ")?;
    let (types, _) = said.split_once(", too")?;
    let (other, ty) = types.split_once(" in place of the ")?;
    Some((other.trim_matches('`'), ty.trim_matches('`')))
}

/// `entry` with an `other` type for each parameter that has the type `ty`.
fn with_another_type(mut entry: Entry, ty: &str, other: &str) -> Entry {
    let params = entry.params.iter_mut().flatten();
    for param in params.filter(|it| it.ty.as_deref() == Some(ty)) {
        param.ty = Some(other.to_owned());
    }
    entry
}

/// `Async<Draft<T>, E> draftOf(…)`, where a table has the whole `derived Async<Draft<T>, E> d = draftOf(…)`, since the
/// function is for a `derived` only.
fn without_a_variable(code: &str) -> String {
    if let [variable, call] = split(code, " = ")[..]
        && let ["derived", ty, _] = split(variable, " ")[..]
    {
        return format!("{ty} {call}");
    }
    code.to_owned()
}

/// `entry` as a member of a value of the type `ty`.
fn on(ty: &str, mut entry: Entry) -> Entry {
    ty.split('<')
        .next()
        .unwrap_or(ty)
        .clone_into(&mut entry.owner);
    entry.receiver = Some(ty.to_owned());
    entry
}

fn names(entry: &Entry) -> Vec<&str> {
    let params = entry.params.iter().flatten();
    params.map(|param| param.name.as_str()).collect()
}

/// The type of the parameter `name` that a row says beside its signature: "`with:` a `string` or
/// `(RegexMatch m) => string`" for an option, "with `(U soFar, T item) => U`" for a callback.
fn type_beside(name: &str, does: &str, options: &str) -> Option<String> {
    if let Some((_, said)) = options.split_once(&format!("`{name}:` ")) {
        let said = said.split([';', '·']).next().unwrap_or(said);
        return Some(code(said).collect::<Vec<_>>().join(" or "));
    }
    let mut said = code(does).filter(|it| it.starts_with('(') && it.contains(" => "));
    said.next().map(str::to_owned)
}

/// `entry` once for each type of a `string or Regex part`.
fn forms(entry: Entry) -> Vec<Entry> {
    let params = entry.params.iter().flatten().enumerate();
    let mut either = params.filter_map(|(at, it)| Some((at, it.ty.as_ref()?.split_once(" or ")?)));
    let Some((at, (one, other))) = either.next() else {
        return vec![entry];
    };
    let with = |ty: &str| {
        let mut entry = entry.clone();
        entry.params.as_mut().expect("a function")[at].ty = Some(ty.to_owned());
        forms(entry)
    };
    [with(one), with(other)].concat()
}

/// The types that `text` has a row for with no error of the call's own, in a table of what each type argument gives. A
/// function has a form for each of them alone.
pub(super) fn types_without_an_error(text: &str) -> Vec<&str> {
    let rows = text
        .lines()
        .skip_while(|it| !it.ends_with("| The call's own error |"));
    let rows = rows.take_while(|it| it.starts_with('|'));
    let rows = rows.filter(|it| it.ends_with("| None |"));
    rows.filter_map(|it| code(it).next()).collect()
}

/// The cells of a table's row, if `line` is one.
pub(super) fn cells(line: &str) -> Option<Vec<String>> {
    let row = line.strip_prefix('|')?.strip_suffix('|')?;
    let row = row.replace("\\|", "\0");
    let cells = row.split('|').map(|cell| cell.trim().replace('\0', "|"));
    Some(cells.collect())
}

/// `text` cut at each `separator` that's in no brackets.
fn split<'a>(text: &'a str, separator: &str) -> Vec<&'a str> {
    let (mut parts, mut start, mut depth) = (Vec::new(), 0, 0);
    for (at, c) in text.char_indices() {
        match c {
            '(' | '<' | '[' | '{' => depth += 1,
            '>' if text[..at].ends_with('=') => {}
            ')' | '>' | ']' | '}' => depth -= 1,
            _ if depth == 0 && text[at..].starts_with(separator) => {
                parts.push(&text[start..at]);
                start = at + separator.len();
            }
            _ => {}
        }
    }
    parts.push(&text[start..]);
    parts
}

/// What `T? find(test)`, `List.range(number from, number to)`, `number length` or `take(n)` says. `None`
/// for what's neither a function nor a fact: an operator, an element, a declaration.
pub(super) fn read(code: &str) -> Option<Entry> {
    let (head, params) = match code.split_once('(') {
        Some((head, params)) => (head, Some(params.strip_suffix(')')?)),
        None => (code, None),
    };
    let (returns, name) = match split(head, " ")[..] {
        [name] => (None, name),
        [ty, name] => (Some(ty.to_owned()), name),
        _ => return None,
    };
    let (name, type_args) = name.split_once('<').unwrap_or((name, ""));
    let (owner, name) = name.rsplit_once('.').unwrap_or(("", name));
    let is_name = |it: &str| it.chars().all(char::is_alphanumeric);
    if name.is_empty() || !is_name(name) || !is_name(owner) {
        return None;
    }
    let mut params: Option<Vec<Param>> = params.map(|params| {
        let params = split(params, ", ").into_iter();
        params.filter(|it| !it.is_empty()).map(read_param).collect()
    });
    // `max(a, b, …)`, `Set(T items…)`. A `…` alone stands for the parameters of the function in front.
    let many = |params: &mut Vec<Param>| {
        let is_alone = params.len() == 1;
        let mut many =
            params.pop_if(|it| it.name.ends_with('…') && !(is_alone && it.name == "…"))?;
        if many.name != "…" {
            many.name.pop();
        }
        Some(many)
    };
    let takes_many = params.as_mut().and_then(many);
    Some(Entry {
        owner: owner.to_owned(),
        name: name.to_owned(),
        type_args: type_args.trim_end_matches('>').to_owned(),
        returns,
        params,
        takes_many,
        ..Entry::default()
    })
}

/// `Type name`, `name: Type = default`, `name:`, or the name alone.
fn read_param(text: &str) -> Param {
    let (written, default) = match text.split_once(" = ") {
        Some((written, default)) => (written, Some(default_value(default))),
        None => (text, None),
    };
    let (ty, name) = match written.split_once(':') {
        Some((name, ty)) => (ty.trim(), name),
        None => written.rsplit_once(' ').unwrap_or(("", written)),
    };
    // `until: ((T value) => boolean)? = null` names what the callback takes, and `((T) => boolean)?` as code has no
    // place for the name.
    let nullable = ty.strip_prefix("((").and_then(|it| it.split_once(") => "));
    let nullable = nullable.map(|(takes, gives)| {
        let takes = split(takes, ", ").into_iter();
        let takes: Vec<&str> = takes
            .filter_map(|it| split(it, " ").first().copied())
            .collect();
        format!("(({}) => {gives}", takes.join(", "))
    });
    let ty = nullable.as_deref().unwrap_or(ty);
    Param {
        name: name.to_owned(),
        ty: (!["", "…"].contains(&ty)).then(|| ty.to_owned()),
        default,
        takes_the_position: false,
    }
}
