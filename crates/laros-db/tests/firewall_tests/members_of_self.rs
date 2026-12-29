//! What `self` has is asked for only by a method with a name that's found nowhere, `first` in place of
//! `self.first`. So an edit elsewhere in the file resolves that method again only when it changes what the
//! type has (Compiler → 10. The front end → Queries, and what an edit rebuilds).

use laros_db::{ItemId, LarosDb, file_items, front_end_diagnostics};
use laros_diagnostics::{Message, NoteId, messages::F007};

use crate::{
    Keys, Shown, executed_queries, forget_executed_queries, fp, nth_range, queries, shown,
};

const PATH: &str = "lib/user.lr";

/// `greet` lacks a `self.`, and `count` has no unknown name.
const FILE: &str = "record Tea { string name }
record User { string first; string last }
impl User {
  function void greet() { log.info(first) }
  function void count() { log.info(1) }
}
";

/// The error at the `first` in `greet`, which `src` has at its place `nth`.
fn error(src: &str, nth: usize, message: impl Into<Message>, written: &str) -> Shown {
    let at = nth_range(src, "first", nth);
    Shown {
        edit: Some((vec![format!("replace {at:?} with {written}")], false)),
        at: (String::from(PATH), Some(at)),
        text: Some(String::from("first")),
        ..Shown::saying(message)
    }
}

fn without_self(src: &str) -> Shown {
    let (kind, r#type) = (NoteId::AField, "User");
    let name = "first";
    error(src, 1, F007::OfSelf { name, kind, r#type }, "self.first")
}

fn keys(db: &LarosDb) -> Keys {
    let file = db.laros_file(&fp(PATH)).expect("a Laros file");
    let items = file_items(db, file);
    let [tea, user, block] = &items.items[..] else {
        panic!("two records and an impl: {:?}", items.items);
    };
    let [greet, count] = &block.inner[..] else {
        panic!("two methods: {:?}", block.inner);
    };
    [
        (tea, "Tea"),
        (user, "User"),
        (block, "the impl"),
        (greet, "greet"),
        (count, "count"),
    ]
    .into_iter()
    .fold(Keys::files(db, &[PATH]), |keys, (item, label)| {
        keys.item(ItemId::new(db, item.key.clone()), label)
    })
}

/// Asserts that [`FILE`] with `to` in place of `from`, which is as long, has the errors `errors`, and that
/// exactly `expected` runs for them beside what reads the file again.
#[track_caller]
fn assert_reruns(
    (from, to): (&str, &str),
    errors: impl Fn(&str) -> Vec<Shown>,
    expected: &[(&str, &[&str])],
) {
    let mut db = LarosDb::with_event_logging();
    db.set_file(fp(PATH), FILE);
    let found = |db: &LarosDb| {
        let file = db.laros_file(&fp(PATH)).expect("a Laros file");
        shown(db, &front_end_diagnostics(db, file))
    };
    assert_eq!(found(&db), [without_self(FILE)]);
    let keys = keys(&db);
    forget_executed_queries(&db);

    let after = FILE.replacen(from, to, 1);
    assert!(after != FILE && after.len() == FILE.len(), "{after}");
    db.set_file(fp(PATH), after.as_str());
    assert_eq!(found(&db), errors(&after), "{after}");
    let read: &[&str] = &[
        "parse",
        "validate",
        "file_items_with_map",
        "front_end_diagnostics",
    ];
    let lowered: &[&str] = &["lowered_body_pair", "lowered_signature_body_pair"];
    let mut by_key = vec![(PATH, read)];
    by_key.extend(["Tea", "User", "the impl", "greet", "count"].map(|item| (item, lowered)));
    by_key.extend_from_slice(expected);
    assert_eq!(executed_queries(&db, &keys), queries(&by_key), "{after}");
}

/// What runs over the file when a field has another name: its items are others, and its names aren't.
const OTHER_ITEMS: &[&str] = &[
    "file_items",
    "file_item_source_map",
    "file_scope_with_errors",
];

#[test]
fn an_edit_of_another_methods_body_does_not_ask_for_the_members_again() {
    assert_reruns(
        ("log.info(1)", "log.info(2)"),
        |src| vec![without_self(src)],
        &[("count", &["body", "body_resolution"])],
    );
}

/// The file's items are others now, so the members are looked up again, and come out the same.
#[test]
fn a_field_of_another_type_does_not_resolve_the_method_again() {
    assert_reruns(
        ("string name", "string size"),
        |src| vec![without_self(src)],
        &[
            (PATH, OTHER_ITEMS),
            ("greet", &["members_of_self"]),
            ("Tea", &["signature_body", "signature_resolution"]),
        ],
    );
}

#[test]
fn a_field_with_another_name_resolves_the_method_again() {
    assert_reruns(
        ("string first", "string given"),
        |src| {
            let name = "first";
            vec![error(src, 0, F007::UnknownOrAText { name }, "\"first\"")]
        },
        &[
            (PATH, OTHER_ITEMS),
            ("greet", &["members_of_self", "body_resolution"]),
            ("User", &["signature_body", "signature_resolution"]),
        ],
    );
}
