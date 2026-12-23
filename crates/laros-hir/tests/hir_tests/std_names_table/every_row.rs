//! Every row of the names table, whatever its kind: how code comes to the row's name decides
//! whether the standard library has to hold it. A kind this file doesn't know fails, so a new
//! one can't pass unread, and so does a name that should be there and isn't.

use std::collections::BTreeSet;

use laros_hir::{StdId, StdKind};

use super::{Row, has_word, names_table, spec};

/// How code comes to the names of one kind of row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reached {
    /// Written alone, and looked up: `redirect`, `Duration`, `<Boundary>`. A dotted one is a
    /// member.
    LookedUp,
    /// Found through what's written before its dot, `math.floor`, or through a value, `at`. An
    /// option is one too: `Money.to` is a named argument of a member of `Money`.
    Member,
    /// A case, named with its union: `Weekday.Friday`. The union is looked up.
    Case,
    /// A setting's or an option's value: written bare, `Static`, or as a call, `Bearer(…)`, it
    /// waits for the type the setting has; written as a record literal, `Allow { … }`, it's
    /// looked up as a type.
    Value,
    /// A word the parser reads: `mount`.
    Word,
    /// Never looked up as a name of the scope, with why.
    Never(&'static str),
}

/// How code comes to the names of the kind `kind`. `None`: nobody has said.
fn reached(kind: &str) -> Option<Reached> {
    if kind.starts_with("case of `") {
        return Some(Reached::Case);
    }
    if kind.starts_with("value of `") {
        return Some(Reached::Value);
    }
    Some(match kind {
        "api" | "type" | "component" => Reached::LookedUp,
        "member" | "source" | "state" | "field" | "option" => Reached::Member,
        "member of `List`"
        | "member of `Locator`"
        | "member of `Money`"
        | "member of `WorkerValue`"
        | "field of `FieldError`"
        | "option of `Query`"
        | "option of `Vercel`"
        | "option of `app`"
        | "option of `sumIn, inCurrency`" => Reached::Member,
        "value" => Reached::Value,
        "declaration" => Reached::Word,
        "attribute" => Reached::Never("it follows an `@`, or is written in a tag"),
        "prop" => Reached::Never("it's found through the component or the element"),
        "lint" => Reached::Never("it's read by `@allow(…)` alone"),
        "setting" | "text of `runtimeText`" => {
            Reached::Never("it stands before its `:` or `{` in the config")
        }
        "property" => Reached::Never("a `Custom` server's module has it, in JavaScript"),
        "command" | "option of `laros check`" | "option of `laros inspect`" => {
            Reached::Never("it's typed in a terminal")
        }
        "file" => Reached::Never("it's a file's name"),
        "metric" => Reached::Never("it's a name in what a server measures"),
        "wire" | "wire of `laros-revisions`" => {
            Reached::Never("it's in a request, a response or a URL")
        }
        _ => return None,
    })
}

/// The names before a dot that no row gives and the standard library doesn't hold: what the
/// chapter's own example calls the value a member is found on.
const VALUES_OF_THE_EXAMPLES: &[(&str, &str)] = &[
    (
        "T",
        "the type argument of a function with a `T is TextForm` (1.8)",
    ),
    ("ctx", "what a `@catch (error, ctx)` binds (14.2)"),
    ("d", "a draft (11.3)"),
    ("entry", "an entry of a collection (3.9)"),
    ("fn", "a function marked `@queue` (5.5)"),
    ("form", "a form (11.1)"),
    ("prompt", "what an `InstallState.Ready` carries (15.6)"),
    ("req", "a raw route's `Request` (5.4)"),
    ("timer", "a timer (12.4)"),
];

/// The names written alone that the table gives as `api`, `type` or `component`, and that the
/// standard library leaves out on purpose, each with why.
const LEFT_OUT: &[(&str, &str)] = &[
    // HTML elements the markup writes as they are, and the placeholder of 12.2.
    ("<a>", "an HTML element (13.1)"),
    ("<body>", "an HTML element (13.2)"),
    ("<form>", "an HTML element (11.1)"),
    ("<slot>", "an HTML element (14.1)"),
    ("<Name>", "a placeholder for a component's own name (12.2)"),
    // Keywords and contextual keywords, which the parser reads.
    ("after", "a keyword (12.1)"),
    ("every", "a keyword (12.1)"),
    ("everyFrame", "a keyword (12.1)"),
    ("notFound", "a keyword (2.3)"),
    ("nothing", "a keyword (14.1)"),
    ("raise", "a keyword (2.6)"),
    // Words of a `style` block.
    ("import", "a style block's `@import` (14.5)"),
    ("var", "a style block's `var(…)` (14.5)"),
    // Config settings, read from `app.config.lr`.
    ("app", "a config setting (15.6)"),
    ("offline", "a config setting (15.2)"),
    // Members and bindings, which type checking resolves on their value.
    ("cancel", "an action's member (10.2)"),
    ("for", "an action's member (10.2)"),
    ("run", "an action's member (10.2)"),
    ("status", "an action's member (10.2)"),
    ("task", "an action's member (10.1)"),
    ("discard", "an outbox entry's member (10.7)"),
    ("reports", "a stream's member (10.3)"),
    ("debounce", "a read's option (9.2)"),
    ("keepLast", "a read's option (9.2)"),
    ("poll", "a read's option (9.2)"),
    ("refresh", "a read's member (9.2)"),
    ("retry", "a read's member (9.2)"),
    ("optimistic", "a form's member (11.1)"),
    ("orUnavailable", "a member of `Result` (2.4)"),
    ("children", "a component's markup parameter (14.1)"),
    ("field", "a binding (14.4)"),
    ("key", "a binding (14.4)"),
    ("value", "a binding (14.4)"),
    ("popover", "an attribute (14.4)"),
    ("popovertarget", "an attribute (14.4)"),
    ("aria-busy", "an attribute (14.4)"),
    ("data-laros-failed", "an attribute (14.4)"),
    ("data-outdated", "an attribute (14.4)"),
    ("data-theme", "an attribute (14.4)"),
    ("data-waiting", "an attribute (14.4)"),
    ("class:", "a binding's prefix (14.4)"),
    ("style:", "a binding's prefix (14.4)"),
    ("on:", "a binding's prefix (12.1)"),
    ("getByAltText", "a `Screen` member (19.2)"),
    ("getByLabel", "a `Screen` member (19.2)"),
    ("getByPlaceholder", "a `Screen` member (19.2)"),
    ("getByRole", "a `Screen` member (19.2)"),
    ("getByTestId", "a `Screen` member (19.2)"),
    ("getByText", "a `Screen` member (19.2)"),
    ("getByTitle", "a `Screen` member (19.2)"),
    // Union cases, which wait for type checking.
    ("Done", "a case of `Async` (19.1)"),
    ("Failed", "a case of `Async` (19.1)"),
    ("Pending", "a case of `Async` (19.1)"),
    ("Invalid", "a case of an endpoint's errors (2.1)"),
    ("Unlisted", "a case of a package's errors (7.3)"),
    // Not code: a command's flag and a file the build writes.
    ("--json", "a command's flag (20.3)"),
    ("llms.txt", "a file the build writes (20.2)"),
];

/// Every word of the two lists in Language specification → Lexical structure → Keywords.
fn keywords(spec: &str) -> BTreeSet<&str> {
    let section = |heading: &str| -> &str {
        let start = spec.find(heading).unwrap_or_else(|| panic!("no{heading}"));
        let rest = &spec[start + 1..];
        &rest[..rest.find("\n#").expect("a heading after it")]
    };
    let reserved = section("\n#### Reserved keywords\n")
        .split('"')
        .skip(1)
        .step_by(2);
    let contextual = section("\n#### Contextual keywords\n")
        .lines()
        .filter(|line| line.starts_with("| `"))
        .flat_map(|line| {
            let words = line[2..].split(" | ").next().expect("a first cell");
            words.split('`').skip(1).step_by(2)
        });
    reserved.chain(contextual).collect()
}

/// Whether a chapter writes `name` as a setting's or a field's record literal: `tiles: Allow {`.
fn is_a_record_literal(chapters: &str, name: &str) -> bool {
    chapters.contains(&format!(": {name} {{"))
}

/// Whether `name` is written like a type or a case, `Allow`, which code would look up.
fn is_capitalized(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_uppercase())
        && name.contains(|c: char| c.is_ascii_lowercase())
        && name.chars().all(|c| c.is_ascii_alphanumeric())
}

/// What's wrong with `row`'s name, or `None` when the standard library holds what code looks up
/// to come to it, and nothing that it doesn't.
fn mistake(row: &Row, rows: &[Row], chapters: &str, keywords: &BTreeSet<&str>) -> Option<String> {
    let std = |name: &str| StdId::all().any(|id| id.name() == name);
    let std_type = |name: &str| StdId::of(name, StdKind::Type).is_some();
    // `HttpError`'s row says `api`: its cases are what you write.
    let std_union = |name: &str| std_type(name) || StdId::of(name, StdKind::Api).is_some();
    let left_out = |name: &str| LEFT_OUT.iter().any(|(n, _)| *n == name);
    let Some(reached) = reached(row.kind) else {
        return Some(String::from("nobody has said how code comes to this kind"));
    };
    let through = |head: &str| {
        let known = std(head)
            || rows.iter().any(|row| row.name == head)
            || VALUES_OF_THE_EXAMPLES.iter().any(|(n, _)| *n == head);
        (!known).then(|| format!("nothing says what `{head}` is"))
    };
    // `<Boundary>.show`: the element before the dot is the component of that name.
    let written = row.name.replace(['<', '>'], "");
    let head = (!left_out(row.name))
        .then(|| written.split_once('.'))
        .flatten()
        .map(|(head, _)| head);
    match reached {
        Reached::LookedUp => match head {
            Some(head) => through(head),
            None => (!std(row.bare()) && !left_out(row.name))
                .then(|| String::from("the standard library doesn't hold it")),
        },
        Reached::Member => head.and_then(through),
        Reached::Case => {
            let union = &row.kind["case of `".len()..row.kind.len() - 1];
            if head != Some(union) {
                return Some(format!("it isn't written `{union}.…`"));
            }
            (!std_union(union)).then(|| format!("the standard library doesn't hold `{union}`"))
        }
        Reached::Value => match (is_a_record_literal(chapters, row.name), std(row.name)) {
            (true, _) if !std_type(row.name) => Some(String::from(
                "it's written as a record literal, and isn't a type of the standard library",
            )),
            (false, true) => Some(String::from(
                "it's never written as a record literal, and is in the standard library",
            )),
            (true | false, _) => None,
        },
        Reached::Word => {
            let words = || row.name.split(' ');
            let read = words().all(|word| keywords.contains(word));
            (!read && !std(row.name))
                .then(|| String::from("it's no keyword, and the standard library doesn't hold it"))
        }
        Reached::Never(why) => {
            is_capitalized(row.name).then(|| format!("it's written like a type, and {why}"))
        }
    }
}

#[test]
fn every_row_is_a_name_the_standard_library_holds_or_one_code_comes_to_another_way() {
    let spec = spec();
    let (rows, chapters) = names_table(&spec);
    let keywords = keywords(&spec);
    assert!(keywords.contains("Self") && keywords.contains("everyFrame"));
    let mistakes: Vec<String> = rows
        .iter()
        .filter_map(|row| {
            let said = mistake(row, &rows, chapters, &keywords)?;
            Some(format!(
                "{} ({}, {}): {said}",
                row.name, row.kind, row.defined_in
            ))
        })
        .collect();
    assert_eq!(mistakes, Vec::<String>::new());
}

/// An exception that stopped being one would hide the next mistake at its name.
#[test]
fn every_exception_is_still_one() {
    let spec = spec();
    let (rows, chapters) = names_table(&spec);
    let std: BTreeSet<&str> = StdId::all().map(StdId::name).collect();
    for (name, why) in LEFT_OUT {
        assert!(
            rows.iter()
                .any(|row| row.name == *name && reached(row.kind) == Some(Reached::LookedUp)),
            "`{name}` ({why}) has no row any more"
        );
        assert!(
            !std.contains(name),
            "`{name}` ({why}) is in the table after all"
        );
    }
    for (name, why) in VALUES_OF_THE_EXAMPLES {
        let prefix = format!("{name}.");
        assert!(
            rows.iter().any(|row| row.name.starts_with(&prefix)),
            "no row names a member of `{name}`, {why}"
        );
        assert!(has_word(chapters, name), "no chapter names `{name}`");
        assert!(
            !std.contains(name) && !rows.iter().any(|row| row.name == *name),
            "`{name}`, {why}, has a row or an entry of its own"
        );
    }
}
