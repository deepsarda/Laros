//! An `export` where none stands: "`laros fix` takes an `export` away where the declaration has what the
//! word asks for: other files can import it, server code calls it as `db.<file>.<function>`, or the router
//! finds it. Where no other file can import it, taking the word away is offered in the editor alone … An
//! `expose` on a function gets no edit … Before anything but a function `expose` is an error in every
//! file, and `laros fix` takes it away" (Language specification → Modules → What a module shares, rule 2).

use std::ops::Range;

use laros_base::ItemKind;
use laros_db::{
    DbLocate, ItemId, LarosDb, body_resolution, docs, file_items, file_scope,
    front_end_diagnostics, signature_resolution,
};
use laros_diagnostics::{Change, Code, Edit, Locate, Place};
use laros_hir::FileKind;

use super::exported_and_exposed::{error_of_expose, error_of_the_word};
use super::{DECLARATIONS, Declaration, FILES, File, TYPES_FILE};
use crate::{assert_errors, assert_no_errors, fp};

/// What may stand between the word and its declaration.
const GAPS: &[&str] = &[
    " ",
    "  ",
    "\t",
    "\n",
    "\n\n",
    "\r\n",
    "\n    ",
    " <!-- Why. --> ",
    " <!-- Why. -->\n",
    "\n<!-- Why. -->\n",
    "\n<!-- Why.\n     And how. -->\n\n",
];

/// The project `files`.
fn project(files: &[(&str, &str)]) -> LarosDb {
    let mut db = LarosDb::default();
    for (path, text) in files {
        db.set_file(fp(path), *text);
    }
    db
}

/// The bytes of the file `path` that `laros fix` replaces and what it writes there, in written order:
/// a change for each error, and each error an `F060`. `Err` says which one has another edit or none.
fn changes(
    db: &LarosDb,
    path: &str,
    are_safe: bool,
) -> Result<Vec<(Range<usize>, String)>, String> {
    let locate = DbLocate::new(db);
    let errors = front_end_diagnostics(db, db.laros_file(&fp(path)).expect("a Laros file"));
    let mut found: Vec<(Range<usize>, String)> = Vec::new();
    for error in errors.iter() {
        let Some(Edit { changes, safe }) = &error.edit else {
            return Err(format!("no edit: {error:?}"));
        };
        let [
            Change::Text {
                at,
                place: Place::Replace,
                text,
            },
        ] = &changes[..]
        else {
            return Err(format!("an edit of more than one replacement: {error:?}"));
        };
        if *safe != are_safe {
            return Err(format!(
                "an edit that's safe or not, and wrongly so: {error:?}"
            ));
        }
        if error.code() != Code::F060 || at.file() != Some(&fp(path)) {
            return Err(format!("another error, or one at another file: {error:?}"));
        }
        let range = locate.range(at).ok_or(format!("places nowhere: {at:?}"))?;
        found.push((range.into(), text.clone()));
    }
    found.sort_by_key(|(at, _)| at.start);
    Ok(found)
}

/// `text`, the file `path` of the project `db`, as the edits of its errors leave it: those that `laros fix`
/// makes, or those that only the editor offers, where they aren't safe.
fn fixed(db: &LarosDb, path: &str, text: &str, are_safe: bool) -> Result<String, String> {
    let mut left = String::new();
    let mut done = 0;
    for (at, written) in changes(db, path, are_safe)? {
        if at.start < done {
            return Err(String::from("two edits change the same text"));
        }
        left.push_str(&text[done..at.start]);
        left.push_str(&written);
        done = at.end;
    }
    left.push_str(&text[done..]);
    Ok(left)
}

/// What the names in each declaration of the file `path` mean, and its documentation, by its key.
fn meanings(db: &LarosDb, path: &str) -> Vec<String> {
    let file = db.laros_file(&fp(path)).expect("a Laros file");
    let items = file_items(db, file);
    let of_items = items.items.iter().map(|item| {
        let id = ItemId::new(db, item.key.clone());
        format!(
            "{:?}\n{:?}\n{:?}\n{:?}",
            item.key,
            signature_resolution(db, id),
            body_resolution(db, id),
            docs(db, id)
        )
    });
    of_items.collect()
}

/// The word goes with the blank behind it, up to the next word or comment, and leaves a file with no error.
/// Before what no other file can import, "taking the word away is offered in the editor alone".
#[test]
fn the_word_goes_before_every_declaration_whatever_stands_behind_it() {
    let mut wrong = Vec::new();
    let (mut safe, mut for_the_editor) = (0, 0);
    for kind in FILES {
        let file = File::of(kind);
        // A setup statement declares nothing, so the word before one is no `F060`.
        let taken = DECLARATIONS
            .into_iter()
            .filter(|&item| item != ItemKind::Setup && file.takes(item));
        for (item, word) in taken.flat_map(|item| [(item, "export"), (item, "expose")]) {
            let error = error_of_the_word(word, kind, item);
            let Some(error) = error.filter(|error| error.rewrite.is_some()) else {
                continue;
            };
            let is_safe = !error.changes_the_program;
            let declaration = Declaration::in_file(item, kind);
            let whole = if file.must == Some(item) {
                ""
            } else {
                file.whole()
            };
            let (attributes, rest) = declaration.written.split_at(declaration.start());
            let above = format!("{}{whole}{attributes}", declaration.above);
            for gap in GAPS {
                *(if is_safe {
                    &mut safe
                } else {
                    &mut for_the_editor
                }) += 1;
                let behind = format!("{gap}{rest}");
                let text = format!("{above}{word}{behind}");
                let db = project(&[TYPES_FILE, (file.path, &text)]);
                let rest = behind.trim_start_matches([' ', '\t', '\r', '\n']);
                let left = fixed(&db, file.path, &text, is_safe).and_then(|left| {
                    if left != format!("{above}{rest}") {
                        return Err(format!("it's left as\n{left}"));
                    }
                    let db = project(&[TYPES_FILE, (file.path, &left)]);
                    let file = db.laros_file(&fp(file.path)).expect("a Laros file");
                    match &front_end_diagnostics(&db, file)[..] {
                        [] => Ok(()),
                        errors => Err(format!("it leaves an error:\n{left}{errors:?}")),
                    }
                });
                if let Err(why) = left {
                    wrong.push(format!("{}:\n{text}{why}", file.path));
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of {}:\n\n{}",
        wrong.len(),
        safe + for_the_editor,
        wrong.join("\n\n")
    );
    // Some of each, so neither is told of all.
    assert!(
        safe > 500 && for_the_editor > 300,
        "{safe} safe, {for_the_editor} not"
    );
}

/// Several in one file, each with an edit of its own, and a file that imports what they share. Every name
/// means what it meant, in both files, and every declaration keeps the comment that documents it.
#[test]
fn several_in_one_file_all_go_and_every_name_means_what_it_meant() {
    let ordinary = concat!(
        "<!-- How many a page shows. -->\n",
        "export number limit = 3\n",
        "\n",
        "<!-- Twice as many. -->\n",
        "export function number twice(number n) { return n + n + limit }\n",
        "function number thrice(number n) { return n + twice(n) }\n",
        "@trace\n",
        "export function number most(number n) { return thrice(n) }\n",
        "export record Todo { string title; Color color = Red }\n",
        "export union Color = Red | Blue\n",
    );
    let component = concat!(
        "import { twice } from \"~/lib/b\"\n",
        "<!-- A card with its number. -->\n",
        "export component Card(number n) { <p>@{twice(n)} @{limit}</p> }\n",
        "export number limit = 3\n",
    );
    let database = concat!(
        "<!-- What a list shows. -->\n",
        "export record Todo { string title }\n",
        "number limit = 3\n",
        "@reads()\n",
        "function number twice(number n) { return n + limit }\n",
        "@reads()\n",
        "export function number most(number n) { return twice(n)? }\n",
    );
    let library = (
        "lib/b.lr",
        "function number twice(number n) { return n + n }\n",
    );
    for (path, text, reader) in [
        (
            "lib/a.lr",
            ordinary,
            (
                "lib/c.lr",
                concat!(
                    "import { Color, Todo, limit, thrice, twice } from \"./a\"\n",
                    "function void f(Todo a, Color b) { log.info(a, b, limit, thrice(1), twice(2)) }\n",
                ),
            ),
        ),
        (
            "ui/a.component.lr",
            component,
            (
                "routes/page.lr",
                concat!(
                    "import { Card, limit } from \"~/ui/a.component\"\n",
                    "page Home() { <Card n=@{limit} /> }\n",
                ),
            ),
        ),
        (
            "db/a.lr",
            database,
            (
                "lib/c.server.lr",
                concat!(
                    "import { Todo } from \"~/db/a\"\n",
                    "export function void f(Todo a) {\n",
                    "  number n = db.a.most(1)?\n",
                    "  log.info(a, n)\n",
                    "}\n",
                ),
            ),
        ),
    ] {
        println!("{path}");
        let before = project(&[library, (path, text), reader]);
        let left = fixed(&before, path, text, true).expect("an edit for each word");
        assert_eq!(left, text.replace("export ", ""));
        let files = [library, (path, &left), reader];
        assert_no_errors(&files);
        let after = project(&files);
        assert_eq!(meanings(&after, path), meanings(&before, path));
        assert_eq!(meanings(&after, reader.0), meanings(&before, reader.0));
        let [was, is] = [&before, &after]
            .map(|db| file_scope(db, db.laros_file(&fp(reader.0)).expect("a Laros file")));
        assert_eq!(is, was);
    }
}

/// "The one comment directly above it, on lines of its own" documents a declaration (Language
/// specification → Lexical structure → Comments, rule 6), so no blank line may stay where the word was.
#[test]
fn a_declaration_below_its_word_keeps_its_documentation() {
    for gap in ["\n", "\r\n", "\n  "] {
        let text = format!("<!-- How many. -->\nexport{gap}number limit = 3\n");
        let before = project(&[("lib/a.lr", &text)]);
        let left = fixed(&before, "lib/a.lr", &text, true).expect("an edit for the word");
        let after = project(&[("lib/a.lr", &left)]);
        assert_eq!(
            meanings(&after, "lib/a.lr"),
            meanings(&before, "lib/a.lr"),
            "{text:?} is left as {left:?}"
        );
    }
}

/// "An `expose` on a function gets no edit, since it asks for a function the browser can call, and such a
/// function belongs in a server file."
#[test]
fn an_expose_before_a_function_has_no_edit_in_any_file() {
    let mut asked = 0;
    for kind in FILES {
        let file = File::of(kind);
        let function = Declaration::in_file(ItemKind::Function, kind);
        let (attributes, function) = function.written.split_at(function.start());
        let Some(expected) = error_of_expose(kind, ItemKind::Function) else {
            continue;
        };
        if !file.takes(ItemKind::Function) {
            continue;
        }
        for gap in GAPS {
            let text = format!(
                "{}{attributes}@public\n«expose»{gap}{function}",
                file.whole()
            );
            println!("{}:\n{text}", file.path);
            assert_errors(&[(file.path, &text)], std::slice::from_ref(&expected));
            asked += 1;
        }
    }
    // All but the two kinds of server file, and the two that take no function.
    assert_eq!(asked, (FILES.len() - 4) * GAPS.len());
}

/// "`export` appears in server files, client files and worker files", with whatever may stand behind it.
#[test]
fn an_export_in_a_server_a_client_and_a_worker_file_has_no_error() {
    for kind in [
        FileKind::Server,
        FileKind::RouteServer,
        FileKind::Client,
        FileKind::Worker,
    ] {
        let path = File::of(kind).path;
        for item in [ItemKind::Function, ItemKind::Constant] {
            for gap in GAPS {
                let text = format!("export{gap}{}", Declaration::of(item).written);
                println!("{path}: {text}");
                assert_no_errors(&[(path, &text)]);
            }
        }
        let several = concat!(
            "export number limit = 3\n",
            "export function number twice(number n) { return n + limit }\n",
            "function number thrice(number n) { return n + twice(n) }\n",
            "export function number most(number n) { return thrice(n) }\n",
        );
        assert_no_errors(&[(path, several)]);
    }
}
