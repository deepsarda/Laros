//! "`Password`, `Upload`, `Regex`, a function, `Markup`, a live value, a handle: **None.** A value that holds one can't
//! be written as JSON, and `json.stringify` of it is a compile error". A `local` field is saved as JSON too, and has no
//! room for `Bytes` (Declarations → url and local, "What a `local` field can hold").

use laros_diagnostics::messages::T042;

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

use super::TYPES;

const BESIDE: &[(&str, &str)] = &[("lib/types.lr", TYPES)];

const IN_SHOW: InProject<'_> = InProject {
    path: "lib/a.lr",
    item: "show",
    before: "\
import { Attempt, Cart, Found, Kept, Rule, Shape, SignIn, Task, Tree } from \"./types\"
function void show(
  Cart cart, Tree tree, Attempt attempt, SignIn signIn, Rule rule, Shape shape, Task task, Found found, Bytes photo,
  Kept<number> count, Kept<Regex> kept, Password password, Upload upload, Regex pattern, Markup title,
  () => void act, List<Regex> patterns, Map<string, Upload> files, Json any,
) {",
    after: "}\n",
    beside: BESIDE,
    without_a_type: &["json"],
};

const SHOWN: InProject<'_> = InProject {
    path: "ui/shown.component.lr",
    item: "Shown",
    before: "\
import { Cart, Kept, ProductId, Shape, SignIn, Task } from \"~/lib/types\"
component Shown() {",
    after: "  <p>Hi</p>\n}\n",
    beside: BESIDE,
    without_a_type: &[],
};

fn whole(what: &str, verb: &'static str) -> Says {
    T042::Json { what, verb }.into()
}

fn in_a_field(ty: &str, field: &str, inner: &str, verb: &'static str) -> Says {
    T042::JsonField {
        ty,
        verb,
        field,
        inner,
    }
    .into()
}

#[test]
fn stringify_takes_only_what_has_a_json_form() {
    const VERB: &str = "written as JSON";
    IN_SHOW.assert_mistakes(vec![
        (
            "string got = json.stringify(«password»)",
            whole("`Password`", VERB),
            "string got = json.stringify(photo)",
        ),
        (
            "string got = json.stringify(«upload»)",
            whole("`Upload`", VERB),
            "string got = json.stringify(any)",
        ),
        (
            "string got = json.stringify(«pattern»)",
            whole("`Regex`", VERB),
            "string got = json.stringify(shape)",
        ),
        (
            "string got = json.stringify(«title»)",
            whole("`Markup`", VERB),
            "string got = json.stringify(tree)",
        ),
        (
            "string got = json.stringify(«act»)",
            whole("A function", VERB),
            "Pii<string> got = json.stringify(cart)",
        ),
        (
            "string got = json.stringify(«patterns»)",
            whole("`List<Regex>`", VERB),
            "string got = json.stringify([1, 2])",
        ),
        (
            "string got = json.stringify(«files»)",
            whole("`Map<string, Upload>`", VERB),
            "string got = json.stringify({ \"a\": shape })",
        ),
        // A part of a record, further inside, of a record that holds itself, and of one with a type parameter.
        (
            "string got = json.stringify(«signIn»)",
            in_a_field("SignIn", "password", "`Password`", VERB),
            "string got = json.stringify(signIn.name)",
        ),
        (
            "string got = json.stringify(«attempt»)",
            in_a_field("Attempt", "by.password", "`Password`", VERB),
            "string got = json.stringify(attempt.count)",
        ),
        (
            "string got = json.stringify(«rule»)",
            in_a_field("Rule", "pattern", "`Regex`", VERB),
            "string got = json.stringify(rule.name)",
        ),
        (
            "string got = json.stringify(«kept»)",
            in_a_field("Kept<Regex>", "value", "`Regex`", VERB),
            "string got = json.stringify(count)",
        ),
        // A case of a union.
        (
            "string got = json.stringify(«task»)",
            in_a_field("Task", "act", "a function", VERB),
            "string got = json.stringify([shape])",
        ),
        (
            "Pii<string> got = json.stringify(«found»)",
            in_a_field("SignIn", "password", "`Password`", VERB),
            "Pii<string> got = json.stringify(cart)",
        ),
    ]);
}

#[test]
fn a_local_field_takes_only_what_the_browser_can_save() {
    const VERB: &str = "kept in a `local` field";
    SHOWN.assert_mistakes(vec![
        (
            "local mut «Password?» kept = null",
            whole("`Password`", VERB),
            "local mut string? kept = null",
        ),
        (
            "local mut «Regex?» kept = null",
            whole("`Regex`", VERB),
            "local mut Shape? kept = null",
        ),
        (
            "local mut «Markup?» kept = null",
            whole("`Markup`", VERB),
            "local mut SafeHtml? kept = null",
        ),
        (
            "local mut «(() => void)?» kept = null",
            whole("A function", VERB),
            "local mut boolean kept = false",
        ),
        // Both can travel, but the browser has no room for them.
        (
            "local mut «Bytes?» kept = null",
            whole("`Bytes`", VERB),
            "local mut Money<Inr>? kept = null",
        ),
        (
            "local mut «Upload?» kept = null",
            whole("`Upload`", VERB),
            "local mut Map<ProductId, number> kept = {}",
        ),
        (
            "local mut «List<Bytes>» kept = []",
            whole("`List<Bytes>`", VERB),
            "local mut List<ProductId> kept = []",
        ),
        (
            "local mut «SignIn?» kept = null",
            in_a_field("SignIn", "password", "`Password`", VERB),
            "local mut Kept<number>? kept = null",
        ),
        (
            "local mut «Kept<Bytes>?» kept = null",
            in_a_field("Kept<Bytes>", "value", "`Bytes`", VERB),
            "local mut Kept<string>? kept = null",
        ),
        (
            "local mut «Task» kept = Stop",
            in_a_field("Task", "act", "a function", VERB),
            "local mut Set<PlainDate> kept = Set()",
        ),
    ]);
}
