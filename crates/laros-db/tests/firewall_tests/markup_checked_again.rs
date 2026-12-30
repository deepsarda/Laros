//! What an edit checks again of the markup (Compiler → 20. The parse-back check → Queries, and what an edit rebuilds):
//! does a browser build it as it's written, inside each component and where another one uses it?

use laros_diagnostics::messages::H003;
use laros_diagnostics::{Message, NoteId};

use crate::after_an_edit::{Edit, Files, NEW_MARKUP, OTHER_MARKUP, assert_edits_of_markup};

const FORMAT: &str = "lib/format.lr";
const PRICE_TAG: &str = "components/price-tag.component.lr";
const PLAN_ROW: &str = "components/plan-row.component.lr";
const LIKE_BUTTON: &str = "components/like-button.component.lr";
const PRICING: &str = "routes/pricing/page.lr";

/// It puts what it's handed in a `<p>`.
pub(crate) const NOTE: (&str, &str) = (
    "components/note.component.lr",
    "\
component Note(Markup children) {
  <p class=\"note\">@{children}</p>
}
",
);

/// `PriceTag` stands in four elements: in the `<li>` and the `<p>` of `PlanRow`, in the `<ul>` around that, and in a
/// `<div>`. `PlanRow` stands in the `<ul>`, and the others in none.
const PRICES: &Files = &[
    (
        FORMAT,
        "\
function string shown(number amount) { return \"@{amount} euros\" }
",
    ),
    (
        PRICE_TAG,
        "\
import { shown } from \"~/lib/format\"

component PriceTag(number amount) {
  <span class=\"price\">only <em>@{shown(amount)}</em> a month</span>
}
",
    ),
    (
        PLAN_ROW,
        "\
import { PriceTag } from \"./price-tag.component\"

component PlanRow(string name, number amount) {
  <li>
    <h3>@{name}</h3>
    <p>Now <PriceTag amount=@{amount} /></p>
  </li>
}
",
    ),
    (
        LIKE_BUTTON,
        "\
component LikeButton() {
  mut number count = 0
  <button class=\"like\" on:click=@{() => count += 1}>Liked by @{count}</button>
}
",
    ),
    NOTE,
    (
        PRICING,
        "\
import { LikeButton } from \"~/components/like-button.component\"
import { Note } from \"~/components/note.component\"
import { PlanRow } from \"~/components/plan-row.component\"
import { PriceTag } from \"~/components/price-tag.component\"

page Pricing() {
  <h1>Prices</h1>
  <ul><PlanRow name=\"Small\" amount=@{5} /></ul>
  <div>Or a day for <PriceTag amount=@{1} /></div>
  <Note>Prices are monthly.</Note>
  <LikeButton />
}
",
    ),
];

#[test]
fn an_edit_that_changes_no_parse_checks_no_markup_again() {
    assert_edits_of_markup(
        PRICES,
        &[],
        &[
            // A comment.
            Edit {
                path: PRICING,
                from: "  <h1>",
                to: "  <!-- Asked for by sales. -->\n\n  <h1>",
                runs: vec![],
                equal: &[],
                says: vec![],
            },
            // A reworded text, in a function and in markup, and another class.
            Edit {
                path: FORMAT,
                from: "euros",
                to: "euros and cents",
                runs: vec![("shown", &["written_markup"])],
                equal: &[],
                says: vec![],
            },
            Edit {
                path: PRICE_TAG,
                from: " a month",
                to: " each month, and nothing else",
                runs: vec![("PriceTag", &["written_markup"])],
                equal: &[],
                says: vec![],
            },
            Edit {
                path: PRICE_TAG,
                from: "class=\"price\"",
                to: "id=\"now\" class=\"price small\"",
                runs: vec![("PriceTag", &["written_markup"])],
                equal: &[],
                says: vec![],
            },
            // A longer handler moves the number behind it to another place in the body's list.
            Edit {
                path: LIKE_BUTTON,
                from: "() => count += 1",
                to: "() => { if (count < 9) { count += 1 } }",
                runs: vec![("LikeButton", &["written_markup", "markup_shape"])],
                equal: &["LikeButton"],
                says: vec![],
            },
            // A number shows as text like a string does.
            Edit {
                path: FORMAT,
                from: "string shown(number amount) { return \"@{amount} euros\" }",
                to: "number shown(number amount) { return amount * 2 }",
                runs: vec![
                    ("shown", &["written_markup"]),
                    ("PriceTag", &["written_markup"]),
                ],
                equal: &[],
                says: vec![],
            },
        ],
    );
}

/// The `<div>` that `PriceTag` starts with, in the `<p>` of `PlanRow`.
fn div_of_price_tag_in_p() -> Message {
    let what = NoteId::StartsWith.with([NoteId::Element.with(["div"]), "PriceTag".into()]);
    H003::ParagraphAroundAUse {
        what,
        around: NoteId::AroundIt.with(["p"]),
        paragraph: NoteId::TheElement.with(["p"]),
        component: "PriceTag",
    }
    .into()
}

#[test]
fn another_element_in_a_component_checks_only_who_can_no_longer_show_it() {
    const ALL_OF_IT: &str = "<span class=\"price\">only <em>@{shown(amount)}</em> a month</span>";
    assert_edits_of_markup(
        PRICES,
        &[],
        &[
            // Deep inside, and at the top: it still fits everywhere.
            Edit {
                path: PRICE_TAG,
                from: "<em>@{shown(amount)}</em>",
                to: "<strong>@{shown(amount)}</strong>",
                runs: vec![("PriceTag", OTHER_MARKUP), ("", &["unfit_in"; 4])],
                equal: &[],
                says: vec![],
            },
            Edit {
                path: PRICE_TAG,
                from: ALL_OF_IT,
                to: "<b>only <em>@{shown(amount)}</em> a month</b>",
                runs: vec![("PriceTag", OTHER_MARKUP), ("", &["unfit_in"; 4])],
                equal: &[],
                says: vec![],
            },
            // Now it doesn't fit in the `<p>`. The page has it in others, and isn't checked again.
            Edit {
                path: PRICE_TAG,
                from: ALL_OF_IT,
                to: "<div>only <em>@{shown(amount)}</em> a month</div>",
                runs: vec![
                    ("PriceTag", OTHER_MARKUP),
                    ("", &["unfit_in"; 4]),
                    ("PlanRow", &["fit_checks"]),
                ],
                equal: &[],
                says: vec![(PLAN_ROW, "Now <«PriceTag» ", div_of_price_tag_in_p())],
            },
            // Asked about the one element around it, and what it shows itself is known.
            Edit {
                path: PLAN_ROW,
                from: "<h3>@{name}</h3>",
                to: "<h4>@{name}</h4>",
                runs: vec![("PlanRow", OTHER_MARKUP), ("", &["unfit_in"])],
                equal: &[],
                says: vec![],
            },
            // What was a text is markup now, in the two elements of `PriceTag` and in the four around that.
            Edit {
                path: FORMAT,
                from: "string shown(number amount) { return \"@{amount} euros\" }",
                to: "Markup shown(number amount) { return <b>@{amount} euros</b> }",
                runs: vec![
                    ("shown", OTHER_MARKUP),
                    ("PriceTag", OTHER_MARKUP),
                    ("", &["unfit_in"; 10]),
                ],
                equal: &[],
                says: vec![],
            },
            // It stands in no element.
            Edit {
                path: LIKE_BUTTON,
                from: "Liked by @{count}",
                to: "Liked by <b>@{count}</b>",
                runs: vec![("LikeButton", OTHER_MARKUP)],
                equal: &[],
                says: vec![],
            },
        ],
    );
}

#[test]
fn a_new_use_asks_only_about_elements_that_the_component_was_not_in() {
    assert_edits_of_markup(
        PRICES,
        &[],
        &[
            Edit {
                path: PRICING,
                from: "</ul>",
                to: "<PlanRow name=\"Large\" amount=@{20} /></ul>",
                runs: vec![("Pricing", OTHER_MARKUP)],
                equal: &[],
                says: vec![],
            },
            // `PlanRow` in an `<ol>`, and `PriceTag` in it.
            Edit {
                path: PRICING,
                from: "</ul>",
                to: "</ul>\n  <ol><PlanRow name=\"Large\" amount=@{20} /></ol>",
                runs: vec![("Pricing", OTHER_MARKUP), ("", &["unfit_in"; 2])],
                equal: &[],
                says: vec![],
            },
            // A new page has it in a `<p>`, like `PlanRow`, and in the two elements of a list of words.
            Edit {
                path: "routes/faq/page.lr",
                from: "",
                to: "\
import { PriceTag } from \"~/components/price-tag.component\"

page Faq() {
  <p>It costs <PriceTag amount=@{5} /></p>
  <dl>
    <dt>A day</dt>
    <dd><PriceTag amount=@{1} /></dd>
  </dl>
}
",
                runs: vec![("Faq", NEW_MARKUP), ("", &["unfit_in"; 2])],
                equal: &[],
                says: vec![],
            },
        ],
    );
}
