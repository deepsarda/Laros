//! An arm for `null` inside a case, `Ok(null) => …`, takes the `null`s of that case away from the arms below it, as
//! `null => 0` does for the whole value (Language specification → Patterns → Exhaustiveness, rule 11).

use laros_diagnostics::messages::T014;

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

const IN_SAY: InProject<'static> = InProject {
    path: "lib/a.lr",
    item: "say",
    before: "\
record User { string id }
union GetError = NotFound | Gone
union Side = Left | Right
union Load = Ready(User? user) | Old(User? user) | Nothing
union Name = Full(string? first, string? last) | At(string? first, number place) | On(string? first, Side side)
function string say(Result<User?, GetError> found, Result<Result<string?, GetError>, GetError> both, Load load, Name name) {
",
    after: "}\n",
    beside: &[],
    without_a_type: &[],
};

const IN_BADGE: InProject<'static> = InProject {
    path: "components/badge.component.lr",
    item: "Badge",
    before: "record User { string id }\ncomponent Badge(Async<User?> me) {",
    after: "}\n",
    beside: &[],
    without_a_type: &[],
};

fn may_be_null(inner: &'static str, name: &'static str) -> Says {
    T014::NullableReceiver { inner, name }.into()
}

#[test]
fn a_bare_name_below_an_arm_for_null_in_its_case_is_never_null() {
    IN_SAY.assert_types(&[(
        "return match (found) { Ok(null) => \"nobody\"; Ok(u) => u.id; Err(_) => \"error\" }",
        &[
            "found: Result<User?, GetError>",
            "\"nobody\": string",
            "u: User",
            "u.id: string",
            "\"error\": string",
            "match (found) { Ok(null) => \"nobody\"; Ok(u) => u.id; Err(_) => \"error\" }: string",
        ],
    )]);
    IN_SAY.assert_right(&[
        "return match (found) { Err(_) | Ok(null) => \"nobody\"; Ok(u) => u.id }",
        "return match (found) { Ok(null) => \"nobody\"; Ok(User u) => u.id; Err(_) => \"error\" }",
        // Two cases deep.
        "return match (both) { Ok(Ok(null)) => \"\"; Ok(Ok(t)) => t.trim(); Ok(Err(_)) | Err(_) => \"error\" }",
    ]);
    IN_BADGE.assert_right(&[
        "  <p>@{match (me) { Pending | Failed(_) | Done(null) => \"\"; Done(u) => u.id }}</p>",
        "  <p>@{match (me) { Pending | Failed(_) | Done(null) => \"\"; Done(User u) => u.id }}</p>",
    ]);
}

/// The name in `Ready(u) | Old(u)` is one, so the arm above it has to take the `null` of each case.
#[test]
fn a_name_in_several_cases_below_an_arm_for_null_in_each_is_never_null() {
    IN_SAY.assert_types(&[(
        "return match (load) { Ready(null) | Old(null) => \"nobody\"; Ready(u) | Old(u) => u.id; Nothing => \"\" }",
        &[
            "load: Load",
            "\"nobody\": string",
            "u: User",
            "u.id: string",
            "\"\": string",
            "match (load) { Ready(null) | Old(null) => \"nobody\"; Ready(u) | Old(u) => u.id; Nothing => \"\" }: string",
        ],
    )]);
    IN_SAY.assert_mistakes(vec![(
        "return match (load) { Ready(u) | Old(u) => «u.id»; Nothing => \"\" }",
        may_be_null("User", "id"),
        "return match (load) { Ready(u) | Old(u) => u?.id ?? \"nobody\"; Nothing => \"\" }",
    )]);
}

#[test]
fn a_bare_name_with_no_arm_for_null_above_it_may_be_null() {
    IN_SAY.assert_mistakes(vec![
        (
            "return match (found) { Ok(u) => «u.id»; Err(_) => \"error\" }",
            may_be_null("User", "id"),
            "return match (found) { Ok(u) => u?.id ?? \"nobody\"; Err(_) => \"error\" }",
        ),
        // `null` in the case around it says nothing about the one inside.
        (
            "return match (both) { Ok(Ok(t)) => «t.trim»(); Ok(Err(_)) | Err(_) => \"error\" }",
            may_be_null("string", "trim"),
            "return match (both) { Ok(Ok(t)) => t?.trim() ?? \"\"; Ok(Err(_)) | Err(_) => \"error\" }",
        ),
    ]);
    IN_BADGE.assert_mistakes(vec![(
        "  <p>@{match (me) { Pending | Failed(_) => \"\"; Done(u) => «u.id» }}</p>",
        may_be_null("User", "id"),
        "  <p>@{match (me) { Pending | Failed(_) => \"\"; Done(u) => u?.id ?? \"\" }}</p>",
    )]);
}

/// `Full(null, _)` takes every `null` in front. `Full(null, null)` takes only those with a second one behind them.
#[test]
fn an_arm_takes_the_nulls_of_a_field_only_if_its_other_fields_take_everything() {
    let on_name =
        |arms: &str| -> &'static str { format!("return match (name) {{ {arms} }}").leak() };
    IN_SAY.assert_right(&[
        on_name("Full(null, _) => \"\"; Full(a, _) => a.trim(); At(_, _) | On(_, _) => \"\""),
        on_name(
            "On(null, Left) => \"\"; On(null, Right) => \"\"; On(a, _) => a.trim(); Full(_, _) | At(_, _) => \"\"",
        ),
    ]);
    IN_SAY.assert_mistakes(vec![
        (
            on_name(
                "Full(null, null) => \"\"; Full(a, _) => «a.trim»(); At(_, _) | On(_, _) => \"\"",
            ),
            may_be_null("string", "trim"),
            on_name(
                "Full(null, null) => \"\"; Full(a, _) => a ?? \"\"; At(_, _) | On(_, _) => \"\"",
            ),
        ),
        (
            on_name("Full(null, _) => \"\"; Full(_, b) => «b.trim»(); At(_, _) | On(_, _) => \"\""),
            may_be_null("string", "trim"),
            on_name("Full(_, null) => \"\"; Full(_, b) => b.trim(); At(_, _) | On(_, _) => \"\""),
        ),
        (
            on_name("At(null, 1) => \"\"; At(a, _) => «a.trim»(); Full(_, _) | On(_, _) => \"\""),
            may_be_null("string", "trim"),
            on_name("At(null, _) => \"\"; At(a, _) => a.trim(); Full(_, _) | On(_, _) => \"\""),
        ),
    ]);
}
