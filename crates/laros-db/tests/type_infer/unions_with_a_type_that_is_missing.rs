//! A union whose member isn't imported yet, or isn't written yet. "A union with a type in it that nobody knows has lost
//! a case" (`docs/errors.md`), so the missing name is the only error: what uses the union may be right, and nobody can say
//! that it isn't.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{F034, T010, T012, T014, T015, T025};

use crate::rows_in_a_project::assert_files;

const PATH: &str = "lib/people.lr";

const ADMINS: &[(&str, &str)] = &[(
    "lib/admins.lr",
    "record Admin { string name; string id; string role }\n",
)];

/// `Admin` is in another file, and nothing imports it from there.
const NOT_IMPORTED: &str = "\
record User { string name; string id }
record Robot { string maker }
union Account = type User | type «Admin» | Guest(string since)
";

const IMPORTED: &str = "\
import { Admin } from \"~/lib/admins\"
record User { string name; string id }
record Robot { string maker }
union Account = type User | type Admin | Guest(string since)
";

/// Which file has it is added where all files are known.
fn not_imported() -> Message {
    F034::Unknown { name: "Admin" }.into()
}

/// Checks each function in a file of its own behind the declarations of `head`, whose errors come first.
#[track_caller]
fn assert_behind(head: &str, of_the_head: &[Message], rows: Vec<(&str, Vec<Message>)>) {
    let rows: Vec<(String, Vec<Message>)> = rows
        .into_iter()
        .map(|(function, says)| {
            let says = of_the_head.iter().cloned().chain(says).collect();
            (format!("{head}{function}\n"), says)
        })
        .collect();
    let files = rows
        .iter()
        .map(|(text, says)| (PATH, text.as_str(), says.clone()));
    assert_files(ADMINS, files.collect());
}

/// Each of these is right as soon as `Admin` is imported.
const RIGHT: &[&str] = &[
    "function string work(Account who) {\n  if (who is User) { return who.name }\n  return \"\"\n}",
    "function string work(Account who) { return if (who is Admin) \"admin\" else \"\" }",
    "function string work(Account who) { return if (who is Guest) who.since else \"\" }",
    "function string work(Account? who) { return if (who is User) who.name else \"\" }",
    "function string work(Account who) { return match (who) { User u => u.name; Admin(a) => a.role; Guest(since) => since } }",
    "function string work(Account who) { return match (who) { User(u) => u.name; Admin => \"admin\"; Guest => \"\" } }",
    "function Account work(User user) { return user }",
    // A union inside the union.
    "union Actor = type Account | type Robot\nfunction string work(Actor who) { return if (who is User) who.name else \"\" }",
    "union Actor = type Account | type Robot\nfunction string work(Actor who) { return if (who is Admin) \"admin\" else \"\" }",
    "union Actor = type Account | type Robot\nfunction string work(Actor who) { return match (who) { User u => u.name; Account(Admin(a)) => a.role; Account(Guest(since)) => since; Robot r => r.maker } }",
];

#[test]
fn what_is_right_once_the_type_is_imported_has_no_error_of_its_own() {
    let rows = || RIGHT.iter().map(|&row| (row, vec![])).collect();
    assert_behind(NOT_IMPORTED, &[not_imported()], rows());
    assert_behind(IMPORTED, &[], rows());
}

/// The missing case may have the field or the method, and it may be the one that lacks an arm.
#[test]
fn what_depends_on_the_missing_type_has_no_error_until_it_is_known() {
    let lacks_an_arm = "function string work(Account who) { return «match (who) { User u => u.name; Guest(since) => since }» }";
    let no_robot =
        "function string work(Account who) { return if («who is Robot») \"robot\" else \"\" }";
    let no_robot_arm = "function string work(Account who) { return match (who) { User => \"\"; Admin => \"\"; Guest => \"\"; «Robot(r)» => r.maker } }";
    let not_a_member = || -> Message {
        T012::NotMember {
            target: "Robot",
            found: "Account",
        }
        .into()
    };
    let known = vec![
        (
            lacks_an_arm,
            vec![
                T025::LeftOut {
                    cases: "`Admin`",
                    example: "Admin(value)",
                }
                .into(),
            ],
        ),
        (no_robot, vec![not_a_member()]),
        (no_robot_arm, vec![not_a_member()]),
        (
            "function string work(Account who) { return if («who is Admn») \"admin\" else \"\" }",
            vec![
                T012::NotMemberNear {
                    target: "Admn",
                    found: "Account",
                    near: "Admin",
                }
                .into(),
            ],
        ),
    ];
    let unmarked: Vec<String> = known
        .iter()
        .map(|(row, _)| row.replace(['«', '»'], ""))
        .collect();
    assert_behind(IMPORTED, &[], known);
    let silent = unmarked.iter().map(|row| (row.as_str(), vec![]));
    let others = [
        "function string work(Account who) { return who.name }",
        "function Account work(Account who) { return who.with(name: \"Asha\") }",
        "function string work(Account who) { return who.label() }",
    ];
    let silent = silent.chain(others.map(|row| (row, vec![])));
    assert_behind(NOT_IMPORTED, &[not_imported()], silent.collect());
}

/// It's a type there, like in the `union`.
#[test]
fn a_missing_type_is_an_error_at_each_place_where_a_type_is_written() {
    let arm = "function string work(Account who) { return match (who) { User u => u.name; «Admin» a => \"\"; Guest(since) => since } }";
    assert_behind(
        NOT_IMPORTED,
        &[not_imported()],
        vec![(arm, vec![not_imported()])],
    );
}

/// No file has an `Admin` here.
#[test]
fn a_type_that_is_written_nowhere_yet_is_the_only_error_too() {
    let file = "\
record User { string name; string id }
union Account = type User | type «Teacher»
function string name(Account who) { return if (who is User) who.name else \"\" }
function string role(Account who) { return if (who is Teacher) \"teacher\" else \"\" }
function string both(Account who) { return match (who) { User u => u.name; Teacher(t) => t.name } }
";
    let missing = F034::Unknown { name: "Teacher" }.into();
    assert_files(&[], vec![(PATH, file, vec![missing])]);
}

/// "Where `who is User` is true", it's a `User`, whatever the other cases are.
#[test]
fn what_is_known_of_the_other_cases_is_still_checked() {
    let no_colour = || -> Message {
        T014::NoSuchMember {
            ty: "User",
            name: "colour",
        }
        .into()
    };
    let rows = || {
        vec![
            (
                "function number work(Account who) { return if (who is User) «who.name» else 0 }",
                vec![T010::TextForNumber {}.into()],
            ),
            (
                "function string work(Account who) { return if (who is User) «who.colour» else \"\" }",
                vec![no_colour()],
            ),
            (
                "function string work(Account who) { return match (who) { User u => «u.colour»; Admin => \"\"; Guest => \"\" } }",
                vec![no_colour()],
            ),
            (
                "function string work(Account who) { return match (who) { User => \"\"; Admin => \"\"; «Guest(since, until)» => since } }",
                vec![
                    T015::WrongValueCount {
                        case: "Guest",
                        holds: "1 value",
                        found: "2",
                        example: "Guest(since)",
                    }
                    .into(),
                ],
            ),
        ]
    };
    assert_behind(NOT_IMPORTED, &[not_imported()], rows());
    assert_behind(IMPORTED, &[], rows());
}
