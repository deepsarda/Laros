//! `<Theme mode="dark">`: an attribute gives a plain `mut` field of the store its first value, and nothing else of it
//! (Language specification → Declarations → Stores, rule 1).

use laros_diagnostics::messages::T023;

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

use super::mismatch;

const THEME: &str = "\
store Theme {
  mut string mode = \"light\"
  mut number size = 1
  mut string? person = null
  local mut List<string> recent = []
  number most = 5
  derived boolean isDark = mode == \"dark\"
  function void toggle() { mode = if (isDark) \"light\" else \"dark\" }
}
";

const LAYOUT: InProject<'static> = InProject {
    path: "routes/layout.lr",
    item: "Root",
    before: "import { Theme } from \"~/lib/theme.store\"\nlayout Root(Markup children) {",
    after: "}\n",
    beside: &[("lib/theme.store.lr", THEME)],
    without_a_type: &[],
};

#[test]
fn an_attribute_gives_a_field_of_a_store_its_first_value() {
    let children = "children: Markup";
    LAYOUT.assert_types(&[
        // Each field has one already.
        ("<Theme>@{children}</Theme>", &[children]),
        ("<Theme mode=\"dark\">@{children}</Theme>", &[children]),
        (
            "<Theme mode=@{\"dark\"} size=@{2}>@{children}</Theme>",
            &["\"dark\": string", "2: number", children],
        ),
        (
            "<Theme person=@{null}>@{children}</Theme>",
            &["null: string?", children],
        ),
    ]);
}

#[test]
fn a_first_value_of_another_type_than_the_field() {
    LAYOUT.assert_mistakes(vec![
        (
            "<Theme mode=@{«1»}>@{children}</Theme>",
            mismatch("number", "string"),
            "<Theme size=@{1}>@{children}</Theme>",
        ),
        (
            "<Theme size=@{«null»}>@{children}</Theme>",
            mismatch("null", "number"),
            "<Theme person=@{null}>@{children}</Theme>",
        ),
    ]);
}

#[test]
fn an_attribute_that_names_no_plain_mut_of_the_store() {
    let nothing = |name| -> Says {
        let store = "Theme";
        T023::NotAStartingValue { store, name }.into()
    };
    let right = "<Theme mode=\"dark\">@{children}</Theme>";
    LAYOUT.assert_mistakes(vec![
        // A constant, a `derived`, a field that the browser saves, a function.
        (
            "<Theme «most»=@{3}>@{children}</Theme>",
            nothing("most"),
            right,
        ),
        (
            "<Theme «isDark»=@{true}>@{children}</Theme>",
            nothing("isDark"),
            right,
        ),
        (
            "<Theme «recent»=@{[\"dark\"]}>@{children}</Theme>",
            nothing("recent"),
            right,
        ),
        (
            "<Theme «toggle»=@{true}>@{children}</Theme>",
            nothing("toggle"),
            right,
        ),
        // Nothing of the store.
        (
            "<Theme «colour»=\"dark\">@{children}</Theme>",
            nothing("colour"),
            right,
        ),
    ]);
}
