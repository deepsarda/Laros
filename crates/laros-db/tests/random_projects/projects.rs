//! Random projects: one file of each kind at its path (and some at the wrong one), projects of
//! several files that import each other's declarations, and the spec's examples, mutated, at
//! the paths they name, alone or with the examples that follow them.

use laros_base::FilePath;
use laros_test_support::fuzz::generate::{Roughness, Shape, source};
use laros_test_support::fuzz::{Example, Input, Rng, corpus, mutate, mutation_count};

use crate::raw_bytes::{FROM_BYTES, break_utf8};

/// A path for each kind of file, the shape of what it holds, and what its declarations are
/// named when other files import them. Some paths are of the wrong folder, some aren't Laros.
const PATHS: &[(&str, Shape)] = &[
    ("lib/util.lr", Shape::Ordinary),
    ("lib/deep/types.lr", Shape::Ordinary),
    ("lib/todos.server.lr", Shape::Server),
    ("routes/api/stats/route.server.lr", Shape::Server),
    ("components/card.component.lr", Shape::Component),
    ("routes/page.lr", Shape::Page),
    ("routes/shop/[id]/page.lr", Shape::Page),
    ("routes/(app)/todos/page.lr", Shape::Page),
    ("routes/layout.lr", Shape::Layout),
    ("routes/not-found.lr", Shape::Page),
    ("lib/util.test.lr", Shape::Test),
    ("db/todos.test.lr", Shape::Test),
    ("db/todos.lr", Shape::Server),
    ("lib/theme.store.lr", Shape::Store),
    ("lib/seal.client.lr", Shape::Ordinary),
    ("lib/hash.worker.lr", Shape::Ordinary),
    ("content/blog.content.lr", Shape::Ordinary),
    ("tokens.lr", Shape::Tokens),
    ("app.config.lr", Shape::Config),
    ("lib/soup.lr", Shape::Soup),
    // In the wrong folder, or named in the wrong case.
    ("lib/page.lr", Shape::Page),
    ("lib/tokens.lr", Shape::Tokens),
    ("db/todos.server.lr", Shape::Server),
    ("static/seed.server.lr", Shape::Server),
    ("routes/Page.lr", Shape::Page),
    // Never read as Laros.
    ("node_modules/pkg/x.lr", Shape::Ordinary),
    ("lib/binding.ts", Shape::Soup),
];

/// Declarations a file exports, for other files to import: a name and its declaration.
const EXPORTS: &[(&str, &str)] = &[
    (
        "add",
        "export function number add(number a, number b) { return a + b }",
    ),
    (
        "Item",
        "export record Item {\n  string name\n  number count = 0\n}",
    ),
    ("Plan", "export union Plan = Free | Pro | Team"),
    ("limit", "export number limit = 10"),
    (
        "Card",
        "export component Card(string title) {\n  <p>@{title}</p>\n}",
    ),
    (
        "listTodos",
        "@public\nexpose function List<Item> listTodos() {\n  return []\n}",
    ),
];

/// One file of a random kind at its path.
pub(crate) fn single_file(rng: &mut Rng) -> Input {
    let (path, shape) = *rng.pick(PATHS);
    let roughness = Roughness::random(rng);
    Input::one(path, source(rng, shape, roughness))
}

/// One well-formed file of a random kind at its path. Most hold no syntax error at all.
pub(crate) fn smooth_file(rng: &mut Rng) -> Input {
    let (path, shape) = *rng.pick(PATHS);
    Input::one(path, source(rng, shape, Roughness::SMOOTH))
}

/// One file of a random kind, read from bytes with broken UTF-8 sequences in it.
pub(crate) fn file_from_broken_bytes(rng: &mut Rng) -> Input {
    let (path, text) = single_file(rng).files.remove(0);
    let text = break_utf8(rng, &text);
    Input::one(format!("{path}{FROM_BYTES}"), text)
}

/// Two to four files, each exporting a few declarations that the others import, now and then
/// by a name that isn't there or a path that isn't, and roughened like any generated file.
pub(crate) fn several_files(rng: &mut Rng) -> Input {
    let count = rng.between(2, 4);
    let mut chosen: Vec<(&str, Shape)> = Vec::new();
    while chosen.len() < count {
        let pick = *rng.pick(&PATHS[..20]);
        if !chosen.iter().any(|(path, _)| *path == pick.0) {
            chosen.push(pick);
        }
    }
    let exports: Vec<Vec<usize>> = chosen
        .iter()
        .map(|_| {
            (0..rng.between(1, 3))
                .map(|_| rng.below(EXPORTS.len()))
                .collect()
        })
        .collect();
    let mut files = Vec::new();
    for (i, (path, shape)) in chosen.iter().enumerate() {
        let mut text = String::new();
        for (j, (other, _)) in chosen.iter().enumerate() {
            if j == i || rng.one_in(3) {
                continue;
            }
            let names: Vec<&str> = exports[j].iter().map(|&e| EXPORTS[e].0).collect();
            let mut names = names.join(", ");
            if rng.one_in(6) {
                names.push_str(", missing");
            }
            text.push_str(&format!(
                "import {{ {names} }} from \"{}\"\n",
                import_path(rng, path, other)
            ));
        }
        let roughness = if rng.one_in(2) {
            Roughness::SMOOTH
        } else {
            Roughness::random(rng)
        };
        text.push_str(&source(rng, *shape, roughness));
        for &e in &exports[i] {
            text.push_str("\n\n");
            text.push_str(EXPORTS[e].1);
        }
        text.push('\n');
        files.push(((*path).to_owned(), text));
    }
    Input { files }
}

/// How `from` names `to` in an import: from the project root (`~/lib/util`), relative to its
/// folder (`./util`, `../lib/util`), or, now and then, a path that names nothing.
fn import_path(rng: &mut Rng, from: &str, to: &str) -> String {
    let target = to.strip_suffix(".lr").unwrap_or(to);
    match rng.below(6) {
        0..=2 => format!("~/{target}"),
        3 | 4 => {
            let from_dir: Vec<&str> = from.split('/').collect();
            let from_dir = &from_dir[..from_dir.len() - 1];
            let to_parts: Vec<&str> = target.split('/').collect();
            let shared = from_dir
                .iter()
                .zip(&to_parts)
                .take_while(|(a, b)| a == b)
                .count();
            let ups = from_dir.len() - shared;
            let rest = to_parts[shared..].join("/");
            if ups == 0 {
                format!("./{rest}")
            } else {
                format!("{}{rest}", "../".repeat(ups))
            }
        }
        _ => String::from("~/lib/nowhere"),
    }
}

/// One example, mutated, at the path it names (or an ordinary file's).
pub(crate) fn mutated_example(rng: &mut Rng) -> Input {
    let example = rng.pick(corpus());
    Input {
        files: vec![mutated_file(rng, example)],
    }
}

/// An example that names its path, with up to three of the examples after it in the spec that
/// name other paths (often the files of one worked example), each mutated.
pub(crate) fn mutated_example_group(rng: &mut Rng) -> Input {
    let named: Vec<&Example> = corpus().iter().filter(|e| e.path.is_some()).collect();
    let first = rng.below(named.len());
    let mut group: Vec<&Example> = vec![named[first]];
    for example in &named[first + 1..(first + 6).min(named.len())] {
        if group.len() < 4 && !group.iter().any(|e| e.path == example.path) {
            group.push(example);
        }
    }
    let mut files: Vec<(String, String)> = Vec::new();
    for example in group {
        let file = mutated_file(rng, example);
        if !files.iter().any(|(path, _)| *path == file.0) {
            files.push(file);
        }
    }
    Input { files }
}

fn mutated_file(rng: &mut Rng, example: &Example) -> (String, String) {
    let count = mutation_count(rng);
    let text = mutate(rng, &example.text, count);
    let path = example
        .path
        .clone()
        .filter(|path| FilePath::new(path).is_ok())
        .unwrap_or_else(|| String::from("lib/example.lr"));
    (path, text)
}
