//! What `@{ }` inside a text in quotes can take (Language specification → Markup → Inserting values): a text value. The
//! others say how to make one.

use laros_diagnostics::messages::T011;

use crate::what_an_insertion_shows::SHOWN;

/// "In a string, the value must be a text value", so what stands there for `null` is one too.
#[test]
fn a_value_that_may_be_null_has_a_text_for_it_inside_a_text() {
    let maybe_null = |shown, ty| T011::MaybeNullInText { shown, ty }.into();
    SHOWN.assert_mistakes(vec![
        (
            "derived string hello = \"Hi @{«nickname»}\"",
            maybe_null("nickname", "string?"),
            "derived string hello = \"Hi @{nickname ?? \"\"}\"",
        ),
        (
            "<p title=\"Hi @{«user.nickname»}\">a</p>",
            maybe_null("user.nickname", "string?"),
            "<p title=\"Hi @{user.nickname ?? \"\"}\">a</p>",
        ),
        // An address is a text too.
        (
            "<a href=\"/users/@{«nickname»}\">a</a>",
            maybe_null("nickname", "string?"),
            "<a href=\"/users/@{nickname ?? \"\"}\">a</a>",
        ),
        (
            "<button on:click=@{() => log.info(\"seen\", value: \"@{«left»} left\")}>a</button>",
            maybe_null("left", "number?"),
            "<button on:click=@{() => log.info(\"seen\", value: \"@{left ?? 0} left\")}>a</button>",
        ),
    ]);
}

/// The name of a case is no text, so each case gets one.
#[test]
fn a_union_whose_cases_hold_nothing_has_a_text_for_each_inside_a_text() {
    let a_case = |found| T011::CaseInText { found }.into();
    let not_text = |found| T011::NotTextInterp { found }.into();
    SHOWN.assert_mistakes(vec![
        (
            "derived string file = \"plans/@{«plan»}\"",
            a_case("Plan"),
            "derived string name = match (plan) { Free => \"free\"; Pro => \"pro\" }\nderived string file = \"plans/@{name}\"",
        ),
        // An address takes any type with a text form, and there a case is written as its name.
        (
            "<p title=\"Plan: @{«plan»}\">a</p>",
            a_case("Plan"),
            "<a href=\"/plans/@{plan}\">a</a>",
        ),
        (
            "derived Pii<string> hello = \"Hi @{«own»}\"",
            a_case("Pii<Plan>"),
            "derived string name = match (own) { Free => \"free\"; Pro => \"pro\" }\nderived Pii<string> hello = \"Hi @{name}\"",
        ),
        // Its cases hold something, which may be a text already.
        (
            "derived string hello = \"Hi @{«contact»}\"",
            not_text("Contact"),
            "derived string hello = \"Hi @{match (contact) { Phone(digits) => digits; Letter(street) => street }}\"",
        ),
    ]);
}
