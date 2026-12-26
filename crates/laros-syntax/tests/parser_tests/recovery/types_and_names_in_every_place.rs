//! "A type and a name written as in another language are one error, the same one wherever a type
//! and a name can stand" (Language specification → Declarations → Scope). These are the whole
//! trees of two forms in every place. Every form in every place, with its error, is in laros-db's
//! `name_errors/types_and_names_in_every_place`.

use std::ops::Range;

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S152, S153},
};

use crate::{Diag, Entry, assert_parse, diag};

/// A file with each place where a type and a name can stand, whatever their order: `§` is one,
/// and the word after it is its name.
const EVERY_PLACE: &str = concat!(
    "§a = v()\n",
    "export §b = v()\n",
    "store S {\n",
    "  §c = v()\n",
    "  mut §d = v()\n",
    "}\n",
    "function void f(\n",
    "  §e,\n",
    "  void g(§h)\n",
    ") {\n",
    "  §i = v()\n",
    "  mut §j = v()\n",
    "  for (§k of l) { }\n",
    "  everyFrame(§m) { }\n",
    "  l.each((§n) => { })\n",
    "}\n",
    "component C(§o) {\n",
    "  derived §p = v()\n",
    "  source §q = v()\n",
    "  local mut §r = v()\n",
    "  url mut §s = v()\n",
    "  ref §t\n",
    "  mount §u = v()\n",
    "  <ul>@for (§w of l; key w) { <li /> }</ul>\n",
    "}\n",
    "record R { §x; string ok }\n",
    "union U = One(§y) | Two\n",
    "tag T(§z)\n",
    "collection P from \"x/*.md\" { §aa }\n",
    "cookie §bb\n",
    "metric §cc\n",
    "config { env { §dd } }\n",
);

/// The two places whose name is a loop's.
const LOOPS: [&str; 2] = ["§k", "§w"];

/// The place that takes no list, and no type of yours but a union of texts: "An `env` entry holds
/// text" (Language specification → Declarations → Scope).
const ENV_ENTRY: &str = "dd";

/// The two places that take only a type first: what a function returns, and a pattern.
const TYPE_FIRST: &str = "function §ee() {\n  return match (v) { §ff => ff }\n}\n";

/// What says how a value is kept, before its type.
const WORDS: [&str; 5] = ["local mut ", "url mut ", "mut ", "derived ", "source "];

/// `file` with `form` in each of its places, and for each of them the range of what it holds,
/// the value's words in it, and the name.
fn in_each_place(file: &str, form: fn(&str) -> String) -> (String, Vec<(Range<usize>, String)>) {
    let mut pieces = file.split('§');
    let mut input = pieces.next().unwrap_or_default().to_owned();
    let mut places = Vec::new();
    for piece in pieces {
        let end = piece
            .find(|c: char| !c.is_ascii_lowercase())
            .unwrap_or(piece.len());
        let (name, after) = piece.split_at(end);
        let words = WORDS.iter().find(|words| input.ends_with(*words));
        let start = input.len() - words.map_or(0, |words| words.len());
        input.push_str(&form(name));
        places.push((start..input.len(), name.to_owned()));
        input.push_str(after);
    }
    (input, places)
}

#[test]
fn a_nullable_list_of_typescript_in_every_place_leaves_its_name_and_what_is_around_it() {
    let file = format!("{EVERY_PLACE}{TYPE_FIRST}number below = 1\n");
    let (input, places) = in_each_place(&file, |name| format!("string[]? {name}"));
    let expected: Vec<Diag> = places
        .iter()
        .map(|(at, name)| {
            let end = at.end - name.len() - 1;
            let fix = if name == ENV_ENTRY {
                NoteId::WriteTypeWithTextForm.with(["string?"])
            } else {
                NoteId::WriteType.with(["List<string>?"])
            };
            diag(
                S152 {
                    found: "string[]?",
                    fix,
                },
                end - "string[]?".len()..end,
                "string[]?",
            )
        })
        .collect();
    assert_eq!(expected.len(), 28);
    assert_parse(
        "typescript_list_in_every_place",
        Entry::File,
        &input,
        &expected,
    );
}

#[test]
fn a_union_after_its_name_in_every_place_leaves_the_name_and_what_is_around_it() {
    // A loop's item with its type behind its name is the loop's own mistake.
    let mut file = format!("{EVERY_PLACE}number below = 1\n");
    for item in LOOPS {
        assert!(file.contains(item));
        file = file.replace(item, "string s");
    }
    let (input, places) = in_each_place(&file, |name| format!("{name}: string | number"));
    let expected: Vec<Diag> = places
        .iter()
        .map(|(at, name)| {
            let written = &input[at.clone()];
            let words = written.split(name.as_str()).next().unwrap_or_default();
            let fix = if name == ENV_ENTRY {
                NoteId::WriteTypeWithTextForm.with([format!("string {name}")])
            } else {
                NoteId::DeclareItLike.with([
                    Arg::from("union Value = string | number"),
                    Arg::from(format!("{words}Value {name}")),
                ])
            };
            diag(
                S153 {
                    found: "string | number",
                    why: NoteId::PipesJoinTypesInUnions,
                    fix,
                },
                at.clone(),
                written,
            )
        })
        .collect();
    assert_eq!(expected.len(), 24);
    assert_parse(
        "union_after_its_name_in_every_place",
        Entry::File,
        &input,
        &expected,
    );
}
