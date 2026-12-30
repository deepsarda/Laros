//! A field or a prop with a slip in its name: one error, at the name, with the one that's left out and looks most
//! like it. A name that looks like none of those is one too many, and what's left out has an error of its own.

use laros_diagnostics::messages::{T015, T023};

use crate::programs::{Around, Says, assert_rows};

#[test]
fn a_misspelled_field_has_one_error_that_names_the_right_one() {
    const IN_SHOW: Around = Around {
        path: "lib/a.lr",
        item: "show",
        before: "\
record User { string name; number age; boolean active = true }
function void show(User user) {
  ",
        after: "\n}\n",
    };
    let record = "User";
    let near = |field, near| -> Says {
        T015::NearField {
            record,
            field,
            near,
        }
        .into()
    };
    let fields = "`name`, `age` and `active`";
    let unknown = |field| -> Says {
        T015::UnknownField {
            record,
            field,
            fields,
        }
        .into()
    };
    let missing = |field| -> Says { T015::MissingField { record, field }.into() };
    assert_rows(
        IN_SHOW,
        &[
            (
                "User other = User { name: \"Asha\", age: 31 }",
                &[
                    "\"Asha\": string",
                    "31: number",
                    "User { name: \"Asha\", age: 31 }: User",
                ],
            ),
            (
                "User other = User { name: \"Asha\", age: 31, active: false }",
                &[
                    "\"Asha\": string",
                    "31: number",
                    "false: boolean",
                    "User { name: \"Asha\", age: 31, active: false }: User",
                ],
            ),
            (
                "User older = user.with(age: 32)",
                &["user: User", "32: number", "user.with(age: 32): User"],
            ),
        ],
        vec![
            (
                "User other = User { «nmae»: \"Asha\", age: 31 }",
                vec![near("nmae", "name")],
            ),
            (
                "User other = User { name: \"Asha\", «aeg»: 31 }",
                vec![near("aeg", "age")],
            ),
            // It has a default, so nothing is missing.
            (
                "User other = User { name: \"Asha\", age: 31, «actve»: false }",
                vec![near("actve", "active")],
            ),
            (
                "User other = User { «nmae»: \"Asha\", «aeg»: 31 }",
                vec![near("nmae", "name"), near("aeg", "age")],
            ),
            (
                "User older = user.with(«aeg»: 32)",
                vec![near("aeg", "age")],
            ),
            // The other field is still missing.
            (
                "User other = «User { «nmae»: \"Asha\" }»",
                vec![missing("age"), near("nmae", "name")],
            ),
            (
                "User other = User { name: \"Asha\", age: 31, «colour»: \"red\" }",
                vec![unknown("colour")],
            ),
            (
                "User other = «User { «colour»: \"red\", age: 31 }»",
                vec![missing("name"), unknown("colour")],
            ),
            (
                "User older = user.with(age: 32, «colour»: \"red\")",
                vec![unknown("colour")],
            ),
        ],
    );
}

#[test]
fn a_field_too_many_names_no_field_or_the_first_ten() {
    const IN_SHOW: Around = Around {
        path: "lib/a.lr",
        item: "show",
        before: "\
record Guest {}
record Address {
  string name; string street; string town; string code; string country; string? company
  string? floor; string? door; string? phone; string? email; string? note; boolean fragile
}
function void show(Address address) {
  ",
        after: "\n}\n",
    };
    let unknown = |record, field, fields| -> Says {
        T015::UnknownField {
            record,
            field,
            fields,
        }
        .into()
    };
    let ten = "`name`, `street`, `town`, `code`, `country`, `company`, `floor`, `door`, `phone`, `email` and 2 more";
    assert_rows(
        IN_SHOW,
        &[
            ("Guest guest = Guest", &["Guest: Guest"]),
            (
                "Address other = address.with(fragile: true)",
                &[
                    "address: Address",
                    "true: boolean",
                    "address.with(fragile: true): Address",
                ],
            ),
        ],
        vec![
            (
                "Guest guest = Guest { «name»: \"Asha\" }",
                vec![unknown("Guest", "name", "nothing")],
            ),
            (
                "Address other = address.with(«weight»: 2)",
                vec![unknown("Address", "weight", ten)],
            ),
        ],
    );
}

#[test]
fn a_misspelled_prop_has_one_error_that_names_the_right_one() {
    const IN_SHOW: Around = Around {
        path: "ui/show.component.lr",
        item: "Show",
        before: "\
component Card(string title, number size = 1, string? hint, Markup? footer) {
  <section title=@{hint} data-size=@{size}><h2>@{title}</h2>@{footer ?? nothing}</section>
}
component Show() {
  <div>",
        after: "</div>\n}\n",
    };
    let component = "Card";
    let near = |prop, near| -> Says {
        T023::NearProp {
            component,
            prop,
            near,
        }
        .into()
    };
    let unknown = |prop, left| -> Says {
        T023::UnknownProp {
            component,
            prop,
            left,
        }
        .into()
    };
    let missing = |prop| -> Says { T023::MissingProp { component, prop }.into() };
    assert_rows(
        IN_SHOW,
        &[
            ("<Card title=\"Cart\" />", &[]),
            (
                "<Card title=\"Cart\" size=@{2} hint=\"3 items\"><slot footer>Pay</slot></Card>",
                &["2: number"],
            ),
        ],
        vec![
            ("<Card «titel»=\"Cart\" />", vec![near("titel", "title")]),
            // It has a default, or it may be `null`, so nothing is missing.
            (
                "<Card title=\"Cart\" «sise»=@{2} />",
                vec![near("sise", "size")],
            ),
            (
                "<Card title=\"Cart\" «hnit»=\"3 items\" />",
                vec![near("hnit", "hint")],
            ),
            (
                "<Card title=\"Cart\"><slot «foter»>Pay</slot></Card>",
                vec![near("foter", "footer")],
            ),
            // The required one is still missing.
            (
                "<«Card» «sise»=@{2} />",
                vec![missing("title"), near("sise", "size")],
            ),
            (
                "<Card title=\"Cart\" «colour»=\"red\" />",
                vec![unknown("colour", "`size`, `hint` and `footer`")],
            ),
            (
                "<«Card» «colour»=\"red\" />",
                vec![
                    missing("title"),
                    unknown("colour", "`title`, `size`, `hint` and `footer`"),
                ],
            ),
        ],
    );
}
