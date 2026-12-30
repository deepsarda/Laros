//! What the compiler knows of each library type besides its file. A type that no list in `src/std_lib/mod.rs` names is
//! plain data, and a function that isn't in one is for everybody. So a new type or function shows up here, to be
//! looked at.

use std::fmt::Write as _;

use laros_base::Name;
use laros_hir::{LibraryFile, LibraryOwner, StdId, StdKind, StdStatus};

/// `form.optimistic(todos, …)` changes its argument, so it's the owner of that one who may call it.
#[test]
fn each_type_is_plain_data_or_lacks_something_and_each_function_of_a_live_one_steers_or_not() {
    let types = StdId::all().filter(|id| {
        let is_a_type = matches!(id.kind(), StdKind::Type | StdKind::Api) && !id.is_function();
        is_a_type && id.status() == StdStatus::V1
    });
    let mut text = String::new();
    for id in types {
        let answers = [
            (id.is_live(), "is live"),
            (!id.has_equality(), "has no `==`"),
            (!id.has_json_form(), "has no JSON form"),
            (id.may_end_with_a_catch_all(), "may end with `_`"),
        ];
        let answers = answers.iter().filter(|(is_so, _)| *is_so);
        let mut answers: Vec<&str> = answers.map(|(_, answer)| *answer).collect();
        if answers.is_empty() {
            answers.push("is plain data");
        }
        writeln!(text, "{}: {}", id.name(), answers.join(", ")).expect("a string takes it");
        let functions = LibraryFile::names_of_functions(LibraryOwner::Std(id), true);
        let mut functions: Vec<&Name> = functions.filter(|_| id.is_live()).collect();
        functions.dedup();
        for function in functions {
            let steers = id.is_steered_by(function.as_str());
            let who = if steers { "its owner" } else { "everybody" };
            writeln!(text, "  {function}: for {who}").expect("a string takes it");
        }
    }
    insta::with_settings!({ snapshot_path => "../../snapshots" }, {
        insta::assert_snapshot!("what_each_type_can_do", text);
    });
}
