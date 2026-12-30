//! A `Result` that nothing takes is an error (Language specification → Errors, rule 4). A `?` helps only where a caller
//! can take the error. The handler of an event, an `effect` and a test have none, so there the error says only how to
//! handle it.

use laros_diagnostics::Message;
use laros_diagnostics::messages::T017;

use crate::lost_parts::{errors_of_all_stages, unmarked};

const DECLARATIONS: &str = "\
union Trouble = Broken
function Result<number, Trouble> save(string note) { return Ok(note.length) }
";

/// Fails with each row that has other errors than `message` at its `«…»`. Those rows without a mark have none.
#[track_caller]
fn assert_errors(path: &str, [before, after]: [&str; 2], message: &Message, rows: &[&str]) {
    let mut wrong = Vec::new();
    for row in rows {
        let marked = format!("{DECLARATIONS}{before}{row}{after}");
        let messages = vec![message.clone(); row.matches('«').count()];
        let (text, expected) = unmarked(path, &marked, &messages);
        let found = errors_of_all_stages(path, &text);
        if found != expected {
            wrong.push(format!("{row}\n  has {found:#?}\n  and not {expected:#?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

const COMPONENT: &str = "ui/a.component.lr";
const IN_A_COMPONENT: [&str; 2] = [
    "component Note(string note, List<string> notes) {\n  mut string problem = \"\"\n  ",
    "\n  <p>@{problem}</p>\n}\n",
];

#[test]
fn without_a_caller_no_question_mark_is_told() {
    assert_errors(
        COMPONENT,
        IN_A_COMPONENT,
        &T017::DroppedWithoutCaller {}.into(),
        &[
            "<button on:click=@{() => «save(note)»}>Save</button>",
            "<button on:click=@{() => { «save(note)»; problem = \"\" }}>Save</button>",
            "<button on:click=@{() => { if (note != \"\") { «save(note)» } }}>Save</button>",
            "<button on:click=@{() => notes.forEach((string n) => «save(n)»)}>Save</button>",
            "effect { «save(note)» }",
        ],
    );
    assert_errors(
        "lib/a.test.lr",
        ["", "\n"],
        &T017::DroppedWithoutCaller {}.into(),
        &[
            "test \"a note is saved\" { «save(\"tea\")» }",
            "function void each(List<string> notes) { notes.forEach((string n) => { «save(n)» }) }",
            // The list has to be one of strings, so this lambda can't give an error.
            "function List<string> each(List<string> notes) { return notes.map((string n) => { «save(n)»; return n }) }",
        ],
    );
}

/// The function around it could return the error, once it returns a `Result`. A lambda whose type nothing says could
/// too.
#[test]
fn in_a_function_a_question_mark_is_told_too() {
    assert_errors(
        COMPONENT,
        IN_A_COMPONENT,
        &T017::DroppedResult {}.into(),
        &[
            "function void keep() { «save(note)» }",
            "function Result<number, Trouble> twice() { «save(note)»; return save(note) }",
        ],
    );
    assert_errors(
        "lib/a.lr",
        [
            "function List<string> each(List<string> notes) {\n  ",
            "\n}\n",
        ],
        &T017::DroppedResult {}.into(),
        &[
            "«save(\"tea\")»; return notes",
            "for (string n of notes) { «save(n)» }; return notes",
            "log.info(\"v\", v: notes.map((string n) => { «save(n)»; return n }).length); return notes",
        ],
    );
}

/// The code that the errors show, in the places where people have them.
#[test]
fn what_the_errors_say_to_write_has_no_error() {
    let without_caller = Message::from(T017::DroppedWithoutCaller {});
    let handled = "match (save(note)) { Ok(_) => {}; Err(_) => { problem = \"It wasn't saved\" } }";
    let sure = "save(note).orBug(\"the test's own note is right\")";
    let shows = |message: &Message, code: &str| {
        let help = message.help(&laros_diagnostics::NoSource);
        assert!(help.contains(&format!("`{code}`")), "{help}");
    };
    shows(&without_caller, handled);
    shows(&without_caller, sure);
    shows(&T017::DroppedResult {}.into(), handled);
    let rows = [
        format!("<button on:click=@{{() => {handled}}}>Save</button>"),
        format!("<button on:click=@{{() => {{ {handled} }}}}>Save</button>"),
        format!("<button on:click=@{{() => {{ {sure} }}}}>Save</button>"),
        format!("function void keep() {{ {handled} }}"),
        String::from(
            "function Result<void, Trouble> keep() { save(note)?; problem = \"\"; return Ok() }",
        ),
        String::from("function Result<number, Trouble> keep() { return save(note) }"),
    ];
    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
    assert_errors(COMPONENT, IN_A_COMPONENT, &without_caller, &rows);
    let in_a_test = format!("test \"a note is saved\" {{ string note = \"tea\"; {sure} }}");
    assert_errors("lib/a.test.lr", ["", "\n"], &without_caller, &[&in_a_test]);
}
