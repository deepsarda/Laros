//! Which props a tag may leave out (Language specification → Declarations → Parameters, the table and rule 2; Markup →
//! Slots, rules 1 to 4): one that may be `null`, one with a default, and an event. What stands between the tags is
//! the prop `children`, which follows the same rule. The error for a prop that isn't there lists what's left out.

use laros_diagnostics::messages::{T010, T023};

use crate::programs::{Around, Says, assert_rows};

const IN_SHOW: Around = Around {
    path: "ui/show.component.lr",
    item: "Show",
    before: "\
component Card(string title, Markup children, Markup? footer) {
  <section><h2>@{title}</h2>@{children}@{footer ?? nothing}</section>
}
component Note(Markup? children) { <p>@{children ?? nothing}</p> }
component Frame(Markup children = <b>Empty</b>) { <div>@{children}</div> }
component Dialog(Markup title, Markup children) { <div><h2>@{title}</h2>@{children}</div> }
component Step(string label, string? hint, number size = 1, () => void next) {
  <button title=@{hint} data-size=@{size} on:click=@{next}>@{label}</button>
}
component Logo() { <b>Shop</b> }
component Show(boolean shown) {
  <div>",
    after: "</div>\n}\n",
};

fn no_children(component: &str) -> Says {
    T023::MissingChildren { component }.into()
}

fn no_content(component: &str) -> Says {
    T023::TakesNoContent { component }.into()
}

fn no_prop(component: &str, prop: &str) -> Says {
    T023::MissingProp { component, prop }.into()
}

fn unknown_prop(component: &str, prop: &str, left: &str) -> Says {
    T023::UnknownProp {
        component,
        prop,
        left,
    }
    .into()
}

fn nothing_left(component: &str, prop: &str) -> Says {
    T023::NoPropLeft { component, prop }.into()
}

/// "Empty content is always written on purpose, so a card with a forgotten body can't render empty unnoticed."
#[test]
fn what_stands_between_the_tags_is_the_prop_children() {
    assert_rows(
        IN_SHOW,
        &[
            ("<Card title=\"a\">Hello</Card>", &[]),
            ("<Card title=\"a\"><p>Hello</p></Card>", &[]),
            (
                "<Card title=\"a\">\n  <!-- soon -->\n  <p>Hello</p>\n</Card>",
                &[],
            ),
            // Text that is worked out, and markup that's there only sometimes, are content too.
            ("<Card title=\"a\">@{\"\"}</Card>", &["\"\": string"]),
            (
                "<Card title=\"a\">@if (shown) { <p>Hello</p> }</Card>",
                &["shown: boolean"],
            ),
            ("<Card title=\"a\"><slot footer>Bye</slot>Hello</Card>", &[]),
            // It may be `null`, or it has a default.
            ("<Note />", &[]),
            ("<Note></Note>", &[]),
            ("<Note>\n  <!-- soon -->\n</Note>", &[]),
            ("<Note>Hello</Note>", &[]),
            ("<Frame />", &[]),
            ("<Frame> </Frame>", &[]),
            ("<Frame>Hello</Frame>", &[]),
        ],
        vec![
            ("<«Card» title=\"a\" />", vec![no_children("Card")]),
            ("<«Card» title=\"a\"></Card>", vec![no_children("Card")]),
            (
                "<«Card» title=\"a\">\n  <!-- soon -->\n</Card>",
                vec![no_children("Card")],
            ),
            // A `<slot>` fills a prop of its own.
            (
                "<«Card» title=\"a\"><slot footer>Bye</slot></Card>",
                vec![no_children("Card")],
            ),
            // One that takes none.
            ("<«Step» label=\"a\">Hello</Step>", vec![no_content("Step")]),
        ],
    );
}

#[test]
fn a_slot_fills_the_prop_with_its_name_and_may_be_left_out_like_any_prop() {
    assert_rows(
        IN_SHOW,
        &[
            // `footer` may be `null`.
            ("<Card title=\"a\">Hello</Card>", &[]),
            (
                "<Dialog><slot title>Delete <b>all</b>?</slot>Hello</Dialog>",
                &[],
            ),
            (
                "<Dialog title=@{<b>Delete?</b>}>Hello</Dialog>",
                &["<b>Delete?</b>: Markup"],
            ),
            (
                "<Card title=\"a\" footer=@{if (shown) <i>Bye</i> else null}>Hello</Card>",
                &[
                    "shown: boolean",
                    "<i>Bye</i>: Markup",
                    "null: Markup?",
                    "if (shown) <i>Bye</i> else null: Markup?",
                ],
            ),
        ],
        vec![
            ("<«Dialog»>Hello</Dialog>", vec![no_prop("Dialog", "title")]),
            (
                "<Card title=\"a\"><slot «header»>Hi</slot>Hello</Card>",
                vec![unknown_prop("Card", "header", "`footer`")],
            ),
            // The prop that a `<slot>` fills is `Markup`.
            (
                "<Card><slot «title»>Hi</slot>Hello</Card>",
                vec![
                    T010::Mismatch {
                        expected: "string",
                        found: "Markup",
                    }
                    .into(),
                ],
            ),
        ],
    );
}

/// "It's optional: calling one the parent didn't pass does nothing."
#[test]
fn an_event_a_nullable_prop_and_one_with_a_default_may_be_left_out() {
    assert_rows(
        IN_SHOW,
        &[
            ("<Step label=\"a\" />", &[]),
            (
                "<Step label=\"a\" hint=@{null} size=@{2} on:next=@{() => {}} />",
                &[
                    "null: string?",
                    "2: number",
                    "{}: void",
                    "() => {}: () => void",
                ],
            ),
        ],
        vec![
            ("<«Step» />", vec![no_prop("Step", "label")]),
            (
                "<«Step» on:next=@{() => {}} hint=\"b\" size=@{2} />",
                vec![no_prop("Step", "label")],
            ),
            // Two that are missing, each with its error.
            (
                "<««Card»» />",
                vec![no_prop("Card", "title"), no_children("Card")],
            ),
        ],
    );
}

/// In the order of their declaration, each as a tag writes it. What stands between the tags is no attribute, so
/// `children` isn't one of them.
#[test]
fn a_prop_that_is_not_there_lists_those_that_the_tag_can_still_pass() {
    let all = "`hint`, `size` and `on:next`";
    assert_rows(
        IN_SHOW,
        &[
            // Each prop that the errors below name.
            ("<Step label=\"a\" hint=\"b\" />", &[]),
            ("<Step label=\"a\" size=@{2} />", &["2: number"]),
            (
                "<Step label=\"a\" on:next=@{() => {}} />",
                &["{}: void", "() => {}: () => void"],
            ),
            (
                "<Card title=\"a\" footer=@{<i>Bye</i>}>Hello</Card>",
                &["<i>Bye</i>: Markup"],
            ),
            ("<Logo />", &[]),
            ("<Note children=@{<b>Hi</b>} />", &["<b>Hi</b>: Markup"]),
        ],
        vec![
            (
                "<Step label=\"a\" «colour»=\"red\" />",
                vec![unknown_prop("Step", "colour", all)],
            ),
            (
                "<Step label=\"a\" size=@{2} «colour»=\"red\" />",
                vec![unknown_prop("Step", "colour", "`hint` and `on:next`")],
            ),
            // One that stands behind it is passed too.
            (
                "<Step label=\"a\" «colour»=\"red\" hint=\"b\" on:next=@{() => {}} />",
                vec![unknown_prop("Step", "colour", "`size`")],
            ),
            // Each of the two has its error, and neither counts as passed.
            (
                "<Step label=\"a\" «colour»=\"red\" «weight»=\"2\" />",
                vec![
                    unknown_prop("Step", "colour", all),
                    unknown_prop("Step", "weight", all),
                ],
            ),
            (
                "<Card title=\"a\" «colour»=\"red\">Hello</Card>",
                vec![unknown_prop("Card", "colour", "`footer`")],
            ),
            (
                "<Step label=\"a\" hint=\"b\" size=@{2} on:next=@{() => {}} «colour»=\"red\" />",
                vec![nothing_left("Step", "colour")],
            ),
            (
                "<Logo «colour»=\"red\" />",
                vec![nothing_left("Logo", "colour")],
            ),
            (
                "<Logo «children»=@{<b>Hi</b>} />",
                vec![nothing_left("Logo", "children")],
            ),
            // `Note` has nothing but its content, and `Logo` not even that.
            (
                "<Note «colour»=\"red\">Hello</Note>",
                vec![nothing_left("Note", "colour")],
            ),
            ("<«Logo»>Hello</Logo>", vec![no_content("Logo")]),
        ],
    );
}
