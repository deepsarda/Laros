//! "A case's name alone takes the case, whatever it holds: `Rect => "a box"`. It binds nothing", and it's "also the form
//! for a member that is a type" (Language specification → Patterns → Pattern forms, rules 2 and 7).

use laros_diagnostics::messages::{T012, T015};

use crate::programs::{Program, types_of_all_expressions};

use super::{In, also_catches, assert_errors, assert_right, left_out, never_matches, not_a_case};

#[test]
fn a_name_alone_takes_the_case_with_all_that_it_holds() {
    assert_right(
        In::Function,
        &[
            r#"string x = match (shape) {
              Circle => "round"
              Rect   => "a box"
            }"#,
            r#"string x = match (shape) {
              Shape.Circle => "round"
              Shape.Rect   => "a box"
            }"#,
            // One that holds something beside one that doesn't.
            "number x = match (door) { Open | Closed => 1 }",
            "number x = match (loaded) {
              Got    => 1
              Missed => 2
            }",
            "number x = match (checked) {
              Ok  => 1
              Err => 2
            }",
            "number x = match (checked) {
              Ok           => 1
              Err(Empty)   => 2
              Err(TooLong) => 3
            }",
            // `Rect(_, _)` and `User(_)` say the same.
            "number x = match (shape) { Circle(_) | Rect(_, _) => 1 }",
            "number x = match (who) { User(_) | Admin(_) => 1 }",
        ],
    );
}

/// "A typed binding reaches as far as a fit does, and so does a type's name alone."
#[test]
fn the_name_of_a_type_alone_goes_where_a_name_can_stand_behind_it() {
    assert_right(
        In::Function,
        &[
            r#"string x = match (who) {
              User  => "a member"
              Admin => "Admin"
            }"#,
            // Members of `Account`, which is a member of `Actor`.
            "number x = match (actor) {
              User  => 1
              Admin => 2
              Guest => 3
            }",
            "number x = match (actor) {
              Account => 1
              Guest g => 2
            }",
            "number x = match (saved) {
              Ok              => 1
              Err(TitleError) => 2
              Err(SaveError)  => 3
            }",
            "number x = match (invited) {
              null => 1
              User => 2
            }",
            "number x = match (kept) {
              Ok(name)  => name.length
              Err(Note) => 2
            }",
            // The member is a `Loaded<User>`.
            "number x = match (reply) {
              Loaded => 1
              Silent => 2
            }",
        ],
    );
}

/// "`number => ...` when you don't need the value" (rule 5).
#[test]
fn a_built_in_type_stands_alone_like_any_member() {
    assert_right(
        In::Function,
        &[
            r#"string x = match (width) {
              number => "fixed"
              Auto   => "auto"
            }"#,
            r#"string x = match (width) {
              number(_) => "fixed"
              Auto      => "auto"
            }"#,
            r#"string x = match (width) {
              number n => "@{n}"
              Auto     => "auto"
            }"#,
            "number x = match (width) { number | Auto => 1 }",
            r#"string x = match (text) {
              null   => "nothing"
              string => "a text"
            }"#,
        ],
    );
    assert_errors(
        In::Function,
        vec![
            (
                "number x = match (width) {
                  number => 1
                  «_»      => 2
                }",
                vec![also_catches("`Auto`", "Auto")],
            ),
            (
                "number x = match (width) {
                  number   => 1
                  «number n» => n
                  Auto     => 0
                }",
                vec![never_matches()],
            ),
            (
                "number x = match (plan) {
                  «number» => 1
                  _      => 2
                }",
                vec![not_a_case("number", "Plan")],
            ),
        ],
    );
}

#[test]
fn a_case_inside_a_state_can_stand_alone_too() {
    assert_right(
        In::Component,
        &[
            "match (status) {
              null | Pending | Done => nothing
              Failed(GaveUp)        => <p>Try again</p>
              Failed                => raise
            }",
            // `NotFound` and `Gone`, and no arm names one of them.
            "match (post) {
              Pending | Done => nothing
              Failed(App)    => <p>That post is gone.</p>
              Failed         => raise
            }",
            "match (paying) {
              Pending | Failed     => nothing
              Done(Pending | Paid) => nothing
              Done(Failed)         => <p>Not paid</p>
            }",
            r#"match (check) {
              Invalid      => <p class="error">Check this field.</p>
              null | Valid => nothing
            }"#,
        ],
    );
}

#[test]
fn a_new_case_of_a_member_stands_inside_the_member() {
    assert_errors(
        In::Function,
        vec![(
            "number x = match (problem) {
              «TooLong» => 1
              SaveError => 2
            }",
            vec![
                T012::CaseOfAMember {
                    case: "TooLong",
                    member: "TitleError",
                    found: "NoteError",
                    right: "TitleError(TooLong)",
                }
                .into(),
            ],
        )],
    );
    assert_right(
        In::Function,
        &["number x = match (problem) {
          TitleError(TooLong) => 1
          TitleError(Empty)   => 2
          SaveError           => 3
        }"],
    );
}

/// "By position, all of them: `Rect(w)` is an error."
#[test]
fn parentheses_have_a_place_for_each_value() {
    assert_errors(
        In::Function,
        vec![(
            "number x = match (shape) {
              Circle  => 1
              «Rect(w)» => w
            }",
            vec![
                T015::WrongValueCount {
                    case: "Rect",
                    holds: "2 values",
                    found: "1",
                    example: "Rect(width, height)",
                }
                .into(),
            ],
        )],
    );
}

/// "If any arm names a case of a union, every case of that union must be named, at that position."
#[test]
fn a_name_alone_names_its_case() {
    assert_errors(
        In::Function,
        vec![
            (
                "number x = «match (shape) { Circle => 1 }»",
                vec![left_out("`Rect`", "Rect(width, height)")],
            ),
            (
                "number x = match (who) {
                  User => 1
                  «_»    => 2
                }",
                vec![also_catches("`Admin`", "Admin(value)")],
            ),
            // `Admin` has the same place as `User`, inside `Account`.
            (
                "number x = match (actor) {
                  User => 1
                  «_»    => 2
                }",
                vec![also_catches("`Admin` and `Guest`", "Account(Admin(value))")],
            ),
        ],
    );
}

/// "A binding inside a case catches every case of the inner union, and so does a name alone."
#[test]
fn a_name_alone_catches_every_case_inside_it() {
    assert_errors(
        In::Function,
        vec![
            (
                "number x = match (checked) {
                  Ok         => 1
                  Err(Empty) => 2
                  «Err»        => 3
                }",
                vec![also_catches("`Err(TooLong)`", "Err(TooLong(max))")],
            ),
            (
                "number x = match (actor) {
                  User    => 1
                  «Account» => 2
                  Guest   => 3
                }",
                vec![also_catches("`Admin`", "Account(Admin(value))")],
            ),
        ],
    );
    assert_errors(
        In::Component,
        vec![(
            "match (post) {
              Pending | Done        => nothing
              Failed(App(NotFound)) => notFound
              «Failed(App)»           => <p>That post is gone.</p>
              Failed                => raise
            }",
            vec![also_catches("`Failed(App(Gone))`", "Failed(App(Gone))")],
        )],
    );
}

#[test]
fn an_arm_below_a_name_alone_that_takes_its_values_can_never_match() {
    assert_errors(
        In::Function,
        vec![
            (
                "number x = match (shape) {
                  Circle     => 1
                  Rect       => 2
                  «Rect(w, h)» => w * h
                }",
                vec![never_matches()],
            ),
            (
                "number x = match (who) {
                  User   => 1
                  «User u» => u.name.length
                  Admin  => 2
                }",
                vec![never_matches()],
            ),
            (
                "number x = match (who) {
                  User u => u.name.length
                  «User»   => 1
                  Admin  => 2
                }",
                vec![never_matches()],
            ),
            // `User` is inside `Account`.
            (
                "number x = match (actor) {
                  «Account» => 1
                  «User»    => 2
                  Guest   => 3
                }",
                vec![
                    also_catches("`Admin`", "Account(Admin(value))"),
                    never_matches(),
                ],
            ),
        ],
    );
    assert_errors(
        In::Component,
        vec![
            (
                "match (status) {
                  null | Pending | Done => nothing
                  Failed(GaveUp)        => <p>Try again</p>
                  «Failed(GaveUp(why))»   => <p>It's still not saved.</p>
                  Failed                => raise
                }",
                vec![never_matches()],
            ),
            // This function has no errors of its own, so `App` holds nothing.
            (
                "match (posts) {
                  Pending | Done => nothing
                  «Failed(App)»    => nothing
                  Failed         => raise
                }",
                vec![never_matches()],
            ),
        ],
    );
}

/// A type parameter is a member like any other type, and its name alone takes it.
#[test]
fn the_name_of_a_type_parameter_alone_takes_its_value() {
    let work = Program {
        path: "lib/a.lr",
        item: "work",
        source: "\
record Guest { string? nickname }
union Found<T> = type T | type Guest
function number work<T>(Found<T> found) { return match (found) { T => 1; Guest => 2 } }
",
        beside: &[],
    };
    let types = types_of_all_expressions(work).expect("it's right");
    assert_eq!(
        types,
        [
            "found: Found<T>",
            "1: number",
            "2: number",
            "match (found) { T => 1; Guest => 2 }: number",
        ]
    );
}
