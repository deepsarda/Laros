//! A file with as many unknown names as declared ones: looking for the name nearest to each takes
//! time linear in the text, where comparing each with each would take the square of it (Compiler →
//! 12. Diagnostics → A nearest name).

use laros_base::FilePath;
use laros_db::{LarosDb, front_end_diagnostics};
use laros_diagnostics::Code;
use laros_test_support::fuzz::growth::{Shape, Text, assert_linear};

const fn row(name: &'static str, open: &'static str) -> Shape {
    Shape {
        name,
        levels: 0,
        before: "",
        open,
        middle: "",
        close: "",
        after: "",
    }
}

/// Each has the row's number for its `#`, so each declares a name of its own and has an unknown one,
/// whose error is the code.
const ROWS: [(Shape, Code); 3] = [
    (
        row(
            "functions that call functions nobody declared",
            "function void s#() { t# }\n",
        ),
        Code::F007,
    ),
    (
        row("records with types nobody declared", "record S# { T# a }\n"),
        Code::F034,
    ),
    (
        row(
            "functions whose names all start alike",
            "function void loadEachOf#() { loadEachIn# }\n",
        ),
        Code::F007,
    ),
];

fn errors(text: &str) -> Vec<Code> {
    let path = FilePath::new("lib/a.lr").expect("a valid path");
    let mut db = LarosDb::new();
    db.set_file(path.clone(), text);
    let file = db.laros_file(&path).expect("a Laros file");
    let errors = front_end_diagnostics(&db, file);
    errors.iter().map(|error| error.code()).collect()
}

#[test]
fn a_file_with_as_many_unknown_names_as_declared_ones_takes_time_linear_in_its_text() {
    for (row, code) in &ROWS {
        assert_eq!(
            errors(&Text::from(row).text(50)),
            vec![*code; 50],
            "{row:?}"
        );
    }
    assert_linear("unknown names", &ROWS.map(|(row, _)| row), |text| {
        let _ = errors(text);
    });
}
