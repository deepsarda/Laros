//! The records, unions and interfaces of the library against the spec: those that it writes as code, the
//! cases of each union against their rows in the names table, and which types have a declaration.

use std::collections::BTreeSet;

use laros_hir::{Item, ItemKind, LibraryFile, Signature, StdId, StdKind, StdSource, StdStatus};
use laros_syntax::ast::{self, AstNode};
use laros_syntax::parse_file;

use super::declared::owner;
use super::{Source, chapters, sources};
use crate::fp;
use crate::std_names_table::{Row, names_table, spec};

/// The types that an example in the API reference declares, which are none of the library's.
const EXAMPLES: [&str; 7] = [
    "Account",
    "CheckoutLabels",
    "GetError",
    "OrderError",
    "RateError",
    "RemoveTodo",
    "SignupError",
];

/// A type's name and its declaration, word by word: without the white space and comments, the `;` between
/// two fields, and the `|` before the first case.
type Written = (String, String);

/// The types that `text` declares.
pub(super) fn written(text: &str) -> Vec<Written> {
    let root = parse_file(&fp("lib/a.lr"), text).syntax();
    let mut all = Vec::new();
    for item in root.children().filter_map(ast::Item::cast) {
        let is_a_type = matches!(
            item,
            ast::Item::RecordDecl(_) | ast::Item::UnionDecl(_) | ast::Item::InterfaceDecl(_)
        );
        let tokens = item.syntax().descendants_with_tokens();
        let tokens = tokens.filter_map(|it| it.into_token());
        let tokens = tokens.filter(|it| !it.kind().is_trivia() && it.text() != ";");
        let words: Vec<String> = tokens.map(|it| it.text().to_owned()).collect();
        if is_a_type && words.len() > 1 && words[1].starts_with(char::is_alphabetic) {
            all.push((words[1].clone(), words.join(" ").replace("= | ", "= ")));
        }
    }
    all
}

/// The declarations that `text` writes in a line, like `union Freshness = Fresh | Stale`, and not in a block
/// of code. One with a `…` leaves something out.
pub(super) fn in_lines(text: &str) -> Vec<Written> {
    let mut all = Vec::new();
    for (at, part) in text.split("\n```").enumerate() {
        // Each second part is a block, and starts with its language.
        for line in part.lines().filter(|_| at % 2 == 0) {
            let line = line.replace("\\|", "|");
            let whole = chapters::code(&line).filter(|it| !it.contains('…'));
            all.extend(whole.flat_map(written));
        }
    }
    all
}

/// The records, unions and interfaces of these files. The facts of a type that's no record have no name.
fn declared() -> impl Iterator<Item = (&'static LibraryFile, &'static Item)> {
    sources().flat_map(|Source { file, .. }| {
        let types = file.items().items.iter();
        let types = types.filter(|it| it.kind().is_type() || it.kind() == ItemKind::Interface);
        types.map(move |item| (file, item))
    })
}

#[test]
fn each_type_that_the_spec_writes_as_code_is_declared_the_same_in_a_library_file() {
    let (_, chapters) = names_table(spec());
    let start = chapters.find("\n# API reference\n").expect("its start");
    let files: Vec<Written> = sources().flat_map(|it| written(&it.text)).collect();
    let file_of = |name: &str| files.iter().find(|(it, _)| it == name);

    let mut wrong = Vec::new();
    for (name, said) in in_lines(chapters) {
        if let Some((_, code)) = file_of(&name).filter(|(_, code)| *code != said) {
            wrong.push(format!("the spec: {said}\n the file: {code}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));

    let said = in_lines(&chapters[start..]).into_iter();
    let unknown: BTreeSet<String> = said
        .map(|(name, _)| name)
        .filter(|it| file_of(it).is_none())
        .collect();
    assert_eq!(
        Vec::from_iter(&unknown),
        EXAMPLES,
        "each of the others is a type that a library file has to declare"
    );
}

/// The type whose case or value a row is, like `Weekday`, and the case's name.
fn case_of<'a>(row: &Row<'a>) -> Option<(&'a str, &'a str)> {
    if row.kind == "state" {
        return row.name.split_once('.');
    }
    let of = ["case of `", "value of `"];
    let of = of.iter().find_map(|it| row.kind.strip_prefix(it))?;
    let of = of.strip_suffix('`')?;
    Some((of, row.name.rsplit('.').next()?))
}

/// Whether a line of `text` names all `cases`, and in this order: "`style:` `Short`, `Medium`, `Long`, `Full`".
fn are_in_this_order(cases: &[&str], text: &str) -> bool {
    text.lines().any(|line| {
        let mut said = Vec::new();
        for code in chapters::code(line) {
            let end = code.find(|c: char| !c.is_alphanumeric());
            let name = &code[..end.unwrap_or(code.len())];
            if cases.contains(&name) && !said.contains(&name) {
                said.push(name);
            }
        }
        said == cases
    })
}

/// The table is sorted by name, so the order of the cases is compared with the chapters.
#[test]
fn each_union_has_the_cases_that_the_names_table_gives_it_and_in_the_order_of_its_chapter() {
    let (table, reference) = names_table(spec());
    let rows: Vec<(&str, &str)> = table.iter().filter_map(case_of).collect();
    let as_code: Vec<Written> = in_lines(reference);
    let (mut wrong, mut unions) = (Vec::new(), BTreeSet::new());
    for source in sources() {
        let text = source.text_of_its_chapters(reference);
        for item in &source.file.items().items {
            let Signature::Union(union) = &item.signature else {
                continue;
            };
            let name = item.name.as_str();
            unions.insert(name);
            let of = match name {
                // "with the three states of an `Async`" (9.1).
                "Stream" => "Async",
                // "its cases are `RequestError`'s", and a panic, which is a type (Compiler → 11. Type checking).
                "CatchErr" => "RequestError",
                _ => name,
            };
            // The credentials of a destination have only the name of their field.
            let rows = rows.iter().filter(|(it, _)| it.eq_ignore_ascii_case(of));
            let rows: BTreeSet<&str> = rows.map(|(_, case)| *case).collect();
            let cases: Vec<&str> = union.cases().map(AsRef::as_ref).collect();
            if BTreeSet::from_iter(cases.iter().copied()) != rows {
                wrong.push(format!("{name}: {cases:?}, and its rows: {rows:?}"));
            } else if !as_code.iter().any(|it| it.0 == of) && !are_in_this_order(&cases, &text) {
                wrong.push(format!(
                    "{name}: no line of its chapters has this order: {cases:?}"
                ));
            }
        }
    }
    // The cases of `Currency` are the compiler's own (`std_names_table`).
    let of_no_union = rows.iter().filter(|(of, _)| {
        of.starts_with(char::is_uppercase) && *of != "Currency" && !unions.contains(of)
    });
    wrong.extend(of_no_union.map(|(of, case)| format!("no file declares {of}, for {case}")));
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Whether the names table has `name`, so that code can write it.
pub(super) fn is_named(name: &str) -> bool {
    StdId::all().any(|id| id.name() == name)
}

#[test]
fn each_type_has_a_declaration_but_those_of_the_language_and_those_that_ship_later() {
    let mut wrong = Vec::new();
    for id in StdId::all() {
        let name = id.name();
        // `boolean`, `string` and `void` are the language's own, and so are the 165 cases of `Currency`.
        let of_the_language = name.starts_with(char::is_lowercase) || name == "Currency";
        // `Optimistic` only stands before a dot.
        let is_a_type = matches!(id.kind(), StdKind::Type | StdKind::Api)
            && id.source() != StdSource::MemberRows;
        let has_one = is_a_type && !of_the_language && id.status() == StdStatus::V1;
        match LibraryFile::declaration(id) {
            Some(item) if has_one && item.name.as_str() == name => {}
            None if !has_one => {}
            other => wrong.push(format!("{name}: {:?}", other.map(|it| &it.key))),
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));

    let unnamed = declared().filter(|(file, item)| {
        let is_the_facts = file.facts().is_some_and(|facts| facts.key == item.key);
        !is_named(if is_the_facts {
            owner(file)
        } else {
            item.name.as_str()
        })
    });
    let unnamed: BTreeSet<&str> = unnamed.map(|(_, item)| item.name.as_str()).collect();
    assert_eq!(
        Vec::from_iter(unnamed),
        [
            "BrowserHttp",
            "CatchErr",
            "Collection",
            "Cookie",
            "Credentials",
            "DoneFacts",
            "Entry",
            "FailedFacts",
            "FailedRun",
            "Identity",
            "PendingFacts",
            "Session"
        ],
        "the names that no code can write"
    );
}

/// The tag of one without a declaration would take any prop.
#[test]
fn each_built_in_component_has_a_declaration() {
    let of_the_table = StdId::all().filter(|id| id.kind() == StdKind::Component);
    let mut expected: BTreeSet<&str> = of_the_table.map(StdId::name).collect();
    // What the import of an SVG gives, under the name that the import says.
    expected.insert("Drawing");

    let items = LibraryFile::all().flat_map(|file| &file.items().items);
    let components = items.filter(|item| item.kind() == ItemKind::Component);
    let declared: BTreeSet<&str> = components.map(|item| item.name.as_str()).collect();
    assert_eq!(declared, expected);
}
