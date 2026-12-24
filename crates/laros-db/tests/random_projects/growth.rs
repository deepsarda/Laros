//! The whole front end takes time linear in the text, on every shape the parser's growth is
//! measured on: parsing, lowering, resolving, collecting the diagnostics, placing them and
//! printing them.

use laros_base::FilePath;
use laros_db::{LarosDb, placed_diagnostics};
use laros_diagnostics::{CommandKind, render_json, render_terminal};
use laros_test_support::fuzz::growth::{assert_linear, pairs, shapes};

use crate::answers::Answers;

/// Every stage over a project whose one file is `text`, and the database dropped.
pub(crate) fn every_stage(text: &str) {
    let path = FilePath::new("components/a.component.lr").expect("a valid path");
    let mut db = LarosDb::new();
    db.set_file(path.clone(), text);
    let file = db.laros_file(&path).expect("a Laros file");
    let _ = Answers::of(&db, &[(path, file)]);
    let placed = placed_diagnostics(&db, CommandKind::Check);
    let _ = (render_terminal(&placed), render_json(&placed));
}

#[test]
fn the_front_end_takes_time_linear_in_every_shape_of_text() {
    assert_linear("the front end", &shapes(), every_stage);
}

/// A text of one shape is read in one pass, and one of two may still not be.
#[test]
fn the_front_end_takes_time_linear_in_pairs_of_shapes() {
    assert_linear("the front end", &pairs(60), every_stage);
}
