//! An edit inside a type that a signature writes. White space and comments there say nothing, so
//! the item tree comes out equal ("no declaration's signature as written changed: … a comment")
//! and no query past it and the lowered bodies runs. With another type written, only the
//! declaration's own signature is resolved again: `body_kinds` reads `body`, `body_resolution` and
//! `file_kind` alone, and no block holds the type (Compiler → 9. Incremental builds and the 50 ms
//! target → The whole query graph).
//!
//! Every query is asked for, over the file and over each declaration, so none is left out only
//! because nothing read it.

use std::sync::Arc;

use laros_db::{
    ItemId, LarosDb, body, body_kinds, body_resolution, body_source_map, docs, file_exports,
    file_item_source_map, file_items, file_kind, front_end_diagnostics, signature_body,
    signature_body_source_map, signature_resolution, style_css, validate,
};
use laros_hir::{Body, BodyKinds, BodyResolution};

use crate::{Keys, REPARSE, executed_queries, forget_executed_queries, fp, queries, scope_errors};

const PATH: &str = "components/t.component.lr";

/// A type with two arguments in each place a signature writes one.
const SRC: &str = concat!(
    "record Row { Map<string,number> cells }\n",
    "<!-- Adds\n     them up. -->\n",
    "function List<Map<string,number>> f<T>(Map<string,number> cells, ",
    "(string,number) => number add) where T is Comparable { return [] }\n",
    "Map<string,number> none = {}\n",
    "component Table(Map<string,number> cells) {\n",
    "  function number own(number n) { return [n].map((number m) => m).length }\n",
    "  <p on:click=@{() => log.info(own(1))}>@{cells.length}</p>\n",
    "  style { p { color: red } }\n",
    "}\n",
);

/// The declarations of [`SRC`], in written order.
const DECLARATIONS: [&str; 4] = ["Row", "f", "none", "Table"];

/// Another file, which reads what [`PATH`] shares. No edit there changes that.
const READER: &str = "lib/reader.lr";
const READER_SRC: &str = concat!(
    "import { f } from \"../components/t.component\"\n",
    "function void g() { log.info(f({}, (string s, number n) => n)) }\n",
);

/// What the queries over one declaration answer, but for those that hold a place.
#[derive(Debug, PartialEq, Eq)]
struct Answers {
    docs: Option<Arc<str>>,
    body: Arc<Body>,
    signature_body: Arc<Body>,
    body_resolution: Arc<BodyResolution>,
    signature_resolution: Arc<BodyResolution>,
    body_kinds: Arc<BodyKinds>,
}

/// Asks every query there is over a file, for each of the two, which have no error, and over each
/// of their declarations.
#[track_caller]
fn ask_every_query(db: &LarosDb) -> Vec<Answers> {
    let mut answers = Vec::new();
    for path in [PATH, READER] {
        let file = db.laros_file(&fp(path)).expect("a Laros file");
        assert_eq!(file_kind(db, file.source()).diagnostics, vec![]);
        assert_eq!(validate(db, file).as_ref(), &[]);
        assert_eq!(scope_errors(db, file).as_ref(), &[]);
        assert_eq!(front_end_diagnostics(db, file).as_ref(), &[]);
        let _ = file_exports(db, file);
        let _ = file_item_source_map(db, file);
        for item in file_items(db, file).all_items() {
            let id = ItemId::new(db, item.key.clone());
            let _ = body_source_map(db, id);
            let _ = signature_body_source_map(db, id);
            let _ = style_css(db, id);
            answers.push(Answers {
                docs: docs(db, id),
                body: body(db, id),
                signature_body: signature_body(db, id),
                body_resolution: body_resolution(db, id),
                signature_resolution: signature_resolution(db, id),
                body_kinds: body_kinds(db, id),
            });
        }
    }
    answers
}

/// A database with both files, every query asked, and the names of its queries' keys.
fn asked() -> (LarosDb, Keys, Vec<Answers>) {
    let mut db = LarosDb::with_event_logging();
    db.set_file(fp(PATH), SRC);
    db.set_file(fp(READER), READER_SRC);
    let answers = ask_every_query(&db);
    let keys = Keys::files(&db, &[PATH, READER])
        .items(&db, PATH)
        .items(&db, READER);
    forget_executed_queries(&db);
    (db, keys, answers)
}

/// What runs for [`PATH`] after an edit that moves the end of the declaration at `moved` and all
/// below it, beside `more`. Each declaration's two bodies, its documentation comment and its
/// `style` block are read from the new tree. The queries that read a lowered body run where a
/// place in it moved, and come out equal but for the maps. A record's block holds no code.
fn read_from_the_new_tree(moved: usize, more: &[(&str, &[&str])]) -> Vec<(String, String)> {
    let mut ran = queries(more);
    ran.extend(queries(&[
        (PATH, REPARSE),
        (PATH, &["validate", "file_item_source_map"]),
    ]));
    for (place, name) in DECLARATIONS.into_iter().enumerate() {
        ran.extend(queries(&[(
            name,
            &[
                "docs",
                "style_css",
                "lowered_body_pair",
                "lowered_signature_body_pair",
            ],
        )]));
        if place >= moved {
            ran.extend(queries(&[(
                name,
                &["signature_body", "signature_body_source_map"],
            )]));
            if name != "Row" {
                ran.extend(queries(&[(name, &["body", "body_source_map"])]));
            }
        }
    }
    ran.sort();
    ran
}

#[test]
fn white_space_or_a_comment_inside_a_type_runs_nothing_past_the_item_tree_and_the_bodies() {
    // The declaration that each type of `SRC` stands in.
    let places = [0, 1, 1, 1, 2, 3];
    assert_eq!(SRC.matches("string,number").count(), places.len());
    for (nth, declaration) in places.into_iter().enumerate() {
        for written in [
            "string, number",
            "string,\n  number",
            "string,<!-- c -->number",
        ] {
            let (at, before) = SRC.match_indices("string,number").nth(nth).expect("a type");
            let mut edited = String::from(SRC);
            edited.replace_range(at..at + before.len(), written);
            println!("{edited}");

            let (mut db, keys, answers) = asked();
            db.set_file(fp(PATH), edited);
            assert_eq!(ask_every_query(&db), answers);
            assert_eq!(
                executed_queries(&db, &keys),
                read_from_the_new_tree(declaration, &[])
            );
        }
    }
}

/// "Line endings may be `\n` or `\r\n`, and mean the same" (Language specification → Lexical
/// structure → Source text).
#[test]
fn a_file_saved_with_the_other_line_endings_runs_nothing_past_the_item_tree_and_the_bodies() {
    let (mut db, keys, answers) = asked();
    db.set_file(fp(PATH), SRC.replace('\n', "\r\n"));
    assert_eq!(ask_every_query(&db), answers);
    // The first line's declaration hasn't moved.
    assert_eq!(executed_queries(&db, &keys), read_from_the_new_tree(1, &[]));
}

/// Written types live strictly in the signature body, so `file_items` backdates on a type-only
/// edit: neither `file_exports` nor `file_scope_with_errors` runs, and neither `f`'s own block
/// nor any other declaration's bodies are resolved or classified again.
#[test]
fn another_parameter_type_resolves_that_signature_and_classifies_no_body_again() {
    let of_the_file: &[&str] = &["front_end_diagnostics"];
    for (written, moved) in [
        // As long as the one before, so nothing moves.
        ("Map<number,string> cells, (", DECLARATIONS.len()),
        ("Map<string,List<number>> cells, (", 1),
    ] {
        let (mut db, keys, before) = asked();
        db.set_file(
            fp(PATH),
            SRC.replace("Map<string,number> cells, (", written),
        );
        let after = ask_every_query(&db);

        // Only `f`'s signature differs, the second of the four declarations and `g`.
        assert_eq!(after.len(), DECLARATIONS.len() + 1);
        for (place, (after, before)) in after.iter().zip(&before).enumerate() {
            let is_f = place == 1;
            assert_eq!(after.signature_body != before.signature_body, is_f);
            assert_eq!(
                after.signature_resolution != before.signature_resolution,
                is_f
            );
            assert_eq!(after.docs, before.docs);
            assert_eq!(after.body, before.body);
            assert_eq!(after.body_resolution, before.body_resolution);
            assert_eq!(after.body_kinds, before.body_kinds);
        }

        let mut signature = vec!["signature_resolution"];
        if moved > 1 {
            signature.extend(["signature_body", "signature_body_source_map"]);
        }
        let mut expected = read_from_the_new_tree(moved, &[(PATH, of_the_file), ("f", &signature)]);
        if moved == DECLARATIONS.len() {
            // Same byte length and `ItemTree` has no written types, so `file_items_with_map`
            // backdates completely and neither `file_items` nor `file_item_source_map` runs.
            expected.retain(|(name, key)| {
                !(key == PATH && matches!(name.as_str(), "file_items" | "file_item_source_map"))
            });
        }
        assert_eq!(executed_queries(&db, &keys), expected, "{written}");
    }
}
