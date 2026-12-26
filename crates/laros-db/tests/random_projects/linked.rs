//! Projects whose files use each other's names, and edits that make those names come and go: a
//! file is added, removed or renamed, and so is a declaration, an import, an `env` key, a
//! collection or a union's case. So an error appears, or goes away, in a file that no edit
//! touched.
//!
//! All names come from short lists, so that a use often names what another file declares now, did
//! before an edit, or will after one.

use std::collections::BTreeMap;

use laros_test_support::fuzz::{Input, Rng};

use crate::edits::{edited, removed};

const FUNCTIONS: &[&str] = &["find", "count"];
const TYPES: &[&str] = &["Item", "Plan", "Shape"];
/// `Date` and `Promise` are names Laros replaces: each is an error, unless a union the file declares
/// or imports has a case of that name.
const CASES: &[&str] = &["Free", "Date", "Promise"];
const CONSTANTS: &[&str] = &["limit", "total"];
const COLLECTIONS: &[&str] = &["Post", "Author"];
const KEYS: &[&str] = &["appUrl", "dbUrl"];

/// What a file holds, which its path decides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// Declarations that other files import, and code that uses theirs.
    Code,
    /// Functions that `db.<file>` reaches, and code.
    Database,
    /// Collections, which `content` reaches.
    Content,
    /// The keys of `env`.
    Config,
}

/// Every path a file may have. Two of a kind, so that one may be renamed to the other.
const PATHS: &[(&str, Kind)] = &[
    ("lib/shared.lr", Kind::Code),
    ("lib/plans.lr", Kind::Code),
    ("lib/site.server.lr", Kind::Code),
    ("components/card.component.lr", Kind::Code),
    ("db/users.lr", Kind::Database),
    ("db/orders.lr", Kind::Database),
    ("content/blog.content.lr", Kind::Content),
    ("content/news.content.lr", Kind::Content),
    ("app.config.lr", Kind::Config),
];

/// A file, as the pieces it's written from: each an import, a declaration or a key.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Pieces {
    kind: Kind,
    pieces: Vec<String>,
}

impl Pieces {
    fn text(&self) -> String {
        match self.kind {
            Kind::Code | Kind::Database | Kind::Content => self.pieces.join("\n") + "\n",
            Kind::Config => {
                let keys = self.pieces.iter().map(|key| format!("    {key}\n"));
                format!(
                    "config {{\n  env {{\n{}  }}\n}}\n",
                    keys.collect::<String>()
                )
            }
        }
    }
}

type Project = BTreeMap<&'static str, Pieces>;

/// A name that code may import, with the path of the file that declares it.
type Shared = (&'static str, String);

/// What the project's files of code declare now.
fn shared_names(project: &Project) -> Vec<Shared> {
    let code = project.iter().filter(|(_, file)| file.kind == Kind::Code);
    code.flat_map(|(path, file)| {
        let names = file.pieces.iter().filter_map(|piece| declared(piece));
        names.map(|name| (*path, name.to_owned()))
    })
    .collect()
}

/// The name `piece` declares, when others may import it: the last word before what it holds.
fn declared(piece: &str) -> Option<&str> {
    let name = piece
        .split(['=', '(', '{'])
        .next()?
        .split_whitespace()
        .last()?;
    let importable = [FUNCTIONS, TYPES, CONSTANTS].concat();
    (!is_import(piece) && importable.contains(&name)).then_some(name)
}

/// A project of most of the paths.
fn new_project(rng: &mut Rng) -> Project {
    let mut project = Project::new();
    for &(path, kind) in PATHS {
        if rng.below(3) > 0 {
            let file = new_file(rng, kind, &shared_names(&project));
            project.insert(path, file);
        }
    }
    project
}

/// The text of each file, by its path.
fn texts(project: &Project) -> BTreeMap<&'static str, String> {
    let files = project.iter();
    files.map(|(path, file)| (*path, file.text())).collect()
}

/// Its files as an input has them.
fn files_of(texts: &BTreeMap<&str, String>) -> Vec<(String, String)> {
    let files = texts.iter();
    files
        .map(|(path, text)| ((*path).to_owned(), text.clone()))
        .collect()
}

/// A project of most of the paths, as it is before any edit.
pub(crate) fn linked_project(rng: &mut Rng) -> Input {
    let files = files_of(&texts(&new_project(rng)));
    Input { files }
}

/// A project of most of the paths, and up to three edits, one after the other.
pub(crate) fn edited_linked_project(rng: &mut Rng) -> Input {
    let mut project = new_project(rng);
    let mut before = texts(&project);
    let mut files = files_of(&before);
    for edit in 1..=rng.between(1, 3) {
        change(rng, &mut project);
        let after = texts(&project);
        for path in before.keys().filter(|path| !after.contains_key(*path)) {
            files.push((removed(path, edit), String::new()));
        }
        for (path, text) in &after {
            if before.get(path) != Some(text) {
                files.push((edited(path, edit), text.clone()));
            }
        }
        before = after;
    }
    Input { files }
}

fn new_file(rng: &mut Rng, kind: Kind, shared: &[Shared]) -> Pieces {
    let mut pieces = Vec::new();
    if kind == Kind::Code {
        if rng.one_in(2) {
            pieces.push(import_of_all(rng));
        }
        pieces.extend((0..rng.below(3)).map(|_| import(rng, shared)));
        pieces.extend((0..rng.below(3)).map(|_| declaration(rng)));
        pieces.extend((0..rng.between(1, 3)).map(|_| usage(rng)));
    } else {
        pieces.extend((0..rng.between(1, 3)).map(|_| piece(rng, kind, shared)));
    }
    Pieces { kind, pieces }
}

fn is_import(piece: &str) -> bool {
    piece.starts_with("import ")
}

/// Whether both declare the same name in the same way, like two unions `Plan`.
fn declare_the_same(a: &str, b: &str) -> bool {
    let head = |piece: &str| piece.split(['=', '(', '{']).next().map(str::to_owned);
    head(a) == head(b)
}

/// One edit: to a file's pieces, or to which files there are.
fn change(rng: &mut Rng, project: &mut Project) {
    let missing: Vec<(&'static str, Kind)> = PATHS
        .iter()
        .copied()
        .filter(|(path, _)| !project.contains_key(path))
        .collect();
    let paths: Vec<&'static str> = project.keys().copied().collect();
    if paths.is_empty() || !missing.is_empty() && rng.one_in(5) {
        let (path, kind) = *rng.pick(&missing);
        let file = new_file(rng, kind, &shared_names(project));
        project.insert(path, file);
        return;
    }
    if rng.one_in(4) && change_cases(rng, project) {
        return;
    }
    let shared = &shared_names(project);
    let path = *rng.pick(&paths);
    let Pieces { kind, mut pieces } = project.remove(path).expect("one of the project's files");
    let at = rng.below(pieces.len().max(1));
    let mut path = path;
    match rng.below(10) {
        // The file is gone.
        0 => return,
        // It has another name.
        1 => {
            let free = missing.iter().find(|(_, other)| *other == kind);
            path = free.map_or(path, |(other, _)| other);
        }
        2 | 3 if !pieces.is_empty() => {
            pieces.remove(at);
        }
        // A piece is written otherwise, mostly with the name it had.
        4..=7 if !pieces.is_empty() => {
            let old = pieces[at].clone();
            let mut new: Vec<String> = (0..60).map(|_| piece(rng, kind, shared)).collect();
            new.retain(|new| *new != old && is_import(new) == is_import(&old));
            let same_name = new.iter().find(|new| declare_the_same(new, &old));
            if let Some(new) = same_name.or(new.first()) {
                pieces[at].clone_from(new);
            }
        }
        _ => {
            // An import stands above every declaration.
            let new = piece(rng, kind, shared);
            let at = if is_import(&new) { 0 } else { pieces.len() };
            pieces.insert(at, new);
        }
    }
    project.insert(path, Pieces { kind, pieces });
}

/// Gives a union of the project other cases and nothing else, so that only the names of its cases
/// change for the files that import it. Says whether there was a union.
fn change_cases(rng: &mut Rng, project: &mut Project) -> bool {
    let pieces = project.values_mut().flat_map(|file| &mut file.pieces);
    let mut unions: Vec<&mut String> = pieces.filter(|piece| piece.starts_with("union ")).collect();
    if unions.is_empty() {
        return false;
    }
    let at = rng.below(unions.len());
    let name = declared(unions[at]).expect("a union's name").to_owned();
    *unions[at] = union(rng, &name);
    true
}

/// Something a file of `kind` holds: what others use, or a use of what they declare.
fn piece(rng: &mut Rng, kind: Kind, shared: &[Shared]) -> String {
    match kind {
        Kind::Code => match rng.below(6) {
            0 => import(rng, shared),
            1 | 2 => declaration(rng),
            _ => usage(rng),
        },
        Kind::Database if rng.one_in(3) => usage(rng),
        Kind::Database => function(rng),
        Kind::Content => {
            let name = rng.pick(COLLECTIONS);
            format!("collection {name} from \"content/{name}/*.md\" {{ string title }}")
        }
        Kind::Config => {
            let public = rng.pick(&["", "public "]);
            format!("{public}string {}", rng.pick(KEYS))
        }
    }
}

/// A file with code that others may import, without its `.lr`.
fn module(rng: &mut Rng) -> &'static str {
    let code: Vec<&str> = PATHS
        .iter()
        .filter(|(_, kind)| *kind == Kind::Code)
        .map(|(path, _)| path.trim_end_matches(".lr"))
        .collect();
    rng.pick(&code)
}

/// An import of everything a file shares, as `shared`.
fn import_of_all(rng: &mut Rng) -> String {
    format!("import * as shared from \"~/{}\"", module(rng))
}

/// An import of one name: mostly of one that a file declares now, else of one that it may declare
/// after an edit.
fn import(rng: &mut Rng, shared: &[Shared]) -> String {
    if !shared.is_empty() && rng.below(4) > 0 {
        let (path, name) = rng.pick(shared);
        return format!(
            "import {{ {name} }} from \"~/{}\"",
            path.trim_end_matches(".lr")
        );
    }
    let name = match rng.below(5) {
        0 => rng.pick(FUNCTIONS),
        1 => rng.pick(CONSTANTS),
        _ => rng.pick(TYPES),
    };
    format!("import {{ {name} }} from \"~/{}\"", module(rng))
}

/// A declaration that others can use. A server file shares a function only with `export`.
fn declaration(rng: &mut Rng) -> String {
    match rng.below(8) {
        0 => function(rng),
        1 => format!("export {}", function(rng)),
        2 => format!("record {} {{ string name }}", rng.pick(TYPES)),
        3 => format!("number {} = 1", rng.pick(CONSTANTS)),
        _ => {
            let name = *rng.pick(TYPES);
            union(rng, name)
        }
    }
}

fn union(rng: &mut Rng, name: &str) -> String {
    let first = rng.below(CASES.len());
    let count = rng.between(1, CASES.len());
    let cases = (first..first + count).map(|case| CASES[case % CASES.len()]);
    format!(
        "union {name} = {}",
        cases.collect::<Vec<&str>>().join(" | ")
    )
}

fn function(rng: &mut Rng) -> String {
    let name = rng.pick(FUNCTIONS);
    format!("function number {name}(number a) {{ return a }}")
}

/// A declaration of its own name that uses what another file declares: in its body, which
/// `body_resolution` answers for, or in its signature, which `signature_resolution` does.
fn usage(rng: &mut Rng) -> String {
    let name = rng.below(1_000);
    match rng.below(7) {
        0..=2 => format!("function number use{name}() {{ return {} }}", value(rng)),
        3 => format!("function void use{name}(number a = {}) {{ }}", value(rng)),
        4 => format!("record Use{name} {{ number a = {} }}", value(rng)),
        5 => format!("function void use{name}({} a) {{ }}", written_type(rng)),
        _ => {
            let (ty, case) = (written_type(rng), rng.pick(CASES));
            format!("function boolean use{name}() {{ return 1 is {ty} && 2 is {case} }}")
        }
    }
}

/// A value of another file, by each way there is to reach one.
fn value(rng: &mut Rng) -> String {
    let function = *rng.pick(FUNCTIONS);
    let constant = *rng.pick(CONSTANTS);
    match rng.below(12) {
        0 => format!("{function}(1)"),
        1 => constant.to_owned(),
        2 => format!("shared.{function}(1)"),
        3 => format!("shared.{constant}"),
        4 => format!("db.{}.{function}(1)", rng.pick(&["users", "orders"])),
        5 => format!("env.{}", rng.pick(KEYS)),
        6 => format!("content.{}.all()", rng.pick(COLLECTIONS)),
        7 => format!("{}.{}", rng.pick(TYPES), rng.pick(CASES)),
        _ => (*rng.pick(CASES)).to_owned(),
    }
}

fn written_type(rng: &mut Rng) -> String {
    let module = rng.pick(&["", "shared."]);
    format!("{module}{}", rng.pick(TYPES))
}
