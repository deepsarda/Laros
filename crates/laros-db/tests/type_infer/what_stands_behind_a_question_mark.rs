//! "`?.` never passes an error up. It's only for a value whose type has a `?`, and behind any other it's a compile
//! error" (Language specification → Expressions → Member access and indexing, rule 2). And a `?` that passes one up ends
//! its chain: "behind it there's no `.`, no `[ ]` and no call, on the same line or the next" (Errors → The ? operator,
//! rule 9).

use laros_diagnostics::messages::T019;

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

const IN_SHOW: InProject<'static> = InProject {
    path: "lib/show.server.lr",
    item: "show",
    before: "\
import { User, Who, LoadError } from \"~/lib/user\"
function Result<User, LoadError> getUser(string id) { return Err(NotThere) }
function Result<User?, LoadError> findUser(string id) { return Err(NotThere) }
function Result<List<User>, LoadError> team() { return Err(NotThere) }
function Result<() => string, LoadError> greeting() { return Err(NotThere) }
function Result<void, LoadError> show(string id, User user, User? boss, Who who) {",
    after: "  return Ok()\n}\n",
    beside: &[
        (
            "lib/user.lr",
            "record User { string id; string name; User? boss }\nrecord Guest { string name }\nunion Who = type User | type Guest\nunion LoadError = NotThere | Broken\n",
        ),
        (
            "db/users.lr",
            "\
import { User } from \"~/lib/user\"
tag Users
@reads(Users)
function List<User> all() { return todo() }
@reads(Users)
function User? byId(string id) { return todo() }
",
        ),
    ],
    without_a_type: &[],
};

fn goes_on() -> Says {
    T019::GoesOnBehind {}.into()
}

fn never_null(found: &'static str) -> Says {
    T019::NeverNull { found }.into()
}

/// Each with one of the ways to write it that the error names.
#[test]
fn nothing_goes_on_behind_a_question_mark_that_passes_an_error_up() {
    IN_SHOW.assert_mistakes(vec![
        (
            "string name = getUser(id)«?.»name",
            goes_on(),
            "string name = (getUser(id)?).name",
        ),
        // The misspelled name behind it isn't a second error.
        (
            "string name = getUser(id)«?.»nam",
            goes_on(),
            "User found = getUser(id)?\nstring name = found.name",
        ),
        (
            "string? name = findUser(id)«?.»name",
            goes_on(),
            "string? name = (findUser(id)?)?.name",
        ),
        (
            "string name = «getUser(id)?»\n  .name",
            goes_on(),
            "string name = (getUser(id)?)\n  .name",
        ),
        (
            "User? first = «team()?»[0]",
            goes_on(),
            "User? first = (team()?)[0]",
        ),
        (
            "string hello = «greeting()?»()",
            goes_on(),
            "string hello = (greeting()?)()",
        ),
        // The `?` stands at the end of what's read from the database.
        (
            "string? name = «db.users.byId(id)?»\n  .name",
            goes_on(),
            "string? name = db.users.byId(id)\n  ?.name?",
        ),
        (
            "User? first = «db.users.all()?»[0]",
            goes_on(),
            "User? first = db.users.all()[0]?",
        ),
    ]);
}

#[test]
fn a_question_mark_with_a_dot_behind_a_value_that_is_never_null_is_an_error() {
    IN_SHOW.assert_mended(vec![(
        "string name = user«?.»name",
        never_null("User"),
        "string name = user.name",
    )]);
    IN_SHOW.assert_mistakes(vec![
        // A test doesn't make it one that may be `null` either.
        (
            "if (who is User) { string name = who«?.»name }",
            never_null("User"),
            "if (who is User) { string name = who.name }",
        ),
        (
            "number count = db.users.all()«?.»count((User u) => u.name == \"a\")",
            never_null("List<User>"),
            "number count = db.users.all().count((User u) => u.name == \"a\")?",
        ),
    ]);
}

#[test]
fn a_question_mark_with_a_dot_skips_a_null() {
    IN_SHOW.assert_right(&[
        "string? name = boss?.name",
        "string? name = boss?.boss?.name",
        "string? name = (boss?.boss)?.name",
        // The database's failure goes up at the end, and the `null` is about the user.
        "string? name = db.users.byId(id)?.name?",
        "string name = db.users.byId(id)?.name? ?? \"nobody\"",
        // "After a test for `null` it does no harm, and stays right."
        "if (boss == null) { return Ok() }\nstring? name = boss?.name",
        "string? name = if (boss != null) boss?.name else null",
        "if (boss is User) { string? name = boss?.name }",
        "if (user.boss == null) { return Ok() }\nstring? name = user.boss?.name",
    ]);
}
