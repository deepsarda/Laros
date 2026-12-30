//! The library files (`src/std_lib/files/*.lr`) against the spec that they write down. Type checking
//! believes every word of them, so each is compared with the chapters of the API reference that it names
//! in its comments, and with the names table, both ways and from `docs/design.md` itself.
//!
//! A new file needs nothing here but a comment that names its chapters: `<!-- 1.12 `Regex` -->`. The tables
//! leave some types out, like the one of `test` in `T? find(test)`. Those fit whatever is declared, and
//! `cargo test each_library_file -- --nocapture` lists them, to be read beside their chapter.

mod chapters;
mod declared;
mod entry;
mod facts;
mod marks;
mod names_of_other_languages;
mod options_and_fields;
mod types;
mod what_each_type_can_do;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use laros_hir::{LibraryFile, LibraryOwner, Signature, StdId, StdKind, StdSource, StdStatus};
use laros_syntax::{parse_file, validate};

use crate::fp;
use crate::std_names_table::{Row, names_table, spec};
use declared::owner;
use entry::Entry;

/// The rows that say in words, and not with a type, which lists or which first arguments they're for: the
/// row, the types of the items or of the argument, and the words.
const SAID_IN_WORDS: &[(&str, &[&str], &str)] = &[
    (
        "1.4 `T sum()`",
        &["number", "Duration", "Size", "Percent", "Money<C>"],
        "On numbers, a unit or a `Money<C>` of one known currency: the total. Empty gives `0`, `0s`, `0B`, `0pct`",
    ),
    (
        "1.4 `string join(string separator)`",
        &["string", "number"],
        "On strings or numbers",
    ),
    (
        "3.1 `math.abs(x)`",
        NUMBER_OR_UNIT,
        "Absolute value and sign, of a number or a unit value",
    ),
    (
        "3.1 `math.sign(x)`",
        NUMBER_OR_UNIT,
        "Absolute value and sign, of a number or a unit value",
    ),
    (
        "3.4 `string format.date(value, style: DateStyle = Medium)`",
        &["PlainDate", "PlainDateTime", "ZonedDateTime"],
        "The date of a `PlainDate`, `PlainDateTime` or `ZonedDateTime`",
    ),
    (
        "3.4 `string format.time(value, style: TimeStyle = Short, zone: boolean = false)`",
        &["PlainTime", "PlainDateTime", "ZonedDateTime"],
        "The time of a `PlainTime`, `PlainDateTime` or `ZonedDateTime`",
    ),
    (
        "3.4 `string format.dateTime(value, date: DateStyle = Medium, time: TimeStyle = Short, zone: boolean = false)`",
        &["PlainDateTime", "ZonedDateTime"],
        "Both, of a `PlainDateTime` or `ZonedDateTime`",
    ),
];

/// A number, and the four unit types (Language specification → Types → Unit types).
const NUMBER_OR_UNIT: &[&str] = &["number", "Duration", "Size", "Percent", "Rate"];

/// The functions called by their name alone that `everywhere.lr` doesn't declare: their types follow from the code
/// they're given or stand in (10.1, 11.1, 10.3). `options_and_fields` compares the first two.
const NOT_DECLARED: [&str; 4] = ["action", "formFor", "send", "report"];

/// What these give depends on the body they stand in, so the checker knows them without a declaration (9.3, 1.15).
const WITHOUT_A_SIGNATURE: [&str; 3] = ["Async.all", "Async.settled", "Link.here"];

const FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/std_lib/files");

/// A library file with its text.
struct Source {
    file: &'static LibraryFile,
    /// `List.lr`
    name: &'static str,
    text: String,
}

/// The files that a chapter describes: all but three, which the document has in tables of another kind.
/// `options_and_fields` compares `Task.lr` and `head.lr`, and `doc_examples` of `laros-db` compares `attributes.lr`.
fn sources() -> impl Iterator<Item = Source> {
    let others = [
        LibraryOwner::Attributes,
        LibraryOwner::Declaration("Task"),
        LibraryOwner::Head,
    ];
    all_sources().filter(move |it| !others.contains(&it.file.owner()))
}

fn all_sources() -> impl Iterator<Item = Source> {
    LibraryFile::all().map(|file| {
        let path = file.items().items[0].key.file.as_str();
        let name = path.strip_prefix(".laros/std/").expect("a library file");
        let text = fs::read_to_string(format!("{FOLDER}/{name}")).expect("a file of the folder");
        Source { file, name, text }
    })
}

impl Source {
    /// Whether it's one of several types, which can have no functions.
    fn is_without_functions(&self) -> bool {
        matches!(self.file.owner(), LibraryOwner::Types(_))
    }

    /// The chapters that its comments name, like `1.4`.
    fn chapters(&self) -> BTreeSet<&str> {
        let comments = self.text.split("<!--").skip(1);
        let comments = comments.filter_map(|it| it.split("-->").next());
        let numbers = comments.flat_map(|it| it.split(|c: char| !c.is_ascii_digit() && c != '.'));
        let numbers = numbers.map(|it| it.trim_matches('.'));
        let chapters: BTreeSet<&str> = numbers.filter(|it| it.contains('.')).collect();
        assert!(
            !chapters.is_empty(),
            "no comment in {} names its chapter",
            self.name
        );
        chapters
    }

    fn text_of_its_chapters(&self, reference: &str) -> String {
        let numbers = self.chapters().into_iter();
        numbers.map(|it| chapters::chapter(reference, it)).collect()
    }

    /// What its chapters say of its functions and facts.
    fn said(&self, reference: &str) -> Vec<Entry> {
        let owner = owner(self.file);
        let mut said = Vec::new();
        for entry in self
            .chapters()
            .iter()
            .flat_map(|it| chapters::entries(reference, it))
        {
            let mut in_words = SAID_IN_WORDS.iter();
            if let Some((_, types, words)) = in_words.find(|(row, ..)| *row == entry.row) {
                assert!(
                    reference.contains(words),
                    "the spec no longer says: {words}"
                );
                said.extend(types.iter().map(|ty| entry.clone().for_type(ty)));
            } else if entry.owner == "Comparable"
                && matches!(self.file.owner(), LibraryOwner::Std(_))
            {
                // `.compare(Self other)`, of every type that's `Comparable` (1.7).
                said.push(Entry {
                    owner: owner.to_owned(),
                    receiver: Some(owner.to_owned()),
                    ..entry.with_type("Self", owner)
                });
            } else {
                said.push(entry);
            }
        }
        let owners = declared::owners(self.file);
        said.retain(|entry| {
            let name = format!("{}.{}", entry.owner, entry.name);
            let has_a_signature = !WITHOUT_A_SIGNATURE.contains(&name.as_str());
            has_a_signature && owners.contains(&entry.owner.as_str())
        });
        let text = self.text_of_its_chapters(reference);
        for ty in chapters::types_without_an_error(&text) {
            // The types that the row leaves out are those of the table, and `r.json<T>()` has its own beside it.
            let calls = said
                .iter()
                .filter(|it| it.type_args == "T" && it.returns.is_none());
            let for_it = calls.map(|it| Entry {
                asks: Some(format!("T is {ty}")),
                ..it.clone()
            });
            said.extend(for_it.collect::<Vec<_>>());
        }
        said
    }
}

/// Compares what `source` declares with what its chapters say: what's wrong, and the declarations with a type
/// that the tables leave out. (A fact that no row of functions has is compared in `facts`.)
fn compare_with_its_chapters(source: &Source, reference: &str) -> (Vec<String>, Vec<String>) {
    let (mut wrong, mut open) = (Vec::new(), Vec::new());
    let (name, said) = (source.name, source.said(reference));
    let declared = declared::entries(source.file);
    for entry in &said {
        let fitting: Vec<&Entry> = declared.iter().filter(|it| entry.fits(it)).collect();
        match fitting[..] {
            [it] if entry.is_open() => open.push(format!("{name}: {} is {it}", entry.row)),
            [_] => {}
            _ => wrong.push(format!(
                "{name}: {} declarations are `{entry}`, for {}",
                fitting.len(),
                entry.row
            )),
        }
    }
    let is_no_fact = |it: &&Entry| it.params.is_some() || it.receiver.is_none();
    let extra = declared.iter().filter(is_no_fact);
    let extra = extra.filter(|it| !said.iter().any(|entry| entry.fits(it)));
    wrong.extend(extra.map(|it| format!("{name}: no row of its chapters says `{it}`")));
    (wrong, open)
}

#[test]
fn each_library_file_declares_what_its_chapters_say_and_nothing_else() {
    let (_, reference) = names_table(spec());
    let compared = sources().filter(|it| !it.is_without_functions());
    let compared = compared.map(|it| compare_with_its_chapters(&it, reference));
    let (wrong, open): (Vec<_>, Vec<_>) = compared.unzip();
    assert!(wrong.concat().is_empty(), "{}", wrong.concat().join("\n"));
    println!("{}", open.concat().join("\n"));
}

/// The names of the functions of `file`, those that update, and its constants.
fn names_of_functions(file: &LibraryFile) -> impl Iterator<Item = String> {
    let functions = declared::functions(file).map(|it| declared::function(file, it));
    let all = functions.chain(declared::constants(file));
    all.flat_map(|it| it.updates.into_iter().chain([it.name]))
}

/// The names of all that `file` declares: its functions, its constants and its facts.
fn names_declared(file: &LibraryFile) -> BTreeSet<String> {
    let mut names: BTreeSet<String> = names_of_functions(file).collect();
    let types = file.items().items.iter();
    let records = types.filter(|it| matches!(it.signature, Signature::Record(_)));
    let facts = records.flat_map(|it| declared::fields(file, it));
    names.extend(facts.map(|it| it.name));
    names
}

/// What the rows of the names table have before the dot for the members of `file`: its type, or what they call
/// a value whose type code can't write or gives a name of its own.
fn before_the_dot(file: &LibraryFile) -> Vec<&'static str> {
    match owner(file) {
        "BoundaryContext" => vec!["ctx"],
        "Collection" => vec!["content.<Collection>", "entry"],
        "Cookie" | "Counter" | "Gauge" | "Histogram" => vec!["name"],
        "Draft" => vec!["d"],
        "Field" => vec!["form.<field>"],
        "Form" => vec!["form"],
        "http" => vec!["http", "http.browser"],
        "Request" => vec!["req"],
        "Run" => vec!["run"],
        "T" => vec!["value"],
        "Timer" => vec!["timer"],
        owner => vec![owner],
    }
}

/// The table has no row for a fact of some types, and the chapters are right (its note).
#[test]
fn each_member_in_the_names_table_is_declared_and_each_function_declared_has_its_row() {
    let (table, _) = names_table(spec());
    let mut wrong = Vec::new();
    // `name.set` is a cookie's and a gauge's, so what's declared is put together first.
    let mut declared: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    for Source { file, .. } in sources().filter(|it| !it.is_without_functions()) {
        let owners = before_the_dot(file);
        for owner in &owners {
            let names = declared.entry(owner).or_default();
            names.extend(names_declared(file));
        }
        for name in names_of_functions(file) {
            // A member of every `T?`, `compare`, and what's called by its name alone have no type in their row,
            // and `T.parse` has the `T` for all.
            let of_the_type = owners.iter().chain([&"T"]);
            let of_the_type = of_the_type.map(|it| format!("{it}.{name}"));
            let full: Vec<String> = of_the_type.collect();
            let is_it = |row: &Row| row.name == name || full.iter().any(|it| it == row.name);
            // `render` has its chapter alone (`std_names_table`).
            let id = StdId::of(&name, StdKind::Api).filter(|_| owner(file).is_empty());
            let is_in_a_chapter = id.is_some_and(|id| id.source() == StdSource::Chapter);
            if !is_in_a_chapter && !table.iter().any(is_it) {
                wrong.push(format!("{} has no row", full[0]));
            }
        }
    }
    let kinds = ["api", "field", "member"];
    let members = table.iter().filter(|it| {
        let is_a_member = kinds.iter().any(|kind| it.kind.starts_with(kind));
        is_a_member && it.status != "later"
    });
    for row in members {
        let Some((owner, name)) = row.name.rsplit_once('.') else {
            continue;
        };
        // `form.<field>` stands for each field of the form's record.
        let names = declared.get(owner).filter(|_| !name.contains('<'));
        let is_listed = WITHOUT_A_SIGNATURE.contains(&row.name);
        if names.is_some_and(|names| names.contains(name) == is_listed) {
            let is_wrong = ["isn't declared", "is declared: take it off its list"];
            wrong.push(format!("{} {}", row.name, is_wrong[usize::from(is_listed)]));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_file_of_several_types_has_no_functions() {
    for source in sources().filter(Source::is_without_functions) {
        let functions = declared::functions(source.file).count();
        assert_eq!(functions, 0, "{}: no type would have them", source.name);
    }
}

#[test]
fn each_function_called_by_its_name_alone_is_declared_or_known_to_be_missing() {
    let everywhere = LibraryFile::of(LibraryOwner::Everywhere).expect("everywhere.lr");
    let mut declared = names_declared(everywhere);
    declared.extend(NOT_DECLARED.map(str::to_owned));
    let functions = StdId::all().filter(|id| {
        let is_a_type = id.name().starts_with(|c: char| c.is_uppercase());
        id.kind() == StdKind::Api && id.status() == StdStatus::V1 && !is_a_type
    });
    let functions: BTreeSet<String> = functions.map(|id| id.name().to_owned()).collect();
    assert_eq!(declared, functions);
}

/// "A way around a check takes a reason", which `laros inspect` lists or a log has (API reference → The rules every API
/// follows, rule 10). So no reason takes personal data, and in a library file that's a `@plain` in front of it.
#[test]
fn each_reason_takes_no_personal_data() {
    let (mut with_a_reason, mut plain) = (Vec::new(), Vec::new());
    for Source { file, name, .. } in sources() {
        for function in declared::functions(file) {
            let Entry {
                name: called,
                params,
                ..
            } = declared::function(file, function);
            let params = params.into_iter().flatten();
            let reasons = params.filter(|param| param.name == "reason");
            with_a_reason.extend(reasons.map(|_| format!("{name}: {called}")));
            if function
                .marks
                .plain_params
                .iter()
                .any(|it| it.as_str() == "reason")
            {
                plain.push(format!("{name}: {called}"));
            }
        }
    }
    assert_eq!(plain, with_a_reason);
    let known = "nullable.lr: orBug".to_owned();
    assert!(plain.contains(&known), "the reasons are found: {plain:?}");
}

#[test]
fn every_library_file_of_the_folder_is_read_and_has_no_error() {
    let folder = fs::read_dir(FOLDER).expect("the folder");
    let folder = folder.map(|it| it.expect("a file").file_name().into_string());
    let folder: BTreeSet<String> = folder.map(|it| it.expect("a name")).collect();
    let mut read: Vec<&str> = all_sources().map(|it| it.name).collect();
    read.sort_unstable();
    assert_eq!(read, Vec::from_iter(&folder), "each once");

    for Source { file, name, text } in all_sources() {
        let path = fp(&format!(".laros/std/{name}"));
        let found = [LibraryFile::at(&path), LibraryFile::of(file.owner())];
        let is_found = found
            .iter()
            .all(|it| it.is_some_and(|it| std::ptr::eq(it, file)));
        assert!(is_found, "{name} by its path and by its owner");

        let parsed = parse_file(&path, text.as_str());
        assert_eq!(parsed.syntax().text().to_string(), text);
        assert_eq!(parsed.errors(), [], "{name}");
        assert_eq!(validate(&path, &parsed.syntax()), [], "{name}");
        for item in file.items().all_items() {
            let (body, names) = file.signature(&item.key).expect("its signature body");
            assert_eq!(body.diagnostics, [], "{:?}", item.key);
            assert_eq!(names.diagnostics, [], "{:?}", item.key);
            assert_eq!(names.missing, [], "{:?}", item.key);
        }
    }
    let of_a_project = LibraryFile::at(&fp("lib/List.lr"));
    let of_no_type = LibraryFile::at(&fp(".laros/std/Lists.lr"));
    assert!(of_a_project.is_none() && of_no_type.is_none());
}

/// The rules of `library.rs`: a function whose first parameter is a `Map` is called on one, and any other on
/// the name `Map`; the record's fields are the facts; `@updates` has the name that changes a `mut`.
#[test]
fn the_functions_of_map_are_called_on_one_or_on_its_name_and_three_have_one_that_updates() {
    let map = StdId::of("Map", StdKind::Type).expect("Map");
    let file = LibraryFile::of(LibraryOwner::Std(map)).expect("Map.lr");
    let entries = declared::entries(file);
    let entries: Vec<String> = entries.iter().map(ToString::to_string).collect();
    assert_eq!(
        entries,
        [
            "number length on a Map<K, V>",
            "boolean isEmpty on a Map<K, V>",
            "List<K> keys on a Map<K, V>",
            "List<V> values on a Map<K, V>",
            "List<MapEntry<K, V>> entries on a Map<K, V>",
            "Map<K, V> with(K key, V value) on a Map<K, V>, updating as set",
            "Map<K, V> removed(K key) on a Map<K, V>, updating as remove",
            "Map<K, V> updated(K key, (V? old) => V f) on a Map<K, V>, updating as update",
            "V? get(K key) on a Map<K, V>",
            "boolean has(K key) on a Map<K, V>",
            "Map<K, V> filter((MapEntry<K, V> entry) => boolean test) on a Map<K, V>",
            "Map<K, U> mapValues((V value) => U f) on a Map<K, V>",
            "void forEach((MapEntry<K, V> entry) => void f) on a Map<K, V>",
            "Map<K, V> from(List<MapEntry<K, V>> entries)",
        ]
    );
}
