//! What an edit inside an `impl` reruns for its other methods. Each method is an item of its own,
//! lowered from its own node, so an edit in one leaves the others' names resolved (Compiler → 10.
//! The front end → Queries, and what an edit rebuilds). The names a syntax error refuses in an
//! `interface`'s head, like the `T` of `interface Paged<T>`, reach every function's bodies, so there only
//! an edit of the head itself resolves them again.

use laros_db::{ItemId, LarosDb, SourceFile, file_items, front_end_diagnostics};
use laros_diagnostics::{
    NoteId,
    messages::{F034, S114},
};

use crate::{
    Keys, Shown, executed_queries, forget_executed_queries, fp, nth_range, queries, shown,
};

const PATH: &str = "lib/paged.lr";

const TWO_METHODS: &str = concat!(
    "record Paged { number total }\n",
    "impl Paged {\n",
    "  function string first(string x) {\n",
    "    string y = x\n",
    "    return y\n",
    "  }\n",
    "  function string last(string x) {\n",
    "    string z = x\n",
    "    return z\n",
    "  }\n",
    "}\n",
);

/// Asserts that `edit`, made to [`TWO_METHODS`], reruns exactly `expected` beside the queries of the
/// file, which has no error before it and none after it.
#[track_caller]
fn assert_reruns(edit: impl Fn(&str) -> String, reparse: &[&str], expected: &[(&str, &[&str])]) {
    let after = edit(TWO_METHODS);
    assert_ne!(after, TWO_METHODS, "the edit changes nothing");
    let mut db = LarosDb::with_event_logging();
    let file = db.set_file(fp(PATH), TWO_METHODS);
    assert_eq!(errors(&db, file), []);
    let keys = keys(&db, file);
    forget_executed_queries(&db);

    db.set_file(fp(PATH), after.as_str());
    assert_eq!(errors(&db, file), []);
    let mut by_key = vec![(PATH, reparse)];
    by_key.extend_from_slice(expected);
    assert_eq!(executed_queries(&db, &keys), queries(&by_key), "{after}");
}

fn errors(db: &LarosDb, file: SourceFile) -> Vec<Shown> {
    shown(
        db,
        &front_end_diagnostics(db, file.laros(db).expect("a Laros file")),
    )
}

/// The keys of the file, its record, its `impl` and the `impl`'s two methods.
fn keys(db: &LarosDb, file: SourceFile) -> Keys {
    let items = file_items(db, file.laros(db).expect("a Laros file"));
    let [paged, block] = &items.items[..] else {
        panic!("a record and an impl: {:?}", items.items);
    };
    let [first, last] = &block.inner[..] else {
        panic!("two methods: {:?}", block.inner);
    };
    [
        (paged, "Paged"),
        (block, "the impl"),
        (first, "first"),
        (last, "last"),
    ]
    .into_iter()
    .fold(Keys::files(db, &[PATH]), |keys, (item, label)| {
        keys.item(ItemId::new(db, item.key.clone()), label)
    })
}

fn takes_none(src: &str, list: &str) -> Shown {
    Shown {
        at: (String::from(PATH), Some(nth_range(src, list, 0))),
        text: Some(String::from(list)),
        edit: None,
        ..Shown::saying(S114 {
            kind: NoteId::AnInterface,
            fix: NoteId::RemoveIt.with([list]),
        })
    }
}

/// What lowering runs for a declaration that isn't the one edited, and hasn't moved.
const LOWERED: &[&str] = &["lowered_body_pair", "lowered_signature_body_pair"];

/// The queries of the file for an edit that moves what's below it.
const MOVED: &[&str] = &[
    "parse",
    "validate",
    "file_items_with_map",
    "file_items",
    "file_item_source_map",
];

/// The queries of the file for an edit that moves nothing.
const IN_PLACE: &[&str] = &["parse", "validate", "file_items_with_map"];

/// What lists the file's errors again: a name was resolved again, or an error changed.
const LISTED: (&str, &[&str]) = (PATH, &["front_end_diagnostics"]);

/// The comment moves everything below it, so both bodies of `last` run again and come out equal.
/// No name is resolved again and no error changed, so the file's errors aren't listed again.
#[test]
fn a_comment_in_a_methods_body_resolves_no_method_again() {
    assert_reruns(
        |src| src.replacen("    return y\n", "    <!-- the same -->\n    return y\n", 1),
        MOVED,
        &[
            ("Paged", LOWERED),
            ("the impl", LOWERED),
            ("first", LOWERED),
            ("first", &["body"]),
            ("last", LOWERED),
            ("last", &["body", "signature_body"]),
        ],
    );
}

#[test]
fn a_comment_between_two_methods_resolves_neither_again() {
    assert_reruns(
        |src| {
            let at = src.rfind("  function").expect("the second method");
            format!("{}  <!-- the last one -->\n{}", &src[..at], &src[at..])
        },
        MOVED,
        &[
            ("Paged", LOWERED),
            ("the impl", LOWERED),
            ("first", LOWERED),
            ("last", LOWERED),
            ("last", &["body", "signature_body"]),
        ],
    );
}

#[test]
fn an_edit_in_a_methods_body_resolves_that_body_alone() {
    // `x` is as long as `y`, so nothing moves.
    assert_reruns(
        |src| src.replacen("return y", "return x", 1),
        IN_PLACE,
        &[
            LISTED,
            ("Paged", LOWERED),
            ("the impl", LOWERED),
            ("first", LOWERED),
            ("first", &["body", "body_resolution"]),
            ("last", LOWERED),
        ],
    );
    // This one moves `last`.
    assert_reruns(
        |src| src.replacen("return y", "return x ?? y", 1),
        MOVED,
        &[
            LISTED,
            ("Paged", LOWERED),
            ("the impl", LOWERED),
            ("first", LOWERED),
            ("first", &["body", "body_resolution"]),
            ("last", LOWERED),
            ("last", &["body", "signature_body"]),
        ],
    );
}

/// An `interface` whose head refuses the `T` that its two functions use.
const REFUSED: &str = concat!(
    "interface Paged<T> {\n",
    "  function T first(T x)\n",
    "  function T last(T x)\n",
    "}\n",
);

/// The head refuses `U` now, so `T` is a type declared nowhere in the head of both functions.
#[test]
fn an_edit_of_the_names_the_head_refuses_resolves_every_function_again() {
    let mut db = LarosDb::with_event_logging();
    let file = db.set_file(fp(PATH), REFUSED);
    assert_eq!(errors(&db, file), [takes_none(REFUSED, "<T>")]);
    let items = file_items(&db, file.laros(&db).expect("a Laros file"));
    let [head] = &items.items[..] else {
        panic!("an interface: {:?}", items.items);
    };
    let [first, last] = &head.inner[..] else {
        panic!("two functions: {:?}", head.inner);
    };
    let keys = [(head, "the head"), (first, "first"), (last, "last")]
        .into_iter()
        .fold(Keys::files(&db, &[PATH]), |keys, (item, label)| {
            keys.item(ItemId::new(&db, item.key.clone()), label)
        });
    forget_executed_queries(&db);

    let after = REFUSED.replace("<T>", "<U>");
    db.set_file(fp(PATH), after.as_str());
    let no_type_t = |text: &str| {
        let start = nth_range(&after, text, 0).start;
        Shown {
            at: (String::from(PATH), Some(start..start + 1)),
            text: Some(String::from("T")),
            edit: None,
            ..Shown::saying(F034::SingleLetter { name: "T" })
        }
    };
    // It's told once for a function.
    assert_eq!(
        errors(&db, file),
        [
            takes_none(&after, "<U>"),
            no_type_t("T first"),
            no_type_t("T last"),
        ]
    );
    // The head's own two bodies are resolved again too. Each function's error is placed through its
    // map. `T` is the file's first unknown name, so what the file offers for one is made now, once. The
    // head's own error quotes the list, whose tokens come from the new text.
    let resolved: &[&str] = &[
        "body",
        "body_resolution",
        "signature_body",
        "signature_resolution",
    ];
    let mapped: &[&str] = &["signature_body_source_map"];
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (PATH, MOVED),
            (PATH, &["names_to_offer", "token_list"]),
            LISTED,
            ("the head", LOWERED),
            ("the head", resolved),
            ("first", LOWERED),
            ("first", resolved),
            ("first", mapped),
            ("last", LOWERED),
            ("last", resolved),
            ("last", mapped),
        ])
    );
}
