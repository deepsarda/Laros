//! "A label follows text built from the value" (Language specification → Types → Labels, rule 2), wherever the text is
//! written: `"Photo of @{user.email}"` is a `Pii<string>` in the prop of a component as much as in code. So a plain
//! `string` takes it only after `reveal`. An address is in `personal_data_in_an_address`.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{T010, T011, T014, T023, T026};

use crate::programs::{Around, Says, assert_rows, assert_rows_alone};
use crate::rows_in_a_project::InProject;

const IN_MARKUP: Around = Around {
    path: "ui/show.component.lr",
    item: "Show",
    before: "\
record User { number id; string name; Pii<string> email; string? nick }
component Card(string title, string? note = null, number count = 0, Markup? around = null) {
  <p>@{title} @{note ?? \"\"} @{count} @{around ?? nothing}</p>
}
component Mail(Pii<string> address, Pii<string>? second = null) { <p>@{address} @{second ?? \"\"}</p> }
component Shown<T>(T value, T? other = null) { <p>a</p> }
component Pick<T>(T value, void picked(T value)) { <button on:click=@{() => picked(value)}>a</button> }
component Show(User user) {
  mut string chosen = \"\"
  mut Pii<string> kept = \"\"
",
    after: "\n}\n",
};

const IN_CODE: Around = Around {
    path: "lib/a.server.lr",
    item: "show",
    before: "\
record Note { string text }
function number unread(string address) { return address.length }
function string show(Pii<string> email, string name, boolean isOpen, string text = \"To\") {
  ",
    after: "\n}\n",
};

/// A store of its own, since a component can't render one that's declared beside it.
const VISITOR: InProject<'static> = InProject {
    path: "routes/layout.lr",
    item: "Root",
    before: "\
import { Visitor } from \"~/lib/visitor.store\"
record User { number id; Pii<string> email }
layout Root(Markup children, User user) {",
    after: "}\n",
    beside: &[(
        "lib/visitor.store.lr",
        "store Visitor { mut string name = \"\"; mut Pii<string> email = \"\" }\n",
    )],
    without_a_type: &[],
};

fn labeled() -> Vec<Says> {
    vec![T010::LabelNeedsReveal { inner: "string" }.into()]
}

fn private(attribute: &str) -> Vec<Says> {
    let found = "Pii<string>";
    vec![T026::Private { attribute, found }.into()]
}

#[test]
fn a_plain_prop_takes_no_text_with_personal_data() {
    let user = "user: User";
    let id = "user.id: number";
    let email = "user.email: Pii<string>";
    assert_rows_alone(
        IN_MARKUP,
        &[
            ("<Card title=\"Photo of @{user.id}\" />", &[user, id]),
            (
                "<Card title=\"Photo of @{user.email.reveal(\"Their own page\")}\" />",
                &[
                    user,
                    email,
                    "\"Their own page\": string",
                    "user.email.reveal(\"Their own page\"): string",
                ],
            ),
            ("<Card title=\"A\" key=\"row-@{user.id}\" />", &[user, id]),
            // The prop has the label, or may have it and be missing.
            (
                "<Mail address=\"To @{user.email}\" second=\"Or @{user.email}\" />",
                &[user, email, user, email],
            ),
            (
                "<Mail address=\"To\" key=\"row-@{user.id}\" />",
                &[user, id],
            ),
        ],
        vec![
            ("<Card «title»=\"Photo of @{user.email}\" />", labeled()),
            // The same as in braces, where the text itself is marked.
            ("<Card title=@{«\"Photo of @{user.email}\"»} />", labeled()),
            ("<Card «title»=\"@{user.email}\" />", labeled()),
            (
                "<Card title=\"A\" «note»=\"Photo of @{user.email}\" />",
                labeled(),
            ),
            (
                "<Card title=\"A\" «around»=\"Hello @{user.email}\" />",
                labeled(),
            ),
            // Quotes make a text, and no text is a number, with the label or without it.
            (
                "<Card title=\"A\" «count»=\"@{user.email}\" />",
                vec![
                    T023::PropIsNoText {
                        component: "Card",
                        prop: "count",
                        expected: "number",
                    }
                    .into(),
                ],
            ),
            // A key is in the page, where everything reads it.
            (
                "<Card title=\"A\" «key»=\"row-@{user.email}\" />",
                private("key"),
            ),
        ],
    );
}

/// The text is typed before the type parameters are known, and only then: a mistake in it is said once.
#[test]
fn a_generic_component_gets_the_label_of_its_text() {
    let missing = || -> Vec<Says> {
        let no_member: Message = T014::NoSuchMember {
            ty: "User",
            name: "nothing",
        }
        .into();
        let maybe_null: Message = T011::MaybeNullInText {
            shown: "user.nick",
            ty: "string?",
        }
        .into();
        vec![no_member.into(), maybe_null.into()]
    };
    let user = "user: User";
    let email = "user.email: Pii<string>";
    assert_rows_alone(
        IN_MARKUP,
        &[
            ("<Shown value=\"Photo of @{user.email}\" />", &[user, email]),
            // One has the label, and the other one takes it.
            (
                "<Shown value=\"Photo of @{user.email}\" other=\"Photo of @{user.id}\" />",
                &[user, email, user, "user.id: number"],
            ),
            (
                "<Shown value=\"Photo of @{user.id}\" other=\"Photo of @{user.email}\" />",
                &[user, "user.id: number", user, email],
            ),
            // The event gives back what the component got.
            (
                "<Pick value=\"Photo of @{user.email}\" on:picked=@{(Pii<string> v) => kept = v} />",
                &[
                    user,
                    email,
                    "kept: Pii<string>",
                    "v: Pii<string>",
                    "(Pii<string> v) => kept = v: (Pii<string>) => void",
                ],
            ),
        ],
        vec![
            (
                "<Pick value=\"Photo of @{user.email}\" on:picked=@{(string «v») => chosen = v} />",
                vec![
                    T010::LambdaParam {
                        name: "v",
                        written: "string",
                        given: "Pii<string>",
                    }
                    .into(),
                ],
            ),
            (
                "<Card title=\"Six @{«user.nothing»} @{«user.nick»}\" />",
                missing(),
            ),
            (
                "<Shown value=\"Six @{«user.nothing»} @{«user.nick»}\" />",
                missing(),
            ),
        ],
    );
}

#[test]
fn a_choice_and_an_attribute_of_a_custom_element_take_no_text_with_personal_data() {
    let user = "user: User";
    let id = "user.id: number";
    assert_rows_alone(
        IN_MARKUP,
        &[
            (
                "<select field=@{chosen}><option value=\"a-@{user.id}\">a</option></select>",
                &["chosen: string", user, id],
            ),
            ("<my-box hidden=\"a @{user.id}\"></my-box>", &[user, id]),
        ],
        vec![
            (
                "<select field=@{chosen}><option «value»=\"a-@{user.email}\">a</option></select>",
                labeled(),
            ),
            // Every attribute of an element is in the page's HTML, even where the choice itself has the label.
            (
                "<select field=@{kept}><option «value»=\"a-@{user.email}\">a</option></select>",
                private("value"),
            ),
            // The script of a custom element says what `hidden` is, so here it's a text like any other.
            (
                "<my-box «hidden»=\"a @{user.email}\"></my-box>",
                private("hidden"),
            ),
        ],
    );
}

#[test]
fn the_first_value_of_a_store_takes_no_text_with_personal_data() {
    let children = "children: Markup";
    VISITOR.assert_types(&[
        (
            "<Visitor name=\"Guest @{user.id}\">@{children}</Visitor>",
            &["user: User", "user.id: number", children],
        ),
        (
            "<Visitor email=\"Guest @{user.email}\">@{children}</Visitor>",
            &["user: User", "user.email: Pii<string>", children],
        ),
    ]);
    VISITOR.assert_mistakes(vec![(
        "<Visitor «name»=\"Guest @{user.email}\">@{children}</Visitor>",
        T010::LabelNeedsReveal { inner: "string" }.into(),
        "<Visitor name=\"Guest\">@{children}</Visitor>",
    )]);
}

#[test]
fn a_plain_place_in_code_takes_no_text_with_personal_data() {
    let email = "email: Pii<string>";
    let text = "\"To @{email}\": Pii<string>";
    assert_rows(
        IN_CODE,
        &[
            (
                "Pii<string> to = \"To @{email}\"\n  return name",
                &[email, text, "name: string"],
            ),
            (
                "List<Pii<string>> all = [\"To @{email}\"]\n  return name",
                &[
                    email,
                    text,
                    "[\"To @{email}\"]: List<Pii<string>>",
                    "name: string",
                ],
            ),
        ],
        vec![
            (
                "Note note = Note { text: «\"To @{email}\"» }\n  return name",
                labeled(),
            ),
            (
                "List<string> all = [name, «\"To @{email}\"»]\n  return name",
                labeled(),
            ),
            (
                "Map<string, string> all = { \"to\": «\"To @{email}\"» }\n  return name",
                labeled(),
            ),
            (
                "string to = if (isOpen) «\"To @{email}\"» else name\n  return name",
                labeled(),
            ),
            (
                "number all = unread(address: «\"To @{email}\"»)\n  return name",
                labeled(),
            ),
            ("return «\"To @{email}\"»", labeled()),
        ],
    );
}

/// What a declaration says above its body and in its parentheses. The right rows have no body, whose types they'd list.
#[test]
fn a_plain_place_in_a_signature_takes_no_text_with_personal_data() {
    let around = Around {
        path: "lib/a.server.lr",
        item: "show",
        before: "",
        after: "\n",
    };
    assert_rows(
        around,
        &[(
            "function void show(Pii<string> email, Pii<string> text = \"To @{email}\") {}",
            &[],
        )],
        vec![(
            "function void show(Pii<string> email, string text = «\"To @{email}\"») {}",
            labeled(),
        )],
    );
    // In `db/`, each function has a mark.
    let in_db = Around {
        path: "db/mails.lr",
        before: "tag Mails(string address)\n",
        ..around
    };
    assert_rows(
        in_db,
        &[(
            "@reads(Mails(address: \"user-@{id}\"))\nfunction void show(number id) {}",
            &[],
        )],
        vec![(
            "@reads(Mails(address: «\"user-@{email}\"»))\nfunction void show(Pii<string> email) {}",
            labeled(),
        )],
    );
}
