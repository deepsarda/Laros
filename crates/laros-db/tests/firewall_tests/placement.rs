//! Placing the front end's diagnostics against the current text: the order they're printed in
//! (API reference → 20.3 Diagnostics, What's printed), an edit that only moves code, one
//! message printed whole, and the quotes and places [`DbLocate`] prints (Compiler → 12.
//! Diagnostics).

use laros_base::{BadUtf8, TextRange, TextSize};
use laros_db::{DbLocate, LarosDb, front_end_diagnostics, placed_diagnostics};
use laros_diagnostics::{
    Anchor, CommandKind, JsonRange, MessageLine, PlacedDiagnostic, ShownCode, Source,
    render_terminal,
};

use crate::{Keys, REPARSE, executed_queries, forget_executed_queries, fp, nth_range, queries};

/// A placed diagnostic as the terminal reads it: code, file, its 1-based line and column and
/// the column after it, message, fix, and how many more of it were merged.
type Printed = (
    &'static str,
    Option<String>,
    Option<(u32, u32, u32, u32)>,
    String,
    String,
    u32,
);

fn printed(placed: &[PlacedDiagnostic]) -> Vec<Printed> {
    placed
        .iter()
        .map(|d| {
            assert_eq!(d.chain, vec![], "{:?} has a chain", d.code);
            (
                d.code.as_str(),
                d.file.as_ref().map(|f| f.as_str().to_owned()),
                d.range.map(
                    |JsonRange {
                         line,
                         column,
                         end_line,
                         end_column,
                     }| (line, column, end_line, end_column),
                ),
                d.message.clone(),
                d.fix.clone(),
                d.more,
            )
        })
        .collect()
}

/// The 1-based line, column, end line and end column of `needle` where `context` is first
/// written in `src`, which is ASCII, so a column is a byte.
fn place(src: &str, context: &str, needle: &str) -> Option<(u32, u32, u32, u32)> {
    let start = nth_range(src, context, 0).start + nth_range(context, needle, 0).start;
    let bytes = start..start + needle.len() as u32;
    let line_col = |at: u32| {
        let before = &src[..at as usize];
        let line = before.matches('\n').count() as u32 + 1;
        let column = (at as usize - before.rfind('\n').map_or(0, |n| n + 1)) as u32 + 1;
        (line, column)
    };
    let (line, column) = line_col(bytes.start);
    let (end_line, end_column) = line_col(bytes.end);
    Some((line, column, end_line, end_column))
}

const A_SRC: &str = concat!(
    "function number f(number a = b, number b = 1) { return nope }\n",
    "function number g() {\n",
    "  return zip\n",
    "}\n",
);

const PAGE_SRC: &str = "page B() { <p>@{xyzzy}</p> }\n";

/// What's printed: "the project's first, then each file's by path; a file's whole-file ones
/// first, then by line, then by column". The front end collects a file's errors stage by
/// stage, a body before its signature, so `f`'s body error comes before its signature's in the
/// list, though it's further right on the line; and `routes/` is set before `lib/`.
#[test]
fn placed_diagnostics_are_printed_by_file_then_whole_file_then_line_and_column() {
    let mut db = LarosDb::new();
    let page = db.set_file(fp("routes/b/Page.lr"), PAGE_SRC);
    let a = db.set_file(fp("lib/a.lr"), A_SRC);
    assert_eq!(
        front_end_diagnostics(&db, a.laros(&db).expect("a Laros file"))
            .iter()
            .map(|d| d.code.as_str())
            .collect::<Vec<_>>(),
        ["F007", "F009", "F007"]
    );
    assert_eq!(
        front_end_diagnostics(&db, page.laros(&db).expect("a Laros file"))
            .iter()
            .map(|d| d.code.as_str())
            .collect::<Vec<_>>(),
        ["F020", "F007"]
    );
    let lib = Some(String::from("lib/a.lr"));
    let routes = Some(String::from("routes/b/Page.lr"));
    let unknown = |name: &str| {
        (
            format!("`{name}` isn't declared"),
            String::from("Check the spelling, or declare or import it."),
        )
    };
    let (nope, nope_fix) = unknown("nope");
    let (zip, zip_fix) = unknown("zip");
    let (xyzzy, xyzzy_fix) = unknown("xyzzy");
    assert_eq!(
        printed(&placed_diagnostics(&db, CommandKind::Check)),
        vec![
            (
                "F009",
                lib.clone(),
                place(A_SRC, "a = b", "b"),
                String::from("the default of `a` reads `b`, a parameter written after it"),
                String::from("Move `b` before `a`, or work the value out in the body."),
                0,
            ),
            (
                "F007",
                lib.clone(),
                place(A_SRC, "nope", "nope"),
                nope,
                nope_fix,
                0
            ),
            ("F007", lib, place(A_SRC, "zip", "zip"), zip, zip_fix, 0),
            (
                "F020",
                routes.clone(),
                None,
                String::from(
                    "routes/b/Page.lr is named like page.lr in another letter case, so it isn't the page of /b"
                ),
                String::from("Rename it to page.lr. laros fix renames it."),
                0,
            ),
            (
                "F007",
                routes,
                place(PAGE_SRC, "xyzzy", "xyzzy"),
                xyzzy,
                xyzzy_fix,
                0
            ),
        ]
    );
}

/// An edit that only moves code (blank lines above `g`, and its `return` on a line of its own,
/// further in) leaves the file's unplaced list equal, by value, since no anchor holds a
/// position, and `front_end_diagnostics` doesn't run again; placed, each error that moved is
/// printed where it now stands.
#[test]
fn a_move_only_edit_keeps_the_unplaced_list_and_moves_the_placed_one() {
    let mut db = LarosDb::with_event_logging();
    let path = fp("lib/a.lr");
    let a = db.set_file(path.clone(), A_SRC);
    let before = front_end_diagnostics(&db, a.laros(&db).expect("a Laros file"));
    let placed_before = printed(&placed_diagnostics(&db, CommandKind::Check));
    assert_eq!(
        placed_before.iter().map(|p| (p.0, p.2)).collect::<Vec<_>>(),
        [
            ("F009", place(A_SRC, "a = b", "b")),
            ("F007", place(A_SRC, "nope", "nope")),
            ("F007", place(A_SRC, "zip", "zip")),
        ]
    );
    let keys = Keys::files(&db, &["lib/a.lr"]).items(&db, "lib/a.lr");
    forget_executed_queries(&db);

    let moved = concat!(
        "function number f(number a = b, number b = 1) { return nope }\n",
        "\n\n",
        "function number g() {\n",
        "\n",
        "      return zip\n",
        "}\n",
    );
    db.set_file(path, moved);
    let after = front_end_diagnostics(&db, a.laros(&db).expect("a Laros file"));
    assert_eq!(after, before);
    let placed_after = printed(&placed_diagnostics(&db, CommandKind::Check));
    // `f`'s two errors stay where they were; `zip` moves from 3:10 to 6:14.
    assert_eq!(placed_after[..2], placed_before[..2]);
    assert_eq!(placed_before[2].2, Some((3, 10, 3, 13)));
    assert_eq!(placed_after[2].2, Some((6, 14, 6, 17)));
    assert_eq!(
        (placed_after[2].0, &placed_after[2].3, &placed_after[2].4),
        (placed_before[2].0, &placed_before[2].3, &placed_before[2].4)
    );
    // The file is parsed and both declarations lowered again. `f` didn't move, so its pairs
    // come out equal and nothing made from them runs; `g`'s two maps changed, its block's and
    // its return type's, so its `body` and `signature_body` run, to the same values, and its
    // map runs for `zip`'s new place. Nothing that resolves names runs again, a signature's
    // no more than a block's, and neither does `front_end_diagnostics`. The new text's lines are
    // counted once for all three errors.
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            ("lib/a.lr", REPARSE),
            (
                "lib/a.lr",
                &["validate", "file_item_source_map", "line_map"],
            ),
            ("f", &["lowered_body_pair", "lowered_signature_body_pair"]),
            (
                "g",
                &[
                    "lowered_body_pair",
                    "body",
                    "body_source_map",
                    "lowered_signature_body_pair",
                    "signature_body",
                ],
            ),
        ])
    );
}

/// A dotted type whose first part no import brings in names a module, never a type (Types →
/// Writing types, rule 6: `Stripe.Checkout.Session` is "read through the name its import
/// brought in"), so it's printed as its own mistake, with a whole-module import as its fix and
/// the nearest imported module (Compiler → 12. Diagnostics, A nearest name: `Strpe` is one edit
/// from `Stripe`, within `max(1, 5 / 3)` = 1). It's placed at `Strpe` alone, the part the
/// message is about (Anchors: "the unknown `Strpe` of `Strpe.Checkout.Session`").
#[test]
fn a_dotted_types_unknown_first_part_is_printed_as_no_module_with_the_nearest_import() {
    let mut db = LarosDb::new();
    let src = concat!(
        "import * as Stripe from \"stripe\"\n",
        "function void pay(Strpe.Checkout.Session s) {}\n",
    );
    db.set_file(fp("lib/pay.lr"), src);
    let placed = placed_diagnostics(&db, CommandKind::Check);
    assert_eq!(
        printed(&placed),
        vec![(
            "F036",
            Some(String::from("lib/pay.lr")),
            Some((2, 19, 2, 24)),
            String::from("no module named Strpe is imported"),
            String::from(
                "Check the spelling, or import it: import * as Strpe from \"…\". Did you mean Stripe?"
            ),
            0,
        )]
    );
    assert_eq!(
        render_terminal(&placed),
        concat!(
            "error[F036]: no module named Strpe is imported (lib/pay.lr:2).\n",
            "           2 | function void pay(Strpe.Checkout.Session s) {}\n",
            "             |                   ^^^^^\n",
            "             Check the spelling, or import it: import * as Strpe from \"…\". Did you mean Stripe?\n",
            "1 error\n",
            "Read more: laros explain F036\n",
        )
    );
}

/// A dotted type's first part is placed at its own name whatever is written around it: a
/// comment before the type, spaces and a comment between the parts, a line break before a `.`
/// (a line that starts with `.` continues the line above: Lexical structure, line breaks), and
/// a type of two parts. Never the trivia, the dots or the parts after it.
#[test]
fn a_dotted_types_unknown_first_part_is_placed_at_its_name_alone_past_trivia() {
    let mut db = LarosDb::new();
    let src = concat!(
        "import * as Stripe from \"stripe\"\n",
        "function void a(<!-- card --> Strpe.Checkout.Session s) {}\n",
        "function void b(Strpe <!-- typo --> . Checkout . Session s) {}\n",
        "function void c(\n",
        "  Strpe\n",
        "    .Checkout.Session s\n",
        ") {}\n",
        "function void d(gx.Point p) {}\n",
    );
    db.set_file(fp("lib/pay.lr"), src);
    let strpe = |line, column| {
        (
            "F036",
            Some(String::from("lib/pay.lr")),
            Some((line, column, line, column + 5)),
            String::from("no module named Strpe is imported"),
            String::from(
                "Check the spelling, or import it: import * as Strpe from \"…\". Did you mean Stripe?",
            ),
            0,
        )
    };
    assert_eq!(
        printed(&placed_diagnostics(&db, CommandKind::Check)),
        vec![
            strpe(2, 31),
            strpe(3, 17),
            strpe(5, 3),
            (
                "F036",
                Some(String::from("lib/pay.lr")),
                Some((8, 17, 8, 19)),
                String::from("no module named gx is imported"),
                String::from("Check the spelling, or import it: import * as gx from \"…\"."),
                0,
            ),
        ]
    );
    // The columns above, found from the text.
    assert_eq!(place(src, "Strpe.Checkout", "Strpe"), Some((2, 31, 2, 36)));
    assert_eq!(place(src, "Strpe <!--", "Strpe"), Some((3, 17, 3, 22)));
    assert_eq!(place(src, "Strpe\n", "Strpe"), Some((5, 3, 5, 8)));
    assert_eq!(place(src, "gx.Point", "gx"), Some((8, 17, 8, 19)));
}

/// Inputs that once panicked the parser are placed and printed like any other: each error at
/// its line and its column, counted in characters (API reference → 20.3 Diagnostics: "A column
/// counts characters (code points), from 1"), and none splits a character. An annotation's `(`
/// and the function's `{` are both left open; a comment left open is its file's only error.
#[test]
fn errors_of_inputs_that_once_panicked_are_placed_and_printed() {
    let place_one = |src: &str| {
        let mut db = LarosDb::new();
        db.set_file(fp("lib/broken.lr"), src);
        let placed = placed_diagnostics(&db, CommandKind::Check);
        (printed(&placed), render_terminal(&placed))
    };
    let file = Some(String::from("lib/broken.lr"));

    let (placed, rendered) = place_one("function void f() {\n  @deprecated(\"x\"\n");
    assert_eq!(
        placed,
        vec![
            (
                "S021",
                file.clone(),
                Some((1, 19, 1, 20)),
                String::from("this `{` is never closed"),
                String::from("Close it with `}` where its block ends."),
                0,
            ),
            (
                "S021",
                file.clone(),
                Some((2, 14, 2, 15)),
                String::from("this `(` is never closed"),
                String::from("Close it with `)`."),
                0,
            ),
        ]
    );
    assert_eq!(
        rendered,
        concat!(
            "error[S021]: this `{` is never closed (lib/broken.lr:1).\n",
            "           1 | function void f() {\n",
            "             |                   ^\n",
            "             Close it with `}` where its block ends.\n",
            "error[S021]: this `(` is never closed (lib/broken.lr:2).\n",
            "           2 |   @deprecated(\"x\"\n",
            "             |              ^\n",
            "             Close it with `)`.\n",
            "2 errors\n",
            "Read more: laros explain S021\n",
        )
    );

    let (placed, _) = place_one("component C() {\n  @a <!-- note\n");
    assert_eq!(
        placed,
        vec![(
            "S004",
            file.clone(),
            Some((2, 6, 2, 10)),
            String::from("this <!-- is never closed, so the comment runs to the end of the file"),
            String::from(
                "Close it with -->. A <!-- inside a comment opens another one, which needs its own -->."
            ),
            0,
        )]
    );

    // `é` is one character: the tag starts at column 3, its name at 4, and both end at 7. The
    // wording of a name's error in markup is still being settled, so only the codes and places
    // are pinned; printing them (in `place_one`) must not panic either.
    let (placed, _) = place_one("component C() {\n  <é3x>hi\n}");
    assert_eq!(
        placed
            .iter()
            .map(|p| (p.0, p.1.clone(), p.2))
            .collect::<Vec<_>>(),
        [
            ("S082", file.clone(), Some((2, 3, 2, 7))),
            ("S013", file, Some((2, 4, 2, 7))),
        ]
    );
}

/// A file read from disk with a four-byte character cut short, in a comment on its second
/// line: the three bytes read as one U+FFFD, the file has one error, at the whole file, naming
/// the first bad byte and its line (Lexical structure → Source text: "byte 0xE9 at line 4
/// isn't part of any character"), and the rest is read as usual, so the comment costs nothing
/// more. Saved again as UTF-8, the error is gone.
#[test]
fn a_file_with_a_character_cut_short_reads_it_as_one_replacement_with_one_error() {
    let mut db = LarosDb::new();
    let path = fp("lib/bytes.lr");
    let file = db.set_file_bytes(
        path.clone(),
        b"function number one() { return 1 }\n<!-- a\xF0\x9F\x98b -->\n",
    );
    assert_eq!(
        &*file.text(&db),
        "function number one() { return 1 }\n<!-- a\u{FFFD}b -->\n"
    );
    assert_eq!(
        file.bad_utf8(&db),
        Some(BadUtf8 {
            byte: 0xF0,
            line: 2
        })
    );
    assert_eq!(
        printed(&placed_diagnostics(&db, CommandKind::Check)),
        vec![(
            "S001",
            Some(String::from("lib/bytes.lr")),
            None,
            String::from(
                "this file isn't valid UTF-8: byte 0xF0 at line 2 isn't part of any character"
            ),
            String::from(
                "Save the file as UTF-8. Until then, each broken byte sequence reads as U+FFFD."
            ),
            0,
        )]
    );

    db.set_file_bytes(
        path,
        "function number one() { return 1 }\n<!-- a😀b -->\n".as_bytes(),
    );
    assert_eq!(file.bad_utf8(&db), None);
    assert_eq!(
        printed(&placed_diagnostics(&db, CommandKind::Check)),
        vec![]
    );
}

/// Quotes `[start, end)` of `lib/q.lr`, written as `src`, through [`DbLocate`].
fn quote_of(src: &str, start: usize, end: usize) -> ShownCode {
    let mut db = LarosDb::new();
    db.set_file(fp("lib/q.lr"), src);
    let at = Anchor::Syntax {
        file: fp("lib/q.lr"),
        range: TextRange::new(TextSize::from(start as u32), TextSize::from(end as u32)),
    };
    let quote = DbLocate::new(&db).quote(&at, MessageLine::First);
    quote.expect("the file has that range")
}

/// The bytes from the first `from` to the end of the first `to` after it.
fn span(src: &str, from: &str, to: &str) -> (usize, usize) {
    let start = src.find(from).unwrap();
    (start, start + src[start..].find(to).unwrap() + to.len())
}

/// "Quoted code is printed from the tree with its trivia left out, so a comment or a line break
/// inside the quoted code never reaches the message: `resend.emails.send(<!-- one call -->{…})`
/// is quoted `resend.emails.send({…})`" (Compiler → 12. Diagnostics, From one diagnostic to
/// the terminal, step 1): the comment leaves nothing, not even a space.
#[test]
fn db_locate_quotes_a_call_without_the_comment_inside_it() {
    let src = concat!(
        "function void f(number total) {\n",
        "  resend.emails.send(<!-- one call -->{ to: total })\n",
        "}\n",
    );
    let (start, end) = span(src, "resend.", "total })");
    assert_eq!(
        quote_of(src, start, end),
        "resend.emails.send({ to: total })"
    );
}

/// A line break and the indentation after it are one space in a quote, as a space would be.
#[test]
fn db_locate_quotes_code_across_a_line_break_on_one_line() {
    let src = concat!(
        "function number f(number total) {\n",
        "  number n = total +\n",
        "    1\n",
        "  return n\n",
        "}\n",
    );
    let (start, end) = span(src, "total +", "1");
    assert_eq!(quote_of(src, start, end), "total + 1");
}

/// A range inside one token quotes that token's own text; a whole file, the project and a file
/// the project lacks have no quote.
#[test]
fn db_locate_quotes_part_of_a_token_and_nothing_for_a_file() {
    let src = "string s = \"hello world\"\n";
    let hello = src.find("hello").unwrap();
    assert_eq!(quote_of(src, hello + 1, hello + 4), "ell");
    let mut db = LarosDb::new();
    db.set_file(fp("lib/q.lr"), src);
    let locate = DbLocate::new(&db);
    let quote = |at: &Anchor| locate.quote(at, MessageLine::First);
    assert_eq!(quote(&Anchor::File(fp("lib/q.lr"))), None);
    assert_eq!(quote(&Anchor::Project), None);
    assert_eq!(
        quote(&Anchor::Syntax {
            file: fp("lib/gone.lr"),
            range: TextRange::new(0.into(), 1.into()),
        }),
        None
    );
}

/// A place prints `path:line`, with the path from the project root and the line from 1, and a
/// whole file its path alone (Compiler → 12. Diagnostics, Anchors: where a diagnostic points).
#[test]
fn db_locate_places_an_anchor_as_its_path_and_line() {
    let mut db = LarosDb::new();
    let path = fp("routes/(app)/todos/page.lr");
    let src = "page Todos() {\n  <p>a</p>\n}\n";
    db.set_file(path.clone(), src);
    let locate = DbLocate::new(&db);
    let p = src.find("<p>").unwrap() as u32;
    assert_eq!(
        locate
            .place(&Anchor::Syntax {
                file: path.clone(),
                range: TextRange::new(p.into(), (p + 3).into()),
            })
            .as_deref(),
        Some("routes/(app)/todos/page.lr:2")
    );
    assert_eq!(
        locate.place(&Anchor::File(path)).as_deref(),
        Some("routes/(app)/todos/page.lr")
    );
    assert_eq!(locate.place(&Anchor::Project), None);
}
