//! A choice on a line of its own in a component, like `title ?? <i>No title</i>`: "The value it gives. Each has to be a
//! text or markup" (Language specification → Markup → Markup statements). `@{ }` shows more than that, so what's only
//! wrong on its own is shown in there.

use laros_diagnostics::messages::T028;

use crate::programs::Says;
use crate::what_a_choice_shows::IN_THE_PAGE;

#[test]
fn a_choice_between_texts_and_markup_is_shown() {
    IN_THE_PAGE.assert_types(&[
        (
            "nickname ?? <i>No name</i>",
            &[
                "nickname: string?",
                "<i>No name</i>: Markup",
                "nickname ?? <i>No name</i>: Markup",
            ],
        ),
        (
            "phone ?? nothing",
            &[
                "phone: Pii<string>?",
                "nothing: Markup",
                "phone ?? nothing: Markup",
            ],
        ),
        (
            "nickname ?? name",
            &[
                "nickname: string?",
                "name: string",
                "nickname ?? name: string",
            ],
        ),
        (
            "nickname ?? if (isNew) <b>New</b> else name",
            &[
                "nickname: string?",
                "isNew: boolean",
                "<b>New</b>: Markup",
                "name: string",
                "if (isNew) <b>New</b> else name: Markup",
                "nickname ?? if (isNew) <b>New</b> else name: Markup",
            ],
        ),
    ]);
    IN_THE_PAGE.assert_right(&[
        "if (isNew) { \"New\" } else { name }",
        "if (isNew) { \"New\" } else { <b>@{name}</b> }",
        "footer ?? shout(name)",
        "match (plan) {\n  Free => nickname ?? nothing\n  Trial(days) => \"@{days} days\"\n  Paid => nothing\n}",
        "for (string topping of toppings ?? []; key topping) { nickname ?? topping }",
    ]);
}

/// The one value is a line that was left over, as it is without the others, and not what the choice gives.
#[test]
fn a_value_that_is_no_text_and_no_markup_has_the_error_that_it_has_alone() {
    for (mistake, found) in [
        ("«stock» ?? \"none\"", "number"),
        ("«stock» ?? nothing", "number"),
        ("nickname ?? «count»", "number"),
        ("«salary» ?? \"none\"", "Pii<number>"),
        ("«toppings» ?? \"none\"", "List<string>"),
        ("«html» ?? nothing", "SafeHtml"),
        ("nickname ?? if (isNew) «count» else name", "number"),
        // All of them are numbers, so that's one mistake.
        ("«stock ?? 0»", "number"),
        ("«stock ?? count»", "number"),
    ] {
        let shown = &mistake.replace(['«', '»'], "");
        // What it says to write.
        let right = format!("<p>@{{{shown}}}</p>");
        let says = || -> Says { T028::NotOnItsOwn { found, shown }.into() };
        let in_a_block = |line: &str| format!("if (isNew) {{ {line} }}");
        let in_an_arm = |line: &str| {
            format!("match (plan) {{\n  Free => {line}\n  Trial | Paid => nothing\n}}")
        };
        IN_THE_PAGE.assert_mistakes(vec![
            (mistake, says(), &right),
            (&in_a_block(mistake), says(), &in_a_block(&right)),
            (&in_an_arm(mistake), says(), &in_an_arm(&right)),
        ]);
    }
}

/// `@{ }` can't show these either, so it's no way out.
#[test]
fn a_value_that_page_text_cant_show_has_the_error_that_it_has_there() {
    IN_THE_PAGE.assert_mistakes(vec![
        (
            "«boss» ?? nothing",
            T028::NotShown { found: "User" }.into(),
            "boss?.name ?? nothing",
        ),
        (
            "«due» ?? \"none\"",
            T028::NeedsFormat {
                found: "PlainDate",
                function: "date",
            }
            .into(),
            "if (due != null) { format.date(due) } else { \"none\" }",
        ),
    ]);
}
