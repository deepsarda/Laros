//! A case that's inside a case of the union, like the `Full` in `App(Full)`, written by its name alone: the error shows
//! where it goes, as a pattern, behind an `is` and as a value (Language specification → Types → Unions, rule 8, and
//! API reference → 2.1 The types).

use laros_diagnostics::messages::{T010, T011, T012};
use laros_diagnostics::{Arg, Message, NoteId};

use crate::programs::{Around, Says, assert_rows};

const IN_SHOW: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "\
union TitleError = Empty | Blank
union SaveError = Full | Closed | TooLong(number max) | Timeout | type TitleError
union Inner = Square(number side) | Dot
union Outer = Wrapped(Inner i) | Nothing
union Deep = Down(Outer o) | Bottom
union Twice = From(Inner i) | To(Inner i) | Nowhere
union Pair = Both(Inner a, Inner b) | Neither
union Plan = Free | Pro
union MoveError = type NotFound | type Clash
record Clash {}
union OrderError = Expired | Lost
union CouponError = Expired | Used
union PayError = type OrderError | type CouponError
function void show(
  RequestError<SaveError> e, RequestError<NotFound> gone, RequestError<never> bare, Outer outer, Deep deep, Twice twice, Pair pair,
  RequestError<MoveError> moved, RequestError<PayError> paid, Result<void, NotFound> found, SaveError mine,
) {
  ",
    after: "\n}\n",
};

/// `case` is one of `member`, which a case of `found` holds, and `right` works where it stands.
fn inside(case: &str, member: &str, found: &str, right: &str) -> Message {
    T012::CaseOfAMember {
        case,
        member,
        found,
        right,
    }
    .into()
}

/// The same for the case of an `e`.
fn of_e(case: &str, member: &str, right: &str) -> Message {
    inside(case, member, "RequestError", right)
}

/// A type that a case holds itself, or a name with several places, each of which has a line.
fn only_inside(case: &str, found: &str, rights: &[&str]) -> Message {
    let lines = rights.iter().map(|&right| NoteId::WriteThis.with([right]));
    let ways: Arg = NoteId::Lines.with(lines);
    T012::InsideACase { case, found, ways }.into()
}

fn no_case(target: &str, found: &str) -> Message {
    T012::NotMember { target, found }.into()
}

/// Checks rows of a `line` with a wrong form for its `HERE`, what's said there, and the forms that the error shows, which
/// have no error in the same place.
#[track_caller]
fn assert_shown(line: &str, rows: Vec<(&str, Message, &[&str])>) {
    let with = |form: &str| line.replace("HERE", form);
    let mut lines = Vec::new();
    for (wrong, says, rights) in rows {
        lines.push((with(&format!("«{wrong}»")), vec![says.into()]));
        lines.extend(rights.iter().map(|right| (with(right), vec![])));
    }
    let rows = lines.iter_mut();
    let rows = rows.map(|(line, says)| (line.as_str(), std::mem::take(says)));
    assert_rows(IN_SHOW, &[], rows.collect());
}

/// Checks a `whole` match, which has no error, and what's said where one of its patterns is written as in a row.
#[track_caller]
fn assert_arms(whole: &str, rows: Vec<(&str, &str, Message)>) {
    let mut lines = vec![(whole.to_owned(), vec![])];
    for (pattern, wrong, says) in rows {
        assert_eq!(whole.matches(pattern).count(), 1, "one {pattern}");
        lines.push((
            whole.replace(pattern, &format!("«{wrong}»")),
            vec![says.into()],
        ));
    }
    let rows = lines.iter_mut();
    let rows = rows.map(|(line, says)| (line.as_str(), std::mem::take(says)));
    assert_rows(IN_SHOW, &[], rows.collect());
}

#[test]
fn an_arm_with_a_case_from_inside_another_one_is_shown_the_whole_pattern() {
    let timeout = || {
        only_inside(
            "Timeout",
            "RequestError",
            &["App(Timeout)", "GaveUp(Timeout)"],
        )
    };
    assert_arms(
        "string said = match (e) {
          App(Full)              => \"a\"
          App(Closed)            => \"b\"
          App(TooLong(n))        => \"c\"
          App(Timeout)           => \"d\"
          App(TitleError(Empty)) => \"e\"
          App(TitleError(Blank)) => \"f\"
          Denied(Forbidden)      => \"g\"
          Denied(Unauthenticated | Redirect(_) | Limited(_)) => \"h\"
          GaveUp(Timeout)        => \"i\"
          GaveUp(Unavailable | Unknown | CutOff) | Invalid(_) | Bug(_) => \"j\"
        }",
        vec![
            ("App(Full)", "Full", of_e("Full", "SaveError", "App(Full)")),
            (
                "App(TooLong(n))",
                "TooLong(n)",
                of_e("TooLong", "SaveError", "App(TooLong(n))"),
            ),
            // A case of a member of the union that `App` holds.
            (
                "App(TitleError(Empty))",
                "Empty",
                of_e("Empty", "TitleError", "App(TitleError(Empty))"),
            ),
            // One of the platform's.
            (
                "Denied(Forbidden)",
                "Forbidden",
                of_e("Forbidden", "Denial", "Denied(Forbidden)"),
            ),
            // Yours or the platform's.
            ("App(Timeout)", "Timeout", timeout()),
            ("GaveUp(Timeout)", "Timeout", timeout()),
        ],
    );
    // `App` holds the record itself.
    assert_arms(
        "string said = match (gone) { App(NotFound) => \"a\"; Invalid(_) | Denied(_) | GaveUp(_) | Bug(_) => \"b\" }",
        vec![(
            "App(NotFound)",
            "NotFound",
            only_inside("NotFound", "RequestError", &["App(NotFound)"]),
        )],
    );
}

/// None is about the cases that such a `match` leaves out.
#[test]
fn two_such_arms_have_an_error_each_and_the_match_has_none() {
    assert_rows(
        IN_SHOW,
        &[],
        vec![
            (
                "string said = match (e) { «Full» => \"a\"; «Closed» => \"b\" }",
                vec![
                    of_e("Full", "SaveError", "App(Full)").into(),
                    of_e("Closed", "SaveError", "App(Closed)").into(),
                ],
            ),
            (
                "string said = match (e) { App(SaveError s) => \"a\"; _ => \"b\" }",
                vec![],
            ),
        ],
    );
}

/// No pattern can stand behind an `is` (Expressions → `is`, rule 1), so what's shown is a test that works.
#[test]
fn a_test_with_is_is_shown_a_comparison_or_a_match() {
    assert_shown(
        "if (HERE) { log.info(\"seen\") }",
        vec![
            (
                "e is Full",
                of_e("Full", "SaveError", "e == App(Full)"),
                &["e == App(Full)"],
            ),
            (
                "e is Empty",
                of_e("Empty", "TitleError", "e == App(TitleError.Empty)"),
                &["e == App(TitleError.Empty)"],
            ),
            (
                "e is Timeout",
                only_inside(
                    "Timeout",
                    "RequestError",
                    &["e == App(Timeout)", "e == GaveUp(Timeout)"],
                ),
                &["e == App(Timeout)", "e == GaveUp(Timeout)"],
            ),
            (
                "gone is NotFound",
                only_inside("NotFound", "RequestError", &["gone == App(NotFound)"]),
                &["gone == App(NotFound)"],
            ),
            // Nothing can be compared with it, since what it holds isn't known. The right row has no `match`, which
            // would have to name every other case too.
            (
                "e is TooLong",
                of_e(
                    "TooLong",
                    "SaveError",
                    "match (e) { App(TooLong(max)) => … }",
                ),
                &["e is App && e.error is TooLong"],
            ),
        ],
    );
}

#[test]
fn a_value_beside_an_equals_sign_is_shown_with_the_case_around_it() {
    for line in ["e == HERE", "HERE == e", "e != HERE"] {
        assert_shown(
            &format!("boolean same = {line}"),
            vec![
                (
                    "Full",
                    of_e("Full", "SaveError", "App(Full)"),
                    &["App(Full)"],
                ),
                (
                    "Empty",
                    of_e("Empty", "TitleError", "App(TitleError.Empty)"),
                    &["App(TitleError.Empty)"],
                ),
            ],
        );
    }
}

/// The union in front of the case says which one is meant, so only its places are shown.
#[test]
fn a_case_compared_with_its_unions_name_in_front_goes_inside_too() {
    for (line, union, says, right) in [
        (
            "e == HERE",
            "SaveError.Full",
            ("Full", "SaveError"),
            "App(Full)",
        ),
        (
            "e == HERE",
            "TitleError.Empty",
            ("Empty", "TitleError"),
            "App(TitleError.Empty)",
        ),
        (
            "e == HERE",
            "SaveError.Timeout",
            ("Timeout", "SaveError"),
            "App(Timeout)",
        ),
        (
            "moved == HERE",
            "MoveError.NotFound",
            ("NotFound", "MoveError"),
            "App(NotFound)",
        ),
        (
            "moved == HERE",
            "NotFound",
            ("NotFound", "MoveError"),
            "App(NotFound)",
        ),
        (
            "paid == HERE",
            "OrderError.Expired",
            ("Expired", "OrderError"),
            "App(OrderError.Expired)",
        ),
    ] {
        let (case, member) = says;
        assert_shown(
            &format!("boolean same = {line}"),
            vec![(union, of_e(case, member, right), &[right])],
        );
    }
    assert_shown(
        "boolean same = outer == HERE",
        vec![(
            "Inner.Dot",
            inside("Dot", "Inner", "Outer", "Wrapped(Dot)"),
            &["Wrapped(Dot)"],
        )],
    );
}

#[test]
fn a_record_beside_an_equals_sign_goes_into_the_case_that_holds_it() {
    for line in ["gone == HERE", "HERE == gone", "gone != HERE"] {
        assert_shown(
            &format!("boolean same = {line}"),
            vec![(
                "NotFound",
                only_inside("NotFound", "RequestError", &["App(NotFound)"]),
                &["App(NotFound)"],
            )],
        );
    }
    assert_shown(
        "boolean same = found == HERE",
        vec![(
            "NotFound",
            only_inside("NotFound", "Result", &["Err(NotFound)"]),
            &["Err(NotFound)"],
        )],
    );
}

/// Neither names a case that's anywhere inside.
#[test]
fn a_value_that_names_no_case_from_inside_is_only_of_another_type() {
    let other = |right| -> Vec<Says> {
        let (op, left) = ("==", "RequestError<SaveError>");
        vec![T011::Comparison { op, left, right }.into()]
    };
    assert_rows(
        IN_SHOW,
        &[],
        vec![
            ("boolean same = «e == NotFound»", other("NotFound")),
            ("boolean same = «e == mine»", other("SaveError")),
            ("boolean same = mine == SaveError.Full", vec![]),
            ("boolean same = e == App(mine)", vec![]),
        ],
    );
}

/// `RequestError` is a union like any other.
#[test]
fn a_union_of_the_project_shows_each_case_around_the_one_that_is_meant() {
    let of_outer = || inside("Dot", "Inner", "Outer", "Wrapped(Dot)");
    let of_deep = || inside("Dot", "Inner", "Deep", "Down(Wrapped(Dot))");
    let of_twice = || only_inside("Dot", "Twice", &["From(Dot)", "To(Dot)"]);
    assert_shown(
        "Outer made = HERE",
        vec![("Dot", of_outer(), &["Wrapped(Dot)"])],
    );
    assert_shown(
        "Deep made = HERE",
        vec![("Dot", of_deep(), &["Down(Wrapped(Dot))"])],
    );
    assert_shown(
        "Twice made = HERE",
        vec![("Dot", of_twice(), &["From(Dot)", "To(Dot)"])],
    );
    assert_arms(
        "string said = match (outer) { Wrapped(Dot) => \"a\"; Wrapped(Square(_)) | Nothing => \"b\" }",
        vec![("Wrapped(Dot)", "Dot", of_outer())],
    );
    assert_arms(
        "string said = match (deep) { Down(Wrapped(Dot)) => \"a\"; Down(Wrapped(Square(_)) | Nothing) | Bottom => \"b\" }",
        vec![("Down(Wrapped(Dot))", "Dot", of_deep())],
    );
    assert_arms(
        "string said = match (twice) { From(Dot) => \"a\"; To(Dot) => \"b\"; From(Square(_)) | To(Square(_)) | Nowhere => \"c\" }",
        vec![
            ("From(Dot)", "Dot", of_twice()),
            ("To(Dot)", "Dot", of_twice()),
        ],
    );
}

/// What a `Result` lacks is its `Ok( )` or `Err( )`, whichever union the case is of.
#[test]
fn a_case_alone_for_a_result_still_lacks_its_ok_or_err() {
    assert_shown(
        "Result<Plan, SaveError> made = HERE",
        vec![
            ("Free", T010::MissingOk {}.into(), &["Ok(Free)"]),
            ("Full", T010::MissingErr {}.into(), &["Err(Full)"]),
        ],
    );
}

/// A case with two values can't be shown with one of them alone, and without errors of its own a call has no `App`.
#[test]
fn a_case_that_fits_nowhere_inside_is_no_member_or_case() {
    assert_arms(
        "string said = match (pair) { Both(a, b) => \"a\"; Neither => \"b\" }",
        vec![("Neither", "Dot", no_case("Dot", "Pair"))],
    );
    assert_arms(
        "string said = match (bare) { GaveUp(_) => \"a\"; Invalid(_) | Denied(_) | Bug(_) => \"b\" }",
        vec![("GaveUp(_)", "Full", no_case("Full", "RequestError<never>"))],
    );
}
