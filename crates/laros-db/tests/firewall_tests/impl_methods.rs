//! What an edit inside an `impl` reruns for its other methods. Each method is an item of its own,
//! lowered from its own node, so an edit in one leaves the others' names resolved (Compiler → 10.
//! The front end → Queries, and what an edit rebuilds). The names a syntax error refuses in the
//! `impl`'s head, like the `T` of `impl Paged<T>`, reach every method's bodies, so there they're
//! tested too: only an edit of the head itself resolves the methods again.

use laros_db::{ItemId, LarosDb, SourceFile, file_items, front_end_diagnostics};
use laros_diagnostics::Code;

use crate::{
    Keys, Shown, executed_queries, forget_executed_queries, fp, nth_range, queries, shown,
};

const PATH: &str = "lib/paged.lr";

/// An `impl` whose head refuses the `T` that its two methods use.
const REFUSED: &str = concat!(
    "record Paged { number total }\n",
    "impl Paged<T> {\n",
    "  function T first(T x) {\n",
    "    T y = x\n",
    "    return y\n",
    "  }\n",
    "  function T last(T x) {\n",
    "    T z = x\n",
    "    return z\n",
    "  }\n",
    "}\n",
);

/// [`REFUSED`] with nothing refused: its methods use `string`.
fn plain() -> String {
    REFUSED.replace("<T>", "").replace("T ", "string ")
}

/// Asserts that `edit`, made to [`REFUSED`] and to [`plain`], reruns exactly `expected` beside
/// the queries of the file, and that the errors stay as they were.
#[track_caller]
fn assert_reruns(edit: impl Fn(&str) -> String, reparse: &[&str], expected: &[(&str, &[&str])]) {
    let plain = plain();
    for before in [REFUSED, &plain] {
        let after = edit(before);
        assert_ne!(after, before, "the edit changes nothing");
        let refused = |src: &str| {
            let list = src.contains("<T>").then(|| takes_none(src, "<T>"));
            Vec::from_iter(list)
        };
        let mut db = LarosDb::with_event_logging();
        let file = db.set_file(fp(PATH), before);
        assert_eq!(errors(&db, file), refused(before));
        let keys = keys(&db, file);
        forget_executed_queries(&db);

        db.set_file(fp(PATH), after.as_str());
        assert_eq!(errors(&db, file), refused(&after));
        let mut by_key = vec![(PATH, reparse)];
        by_key.extend_from_slice(expected);
        assert_eq!(executed_queries(&db, &keys), queries(&by_key), "{after}");
    }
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
        code: Code::S114,
        at: (String::from(PATH), Some(nth_range(src, list, 0))),
        text: Some(String::from(list)),
        message: String::from("the type in an `impl` takes no type parameters"),
        fix: String::from(
            "Write a generic function instead, like `function boolean isEmpty<T>(Paged<T> page)`.",
        ),
        edit: None,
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

/// The head refuses `U` now, so `T` is a type declared nowhere in every body of both methods.
#[test]
fn an_edit_of_the_names_the_head_refuses_resolves_every_method_again() {
    let mut db = LarosDb::with_event_logging();
    let file = db.set_file(fp(PATH), REFUSED);
    assert_eq!(errors(&db, file), [takes_none(REFUSED, "<T>")]);
    let keys = keys(&db, file);
    forget_executed_queries(&db);

    let after = REFUSED.replace("<T>", "<U>");
    db.set_file(fp(PATH), after.as_str());
    let no_type_t = |text: &str, nth: usize| {
        let start = nth_range(&after, text, nth).start;
        Shown {
            code: Code::F034,
            at: (String::from(PATH), Some(start..start + 1)),
            text: Some(String::from("T")),
            message: String::from("no type named T is declared or imported"),
            fix: String::from("Check the spelling, or import it: import { T } from \"…\"."),
            edit: None,
        }
    };
    // A declaration's block is reported before its signature.
    assert_eq!(
        errors(&db, file),
        [
            takes_none(&after, "<U>"),
            no_type_t("T y", 0),
            no_type_t("T first", 0),
            no_type_t("T x", 0),
            no_type_t("T z", 0),
            no_type_t("T last", 0),
            no_type_t("T x", 1),
        ]
    );
    // The `impl` holds the head, so its own two bodies are resolved again too. Each method's
    // errors are placed through its maps. `T` is the file's first unknown name, so what the file
    // offers for one is made now, once, and each block that writes it asks for its clauses' names.
    let resolved: &[&str] = &[
        "body",
        "body_resolution",
        "signature_body",
        "signature_resolution",
    ];
    let mapped: &[&str] = &["body_source_map", "signature_body_source_map"];
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (PATH, MOVED),
            (PATH, &["names_to_offer"]),
            LISTED,
            ("Paged", LOWERED),
            ("the impl", LOWERED),
            ("the impl", resolved),
            ("first", LOWERED),
            ("first", resolved),
            ("first", mapped),
            ("first", &["provided_names"]),
            ("last", LOWERED),
            ("last", resolved),
            ("last", mapped),
            ("last", &["provided_names"]),
        ])
    );
}
