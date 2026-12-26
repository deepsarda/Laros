//! What a `cleanup` sees: "the constants declared at the top level of its effect's block"
//! (Language specification → Declarations → ref, mount and effect, rule 5) and the names around
//! the effect. A constant of a block inside, or a `mut`, isn't one, so it isn't declared there. A
//! `mount`'s cleanup sees the value the `mount` keeps (rule 3).

use laros_diagnostics::{Arg, NoteId, messages::F005};

use crate::resolve::whole_file::{Found, not_declared, resolve_whole_file};

/// Asserts the errors of the component `A` whose one prop is `room` and whose body starts with
/// `inside`, at line 2, and the names `inside` writes.
fn assert_inside(inside: &str, errors: &[Found], names: &[&str]) {
    let src = format!("component A(string room) {{\n{inside}  <p>a</p>\n}}\n");
    let file = resolve_whole_file("components/a.component.lr", &src);
    assert_eq!(file.errors, errors, "{src}");
    let prop: &[&str] = &["1:13 string = std string"];
    assert_eq!(file.names, [prop, names].concat(), "{src}");
}

const ROOM: &str = "local 1:20";

#[test]
fn a_cleanup_sees_the_constants_at_the_top_of_its_effects_block() {
    assert_inside(
        concat!(
            "  effect {\n",
            "    string joined = room\n",
            "    joined\n",
            "  } cleanup {\n",
            "    joined\n",
            "    room\n",
            "  }\n",
        ),
        &[],
        &[
            "3:5 string = std string",
            &format!("3:21 room = {ROOM}"),
            "4:5 joined = local 3:12",
            "6:5 joined = local 3:12",
            &format!("7:5 room = {ROOM}"),
        ],
    );
}

#[test]
fn code_that_a_cleanup_runs_later_or_under_a_condition_sees_them_too() {
    assert_inside(
        concat!(
            "  effect {\n",
            "    string joined = room\n",
            "  } cleanup {\n",
            "    () => string leave = () => joined\n",
            "    after(1s) { joined }\n",
            "    if (room == joined) { joined }\n",
            "  }\n",
        ),
        &[],
        &[
            "3:5 string = std string",
            &format!("3:21 room = {ROOM}"),
            "5:11 string = std string",
            "5:32 joined = local 3:12",
            "6:17 joined = local 3:12",
            &format!("7:9 room = {ROOM}"),
            "7:17 joined = local 3:12",
            "7:27 joined = local 3:12",
        ],
    );
}

#[test]
fn a_constant_of_a_block_inside_the_effect_isnt_declared_in_its_cleanup() {
    assert_inside(
        concat!(
            "  effect {\n",
            "    if (true) { string joined = room }\n",
            "  } cleanup {\n",
            "    joined\n",
            "  }\n",
        ),
        &[not_declared("5:5", "joined")],
        &[
            "3:17 string = std string",
            &format!("3:33 room = {ROOM}"),
            "5:5 joined = unknown",
        ],
    );
}

#[test]
fn an_effects_mut_isnt_declared_in_its_cleanup() {
    assert_inside(
        concat!(
            "  effect {\n",
            "    mut string joined = room\n",
            "  } cleanup {\n",
            "    joined\n",
            "  }\n",
        ),
        &[not_declared("5:5", "joined")],
        &[
            "3:9 string = std string",
            &format!("3:25 room = {ROOM}"),
            "5:5 joined = unknown",
        ],
    );
}

/// The effect's constants are declared around its cleanup, so a local there can't take the name
/// of one (Declarations → Scope, rule 3).
#[test]
fn a_cleanups_local_named_like_its_effects_constant_is_declared_twice() {
    assert_inside(
        concat!(
            "  effect {\n",
            "    string joined = room\n",
            "  } cleanup {\n",
            "    string joined = room\n",
            "  }\n",
        ),
        &[Found {
            at: String::from("5:12"),
            text: String::from("joined"),
            ..Found::saying(F005::Variable {
                name: "joined",
                first: NoteId::OnLine.with([Arg::from(NoteId::TheVariable), Arg::from("3:12")]),
            })
        }],
        &[
            "3:5 string = std string",
            &format!("3:21 room = {ROOM}"),
            "5:5 string = std string",
            &format!("5:21 room = {ROOM}"),
        ],
    );
}

#[test]
fn a_mounts_cleanup_sees_the_value_the_mount_keeps() {
    assert_inside(
        concat!(
            "  mount string m = room cleanup {\n",
            "    m\n",
            "    room\n",
            "    nope\n",
            "  }\n",
        ),
        &[not_declared("5:5", "nope")],
        &[
            "2:9 string = std string",
            &format!("2:20 room = {ROOM}"),
            "3:5 m = local 2:16",
            &format!("4:5 room = {ROOM}"),
            "5:5 nope = unknown",
        ],
    );
}
