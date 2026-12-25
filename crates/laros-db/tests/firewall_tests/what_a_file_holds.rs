//! What a file holds is checked over the file's kind and its items (`F057` to `F060`), with the file's list of
//! errors and in no query of its own. Both come out equal after an edit inside a body, a comment or a
//! space, so nothing is checked again. And it's no part of the file's scope, so a declaration in the wrong
//! file makes no body resolve again (Compiler → 10. The front end → Queries, and what an edit rebuilds).

use laros_db::{ItemId, LarosDb, file_items, front_end_diagnostics};
use laros_diagnostics::Code;

use crate::{
    Keys, Shown, executed_queries, forget_executed_queries, fp, nth_range, queries, shown,
};

const PAGE: &str = "routes/page.lr";
const LIB: &str = "lib/a.lr";

const PAGE_TEXT: &str = concat!(
    "function number twice(number n) { return n + n }\n",
    "page Home() {\n",
    "  <h1>@{twice(2)}</h1>\n",
    "}\n",
    "page About() {\n",
    "  <h1>About</h1>\n",
    "}\n",
);

const LIB_TEXT: &str = concat!(
    "function number twice(number n) { return n + n }\n",
    "function number four() { return twice(2) }\n",
);

/// The errors of the file at `path`.
fn errors(db: &LarosDb, path: &str) -> Vec<Shown> {
    let file = db.laros_file(&fp(path)).expect("a Laros file");
    shown(db, &front_end_diagnostics(db, file))
}

/// `F058`, at the word of `About` in `text`, the page's file: the second `page` there. It names the line of
/// the first one, `Home`.
fn second_page(text: &str) -> Shown {
    let at = nth_range(text, "page", 1);
    let first = nth_range(text, "page", 0).start as usize;
    let line = text[..first].matches('\n').count() + 1;
    Shown {
        code: Code::F058,
        at: (String::from(PAGE), Some(at.clone())),
        text: Some(String::from("page")),
        message: format!("This file already has a page, on line {line}"),
        fix: String::from(
            "To make another page, put it in a `page.lr` in a folder of its own: \
             `routes/cart/page.lr` is `/cart`.\n\
             If it's only a part of a page, make it a component: write `component` in place of `page`.",
        ),
        edit: Some((vec![format!("replace {at:?} with component")], false)),
    }
}

/// `F060`, at the first `export` of `text`, the ordinary file.
fn exported(text: &str) -> Shown {
    Shown {
        code: Code::F060,
        at: (String::from(LIB), Some(nth_range(text, "export", 0))),
        text: Some(String::from("export")),
        message: String::from(
            "You don't need `export` here, because other files can import everything in this one",
        ),
        fix: String::from("Take it out."),
        // `laros fix` takes it away, with the blank behind it.
        edit: Some((
            vec![format!("replace {:?} with ", nth_range(text, "export ", 0))],
            true,
        )),
    }
}

/// A database with `text` at `path`, whose errors have been asked for once, and its keys.
fn asked(path: &str, text: &str) -> (LarosDb, Keys) {
    let mut db = LarosDb::with_event_logging();
    db.set_file(fp(path), text);
    let _ = errors(&db, path);
    let keys = Keys::files(&db, &[path]).items(&db, path);
    forget_executed_queries(&db);
    (db, keys)
}

/// The queries that read a file again after an edit that moves something in it, and place its error.
const MOVED: &[&str] = &[
    "parse",
    "validate",
    "file_items_with_map",
    "file_items",
    "file_item_source_map",
];

/// The queries that read an item's two bodies again. Each comes out equal where neither it nor its
/// place changed.
const LOWERED: &[&str] = &["lowered_body_pair", "lowered_signature_body_pair"];

/// Text of the page, what stands there after the edit, and the queries that run then, each group for its
/// file or its item.
type Edit = (
    &'static str,
    &'static str,
    &'static [(&'static str, &'static [&'static str])],
);

/// No body whose code is the same is resolved again, and nothing runs for the error. It moves with its text
/// all the same, and so does the line that it names.
#[test]
fn an_edit_in_a_body_a_comment_or_a_space_does_not_check_again_what_a_file_holds() {
    // What runs beside reading the text and the bodies again: a body whose place moved comes out
    // equal, and only one whose code changed is resolved again.
    let edits: [Edit; 7] = [
        (
            "n + n",
            "n + n + 1",
            &[
                (PAGE, MOVED),
                (PAGE, &["front_end_diagnostics"]),
                ("twice", &["body", "body_resolution"]),
                ("Home", &["body"]),
                ("About", &["body"]),
            ],
        ),
        // As long as before, so nothing moves, and even the file's items aren't read again.
        (
            "<h1>@{twice(2)}</h1>",
            "<h2>@{twice(3)}</h2>",
            &[
                (PAGE, &["parse", "validate", "file_items_with_map"]),
                (PAGE, &["front_end_diagnostics"]),
                ("Home", &["body", "body_resolution"]),
            ],
        ),
        // Above everything: each declaration moves, and so does the line of the first page.
        (
            "function number twice",
            "\n\nfunction number twice",
            &[
                (PAGE, MOVED),
                ("twice", &["body", "signature_body"]),
                ("Home", &["body"]),
                ("About", &["body"]),
            ],
        ),
        (
            "function number twice",
            "<!-- Twice\n     as many. -->\nfunction number twice",
            &[
                (PAGE, MOVED),
                ("twice", &["body", "signature_body"]),
                ("Home", &["body"]),
                ("About", &["body"]),
            ],
        ),
        (
            "page Home",
            "<!-- The first. -->\npage Home",
            &[(PAGE, MOVED), ("Home", &["body"]), ("About", &["body"])],
        ),
        (
            "  <h1>About",
            "  <!-- The second. -->\n  <h1>About",
            &[(PAGE, MOVED), ("About", &["body"])],
        ),
        (
            "page About() {\n",
            "\n\npage   About()   {\n\n",
            &[(PAGE, MOVED), ("About", &["body"])],
        ),
    ];
    for (old, new, expected) in edits {
        let (mut db, keys) = asked(PAGE, PAGE_TEXT);
        let text = PAGE_TEXT.replacen(old, new, 1);
        assert_ne!(text, PAGE_TEXT);
        db.set_file(fp(PAGE), text.as_str());
        assert_eq!(errors(&db, PAGE), [second_page(&text)]);
        let read_again: [(&str, &[&str]); 4] = [
            // The error's text has the line of the first page.
            (PAGE, &["line_map"]),
            ("twice", LOWERED),
            ("Home", LOWERED),
            ("About", LOWERED),
        ];
        assert_eq!(
            executed_queries(&db, &keys),
            queries(&[&read_again, expected].concat()),
            "{new:?}"
        );
    }
}

/// A file's scope and its list of errors: they read the file's items, which changed. The scope comes out
/// equal, so neither its names nor its errors are taken from it again.
const OF_THE_ITEMS: &[&str] = &["file_scope_with_errors", "front_end_diagnostics"];

/// A block with no name of its own adds none to the file's scope, so that comes out equal, and no body
/// but the block's own is resolved.
#[test]
fn a_new_misplaced_declaration_makes_no_other_body_resolve_again() {
    let (mut db, keys) = asked(LIB, LIB_TEXT);
    let block = "tokens { color { ink: \"black\" } }\n";
    let text = format!("{LIB_TEXT}{block}");
    db.set_file(fp(LIB), text.as_str());
    assert_eq!(
        errors(&db, LIB),
        [Shown {
            code: Code::F057,
            at: (String::from(LIB), Some(nth_range(&text, "tokens", 0))),
            text: Some(String::from("tokens")),
            message: String::from(
                "`tokens` goes in the file `tokens.lr`, in the top folder of your project",
            ),
            fix: String::from("Move it there. If you don't have that file yet, make it."),
            edit: None,
        }]
    );
    let file = db.laros_file(&fp(LIB)).expect("a Laros file");
    let items = file_items(&db, file);
    let added = items.all_items().last().expect("the block").key.clone();
    let keys = keys.item(ItemId::new(&db, added), "the block");
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (LIB, MOVED),
            (LIB, OF_THE_ITEMS),
            ("twice", LOWERED),
            ("four", LOWERED),
            ("the block", LOWERED),
            (
                "the block",
                &[
                    "body",
                    "body_resolution",
                    "signature_body",
                    "signature_resolution",
                ],
            ),
        ])
    );
}

/// The word isn't part of a declaration's name, its signature or its body.
#[test]
fn a_new_export_in_the_wrong_file_makes_no_body_resolve_again() {
    let (mut db, keys) = asked(LIB, LIB_TEXT);
    let text = LIB_TEXT.replacen("function number four", "export function number four", 1);
    // `four` moved, and what it says is the same.
    let ran: [(&str, &[&str]); 5] = [
        (LIB, OF_THE_ITEMS),
        (LIB, MOVED),
        ("twice", LOWERED),
        ("four", LOWERED),
        ("four", &["body", "signature_body"]),
    ];
    db.set_file(fp(LIB), text.as_str());
    assert_eq!(errors(&db, LIB), [exported(&text)]);
    assert_eq!(executed_queries(&db, &keys), queries(&ran));
    // Neither does taking it away. The error's place was read, so it's read again to see that the errors
    // are others now.
    db.set_file(fp(LIB), LIB_TEXT);
    assert_eq!(errors(&db, LIB), []);
    assert_eq!(executed_queries(&db, &keys), queries(&ran));
}

/// Each file's answer is its own: an edit of one checks no other again.
#[test]
fn a_new_misplaced_declaration_checks_no_other_file_again() {
    let mut db = LarosDb::with_event_logging();
    db.set_file(fp(LIB), LIB_TEXT);
    db.set_file(fp(PAGE), PAGE_TEXT);
    let _ = (errors(&db, LIB), errors(&db, PAGE));
    let keys = Keys::files(&db, &[LIB, PAGE]).items(&db, LIB);
    forget_executed_queries(&db);
    db.set_file(fp(LIB), LIB_TEXT.replacen("function", "export function", 1));
    let _ = errors(&db, LIB);
    forget_executed_queries(&db);
    assert_eq!(errors(&db, PAGE), [second_page(PAGE_TEXT)]);
    assert_eq!(executed_queries(&db, &keys), queries(&[]));
}
