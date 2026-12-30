//! The library's file `attributes.lr` says which attributes there are, what each one goes on and what it takes. All
//! three also stand in the document's tables (Language specification → Attributes → The attributes), in words. So do
//! the names that `@allow` takes.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use laros_docs::read_design_doc;
use laros_hir::{AttrArgs, Body, Expr, LibraryFile, LibraryOwner, Signature};

/// The words of the column "Goes on", each with the names that `attributes.lr` has for them.
const GOES_ON: [(&str, &[&str]); 29] = [
    (
        "A field, a field of a union's case, or a newtype",
        &["Fields", "CaseFields", "Newtypes"],
    ),
    ("A method in a record's `impl`", &["Methods"]),
    ("A case of a save's error union", &["Cases"]),
    (
        "An `Upload` field, in a union's case too",
        &["Fields", "CaseFields"],
    ),
    (
        "A field, a field of a union's case, or a member of a union",
        &["Fields", "CaseFields", "Cases"],
    ),
    // "On a record or newtype used as an error, or before a new case of a union" (API reference → 2.2 `@status(code)`).
    (
        "An error type, or a case of an error union",
        &["Records", "Newtypes", "Cases"],
    ),
    ("A `local` field or a `cookie`", &["Locals", "Cookies"]),
    (
        "An exposed function, or a raw route",
        &["ExposedFunctions", "RawRoutes"],
    ),
    ("A function in `route.server.lr`", &["Functions"]),
    (
        "An exposed function, or a raw route that reads the session",
        &["ExposedFunctions", "RawRoutes"],
    ),
    ("An exposed function", &["ExposedFunctions"]),
    (
        "A function with no parameters, in a server file",
        &["Functions"],
    ),
    (
        "The write that keeps a device's push subscription",
        &["ExposedFunctions"],
    ),
    ("A function in a server file. *Later*", &["Functions"]),
    ("A function", &["Functions"]),
    ("One function per app", &["Functions"]),
    (
        "The `session` declaration, where it's required, or a cookie",
        &["Sessions", "Cookies"],
    ),
    ("A cookie", &["Cookies"]),
    ("A field of a webhook verifier's value", &["Fields"]),
    (
        "A `db/` function, and any function whose own body calls another service. Never a method",
        &["Functions"],
    ),
    ("A tag's parameter", &["TagParameters"]),
    (
        "A read function, and the `@identity` provider",
        &["Functions"],
    ),
    (
        "A read function that requires a session",
        &["ExposedFunctions"],
    ),
    ("A `db/` function", &["Functions"]),
    (
        "An environment variable, in the config file",
        &["EnvVariables"],
    ),
    // The declaration that the plan pins is a value: "`recent` is pinned @shared" (The graph → Pages: copies and
    // the two answers → Pins).
    (
        "A page, a component or a declaration",
        &["Pages", "Components", "Values"],
    ),
    ("A route or a module. *Later*", &["Pages"]),
    (
        "Any declaration, a field of a record, or a tag's parameter",
        &["Declarations", "Fields", "TagParameters"],
    ),
    ("Any declaration. *Later*", &["Declarations"]),
];

/// An attribute of the document's tables.
#[derive(Debug)]
struct Documented<'a> {
    goes_on: &'a str,
    /// What stands between its parentheses, one by one: `rate` and `by:`.
    params: Vec<&'a str>,
}

/// An attribute of `attributes.lr`, in one of its forms.
#[derive(Debug)]
struct Declared {
    goes_on: Vec<String>,
    /// Each parameter's name, and whether it has a default.
    params: Vec<(String, bool)>,
    takes_many: bool,
    /// Whether the compiler says that it isn't in this version yet.
    is_later: bool,
}

/// The rows of the tables, by the attribute's name. One that stands twice in a row, like `` `@shared`,
/// `@shared(paths:)` ``, has the parameters of its last form.
fn documented(spec: &str) -> BTreeMap<&str, Documented<'_>> {
    let start = spec.find("\n### The attributes\n").expect("the tables");
    let tables = &spec[start + 1..];
    let end = tables[1..].find("\n### ").expect("a section below them");
    let mut all = BTreeMap::new();
    for row in tables[..end].lines().filter(|it| it.starts_with("| `@")) {
        let cells: Vec<&str> = row.trim_matches('|').split('|').map(str::trim).collect();
        let [attributes, goes_on, _entry] = cells[..] else {
            panic!("three columns: {row}");
        };
        for written in attributes.split("`@").skip(1) {
            let written = written.split('`').next().expect("the end of the code");
            let (name, params) = written.split_once('(').unwrap_or((written, ")"));
            let params = params.strip_suffix(')').expect("the end of the parameters");
            let params = params.split(", ").filter(|it| !it.is_empty()).collect();
            all.insert(name, Documented { goes_on, params });
        }
    }
    all
}

/// The arguments of `@name` among `attributes`, which are names of places.
fn places(body: &Body, attributes: &[AttrArgs], name: &str) -> Vec<String> {
    let of_name = attributes.iter().filter(|it| it.attr.as_str() == name);
    let args = of_name.flat_map(|it| it.args.iter().flatten());
    let places = args.map(|arg| {
        let Expr::Path(path) = &body.exprs[arg.value] else {
            panic!("`@{name}` takes the names of places");
        };
        path.segments[0].to_string()
    });
    places.collect()
}

/// The attributes that `attributes.lr` has for a project, each with its forms.
fn declared() -> BTreeMap<&'static str, Vec<Declared>> {
    let file = LibraryFile::of(LibraryOwner::Attributes).expect("the library's attributes");
    let mut all = BTreeMap::<_, Vec<Declared>>::new();
    for item in &file.items().items {
        let Signature::Function(function) = &item.signature else {
            continue;
        };
        let (body, _) = file.signature(&item.key).expect("its signature");
        let mut goes_on = places(body, &body.signature_entries.attr_args, "on");
        // For the library's own files.
        goes_on.retain(|place| place != "Library");
        if goes_on.is_empty() {
            continue;
        }
        let params = function.params.iter();
        let has = |mark| item.attrs.iter().any(|it| it.as_str() == mark);
        let form = Declared {
            goes_on,
            params: params
                .map(|it| (it.name.to_string(), it.has_default))
                .collect(),
            takes_many: has("many"),
            is_later: has("later"),
        };
        all.entry(item.name.as_str()).or_default().push(form);
    }
    all
}

fn design_doc() -> String {
    let workspace: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    read_design_doc(&workspace).expect("the document")
}

#[test]
fn the_library_declares_the_attributes_of_the_documents_tables_and_no_others() {
    let spec = design_doc();
    let (in_document, in_library) = (documented(&spec), declared());
    let names = |it: Vec<&str>| it.join("\n");
    assert_eq!(
        names(in_library.keys().copied().collect()),
        names(in_document.keys().copied().collect()),
    );
    assert!(
        in_document.len() >= 42,
        "the tables had 42 attributes, and have {}",
        in_document.len()
    );
}

#[test]
fn each_attribute_goes_on_what_its_row_says() {
    let spec = design_doc();
    let library = declared();
    let mut used = Vec::new();
    for (name, row) in documented(&spec) {
        let mut words = GOES_ON.iter();
        let words = words.find(|(words, _)| *words == row.goes_on);
        let (words, places) = words.unwrap_or_else(|| {
            panic!(
                "`@{name}` goes on something new. Write down which places it is: {}",
                row.goes_on
            )
        });
        used.push(*words);
        for form in &library[name] {
            assert_eq!(form.goes_on, *places, "`@{name}` goes on: {words}");
            let is_later = words.ends_with("*Later*");
            assert_eq!(form.is_later, is_later, "`@{name}` ships later");
        }
    }
    let unused: Vec<&str> = GOES_ON
        .iter()
        .map(|(words, _)| *words)
        .filter(|words| !used.contains(words))
        .collect();
    assert_eq!(unused, Vec::<&str>::new(), "no row says this any more");
}

/// A row names a parameter as code writes its argument: `rate` by its position, `by:` with its name, and `tags…`
/// several. `@accept(types…)` needs one at least, so the library declares the first one and a list of the others. A row
/// leaves out one that every attribute of its kind has, like `message:`, and that one has a default.
#[test]
fn each_attribute_takes_what_its_row_shows_and_only_options_beyond_that() {
    let spec = design_doc();
    let library = declared();
    for (name, row) in documented(&spec) {
        for form in &library[name] {
            assert!(
                form.params.len() >= row.params.len(),
                "`@{name}` shows {:?}, and takes {:?}",
                row.params,
                form.params
            );
            let (shown, left_out) = form.params.split_at(row.params.len());
            for ((param, has_default), written) in shown.iter().zip(&row.params) {
                if let Some(option) = written.strip_suffix(':') {
                    assert_eq!(param, option, "`@{name}`");
                } else {
                    assert!(!has_default, "`@{name}` takes `{param}` by its name only");
                }
            }
            let shows_many = row.params.iter().any(|it| it.ends_with('…'));
            let hidden = left_out.iter().filter(|(_, has_default)| !has_default);
            let hidden: Vec<&str> = hidden.map(|(param, _)| param.as_str()).collect();
            let of_the_list = if name == "accept" {
                &["others"][..]
            } else {
                &[]
            };
            assert_eq!(hidden, of_the_list, "`@{name}` needs these too");
            assert_eq!(form.takes_many, shows_many, "`@{name}` takes several");
        }
    }
}

/// The names in the tables of lints and of the accessibility rules (API reference → 20.3 Diagnostics).
fn documented_lints(spec: &str) -> BTreeSet<&str> {
    let start = spec.find("\n### 20.3 Diagnostics").expect("the chapter");
    let chapter = &spec[start + 1..];
    let end = chapter[1..].find("\n### ").expect("a chapter below it");
    let mut names = BTreeSet::new();
    for header in ["\n| Lint |", "\n| Rules |"] {
        let table = chapter[..end].find(header).expect("the table");
        let rows = chapter[table + 1..end].lines().skip(2);
        for row in rows.take_while(|it| it.starts_with('|')) {
            let first = row[1..].split('|').next().expect("the first column");
            names.extend(first.split('`').skip(1).step_by(2));
        }
    }
    names
}

/// A lint that the library doesn't know can't be silenced, and one that the document doesn't have is silenced for
/// nothing.
#[test]
fn the_library_knows_the_lints_of_the_documents_tables_and_no_others() {
    let spec = design_doc();
    let mut documented = documented_lints(&spec);
    // "One rule has a name and is an error", and "An error can't be silenced".
    assert!(documented.remove("useAltText"));
    let file = LibraryFile::of(LibraryOwner::Attributes).expect("the library's attributes");
    let mut lints = file
        .items()
        .items
        .iter()
        .filter(|it| it.name.as_str() == "Lint");
    let Some(Signature::Union(union)) = lints.next().map(|it| &it.signature) else {
        panic!("`attributes.lr` has a union `Lint`");
    };
    let declared: BTreeSet<String> = union
        .members
        .iter()
        .map(|it| {
            let (first, rest) = it.name.as_str().split_at(1);
            format!("{}{rest}", first.to_lowercase())
        })
        .collect();
    let declared: BTreeSet<&str> = declared.iter().map(String::as_str).collect();
    assert_eq!(declared, documented);
    assert!(
        documented.len() >= 57,
        "the tables have {}",
        documented.len()
    );
}
