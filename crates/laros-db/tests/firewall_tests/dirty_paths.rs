//! The dirty paths of the firewall (Compiler → 10. The front end → Queries, and what an edit
//! rebuilds): a comment above a file's errors leaves its unplaced diagnostics equal, since their
//! anchors name nodes by id, while each placed one moves by exactly the bytes inserted; a new
//! `db/` file reruns the resolution of only the bodies that name `db`.

use laros_db::{
    ItemId, LarosDb, body_resolution, file_items, front_end_diagnostics, project_modules,
};
use laros_diagnostics::{
    Arg, Message, NoteId,
    messages::{F005, F007, F009, F028, F043},
};

use crate::{
    CONFIG, Keys, REPARSE, Shown, executed_queries, forget_executed_queries, fp, nth_range,
    queries, shown,
};

const ERRORS_SRC: &str = concat!(
    "import { Missing } from \"./other\"\n",
    "function number helper() { return 1 }\n",
    "function number helper() { return 2 }\n",
    "function number reads() { return nope }\n",
    "function void defaults(number a = b, number b = 1) {}\n",
);

/// The four errors of `ERRORS_SRC`, read through the database, with `prefix` written above it:
/// what the file's scope finds, in the order its imports and declarations are written, then
/// each declaration's.
fn errors_with(prefix: &str) -> Vec<Shown> {
    let src = format!("{prefix}{ERRORS_SRC}");
    let line = |n: usize| n + prefix.matches('\n').count();
    // `needle`, where `context` is written.
    let at = |message: Message, context: &str, needle: &str| {
        let start = nth_range(&src, context, 0).start + nth_range(context, needle, 0).start;
        Shown {
            at: (
                String::from("lib/errors.lr"),
                Some(start..start + needle.len() as u32),
            ),
            text: Some(needle.to_owned()),
            edit: None,
            ..Shown::saying(message)
        }
    };
    // The edit puts the name in quotes.
    let a_text = |error: Shown| {
        let (_, at) = &error.at;
        let change = format!("replace {:?} with \"nope\"", at.clone().expect("a place"));
        Shown {
            edit: Some((vec![change], false)),
            ..error
        }
    };
    vec![
        at(
            F028::OtherNames {
                name: "Missing",
                file: "lib/other.lr",
                names: NoteId::Names.with(["other"]),
            }
            .into(),
            "{ Missing }",
            "Missing",
        ),
        at(
            F005::AnythingElse {
                name: "helper",
                first: NoteId::OnLine.with([
                    Arg::from(NoteId::TheNamedFunction),
                    Arg::from(line(2).to_string()),
                ]),
            }
            .into(),
            "helper() { return 2 }",
            "helper",
        ),
        a_text(at(
            F007::UnknownOrAText { name: "nope" }.into(),
            "return nope",
            "nope",
        )),
        at(
            F009 {
                name: "a",
                later: "b",
            }
            .into(),
            "a = b",
            "b",
        ),
    ]
}

#[test]
fn a_comment_above_a_files_errors_keeps_them_equal_and_moves_each_place() {
    let mut db = LarosDb::with_event_logging();
    let path = fp("lib/errors.lr");
    db.set_file(fp("lib/other.lr"), "function number other() { return 1 }\n");
    let sf = db.set_file(path.clone(), ERRORS_SRC);

    let before = front_end_diagnostics(&db, sf.laros(&db).expect("a Laros file"));
    assert_eq!(shown(&db, &before), errors_with(""));
    let keys = Keys::files(&db, &["lib/errors.lr", "lib/other.lr"]).items(&db, "lib/errors.lr");
    forget_executed_queries(&db);

    let comment = "<!-- helpers for the page -->\n";
    db.set_file(path, format!("{comment}{ERRORS_SRC}"));
    let after = front_end_diagnostics(&db, sf.laros(&db).expect("a Laros file"));
    // The same list, by value: no anchor holds a position.
    assert_eq!(after, before);
    // Placed against the new text, each error moves down a line and by the comment's bytes.
    assert_eq!(shown(&db, &after), errors_with(comment));
    // Each of the four declarations is lowered again, its block and its signature, whose types
    // moved, and both bodies come out equal ("A comment or a blank line": the bodies and the
    // source maps run again, and every item and body comes out equal). So file scope and
    // resolution don't run again, and neither does `front_end_diagnostics`. The source map of
    // the one body and the one signature with an error is asked for, to place it, and
    // `lib/other.lr`, which didn't change, is read for nothing. The new text's lines are counted
    // once for both errors.
    let lowered: &[&str] = &[
        "lowered_body_pair",
        "body",
        "lowered_signature_body_pair",
        "signature_body",
    ];
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            ("lib/errors.lr", REPARSE),
            (
                "lib/errors.lr",
                &["validate", "file_item_source_map", "line_map"],
            ),
            ("helper", lowered),
            ("helper#1", lowered),
            ("reads", lowered),
            ("reads", &["body_source_map"]),
            ("defaults", lowered),
            ("defaults", &["signature_body_source_map"]),
        ])
    );
}

#[test]
fn a_new_db_file_reruns_only_the_resolutions_of_bodies_that_name_db() {
    let mut db = LarosDb::with_event_logging();
    let user = "lib/use.server.lr";
    let src = concat!(
        "function void fromDb() { log.info(db.orders) }\n",
        "function number plain() { return 1 }\n",
        "function void shadowed(string db) { log.info(db) }\n",
    );
    let sf = db.set_file(fp(user), src);
    let functions: Vec<_> = file_items(&db, sf.laros(&db).expect("a Laros file"))
        .items
        .iter()
        .map(|item| item.key.clone())
        .collect();
    let resolve_all = |db: &LarosDb| -> Vec<_> {
        functions
            .iter()
            .map(|key| body_resolution(db, ItemId::new(db, key.clone())))
            .collect()
    };
    let orders = laros_db::body(&db, ItemId::new(&db, functions[0].clone()))
        .exprs
        .iter()
        .find(
            |(_, e)| matches!(e, laros_hir::Expr::Field { name, .. } if name.as_str() == "orders"),
        )
        .map(|(id, _)| id)
        .expect("`db.orders`");
    let none = laros_base::ArenaMap::default();
    // No file is `db.orders` yet, which is the one error at its name.
    let [from_db, plain, shadowed] = &resolve_all(&db)[..] else {
        panic!("three functions");
    };
    assert_eq!(
        shown(&db, &from_db.diagnostics),
        [Shown {
            at: (String::from(user), Some(nth_range(src, "orders", 0))),
            text: Some(String::from("orders")),
            edit: None,
            ..Shown::saying(F043::NoFiles { name: "orders" })
        }]
    );
    assert_eq!(plain.diagnostics, []);
    assert_eq!(shadowed.diagnostics, []);
    assert_eq!(
        from_db.member_resolutions,
        laros_base::ArenaMap::from_iter([(orders, laros_hir::ProjectMember::Unknown)])
    );
    assert_eq!(plain.member_resolutions, none);
    assert_eq!(shadowed.member_resolutions, none);
    forget_executed_queries(&db);

    db.set_file(
        fp("db/orders.lr"),
        "record Order { string id }\n@reads()\nfunction List<Order> all() { return [] }\n",
    );
    let resolved = resolve_all(&db);
    // `fromDb` names the project's `db`, so it reads the project's modules, which read the new
    // file; `plain` names no module, and `shadowed`'s `db` is its own parameter. The file the
    // three are in is looked up again in the new list, and so is what the modules read: the files
    // of `db/`, the content files, and the config file, which this project doesn't have, so the
    // `env` names look for it in another letter case.
    let keys = Keys::files(&db, &[user, "db/orders.lr"])
        .items(&db, user)
        .path(&db, CONFIG)
        .folder(&db, "db");
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (user, &["file_at"]),
            ("db/orders.lr", REPARSE),
            ("db/orders.lr", &["file_at"]),
            (CONFIG, &["file_at"]),
            ("db/", &["files_in"]),
            ("", &["project_modules", "content_files", "env_names"]),
            ("fromDb", &["body_resolution"]),
        ])
    );
    // `db.orders` now names the new file, and its error is gone; `shadowed`'s `db` is its
    // parameter.
    for resolution in &resolved {
        assert_eq!(resolution.diagnostics, []);
    }
    assert_eq!(
        resolved[0].member_resolutions,
        laros_base::ArenaMap::from_iter([(
            orders,
            laros_hir::ProjectMember::DbFile(fp("db/orders.lr"))
        )])
    );
    assert_eq!(resolved[1].member_resolutions, none);
    assert_eq!(resolved[2].member_resolutions, none);
    assert!(project_modules(&db).db_files.contains_key("orders"));
}

#[test]
fn a_whitespace_edit_reparses_and_everything_after_the_item_tree_and_bodies_backdates() {
    let mut db = LarosDb::with_event_logging();
    let path = fp("lib/spaced.lr");
    let src = concat!(
        "function number add(number a, number b = 1) {\n",
        "  return a + b\n",
        "}\n",
        "number total = add(1)\n",
    );
    let sf = db.set_file(path.clone(), src);
    let items: Vec<_> = file_items(&db, sf.laros(&db).expect("a Laros file"))
        .items
        .iter()
        .map(|item| item.key.clone())
        .collect();
    let resolve_all = |db: &LarosDb| {
        assert_eq!(
            front_end_diagnostics(db, sf.laros(db).expect("a Laros file")).as_ref(),
            &[]
        );
        let _ = laros_db::file_exports(db, sf.laros(db).expect("a Laros file"));
        items
            .iter()
            .map(|key| {
                let id = ItemId::new(db, key.clone());
                let _ = laros_db::body_kinds(db, id);
                let _ = laros_db::signature_resolution(db, id);
                (laros_db::body(db, id), laros_db::signature_body(db, id))
            })
            .collect::<Vec<_>>()
    };
    let bodies = resolve_all(&db);
    let keys = Keys::files(&db, &["lib/spaced.lr"]).items(&db, "lib/spaced.lr");
    forget_executed_queries(&db);

    db.set_file(
        path,
        concat!(
            "function number add(number a,   number b = 1) {\n",
            "\n",
            "      return a  +  b\n",
            "}\n",
            "\n\n",
            "number total =   add(1)\n",
        ),
    );
    assert_eq!(resolve_all(&db), bodies);
    // `parse` is `no_eq`, so what reads it reruns; every value made from it is equal and
    // backdates there. A signature body holds the signature's types, whose places moved in both
    // declarations (`b`'s type in `add`, `total`'s own below it), so both run again and come
    // out equal, and no `signature_resolution` runs. `front_end_diagnostics` doesn't either.
    let lowered: &[&str] = &[
        "lowered_body_pair",
        "body",
        "lowered_signature_body_pair",
        "signature_body",
    ];
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            ("lib/spaced.lr", REPARSE),
            ("lib/spaced.lr", &["validate", "file_item_source_map"]),
            ("add", lowered),
            ("total", lowered),
        ])
    );
}
