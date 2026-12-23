//! Files set from the bytes read from disk ([`LarosDb::set_file_bytes`]). A file that isn't
//! valid UTF-8 is "one compile error, for the whole file: each broken sequence of bytes is read
//! as one U+FFFD … and the rest of the file is read as usual" (Language specification → Lexical
//! structure → Source text), and the error names "the first bad byte and its line" (Compiler →
//! 10. The front end → Errors the lexer finds). It's a fact of the bytes, not of the text they
//! read as, so an edit can change it and leave the text as it was.

use laros_db::{
    ItemId, LarosDb, SourceFile, body_resolution, file_items, front_end_diagnostics, parse,
    placed_diagnostics, signature_resolution,
};
use laros_diagnostics::{Anchor, Arg, Code, CommandKind, Diagnostic};

use crate::{Keys, REPARSE, Shown, executed_queries, forget_executed_queries, fp, queries, shown};

const PATH: &str = "lib/bytes.lr";

/// The one error of `lib/bytes.lr`, read with a broken byte: at the whole file, with no bytes of
/// its own.
fn not_utf8(byte: &str, line: u32) -> Shown {
    Shown {
        code: Code::S001,
        at: (String::from(PATH), None),
        text: None,
        message: format!(
            "this file isn't valid UTF-8: byte {byte} at line {line} isn't part of any character"
        ),
        fix: String::from(
            "Save the file as UTF-8. Until then, each broken byte sequence reads as U+FFFD.",
        ),
        edit: None,
    }
}

fn diagnostics(db: &LarosDb, file: SourceFile) -> Vec<Diagnostic> {
    front_end_diagnostics(db, file.laros(db).expect("a Laros file")).to_vec()
}

/// Three broken sequences, on lines 1, 2 and 4: a character of three bytes cut short after two
/// (one U+FFFD), two bytes that no character can start with or go on with (one each), and a
/// Latin-1 `é` in a string. The file has one error, which names the first; a string and a
/// comment holding a U+FFFD are an ordinary string and comment.
#[test]
fn a_file_with_several_broken_sequences_has_one_error_naming_the_first() {
    let mut db = LarosDb::new();
    let file = db.set_file_bytes(
        fp(PATH),
        b"<!-- \xE2\x82 -->\n<!-- \xFF\x80 -->\nfunction string name() {\n  return \"caf\xE9\"\n}\n",
    );
    let text = concat!(
        "<!-- \u{FFFD} -->\n",
        "<!-- \u{FFFD}\u{FFFD} -->\n",
        "function string name() {\n",
        "  return \"caf\u{FFFD}\"\n",
        "}\n",
    );
    assert_eq!(&*file.text(&db), text);
    let laros = file.laros(&db).expect("a Laros file");
    assert_eq!(parse(&db, laros).syntax().text().to_string(), text);
    let found = diagnostics(&db, file);
    assert_eq!(
        found,
        [Diagnostic::new(
            Code::S001,
            Anchor::File(fp(PATH)),
            [Arg::Text("0xE2".into()), Arg::Count(1)],
        )]
    );
    assert_eq!(shown(&db, &found), [not_utf8("0xE2", 1)]);
}

/// The error is for Laros source: an image, which is never UTF-8, is a file of the project like
/// any other, and reports nothing.
#[test]
fn an_images_bytes_are_no_error() {
    let mut db = LarosDb::new();
    let image = db.set_file_bytes(fp("assets/hero.png"), b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR");
    assert_eq!(
        &*image.text(&db),
        "\u{FFFD}PNG\r\n\u{1a}\n\0\0\0\rIHDR",
        "the bytes read as any file's do"
    );
    assert_eq!(placed_diagnostics(&db, CommandKind::Check), []);
}

/// One save of a file, the errors it has then, and the file's queries that run beside its
/// parse.
struct Save {
    what: &'static str,
    bytes: Vec<u8>,
    errors: Vec<Shown>,
    reported: &'static [&'static str],
}

/// Four saves of a file whose bytes differ and whose text is the same, `<!-- caf\u{FFFD} -->`
/// and a function. Each parses again, and everything made from the tree comes out equal, places
/// too, so no body, scope or resolution runs. `front_end_diagnostics` runs when the error
/// changes, and only then: the file's error is never the one of an older save.
#[test]
fn a_bytes_edit_with_the_same_text_changes_only_the_files_one_error() {
    let rest = b" -->\nfunction number half(number n) { return n / 2 }\n";
    let saved = |broken: &[u8]| [b"<!-- caf", broken, rest].concat();
    let mut db = LarosDb::with_event_logging();
    let file = db.set_file_bytes(fp(PATH), &saved(b"\xE9"));
    let text = file.text(&db);
    let laros = file.laros(&db).expect("a Laros file");
    let half = file_items(&db, laros).items[0].key.clone();
    let resolve = |db: &LarosDb| {
        let id = ItemId::new(db, half.clone());
        (body_resolution(db, id), signature_resolution(db, id))
    };
    assert_eq!(shown(&db, &diagnostics(&db, file)), [not_utf8("0xE9", 1)]);
    let resolved = resolve(&db);
    let keys = Keys::files(&db, &[PATH]).items(&db, PATH);

    let saves = [
        Save {
            what: "another first byte",
            bytes: saved(b"\xE8"),
            errors: vec![not_utf8("0xE8", 1)],
            reported: &["front_end_diagnostics"],
        },
        Save {
            what: "the same first byte, of a longer sequence",
            bytes: saved(b"\xE8\x80"),
            errors: vec![not_utf8("0xE8", 1)],
            reported: &[],
        },
        Save {
            what: "a U+FFFD the file holds itself",
            bytes: saved("\u{FFFD}".as_bytes()),
            errors: vec![],
            reported: &["front_end_diagnostics"],
        },
        Save {
            what: "the same bytes",
            bytes: saved("\u{FFFD}".as_bytes()),
            errors: vec![],
            reported: &[],
        },
    ];
    for save in saves {
        let Save {
            what,
            bytes,
            errors,
            reported,
        } = save;
        forget_executed_queries(&db);
        assert_eq!(db.set_file_bytes(fp(PATH), &bytes), file, "{what}");
        assert_eq!(file.text(&db), text, "{what}");
        assert_eq!(shown(&db, &diagnostics(&db, file)), errors, "{what}");
        assert_eq!(resolve(&db), resolved, "{what}");
        assert_eq!(
            executed_queries(&db, &keys),
            queries(&[
                (PATH, &["parse", "validate", "file_items_with_map"]),
                (PATH, reported),
                (
                    "half",
                    &["lowered_body_pair", "lowered_signature_body_pair"]
                ),
            ]),
            "{what}"
        );
    }

    // Saved as UTF-8 with the character it was meant to be, the text changes, and the comment
    // is a byte shorter (`é` is two, U+FFFD three): that's an edit like any other.
    forget_executed_queries(&db);
    db.set_file_bytes(fp(PATH), &saved("é".as_bytes()));
    assert_eq!(diagnostics(&db, file), []);
    assert_eq!(resolve(&db), resolved);
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (PATH, REPARSE),
            (PATH, &["validate", "file_item_source_map"]),
            (
                "half",
                &[
                    "lowered_body_pair",
                    "body",
                    "lowered_signature_body_pair",
                    "signature_body",
                ],
            ),
        ])
    );
}
