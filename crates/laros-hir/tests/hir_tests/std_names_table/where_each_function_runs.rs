//! Where each function of the library runs, against the columns "Runs" and "In a worker" of the names table. A
//! function takes over the row of its whole type, like `List`, without anybody saying so. So a new one of a type whose
//! functions don't all run in the same places shows up here.

use std::collections::BTreeMap;

use laros_base::Name;
use laros_hir::{
    Ambient, ContextOp, DataForm, LibraryFile, LibraryFunction, LibraryOwner, Place, PlaceSet,
    Runs, StdId, StdKind, StdStatus, StdVisibility, TypeRef,
};

use super::{Row, names_table, spec};

/// What the chapters' examples call a value of a type, in front of the dot. The names table has the names of its
/// functions so: `d.discard`, of a draft.
const EXAMPLES: &[(&str, &str)] = &[
    ("BoundaryContext", "ctx"),
    ("BrowserHttp", "http.browser"),
    ("Collection", "content.<Collection>"),
    ("Cookie", "name"),
    ("Draft", "d"),
    ("Form", "form"),
    ("InstallPrompt", "prompt"),
    ("Request", "req"),
    ("Run", "run"),
    ("Timer", "timer"),
    ("any", "value"),
];

/// The places that a row names. The build runs what a server runs: the pages that it makes ahead have the same reads.
fn places(row: &Row) -> PlaceSet {
    const SERVER: PlaceSet = PlaceSet::of(&[Place::Build, Place::Server]);
    let places = match row.runs {
        "both" => SERVER.or(PlaceSet::of(&[Place::BrowserPage])),
        "server" => SERVER,
        "browser" => PlaceSet::of(&[Place::BrowserPage]),
        "worker" | "tooling" => PlaceSet::NONE,
        other => panic!("`{}` runs in `{other}`?", row.name),
    };
    match row.in_a_worker {
        "yes" => places.or(PlaceSet::of(&[Place::BrowserWorker])),
        "no" => places,
        other => panic!("`{}` runs in a worker: `{other}`?", row.name),
    }
}

/// The row that says where `name` of `owner` runs: its own, the one it shares with other types, or that of the type.
fn row_of<'a>(rows: &'a [Row<'a>], owner: &str, name: &str) -> Option<&'a Row<'a>> {
    let example = EXAMPLES.iter().find(|(of, _)| *of == owner);
    let example = example.map_or(owner, |(_, value)| value);
    let written = [
        format!("{owner}.{name}"),
        format!("{example}.{name}"),
        name.to_owned(),
        owner.to_owned(),
        example.to_owned(),
    ];
    let is_code = |row: &&Row| {
        let kinds = ["api", "member", "source", "type"];
        kinds.iter().any(|kind| row.kind.starts_with(kind)) || row.name == "untrack"
    };
    written.iter().find_map(|wanted| {
        let mut rows = rows.iter().filter(is_code);
        rows.find(|row| row.bare() == wanted)
    })
}

/// What stands before the dot of a call: the name of the module or the type, or of the type of the value. `Identity` and
/// `Session` are the types of modules, which code can't name.
fn owner_of(file: &LibraryFile, function: &LibraryFunction) -> String {
    let owner = match file.owner() {
        LibraryOwner::Std(id) => id.name(),
        LibraryOwner::Declaration(name) | LibraryOwner::Types(name) => name,
        LibraryOwner::Nullable => "nullable",
        LibraryOwner::AnyValue => "any",
        LibraryOwner::Everywhere => "",
        LibraryOwner::Attributes | LibraryOwner::Head => unreachable!("nobody calls them"),
    };
    let value = function.on_a_value.then(|| {
        let (body, _) = file.signature(&function.key)?;
        let first = &body.types[*body.signature_types.params.first()?];
        match first {
            TypeRef::Named { path, .. } => path.segments.last().map(ToString::to_string),
            TypeRef::Nullable(_) | TypeRef::Function { .. } | TypeRef::Missing => None,
        }
    });
    let of_a_type = matches!(
        file.owner(),
        LibraryOwner::Std(_) | LibraryOwner::Declaration(_)
    );
    value
        .flatten()
        .filter(|ty| of_a_type && !["Identity", "Session"].contains(&ty.as_str()))
        .unwrap_or_else(|| owner.to_owned())
}

/// Every function that code can call, with what stands before its dot.
fn functions() -> impl Iterator<Item = (String, &'static LibraryFunction)> {
    let files = LibraryFile::all().filter(|file| {
        let (attributes, head) = (LibraryOwner::Attributes, LibraryOwner::Head);
        ![attributes, head, LibraryOwner::Declaration("Task")].contains(&file.owner())
    });
    files.flat_map(|file| {
        let functions = file.functions().iter();
        functions.map(|function| (owner_of(file, function), function))
    })
}

/// `render`, of a test, has no row (API reference → 19.2 Rendering and finding). And which `compare` runs is up to the
/// type of the value, so `Comparable` itself doesn't say where.
#[test]
fn each_function_runs_where_the_names_table_says() {
    let (rows, _) = names_table(spec());
    let mut wrong = Vec::new();
    for (owner, function) in functions() {
        let name = function.key.name.ident().expect("a name").as_str();
        let runs = Runs::of(&function.key).map(|runs| runs.places);
        let wanted = match (owner.as_str(), name) {
            ("", "render") => Some(PlaceSet::NONE),
            ("values", "compare") => None,
            _ => {
                let row = row_of(&rows, &owner, name);
                Some(places(row.unwrap_or_else(|| {
                    panic!("no row for `{name}` of `{owner}`")
                })))
            }
        };
        if runs != wanted {
            wrong.push(format!(
                "{owner}.{name}: in {runs:?}, and the table says {wanted:?}"
            ));
        }
    }
    wrong.dedup();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// They stand in no file, since what they take depends on the body around the call.
#[test]
fn the_functions_without_a_signature_run_where_the_names_table_says() {
    let (rows, _) = names_table(spec());
    for (owner, kind, name) in [
        ("Async", StdKind::Type, "all"),
        ("Async", StdKind::Type, "settled"),
        ("Link", StdKind::Type, "here"),
    ] {
        let id = StdId::of(owner, kind).expect("a type of the library");
        let key = LibraryFile::key_of_undeclared(id, &Name::new(name));
        let row = row_of(&rows, owner, name).expect("a row");
        assert_eq!(row.name, format!("{owner}.{name}"));
        let runs = Runs::of(&key).map(|runs| runs.places);
        assert_eq!(runs, Some(places(row)), "{owner}.{name}");
    }
}

/// `action` and `formFor` are called by their name, like `navigate`, and take a function that no signature can say.
#[test]
fn each_function_that_is_called_by_its_name_alone_runs_where_the_names_table_says() {
    let (rows, _) = names_table(spec());
    let named = StdId::all().filter(|id| id.is_function() && id.status() == StdStatus::V1);
    let mut wrong = Vec::new();
    let mut names = Vec::new();
    for id in named {
        names.push(id.name());
        let is_for_tests = id.visibility() == StdVisibility::Tests;
        let wanted = match row_of(&rows, "", id.name()) {
            Some(row) => places(row),
            None if is_for_tests => PlaceSet::NONE,
            None => panic!("no row for `{}`", id.name()),
        };
        let runs = Runs::of_name(id).map(|runs| runs.places);
        if runs != Some(wanted) {
            wrong.push(format!(
                "{}: in {runs:?}, and the table says {wanted:?}",
                id.name()
            ));
        }
    }
    assert!(
        names.contains(&"action") && names.contains(&"navigate"),
        "{names:?}"
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The rule about labels reads the mark, and the graph reads what the function does: both have to know of each function
/// that sends a body.
#[test]
fn a_function_sends_the_body_it_takes_to_another_service_just_where_its_mark_says_so() {
    let mut senders = Vec::new();
    for (owner, function) in functions() {
        let runs = Runs::of(&function.key);
        let writes = runs.is_some_and(|runs| runs.op == Some(ContextOp::CallWrite));
        let sends = writes && function.marks.data == Some(DataForm::Body);
        let name = format!("{owner}.{}", function.key.name.ident().expect("a name"));
        assert_eq!(function.marks.leaves, sends, "{name}");
        senders.extend(sends.then_some(name));
    }
    senders.sort();
    senders.dedup();
    let names = ["delete", "patch", "post", "put"].map(|name| format!("BrowserHttp.{name}"));
    let of_a_server = ["patch", "post", "put"].map(|name| format!("http.{name}"));
    assert_eq!(senders, [&names[..], &of_a_server].concat());
}

/// Compiler → 13. The fact engine → Key, its seeds: the clock, the zone and what's random are in the key of whoever
/// calls these. A seeded sequence is the same each time.
#[test]
fn just_these_functions_read_the_clock_the_zone_or_something_random() {
    let mut readers = BTreeMap::new();
    for (owner, function) in functions() {
        let name = format!("{owner}.{}", function.key.name.ident().expect("a name"));
        if let Some(reads) = Runs::of(&function.key).and_then(|runs| runs.reads) {
            readers.insert(name, reads);
        }
    }
    let clock = ["time.elapsed", "time.now"].map(|name| (name, Ambient::Clock));
    let random = [
        "bytes", "chance", "id", "number", "pick", "shuffled", "uuid", "whole",
    ];
    let random = random.map(|name| (format!("random.{name}"), Ambient::Random));
    let wanted: BTreeMap<_, _> = clock
        .into_iter()
        .chain([("time.zone", Ambient::Zone)])
        .map(|(name, reads)| (name.to_owned(), reads))
        .chain(random)
        .collect();
    assert_eq!(readers, wanted);
}
