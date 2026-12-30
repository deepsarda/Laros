//! A choice in an attribute, in a `style:` or as a `key`, whose values have no type together: `title=@{left ?? "none"}`
//! with a number. "The attribute's kind decides what it takes" (Language specification → Markup → What an HTML attribute
//! takes), and each of these values can be written there. One that can't has the error that it has when it stands there
//! alone.

use laros_diagnostics::messages::{T010, T026};

use crate::programs::{Around, Says, assert_rows_alone};

use super::{boolean_as_text, not_a_text};

const IN_SHOW: Around = Around {
    path: "ui/show.component.lr",
    item: "Show",
    before: "\
union Color = Red | Green
record User { string id; number? place; Pii<string> email; Pii<string>? phone }
component Row(User user) { <p>@{user.id}</p> }
component Show(boolean open, string title, string? subtitle, number count, number? left, Money<Inr>? price, User user, User? current, List<User> users, List<string> tags, ImageAsset cover, ImageAsset? small) {
",
    after: "\n}\n",
};

fn private(attribute: &str, found: &str) -> Vec<Says> {
    vec![T026::Private { attribute, found }.into()]
}

fn list_of_classes() -> Vec<Says> {
    let found = "List<string>";
    vec![T026::Class { found }.into()]
}

#[test]
fn a_choice_between_a_text_and_a_number_is_a_text() {
    assert_rows_alone(
        IN_SHOW,
        &[
            (
                "<p title=@{left ?? \"none\"}>a</p>",
                &[
                    "left: number?",
                    "\"none\": string",
                    "left ?? \"none\": string",
                ],
            ),
            // It's left out where either one is `null`.
            (
                "<p title=@{if (open) left else subtitle}>a</p>",
                &[
                    "open: boolean",
                    "left: number?",
                    "subtitle: string?",
                    "if (open) left else subtitle: string?",
                ],
            ),
            (
                "<p data-size=@{match (count) {\n  1 => 1\n  2 => \"two\"\n  _ => null\n}}>a</p>",
                &[
                    "count: number",
                    "1: number",
                    "\"two\": string",
                    "null: string?",
                    "match (count) { 1 => 1 2 => \"two\" _ => null }: string?",
                ],
            ),
            (
                "<p title=@{if (open) { left ?? \"none\" } else { null }}>a</p>",
                &[
                    "open: boolean",
                    "left: number?",
                    "\"none\": string",
                    "left ?? \"none\": string",
                    "{ left ?? \"none\" }: string",
                    "null: string?",
                    "{ null }: string?",
                    "if (open) { left ?? \"none\" } else { null }: string?",
                ],
            ),
            (
                "<p style:width=@{if (open) count else \"auto\"}>a</p>",
                &[
                    "open: boolean",
                    "count: number",
                    "\"auto\": string",
                    "if (open) count else \"auto\": string",
                ],
            ),
        ],
        vec![],
    );
}

/// An `aria-` attribute takes "a `boolean`, or a text, for those with more than two states".
#[test]
fn an_attribute_with_more_than_two_states_takes_a_choice_between_them() {
    assert_rows_alone(
        IN_SHOW,
        &[(
            "<button aria-pressed=@{if (count == 1) \"mixed\" else open}>a</button>",
            &[
                "count: number",
                "1: number",
                "count == 1: boolean",
                "\"mixed\": string",
                "open: boolean",
                "if (count == 1) \"mixed\" else open: string",
            ],
        )],
        vec![(
            "<button aria-pressed=@{if (open) \"mixed\" else «user»}>a</button>",
            not_a_text("aria-pressed", "User"),
        )],
    );
}

#[test]
fn a_picture_comes_from_an_imported_file_or_from_an_address() {
    assert_rows_alone(
        IN_SHOW,
        &[
            (
                "<img src=@{if (open) cover else \"/none.png\"} alt=\"a\" />",
                &[
                    "open: boolean",
                    "cover: ImageAsset",
                    "\"/none.png\": Link?",
                    "if (open) cover else \"/none.png\": Link?",
                ],
            ),
            (
                "<img src=@{small ?? \"/none.png\"} alt=\"a\" />",
                &[
                    "small: ImageAsset?",
                    "\"/none.png\": Link?",
                    "small ?? \"/none.png\": Link?",
                ],
            ),
        ],
        vec![(
            "<img src=@{if (open) cover else «title»} alt=\"a\" />",
            vec![
                T026::NotASource {
                    attribute: "src",
                    found: "string",
                }
                .into(),
            ],
        )],
    );
}

#[test]
fn a_key_is_the_first_of_two_values_that_is_there() {
    assert_rows_alone(
        IN_SHOW,
        &[
            (
                "<div>@for (User u of users; key u.place ?? u.id) { <p>a</p> }</div>",
                &[
                    "users: List<User>",
                    "u: User",
                    "u.place: number?",
                    "u: User",
                    "u.id: string",
                    "u.place ?? u.id: string",
                ],
            ),
            (
                "<Row key=@{left ?? title} user=@{user} />",
                &[
                    "left: number?",
                    "title: string",
                    "left ?? title: string",
                    "user: User",
                ],
            ),
        ],
        vec![
            (
                "<div>@for (User u of users; key u.place ?? «u») { <p>a</p> }</div>",
                not_a_text("key", "User"),
            ),
            (
                "<Row key=@{left ?? «tags»} user=@{user} />",
                not_a_text("key", "List<string>"),
            ),
        ],
    );
}

/// "A `Pii`, a `Password`, a `Money` or a record in an attribute is a compile error" (rule 3), also beside a value that
/// is right. It names the type without its `?`, since `null` may stand there.
#[test]
fn a_value_of_a_choice_that_an_attribute_does_not_take_has_its_own_error() {
    assert_rows_alone(
        IN_SHOW,
        &[],
        vec![
            (
                "<p title=@{if (count == 3) «user.phone» else 3}>a</p>",
                private("title", "Pii<string>"),
            ),
            (
                "<p title=@{«user.phone» ?? left}>a</p>",
                private("title", "Pii<string>"),
            ),
            (
                "<p style:color=@{if (open) «user.email» else 3}>a</p>",
                private("style:color", "Pii<string>"),
            ),
            (
                "<p title=@{«current» ?? \"nobody\"}>a</p>",
                not_a_text("title", "User"),
            ),
            (
                "<p title=@{«price» ?? \"free\"}>a</p>",
                not_a_text("title", "Money<Inr>"),
            ),
            (
                "<p class=@{if (open) «tags» else \"none\"}>a</p>",
                list_of_classes(),
            ),
            (
                "<p title=@{if (open) «true» else \"yes\"}>a</p>",
                boolean_as_text("title"),
            ),
            (
                "<p title=@{if (open) «Red» else \"none\"}>a</p>",
                vec![T010::UnreadableBareCase { case: "Red" }.into()],
            ),
            // Each of the two has its own.
            (
                "<p title=@{if (open) «user» else «tags»}>a</p>",
                vec![
                    T026::NotAText {
                        attribute: "title",
                        found: "User",
                    }
                    .into(),
                    T026::NotAText {
                        attribute: "title",
                        found: "List<string>",
                    }
                    .into(),
                ],
            ),
            (
                "<p title=@{if (open) { left ?? «user» } else { null }}>a</p>",
                not_a_text("title", "User"),
            ),
        ],
    );
}
