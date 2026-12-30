//! What an edit does to the error at a second provider of a type, which also says where the first one is. "Add a blank
//! line above", and "the message moves down a line with its code", while "the error is the same value and nothing that
//! holds it runs again" (Compiler → Diagnostics → How an anchor survives an edit).

use laros_db::{LarosDb, placed_diagnostics};
use laros_diagnostics::messages::T046;
use laros_diagnostics::{CommandKind, Message, NoSource};

use crate::{forget_executed_queries, fp};

const FIRST: &str = "lib/a.server.lr";
const SECOND: &str = "lib/b.server.lr";

const PROJECT: [(&str, &str); 3] = [
    ("lib/types.lr", "record Lang { string code }\n"),
    (
        FIRST,
        "\
import { Lang } from \"./types\"
@provides function Lang english() { return Lang { code: \"en\" } }
",
    ),
    (
        SECOND,
        "\
import { Lang } from \"./types\"
@provides function Lang german() { return Lang { code: \"de\" } }
",
    ),
];

/// The queries that give the error.
const OF_THE_PROJECT: [&str; 2] = ["once_per_app", "project_and_route_diagnostics"];

/// The file, the line and the text of an error.
type Printed = (String, u32, String);

fn printed(db: &LarosDb) -> Vec<Printed> {
    let placed = placed_diagnostics(db, CommandKind::Check).into_iter();
    let each = placed.map(|error| {
        let file = error.file.expect("an error in a file");
        let range = error.range.expect("an error at a place");
        (file.as_str().to_owned(), range.line, error.message)
    });
    each.collect()
}

/// The error at `german` on `line` of its file, where `english` is on `line_of_first` of its own.
fn twice(line: u32, line_of_first: u32) -> Printed {
    let place = format!("{FIRST}:{line_of_first}");
    let (function, other, value) = ("german", "english", "Lang");
    let error: Message = T046::Provider {
        function,
        other,
        place,
        value,
    }
    .into();
    (SECOND.to_owned(), line, error.text(&NoSource))
}

/// Writes `to` for `from` in the file `path` alone. Gives the errors after that, and what ran of [`OF_THE_PROJECT`].
fn edited(path: &str, from: &str, to: &str) -> (Vec<Printed>, Vec<&'static str>) {
    let mut db = LarosDb::with_event_logging();
    for (path, source) in PROJECT {
        db.set_file(fp(path), source);
    }
    assert_eq!(printed(&db), [twice(2, 2)]);
    forget_executed_queries(&db);

    let before = PROJECT.iter().find(|file| file.0 == path);
    let (_, before) = before.expect("a file of the project");
    assert_eq!(before.matches(from).count(), 1, "`{from}`");
    db.set_file(fp(path), before.replace(from, to));
    let errors = printed(&db);
    let ran = db.take_executed_queries().into_iter().map(|it| it.name);
    let mut ran: Vec<&str> = ran.filter(|it| OF_THE_PROJECT.contains(it)).collect();
    ran.sort_unstable();
    (errors, ran)
}

#[test]
fn a_line_above_either_provider_moves_the_error_and_works_out_nothing_again() {
    let (from, to) = ("@provides", "<!-- For the emails. -->\n\n@provides");
    assert_eq!(edited(FIRST, from, to), (vec![twice(2, 4)], vec![]));
    assert_eq!(edited(SECOND, from, to), (vec![twice(4, 2)], vec![]));
}

#[test]
fn the_body_of_a_provider_works_out_nothing_again() {
    let edits = [
        (FIRST, "\"en\"", "\"en-GB\""),
        (SECOND, "\"de\"", "\"de-AT\""),
    ];
    for (path, from, to) in edits {
        assert_eq!(
            edited(path, from, to),
            (vec![twice(2, 2)], vec![]),
            "{path}"
        );
    }
}

#[test]
fn the_error_goes_once_one_of_the_two_provides_nothing() {
    for path in [FIRST, SECOND] {
        let after = edited(path, "@provides function", "function");
        assert_eq!(after, (vec![], OF_THE_PROJECT.to_vec()), "{path}");
    }
}
