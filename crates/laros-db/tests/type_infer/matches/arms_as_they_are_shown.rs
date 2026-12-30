//! A `match` with something left out shows an arm for it: "Add an arm for what's missing, for example: `Tube(value) => …`".
//! Somebody who writes that arm as it's shown, and the next one, and so on, has a whole `match` in the end. That's also so
//! in a file that has only the union, and none of the types that are its cases.

use crate::RenderedDiag;
use crate::lost_parts::errors_in_the_project;
use crate::packages::CHART_KIT;
use crate::packages::cases_behind_their_unions_name::SHOP;
use crate::programs::assert_no_row_is_wrong;

/// The file `lib/types.lr`, from which the rows import a union.
const TYPES: &str = "\
record Box { number width }
record Tube { number radius }
record User { string name }
record Admin { string name }
record Guest {}
newtype UserId(string)
newtype OrderId(string)
union Parcel = type Box | type Tube
union Account = type User | type Admin
union Actor = type Account | type Guest | Nobody
union Answer = List<string> | string | number | None
union Subject = type UserId | type OrderId
union State = Pending | Failed(string reason) | Paid(number at, string by)
union When = type Instant | type Duration | Never
union Fit = Small | Made(Account who)
";

/// More arms than any row needs.
const MOST_ARMS: usize = 20;

/// The arm that the `help` of an error shows, if it's the one about cases that no arm has, or that `_` also catches.
fn arm_shown_in(help: &str) -> Option<String> {
    let (says, arm) = help.split_once("for example: `")?;
    let is_about_arms = says.starts_with("Add an arm for what's missing")
        || says.starts_with("Name what it catches");
    let arm = arm.strip_suffix(" => …`.")?;
    is_about_arms.then(|| arm.to_owned())
}

/// The errors of a `match` on a `ty` with the `arms`, and the text of its file.
fn errors_of(import: &str, ty: &str, arms: &str) -> (Vec<RenderedDiag>, String) {
    let text =
        format!("{import}\nfunction number show({ty} it) {{ return match (it) {{\n{arms}}} }}\n");
    let drawing = include_str!("../binding_files/drawing.ts");
    let people = include_str!("../binding_files/people.ts");
    let mut files = vec![
        ("lib/show.server.lr", text.as_str()),
        ("lib/types.lr", TYPES),
        ("bindings/drawing.ts", drawing),
        ("bindings/people.ts", people),
        CHART_KIT,
    ];
    files.extend(SHOP.beside);
    (errors_in_the_project(&files), text)
}

/// The arms that a `match` on a `ty` shows, one after the other, when each is added to the `arms` that it has. As long
/// as one is missing, `last` stands behind them.
fn arms_shown(import: &str, ty: &str, arms: &str, last: &str) -> Result<Vec<String>, String> {
    let mut shown = Vec::new();
    let mut arms = arms.to_owned();
    while shown.len() < MOST_ARMS {
        if errors_of(import, ty, &arms).0.is_empty() {
            return Ok(shown);
        }
        let (errors, text) = errors_of(import, ty, &format!("{arms}{last}"));
        let arm = match &*errors {
            [error] => arm_shown_in(&error.fix),
            _ => None,
        };
        let Some(arm) = arm else {
            let errors = errors
                .iter()
                .map(|it| format!("\n  {}: {}", it.code, it.message));
            return Err(format!("{text}{}", errors.collect::<String>()));
        };
        arms += &format!("{arm} => 0\n");
        shown.push(arm);
    }
    Err(format!("the arms have no end: {shown:?}"))
}

/// An import, a type, the arms that the `match` has, and those that it shows.
type Row<'a> = (&'a str, &'a str, &'a str, &'a [&'a str]);

#[track_caller]
fn assert_shown(rows: &[Row]) {
    assert_shown_before("", rows);
}

/// Checks the rows with the arm `last` behind the others, until nothing is missing without it.
#[track_caller]
fn assert_shown_before(last: &str, rows: &[Row]) {
    let mut wrong = Vec::new();
    for (import, ty, arms, expected) in rows {
        match arms_shown(import, ty, arms, last) {
            Ok(shown) if shown == *expected => {}
            Ok(shown) => wrong.push(format!("{ty} with {arms:?}\n  shows {shown:#?}")),
            Err(error) => wrong.push(format!("{ty} with {arms:?}\n  ends with:\n{error}")),
        }
    }
    assert_no_row_is_wrong(rows.len(), &wrong);
}

#[test]
fn an_arm_for_a_case_of_a_union_of_yours_works_as_it_is_shown() {
    assert_shown(&[
        (
            "import { Parcel } from \"~/lib/types\"",
            "Parcel",
            "",
            &["Box(value)", "Tube(value)"],
        ),
        (
            "import { Parcel } from \"~/lib/types\"",
            "Parcel?",
            "Tube(tube) => 1\n",
            &["null", "Box(value)"],
        ),
        // A type of the file with the same name is another one.
        (
            "import { Parcel } from \"~/lib/types\"\nrecord Box { string of }",
            "Parcel",
            "",
            &["Box(value)", "Tube(value)"],
        ),
        (
            "import { Subject } from \"~/lib/types\"",
            "Subject",
            "",
            &["UserId(value)", "OrderId(value)"],
        ),
        (
            "import { State } from \"~/lib/types\"",
            "State",
            "",
            &["Pending", "Failed(reason)", "Paid(at, by)"],
        ),
        (
            "import { Fit } from \"~/lib/types\"",
            "Fit",
            "",
            &["Small", "Made(who)"],
        ),
        // A union in a union: whole, or the case of it that's left.
        (
            "import { Actor } from \"~/lib/types\"",
            "Actor",
            "",
            &["Account(value)", "Guest", "Nobody"],
        ),
        (
            "import { Actor } from \"~/lib/types\"",
            "Actor",
            "Account(User(user)) => 1\nGuest => 2\n",
            &["Account(Admin(value))", "Nobody"],
        ),
        (
            "import { Actor, Fit } from \"~/lib/types\"",
            "Result<Actor, Fit>",
            "",
            &["Ok(value)", "Err(error)"],
        ),
    ]);
}

/// `string` and `number` are no names of cases, so `string(value)` would be a call.
#[test]
fn an_arm_for_a_type_of_the_library_works_as_it_is_shown() {
    assert_shown(&[
        (
            "import { Answer } from \"~/lib/types\"",
            "Answer",
            "",
            &["List(value)", "string value", "number value", "None"],
        ),
        (
            "import { When } from \"~/lib/types\"",
            "When",
            "",
            &["Instant(value)", "Duration(value)", "Never"],
        ),
        ("", "string?", "", &["null", "string value"]),
        ("", "boolean?", "", &["null", "true", "false"]),
    ]);
}

/// `List(value)` doesn't say which list, and `User(value)` isn't what the `T` of a union is called in it. A type inside
/// of a package's `Chart` is written with both names.
#[test]
fn an_arm_for_a_type_that_its_name_alone_does_not_find_works_as_it_is_shown() {
    assert_shown(&[
        (
            "union Column = List<string> | List<number>",
            "Column",
            "",
            &["List<string> value", "List<number> value"],
        ),
        (
            "import { User } from \"~/lib/types\"\nunion Found<T> = type T | Missing",
            "Found<User>",
            "",
            &["User value", "Missing"],
        ),
        (
            "import Chart from \"chart-kit\"\nunion Part = type Chart.Bar | Gap",
            "Part",
            "",
            &["Chart.Bar value", "Gap"],
        ),
    ]);
}

#[test]
fn an_arm_for_a_case_of_a_packages_union_works_as_it_is_shown() {
    let sizes = ["Small", "Large", "Unlisted(tag, value)"];
    assert_shown(&[
        (
            "import { Size } from \"~/bindings/parcels.ts\"",
            "Size",
            "",
            &sizes,
        ),
        (
            "import * as shop from \"~/bindings/parcels.ts\"",
            "shop.Size",
            "",
            &sizes,
        ),
        (
            "import Paint from \"paint-kit\"",
            "Paint.Brush.Tip.Tone",
            "Paint.Brush.Tip.Tone.Small => 1\n",
            &["Large", "Unlisted(tag, value)"],
        ),
        // Objects, whose types the file doesn't import.
        (
            "import { Parcel } from \"~/bindings/parcels.ts\"",
            "Parcel",
            "",
            &["Box(value)", "Tube(value)"],
        ),
        // Texts without a name, and a type beside a text.
        (
            "import { Size } from \"~/bindings/drawing.ts\"",
            "Size",
            "",
            &[
                "Small",
                "\"extra-large\"",
                "\"extra_large\"",
                "\"2d\"",
                "Unlisted(tag, value)",
            ],
        ),
        (
            "import { Width } from \"~/bindings/drawing.ts\"",
            "Width",
            "",
            &["Thin", "Auto", "number value", "Unlisted(tag, value)"],
        ),
    ]);
}

/// "This arm also catches `Tube`, which no arm names": with the arm that it shows in the place of `_`, and so on, the
/// `match` is whole.
#[test]
fn an_arm_in_the_place_of_a_catch_all_works_as_it_is_shown() {
    assert_shown_before(
        "_ => 9\n",
        &[
            (
                "import { Parcel } from \"~/lib/types\"",
                "Parcel",
                "Box(box) => 1\n",
                &["Tube(value)"],
            ),
            (
                "import { State } from \"~/lib/types\"",
                "State",
                "Pending => 1\n",
                &["Failed(reason)", "Paid(at, by)"],
            ),
            (
                "import { Actor } from \"~/lib/types\"",
                "Actor",
                "Account(User(user)) => 1\n",
                &["Account(Admin(value))", "Guest", "Nobody"],
            ),
            (
                "import { Size } from \"~/bindings/parcels.ts\"",
                "Size",
                "Small => 1\n",
                &["Large", "Unlisted(tag, value)"],
            ),
            (
                "import { Parcel } from \"~/bindings/parcels.ts\"",
                "Parcel",
                "Tube(tube) => 1\n",
                &["Box(value)"],
            ),
        ],
    );
}
