//! `??` "gives a fallback when the value is `null`" (Guide). Where the value in front of it is never `null`, what's
//! behind it is never used, and that's an error.

use laros_db::{ItemId, infer};
use laros_diagnostics::messages::{T014, T019};

use crate::programs::Says;
use crate::rows_in_a_project::InProject;
use crate::{item_key, make_db};

const IN_SHOW: InProject<'static> = InProject {
    path: "lib/show.server.lr",
    item: "show",
    before: "\
import { User, LoadError } from \"~/lib/user\"
function Result<User, LoadError> load(string id) { return Err(NotThere) }
function Result<void, LoadError> show(string id, User user, User? boss, User guest, List<string> names) {",
    after: "  return Ok()\n}\n",
    beside: &[
        (
            "lib/user.lr",
            "record User { string id; string name; User? boss }\nunion LoadError = NotThere | Broken\n",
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

/// `T` may be a type with a `?`, and a list of them is still a list.
const OF_ANY_TYPE: InProject<'static> = InProject {
    path: "lib/pick.lr",
    item: "pick",
    before: "function void pick<T>(T one, T other, List<T> all, List<T>? some) {",
    after: "}\n",
    beside: &[],
    without_a_type: &[],
};

fn never_used(found: &'static str) -> Says {
    T019::NeverUsed { found }.into()
}

#[test]
fn a_fallback_behind_a_value_that_is_never_null_is_an_error_whose_quick_fix_takes_it_out() {
    IN_SHOW.assert_mended(vec![
        (
            "User found = user «??» guest",
            never_used("User"),
            "User found = user",
        ),
        (
            "number count = (names.length «??» 0) + 1",
            never_used("number"),
            "number count = (names.length) + 1",
        ),
        // The `?` has passed the error up already.
        (
            "User found = load(id)? «??» guest",
            never_used("User"),
            "User found = load(id)?",
        ),
        (
            "List<User> all = db.users.all()? «??» []",
            never_used("List<User>"),
            "List<User> all = db.users.all()?",
        ),
        // All of its lines go.
        (
            "User found = user «??» User {\n  id: \"1\",\n  name: \"Asha\",\n  boss: null,\n}",
            never_used("User"),
            "User found = user",
        ),
    ]);
    OF_ANY_TYPE.assert_mended(vec![(
        "List<T> found = all «??» []",
        never_used("List<T>"),
        "List<T> found = all",
    )]);
}

/// The type may lack its `?` instead, and then the fallback is right. So `laros fix` doesn't take it out by itself.
#[test]
fn the_quick_fix_of_a_fallback_that_is_never_used_is_a_guess() {
    const PATH: &str = "lib/greet.lr";
    let source = "function string greet(string name) { return name ?? \"nobody\" }\n";
    let db = make_db(&[(PATH, source)]);
    let item = ItemId::new(&db, item_key(&db, PATH, "greet"));
    let errors = &infer(&db, item).diagnostics;
    let edits = errors.iter().filter_map(|it| it.edit.as_ref());
    assert_eq!(edits.map(|it| it.safe).collect::<Vec<_>>(), [false]);
}

#[test]
fn a_fallback_behind_a_value_that_may_be_null_is_right() {
    IN_SHOW.assert_right(&[
        "User found = boss ?? guest",
        "User found = user.boss ?? guest",
        "User found = boss ?? user.boss ?? guest",
        "string name = names[0] ?? \"nobody\"",
        // The database's failure goes up, and the `null` is about the user.
        "User found = db.users.byId(id)? ?? guest",
        // As with `?.`, it does no harm after a test for `null`.
        "if (boss == null) { return Ok() }\nUser found = boss ?? guest",
        "if (user.boss == null) { return Ok() }\nUser found = user.boss ?? guest",
        "if (boss is User) { User found = boss ?? guest }",
        "boolean isAsha = boss != null && (boss ?? guest).name == \"Asha\"",
    ]);
    OF_ANY_TYPE.assert_right(&["T found = one ?? other", "List<T> found = some ?? []"]);
}

#[test]
fn a_misspelled_field_in_front_of_a_fallback_has_only_its_own_error() {
    IN_SHOW.assert_mistakes(vec![(
        "User found = «user.bos» ?? guest",
        T014::Near {
            ty: "User",
            name: "bos",
            near: "boss",
        }
        .into(),
        "User found = user.boss ?? guest",
    )]);
}
