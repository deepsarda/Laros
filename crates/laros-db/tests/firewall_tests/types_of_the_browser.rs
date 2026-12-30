//! What's read of the browser's types (API reference → 12.6 The `dom` module). There are thousands, so one is read only
//! when a program needs it, and no other with it. No edit changes one, so it's read once.

use laros_base::{ItemKey, ItemKind, ItemName, Name};
use laros_db::{ItemId, LarosDb, file_items, infer};

use crate::{Keys, REPARSE, executed_queries, forget_executed_queries, fp, queries};

const PAGE: &str = "ui/page.component.lr";
const LIB: &str = "lib/size.lr";

fn check(db: &LarosDb, path: &str) {
    let file = db.laros_file(&fp(path)).expect("a Laros file");
    for item in file_items(db, file).all_items() {
        let result = infer(db, ItemId::new(db, item.key.clone()));
        assert_eq!(result.diagnostics, [], "{path}");
    }
}

/// Asserts that a new project with only `text` in the file `path` reads the browser's `types`, each once, and no other.
#[track_caller]
fn assert_reads(path: &str, text: &str, types: &[&str]) {
    let mut db = LarosDb::with_event_logging();
    db.set_file(fp(path), text);
    check(&db, path);
    let files: Vec<String> = types.iter().map(|name| in_dom(name)).collect();
    let files: Vec<&str> = files.iter().map(String::as_str).collect();
    let mut read = executed_queries(&db, &Keys::files(&db, &files));
    read.retain(|(query, _)| query == "browser_type");
    let expected: Vec<_> = files
        .iter()
        .map(|&file| (file, &["browser_type"][..]))
        .collect();
    assert_eq!(read, queries(&expected), "{text}");
}

/// The file that the type `name` is looked up in.
fn in_dom(name: &str) -> String {
    format!(".laros/dom/{name}")
}

#[test]
fn a_program_without_dom_reads_no_type_of_the_browser() {
    assert_reads(
        LIB,
        "function number twice(number n) { return n * 2 }\n",
        &[],
    );
    // A handler gets an event, and none of these asks for it.
    assert_reads(
        PAGE,
        "\
component Page(string title) {
  mut number count = 0
  <Window on:keydown=@{() => count += 1} />
  <button on:click=@{() => count += 1}>@{title}</button>
  <input aria-label=\"a\" on:input=@{() => log.info(\"a\", v: title)} />
}
",
        &[],
    );
}

#[test]
fn a_type_is_read_without_those_that_it_names() {
    // Its `view` is a `dom.Window`, and its `target` a `dom.EventTarget`.
    assert_reads(
        LIB,
        "function number across(dom.MouseEvent e) { return e.clientX }\n",
        &["MouseEvent"],
    );
    assert_reads(
        LIB,
        "function number? wide(dom.MouseEvent e) { return e.view?.innerWidth }\n",
        &["MouseEvent", "Window"],
    );
}

/// The lists of the elements and their events say which types those are.
#[test]
fn a_handler_and_a_ref_read_the_types_of_their_element() {
    assert_reads(
        PAGE,
        "component Page() { <button on:click=@{(dom.MouseEvent e) => log.info(\"a\", x: e.clientX)}>a</button> }\n",
        &[
            "HTMLElementEventMap",
            "HTMLElementTagNameMap",
            "MouseEvent",
            "PointerEvent",
            "SVGElementTagNameMap",
        ],
    );
    assert_reads(
        PAGE,
        "component Page() {\n  ref dom.HTMLElement box\n  <div ref=@{box}>a</div>\n}\n",
        &[
            "HTMLDivElement",
            "HTMLElement",
            "HTMLElementTagNameMap",
            "SVGElementTagNameMap",
        ],
    );
}

/// What runs for every function of a file whose text is new. It comes out equal for one that nothing moved.
const LOWERED: [&str; 2] = ["lowered_body_pair", "lowered_signature_body_pair"];

#[test]
fn no_edit_reads_a_type_of_the_browser_again() {
    let text = "\
<!-- For the mouse. -->
function number across(dom.MouseEvent e) { return e.clientX }
function number twice(number n) { return n * 2 }
";
    let mut db = LarosDb::with_event_logging();
    db.set_file(fp(LIB), text);
    check(&db, LIB);
    let key_event = in_dom("KeyboardEvent");
    let of_the_browser = ItemKey {
        file: fp(&key_event),
        kind: ItemKind::Interface,
        name: ItemName::Ident(Name::new("KeyboardEvent")),
        nth: 0,
        container: None,
    };
    let keys = Keys::files(&db, &[LIB, &key_event])
        .items(&db, LIB)
        .item(ItemId::new(&db, of_the_browser), "KeyboardEvent");
    let read_file = [REPARSE, &["file_item_source_map"]].concat();
    let mut after = |new: &str| {
        forget_executed_queries(&db);
        db.set_file(fp(LIB), new);
        check(&db, LIB);
        executed_queries(&db, &keys)
    };

    // A comment, which moves both functions.
    let moved = [&LOWERED[..], &["body", "signature_body"]].concat();
    let commented = text.replace("For the mouse", "For the mouse and the keys");
    assert_eq!(
        after(&commented),
        queries(&[(LIB, &read_file), ("across", &moved), ("twice", &moved)])
    );
    // Another field of the event, which moves nothing.
    let new_body = [
        &LOWERED[..],
        &["body", "body_kinds", "body_resolution", "infer"],
    ]
    .concat();
    let down = commented.replace("e.clientX", "e.clientY");
    assert_eq!(
        after(&down),
        queries(&[
            (LIB, &["parse", "validate", "file_items_with_map"]),
            ("across", &new_body),
            ("twice", &LOWERED),
        ])
    );
    // Another type is read, and the first one isn't again.
    let with_a_key = down
        .replace("twice(number n)", "twice(dom.KeyboardEvent n)")
        .replace("n * 2", "n.location * 2");
    let new_signature = ["signature_body", "signature_resolution", "signature"];
    assert_eq!(
        after(&with_a_key),
        queries(&[
            (LIB, &read_file),
            ("across", &LOWERED),
            ("twice", &[&new_body[..], &new_signature].concat()),
            (&key_event, &["browser_type"]),
            ("KeyboardEvent", &["type_decl"]),
        ])
    );
}
