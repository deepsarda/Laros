//! What an attribute, a binding and a handler of markup take (Language specification → Markup → Attributes, What an
//! HTML attribute takes, and Bindings; API reference → 12.5 and 14.4).

mod built_in_components;
mod by_the_kind_of_attribute;
mod choices_between_kinds_of_values;
mod choices_with_a_value;
mod classes_styles_and_keys;
mod events_of_a_component;
mod events_without_on;
mod handlers;
mod props_of_a_component;
mod what_a_control_is_bound_to;
mod what_field_may_change;

use laros_diagnostics::messages::{T010, T026};

use crate::programs::{Around, Says, does_not_fit};

fn mismatch(expected: &str, found: &str) -> Vec<Says> {
    vec![does_not_fit(found, expected).into()]
}

/// For `"Red"` in quotes where a `Color` goes.
fn red_in_quotes() -> Vec<Says> {
    vec![
        T010::CaseAsText {
            case: "Red",
            r#union: "Color",
        }
        .into(),
    ]
}

/// In an attribute, a binding or a key that takes a text or a number.
fn not_a_text(attribute: &str, found: &str) -> Vec<Says> {
    vec![T026::NotAText { attribute, found }.into()]
}

/// The same for a `boolean`, which people expect to be written as `"true"`.
fn boolean_as_text(attribute: &str) -> Vec<Says> {
    vec![T026::BooleanAsText { attribute }.into()]
}

/// A component with a prop of each type that a row needs.
const WITH_PROPS: Around = Around {
    path: "ui/show.component.lr",
    item: "Show",
    before: "\
newtype UserId(string)
union Color = Red | Green
record User { UserId id; string name; Pii<string> email; List<string> tags = [] }
component Row(User user) { <p>@{user.name}</p> }
component Show(
  boolean open, boolean? maybe, string title, string? subtitle, number count, number? left,
  Color color, PlainDate day, Money<Inr> price, User user, List<User> users, List<string> tags,
  Link home, Link? next, Url site, ImageAsset cover, ImageAsset? small, FileAsset clip, Upload photo, SafeHtml body, Owned<string> slogan,
) {
",
    after: "\n}\n",
};
