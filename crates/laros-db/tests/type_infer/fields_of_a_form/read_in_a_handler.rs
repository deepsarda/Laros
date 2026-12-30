//! A field of a form or a draft that a test in markup narrows, read in a handler there: "the variable is a constant,
//! and the field behind it changes while the page is open" (Language specification → Expressions → How long a narrowing
//! lasts, rule 3).

use laros_diagnostics::messages::T016;

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

use super::SHOWN;

fn ended(name: &'static str) -> Says {
    T016::NarrowingEndedByHandler { name }.into()
}

#[test]
fn a_test_in_markup_says_nothing_in_a_handler_there() {
    SHOWN.assert_mistakes(vec![
        (
            "if (form.day != null) { <button on:click=@{() => log.info(\"day\", year: «form.day.year»)}>Log</button> }",
            ended("form.day"),
            "if (form.day != null) { <button on:click=@{() => log.info(\"day\", year: form.day?.year)}>Log</button> }",
        ),
        (
            "if (draft.day != null) { <button on:click=@{() => log.info(\"day\", year: «draft.day.year»)}>Log</button> }",
            ended("draft.day"),
            "if (draft.day != null) { <button on:click=@{() => log.info(\"day\", year: draft.day?.year)}>Log</button> }",
        ),
    ]);
}

/// `form` is no prop here, so only the rule about its fields ends the narrowing.
#[test]
fn a_test_in_markup_says_nothing_in_a_handler_of_the_component_that_made_the_form() {
    let made = InProject {
        path: "ui/edit-profile.component.lr",
        item: "EditProfile",
        before: "\
import { Profile, Saved, save } from \"~/lib/profile\"

component EditProfile(void greet(string name)) {
  Form<Profile, Saved> form = formFor(save)",
        ..SHOWN
    };
    made.assert_mistakes(vec![
        (
            "if (form.day != null) { <button on:click=@{() => log.info(\"day\", year: «form.day.year»)}>Log</button> }",
            ended("form.day"),
            "if (form.day != null) { <button on:click=@{() => log.info(\"day\", year: form.day?.year)}>Log</button> }",
        ),
        (
            "if (form.nick != null) { <button on:click=@{() => greet(«form.nick»)}>Hi</button> }",
            ended("form.nick"),
            "if (form.nick != null) { <button on:click=@{() => greet(form.nick ?? \"\")}>Hi</button> }",
        ),
    ]);
}
