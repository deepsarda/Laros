//! What the result keeps for the stages behind type checking: what each arm of a `match` says of the matched value
//! (Compiler → Type checking → Narrowing), and which blocks always leave. "It never decides for itself what narrows"
//! (Compiler → The signed-out view → How it's worked out).

use laros_db::{ItemId, LarosDb, body, infer};
use laros_diagnostics::BodyPart;
use laros_hir::{BlockId, PatId};
use laros_types::BodyTypes;

use super::WORK;
use super::how_long_it_lasts::CARD;
use crate::a_visitor_who_may_be_missing::FOR_ANYONE;
use crate::cases_ruled_out::VISITORS;
use crate::narrowing::places_with_what_they_are;
use crate::rows_in_a_project::InProject;
use crate::{item_key, make_db};

fn said_by_arms(project: &InProject<'_>, db: &LarosDb, types: &BodyTypes) -> Vec<(PatId, String)> {
    let arms = types.arm_narrowings.iter();
    arms.map(|(pat, all)| (*pat, places_with_what_they_are(project, db, all)))
        .collect()
}

fn assert_arms_say(rows: &[(&str, &[&str])]) {
    let says = |db: &LarosDb, types: &BodyTypes| said_by_arms(&WORK, db, types);
    WORK.assert_kept(BodyPart::Block, says, rows);
}

/// "Of the matched value what an `is` with its case says, on top of what the arms above it have ruled out."
#[test]
fn an_arm_is_kept_with_what_it_says_of_the_matched_value() {
    assert_arms_say(&[
        (
            "match (who) { «User» => {}; «Admin a» => {}; «Guest(_)» => {} }",
            &["who is User", "who is Admin", "who is Guest"],
        ),
        // The whole pattern has it, and not each of its cases.
        (
            "match (who) { «User | Guest» => {}; «Admin» => {} }",
            &["who is Visitor with User | Guest left", "who is Admin"],
        ),
        (
            "match (maybe) { «null» => {}; «one» => {} }",
            &["maybe is Visitor? with null left", "maybe is Visitor"],
        ),
        (
            "match (actor) { «User» => {}; «Admin | Guest» => {} }",
            &[
                "actor is User",
                "actor is Actor with Account(Admin) | Guest left",
            ],
        ),
        // A new case has no type of its own, and one with a value in it rules nothing out.
        (
            "match (plan) { «Pro(1)» => {}; «Free» => {}; «Pro(seats)» => {}; «Team» => {} }",
            &[
                "plan is Plan with Pro left",
                "plan is Plan with Free left",
                "plan is Plan with Pro left",
                "plan is Plan with Team left",
            ],
        ),
        (
            "match (post.author) { «Guest» => {}; «User | Admin» => {} }",
            &[
                "post.author is Guest",
                "post.author is Visitor with User | Admin left",
            ],
        ),
        // One inside another.
        (
            "match (who) { «Guest» => {}; «User | Admin» => { match (who) { «User» => {}; «Admin» => {} } } }",
            &[
                "who is Guest",
                "who is Visitor with User | Admin left",
                "who is User",
                "who is Admin",
            ],
        ),
    ]);
}

/// The signed-out view asks which arms can't run while the `Viewer` is `null`.
#[test]
fn an_arm_of_a_match_on_the_visitor_says_whether_somebody_is_signed_in() {
    let says = |db: &LarosDb, types: &BodyTypes| said_by_arms(&FOR_ANYONE, db, types);
    FOR_ANYONE.assert_kept(
        BodyPart::Block,
        says,
        &[
            (
                "match (Viewer) { «null» => {}; «Viewer v» => {} }",
                &["Viewer is Viewer? with null left", "Viewer is Viewer"],
            ),
            (
                "Viewer? me = Viewer\nmatch (me) { «null» => {}; «_» => {} }",
                &["me is Viewer? with null left", "me is Viewer"],
            ),
        ],
    );
}

/// "A test on something computed from it isn't": there's no place to say it of.
#[test]
fn an_arm_that_says_nothing_isnt_kept() {
    assert_arms_say(&[
        (
            "match (words.find((string word) => word.isEmpty)) { null => {}; _ => {} }",
            &[],
        ),
        ("match (words.length) { 0 => {}; _ => {} }", &[]),
        ("match (post.title) { \"a\" => {}; _ => {} }", &[]),
    ]);
}

fn blocks_that_leave(_: &LarosDb, types: &BodyTypes) -> Vec<(BlockId, String)> {
    let blocks = types.blocks_that_leave.iter();
    blocks.map(|block| (*block, "leaves".to_owned())).collect()
}

/// "A `return`, `raise`, `notFound`, `break`, `continue` or a panic." The marked blocks are all that leave.
#[test]
fn a_block_that_always_leaves_is_kept() {
    let assert_leave = |project: &InProject<'_>, rows: &[&str]| {
        let marks = |row: &&str| vec!["leaves"; row.matches('«').count()];
        let says: Vec<_> = rows.iter().map(marks).collect();
        let rows: Vec<_> = rows
            .iter()
            .copied()
            .zip(says.iter().map(Vec::as_slice))
            .collect();
        project.assert_kept(BodyPart::Block, blocks_that_leave, &rows);
    };
    assert_leave(
        &VISITORS,
        &[
            // The function's own block ends in a `return`, too.
            "function number work(User? user) «{\n  if (user == null) «{ return 0 }»\n  return user.level\n}»",
            "function number work(User? user) «{\n  match (user) { null => «{ return 0 }»; _ => {} }\n  return user.level\n}»",
            "function void work(boolean isOpen) {\n  if (isOpen) «{ return }» else { log.info(\"a\") }\n}",
            "function void work(List<string> words) {\n  for (string word of words) {\n    if (word.isEmpty) «{ continue }»\n    if (word == \"a\") «{ break }»\n  }\n}",
            "function void work(boolean isOpen) {\n  if (isOpen) «{ panic(\"closed\") }»\n}",
            // Both ways out of it leave, or only one does.
            "function void work(boolean isOpen, User? user) {\n  if (isOpen) «{\n    if (user == null) «{ return }» else «{ return }»\n  }»\n}",
            "function void work(boolean isOpen, User? user) {\n  if (isOpen) {\n    if (user == null) «{ return }»\n  }\n}",
            // A lambda whose value waits for what the others are ends as any other does.
            "function number work(List<User?> users) «{\n  return users.map((User? user) => { if (user == null) { log.info(\"a\"); Ok(1) } else { Err(\"b\") } }).length\n}»",
            "function number work(List<User?> users) «{\n  return users.map((User? user) => { if (user == null) «{ return Ok(1) }» else { Err(\"b\") } }).length\n}»",
            "function number work(List<User?> users) «{\n  return users.map((User? user) => «{ if (user == null) «{ return Ok(1) }» else «{ return Err(\"b\") }» }»).length\n}»",
            // The loop may have nothing to go through.
            "function void work(List<string> words) {\n  for (string word of words) «{ return }»\n}",
            // The lambda leaves itself, and not what's around it.
            "function void work(boolean isOpen) {\n  if (isOpen) { () => number one = () => «{ return 1 }» }\n}",
        ],
    );
    assert_leave(
        &CARD,
        &[
            "if (note == null) «{ notFound }»\n<p>@{note}</p>",
            "match (posts) { Pending => <p>Wait</p>; Failed(e) => «{ raise e }»; Done(list) => <p>@{list.length}</p> }",
        ],
    );
}

/// Neither has a position in it.
#[test]
fn a_comment_and_an_empty_line_leave_what_is_kept_as_it_was() {
    let kept = |code: &str| {
        let db = make_db(&[("lib/a.lr", code)]);
        let item = ItemId::new(&db, item_key(&db, "lib/a.lr", "work"));
        let types = infer(&db, item).of(BodyPart::Block).clone();
        assert!(!types.arm_narrowings.is_empty() && !types.blocks_that_leave.is_empty());
        (body(&db, item).as_ref().clone(), types)
    };
    let before = "function string work(string? text) {\n  match (text) { null => { return \"\" }; _ => {} }\n  return text\n}\n";
    let after = "<!-- What it says. -->\n\nfunction string work(string? text) {\n\n  <!-- Nothing? -->\n  match (text) { null => { return \"\" }; _ => {} }\n\n  return text\n}\n";
    assert_eq!(kept(before), kept(after));
}
