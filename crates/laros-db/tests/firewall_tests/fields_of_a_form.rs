//! What an edit of the function that a form runs, or of the record that the form fills in, checks again in the component
//! with the form. It's checked against the function's signature and the types of the record's fields, never against what
//! the function does (Compiler → 11. Type checking → Queries, and what an edit rebuilds: "`signature(labels)`, so no
//! caller is checked again").

use laros_db::{ItemId, LarosDb, file_items, infer};
use laros_diagnostics::Diagnostic;
use laros_diagnostics::messages::{T010, T015};

use crate::after_an_edit::{CHECKED, Edit, NEW, assert_edits};
use crate::{
    Keys, Shown, executed_queries, forget_executed_queries, fp, nth_range, queries, shown,
};

const SERVER: &str = "routes/todos.server.lr";
const SERVER_SOURCE: &str = "\
record NewTodo { string title; PlainDate day; number minutes }
record Todo { string title }

@public
expose function Todo addTodo(NewTodo input) { return Todo { title: input.title } }
";

const COMPONENT: &str = "components/add.component.lr";
const COMPONENT_SOURCE: &str = "\
import { NewTodo, Todo, addTodo } from \"~/routes/todos.server\"

component Add() {
  Form<NewTodo, Todo, never> form = formFor(addTodo)
  derived PlainDate? day = form.day
  <button on:click=@{() => form.title = \"\"}>@{day?.year ?? nothing}</button>
}
";

/// The errors in the bodies of both files, as they're found: showing one asks for its place, which is a query more.
fn check(db: &LarosDb) -> Vec<Diagnostic> {
    let mut errors = Vec::new();
    for path in [SERVER, COMPONENT] {
        let file = db.laros_file(&fp(path)).expect("a Laros file");
        for item in file_items(db, file).all_items() {
            let result = infer(db, ItemId::new(db, item.key.clone()));
            errors.extend(result.diagnostics.iter().cloned());
        }
    }
    errors
}

/// Asks for everything once, writes `new` for `old` in the server's file, and asks again: what ran for the component and
/// its file, what ran for the others, and the errors.
fn after_writing(old: &str, new: &str) -> [Vec<(String, String)>; 2] {
    let (ran, errors) = after_a_wrong_edit(old, new);
    assert_eq!(errors, [], "{new}");
    ran
}

fn after_a_wrong_edit(old: &str, new: &str) -> ([Vec<(String, String)>; 2], Vec<Shown>) {
    let mut db = LarosDb::with_event_logging();
    db.set_file(fp(SERVER), SERVER_SOURCE);
    db.set_file(fp(COMPONENT), COMPONENT_SOURCE);
    assert_eq!(shown(&db, &check(&db)), []);
    let keys = Keys::files(&db, &[SERVER, COMPONENT])
        .items(&db, SERVER)
        .items(&db, COMPONENT);
    forget_executed_queries(&db);

    let edited = SERVER_SOURCE.replacen(old, new, 1);
    assert_ne!(edited, SERVER_SOURCE, "`{old}` isn't in the file");
    db.set_file(fp(SERVER), edited);
    let errors = check(&db);
    let (component, others) = executed_queries(&db, &keys)
        .into_iter()
        .partition(|(_, key)| ["Add", COMPONENT].contains(&key.as_str()));
    ([component, others], shown(&db, &errors))
}

#[test]
fn an_edit_in_the_body_of_the_function_that_a_form_runs_checks_only_that_function_again() {
    let [component, _] = after_writing("title: input.title", "title: input.title.trim()");
    assert_eq!(component, []);

    let [component, others] = after_writing("title: input.title", "title: \"Buy a tea\"");
    assert_eq!(component, []);
    // The whole file is read again, and the two records come out equal.
    let read = &["lowered_body_pair", "lowered_signature_body_pair"];
    assert_eq!(
        others,
        queries(&[
            (SERVER, &["parse", "validate", "file_items_with_map"]),
            ("NewTodo", read),
            ("Todo", read),
            (
                "addTodo",
                &[
                    "lowered_body_pair",
                    "body",
                    "body_kinds",
                    "body_resolution",
                    "lowered_signature_body_pair",
                    "infer",
                ]
            ),
        ])
    );
}

#[test]
fn a_comment_in_the_record_that_a_form_fills_in_checks_nothing_again() {
    let [component, others] = after_writing(
        "{ string title;",
        "{\n  <!-- what to do -->\n  string title;",
    );
    assert_eq!(component, []);
    let checked = others
        .iter()
        .filter(|(query, _)| ["type_decl", "signature", "infer"].contains(&query.as_str()));
    assert_eq!(checked.count(), 0, "{others:?}");
}

#[test]
fn another_type_of_a_field_checks_the_component_with_the_form_again() {
    let ([component, _], errors) = after_a_wrong_edit("PlainDate day", "PlainTime day");
    assert_eq!(component, queries(&[("Add", &["infer"])]));
    let another_day = Shown {
        at: (
            COMPONENT.to_owned(),
            Some(nth_range(COMPONENT_SOURCE, "form.day", 0)),
        ),
        text: Some("form.day".to_owned()),
        ..Shown::saying(T010::Mismatch {
            found: "PlainTime?",
            expected: "PlainDate?",
        })
    };
    assert_eq!(errors, [another_day]);
}

/// The record is one answer to the component, so it's checked again, and finds nothing.
#[test]
fn another_type_of_a_field_that_the_component_doesnt_read_leaves_it_right() {
    let [component, _] = after_writing("number minutes", "Duration minutes");
    assert_eq!(component, queries(&[("Add", &["infer"])]));
}

/// The names in `@field(…)` stand in the declaration of the union, which `signup` only names.
#[test]
fn a_field_that_a_case_names_checks_the_component_with_the_form_again() {
    let server = "\
record Signup { string email }
union SignupError = @field(email, \"It has an account.\") EmailTaken | Closed

@public
expose function Result<string, SignupError> signup(Signup s) { return Ok(s.email) }
";
    let component = "\
import { Signup, SignupError, signup } from \"~/routes/todos.server\"

component Add() {
  Form<Signup, string, SignupError> form = formFor(signup)
  <p>@{form.email}</p>
}
";
    let edit = |from, to| Edit {
        path: SERVER,
        from,
        to,
        runs: vec![],
        equal: &[],
        says: vec![],
    };
    // Its own attributes are checked too, whatever changed in them.
    let of_the_union = ("SignupError", NEW);
    let (case, field, record, near) = ("EmailTaken", "emial", "Signup", "email");
    let no_field = T015::NoFieldOfCase {
        case,
        field,
        record,
        near,
    };
    assert_edits(
        &[(SERVER, server), (COMPONENT, component)],
        &[
            edit(
                "union SignupError = @field",
                "<!-- what to say -->\nunion SignupError =\n  @field",
            ),
            // The message stands beside the name.
            Edit {
                runs: vec![of_the_union, ("Add", &["infer"])],
                equal: &["Add", "SignupError"],
                ..edit("It has an account.", "It's taken.")
            },
            Edit {
                runs: vec![of_the_union, ("Add", CHECKED)],
                equal: &["SignupError"],
                says: vec![(COMPONENT, "formFor(«signup»)", no_field.into())],
                ..edit("@field(email", "@field(emial")
            },
        ],
    );
}
