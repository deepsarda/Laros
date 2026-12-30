//! "Making a body … settles everything the tree alone decides, so no later stage reads syntax
//! again" (Compiler → 10. The front end → Bodies). So two programs that mean different things
//! never lower to the same item tree and bodies: a stage that reads them would check the one
//! as the other, and an edit from the one to the other would rebuild nothing.
//!
//! Each pair is two texts of one file, with what tells them apart, and in which part of the
//! HIR. The parts are compared, and then the file is edited from each text to the other: what
//! reads a part that differs runs again, and what reads the others doesn't.
//!
//! That a program with one token less or another one differs is tried on the example apps, in
//! `random_projects/one_token_changed.rs`. Here are the pairs that differ in more than one token.

use std::{collections::BTreeMap, sync::Arc};

use laros_db::{
    ItemId, LarosDb, QueryEvent, SourceFile, body, body_resolution, file_items, file_scope,
    front_end_diagnostics, signature_body, signature_resolution,
};
use laros_hir::{Body, ItemTree};

use crate::{forget_executed_queries, fp, salsa_id};

/// A part of a file's HIR, which one query makes and others read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Part {
    /// The item tree, which notes that a default is written, but not its value. The file's scope
    /// reads it.
    Items,
    /// An item's signature body. Its resolution reads it.
    Signature,
    /// An item's block body. Its resolution reads it.
    Block,
}
use Part::{Block, Items, Signature};

impl Part {
    const ALL: [Self; 3] = [Items, Signature, Block];

    /// The query that reads this part to find what its names mean.
    const fn reader(self) -> &'static str {
        match self {
            Items => "file_scope_with_errors",
            Signature => "signature_resolution",
            Block => "body_resolution",
        }
    }
}

struct Pair {
    /// What the one text says and the other doesn't.
    differ_in: &'static str,
    path: &'static str,
    texts: [&'static str; 2],
    /// The parts of the HIR that differ. None: the two texts mean the same.
    parts: &'static [Part],
}

const fn pair(
    differ_in: &'static str,
    path: &'static str,
    texts: [&'static str; 2],
    parts: &'static [Part],
) -> Pair {
    Pair {
        differ_in,
        path,
        texts,
        parts,
    }
}

const CONFIG: &str = "app.config.lr";
const STORE: &str = "lib/prefs.store.lr";
const COMPONENT: &str = "ui/a.component.lr";
const SERVER: &str = "lib/a.server.lr";
const PLAIN: &str = "lib/a.lr";

const DIFFERENT: &[Pair] = &[
    pair(
        "which setting has the value",
        CONFIG,
        [
            "config {\n  redirects { }\n  publicUrl: \"https://a.dev\"\n}\n",
            "config {\n  redirects: \"https://a.dev\"\n  publicUrl { }\n}\n",
        ],
        &[Block],
    ),
    pair(
        "which nested setting has the value",
        CONFIG,
        [
            "config {\n  offline { enabled { }; fallback: \"/a\" }\n}\n",
            "config {\n  offline { enabled: \"/a\"; fallback { } }\n}\n",
        ],
        &[Block],
    ),
    pair(
        "whether the value is the setting's or the one's inside it",
        CONFIG,
        [
            "config {\n  navigation { keptPages: 5 }\n}\n",
            "config {\n  navigation: 5\n  keptPages { }\n}\n",
        ],
        &[Items, Block],
    ),
    pair(
        "which entry has the default",
        CONFIG,
        [
            "config {\n  env { string a = \"x\"; string b }\n}\n",
            "config {\n  env { string a; string b = \"x\" }\n}\n",
        ],
        &[Items, Block],
    ),
    pair(
        "which setting has which value",
        CONFIG,
        [
            "config {\n  runtimeText { failed: \"a\"; reference: \"b\" }\n}\n",
            "config {\n  runtimeText { failed: \"b\"; reference: \"a\" }\n}\n",
        ],
        &[Block],
    ),
    pair(
        "a setting's value or an entry's default",
        CONFIG,
        [
            "config {\n  redirects { }\n  env { string b = \"x\" }\n}\n",
            "config {\n  redirects: \"x\"\n  env { string b }\n}\n",
        ],
        &[Items, Block],
    ),
    pair(
        "which field has the attribute",
        STORE,
        [
            "store P {\n  @keepAtSignOut local mut string? a = null\n  local mut string? b = null\n}\n",
            "store P {\n  local mut string? a = null\n  @keepAtSignOut local mut string? b = null\n}\n",
        ],
        &[Block],
    ),
    pair(
        "an attribute with no arguments on a nested function",
        COMPONENT,
        [
            "component A() {\n  @trace function void f() { log.info(\"a\") }\n  <p>a</p>\n}\n",
            "component A() {\n  function void f() { log.info(\"a\") }\n  <p>a</p>\n}\n",
        ],
        &[Block],
    ),
    pair(
        "which nested function has the attribute",
        COMPONENT,
        [
            "component A() {\n  @trace function void f() { }\n  function void g() { }\n  <p>a</p>\n}\n",
            "component A() {\n  function void f() { }\n  @trace function void g() { }\n  <p>a</p>\n}\n",
        ],
        &[Block],
    ),
    pair(
        "which attribute a nested function has",
        SERVER,
        [
            "function void f() {\n  @reads() function void g() { }\n}\n",
            "function void f() {\n  @writes() function void g() { }\n}\n",
        ],
        &[Block],
    ),
    pair(
        "the parentheses of a nested function's attribute",
        SERVER,
        [
            "function void f() {\n  @trace function void g() { }\n}\n",
            "function void f() {\n  @trace() function void g() { }\n}\n",
        ],
        &[Block],
    ),
    pair(
        "the parentheses of a function's attribute",
        SERVER,
        [
            "@trace export function number all() { return 1 }\n",
            "@trace() export function number all() { return 1 }\n",
        ],
        &[Signature],
    ),
    pair(
        "which attribute has the arguments",
        SERVER,
        [
            "tag Todos\n@reads(Todos) @writes() function void f() { }\n",
            "tag Todos\n@reads() @writes(Todos) function void f() { }\n",
        ],
        &[Signature],
    ),
];

/// The same program written another way, so a part that differs for any two texts, as one that
/// held a position would, shows. The last three are what `random_projects/one_token_changed.rs` leaves
/// out.
const SAME: &[Pair] = &[
    pair(
        "a comment before each value",
        CONFIG,
        [
            "config {\n  redirects { }\n  publicUrl: \"https://a.dev\"\n}\n",
            "config {\n  <!-- none -->\n  redirects { }\n\n  publicUrl: <!-- here --> \"https://a.dev\"\n}\n",
        ],
        &[],
    ),
    pair(
        "an attribute on a line of its own",
        STORE,
        [
            "store P {\n  @keepAtSignOut local mut string? theme = null\n}\n",
            "store P {\n  @keepAtSignOut\n  <!-- the person's choice -->\n  local mut string? theme = null\n}\n",
        ],
        &[],
    ),
    pair(
        "a comment inside the parentheses",
        SERVER,
        [
            "@reads() function number all() { return 1 }\n",
            "@reads( <!-- none --> )\nfunction number all() { return 1 }\n",
        ],
        &[],
    ),
    pair(
        "a `|` before a union's first member",
        PLAIN,
        [
            "union Shape = Circle | Square\n",
            "union Shape = | Circle | Square\n",
        ],
        &[],
    ),
    pair(
        "the name and the default of a parameter's own parameter, in a nested function",
        PLAIN,
        [
            "function void f() {\n  function void g(void save(string title = \"x\")) { save(\"a\") }\n}\n",
            "function void f() {\n  function void g(void save(string text)) { save(\"a\") }\n}\n",
        ],
        &[],
    ),
    pair(
        "the space beside a comment between two tags",
        COMPONENT,
        [
            "component A() {\n  <b>a</b> <!-- a note -->\n  <b>b</b>\n}\n",
            "component A() {\n  <b>a</b><!-- a note -->\n  <b>b</b>\n}\n",
        ],
        &[],
    ),
];

/// A database with `text` as its one file, everything of it read once.
fn read_once(path: &str, text: &str) -> (LarosDb, SourceFile) {
    let mut db = LarosDb::with_event_logging();
    let file = db.set_file(fp(path), text);
    read(&db, file);
    (db, file)
}

/// The HIR of a file.
struct Hir {
    /// The key of the queries over the file.
    file: String,
    items: Arc<ItemTree>,
    /// Each item's signature body and block body, by the key of the queries over the item.
    bodies: BTreeMap<String, [Arc<Body>; 2]>,
}

/// A part of the HIR, and the key of the query that reads it.
type PartOf = (Part, String);

/// Reads all the front end knows about `file`, and gives its HIR. The file has no error but a setting
/// with a value it doesn't take, which is another program than the right one all the same.
fn read(db: &LarosDb, file: SourceFile) -> Hir {
    let text = file.text(db).to_string();
    let key = salsa_id(&file);
    let file = file.laros(db).expect("a Laros file");
    let errors = front_end_diagnostics(db, file);
    let mut others = errors
        .iter()
        .filter(|d| !d.code().as_str().starts_with('G'));
    assert_eq!(others.next(), None, "{text}");
    let _ = file_scope(db, file);
    let items = file_items(db, file);
    let bodies = items
        .all_items()
        .map(|item| {
            let item = ItemId::new(db, item.key.clone());
            let _ = (body_resolution(db, item), signature_resolution(db, item));
            (salsa_id(&item), [signature_body(db, item), body(db, item)])
        })
        .collect();
    Hir {
        file: key,
        items,
        bodies,
    }
}

/// The parts of `b` that aren't the same in `a`.
fn differing(a: &Hir, b: &Hir) -> Vec<PartOf> {
    let items = (a.items != b.items).then(|| (Items, b.file.clone()));
    let bodies = b.bodies.iter().flat_map(|(key, bodies)| {
        let before = a.bodies.get(key);
        [Signature, Block]
            .into_iter()
            .enumerate()
            .filter(move |&(nth, _)| before.is_none_or(|before| before[nth] != bodies[nth]))
            .map(|(_, part)| (part, key.clone()))
    });
    let mut parts: Vec<_> = items.into_iter().chain(bodies).collect();
    parts.sort();
    parts
}

/// The parts whose readers ran since the last look.
fn read_again(db: &LarosDb) -> Vec<PartOf> {
    let ran = db.take_executed_queries();
    let part_of = |event: &QueryEvent| {
        let part = Part::ALL
            .into_iter()
            .find(|part| event.name == part.reader())?;
        Some((part, salsa_id(&event.query)))
    };
    let mut parts: Vec<_> = ran.iter().filter_map(part_of).collect();
    parts.sort();
    parts
}

fn check(pairs: &[Pair]) {
    let mut wrong = Vec::new();
    for Pair {
        differ_in,
        path,
        texts: [a, b],
        parts,
    } in pairs
    {
        assert_ne!(a, b, "{differ_in}");
        for (from, to) in [(a, b), (b, a)] {
            let (mut db, file) = read_once(path, from);
            let before = read(&db, file);
            forget_executed_queries(&db);
            db.set_file(fp(path), *to);
            let after = read(&db, file);
            let again = read_again(&db);
            let differ = differing(&before, &after);
            let mut kinds: Vec<_> = differ.iter().map(|&(part, _)| part).collect();
            kinds.dedup();
            if kinds != *parts || again != differ {
                wrong.push(format!(
                    "{differ_in}, from\n{from}to\n{to}differ in {differ:?}, read again: {again:?}, not {parts:?}"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

#[test]
fn two_programs_that_mean_different_things_differ_and_an_edit_between_them_is_read_again() {
    check(DIFFERENT);
}

#[test]
fn one_program_written_two_ways_is_the_same_and_an_edit_between_them_is_read_by_nothing() {
    check(SAME);
}
