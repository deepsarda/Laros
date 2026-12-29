//! `field=` changes its target while someone types, so it takes what an assignment there could change, and has the
//! same errors.

use laros_diagnostics::messages::{T014, T016, T026, T027};

use crate::programs::{Around, Says, assert_rows_alone};

use super::mismatch;

const EDIT: Around = Around {
    path: "ui/edit.component.lr",
    item: "Edit",
    before: "\
record Profile { string name }
record Task { string title }
component TextField(string label, Field<string> field) { <label>@{label} <input field=@{field} /></label> }
component Edit(string label, Profile person) {
  mut Profile profile = Profile { name: \"a\" }
  mut Profile? open = null
  mut List<Task> own = []
  mut string title = \"\"
  mut string? nick = null
  string fixed = \"a\"
  derived string shown = title.trim()
",
    after: "\n}\n",
};

fn not_mutable(name: &str) -> Vec<Says> {
    vec![T016::NotMutable { name }.into()]
}

fn prop(name: &str) -> Vec<Says> {
    let component = "Edit";
    vec![T016::Prop { name, component }.into()]
}

#[test]
fn field_takes_what_the_component_may_assign() {
    assert_rows_alone(
        EDIT,
        &[(
            "<label>a <input field=@{profile.name} /></label>",
            &["profile: Profile", "profile.name: string"],
        )],
        vec![
            ("<input field=@{«label»} />", prop("label")),
            ("<input field=@{«person.name»} />", prop("person")),
            ("<input field=@{«fixed»} />", not_mutable("fixed")),
            ("<input field=@{«shown»} />", not_mutable("shown")),
            // A row of a list is a copy.
            (
                "<div>@for (Task t of own; key t.title) { <input field=@{«t.title»} /> }</div>",
                not_mutable("t"),
            ),
            (
                "<input field=@{«open.name»} />",
                vec![
                    T014::NullableTarget {
                        inner: "Profile",
                        name: "name",
                    }
                    .into(),
                ],
            ),
            // Nothing can be written back into what an operator gives, or into a text.
            (
                "<input field=@{«nick ?? \"\"»} />",
                vec![T027::NoVariable {}.into()],
            ),
            (
                "<input «field»=\"title\" />",
                vec![T027::NoVariable {}.into()],
            ),
        ],
    );
}

/// On a component, `field` is a prop like the others: a field of a form, which the component binds.
#[test]
fn a_component_takes_a_field_of_a_form_and_no_state() {
    let page = Around {
        before: "\
component TextField(string label, Field<string> field) { <label>@{label} <input field=@{field} /></label> }
component Edit(Field<string> name, Field<number> amount) {
  mut string title = \"\"
",
        ..EDIT
    };
    assert_rows_alone(
        page,
        &[(
            "<TextField label=\"a\" field=@{name} />",
            &["name: Field<string>"],
        )],
        vec![
            (
                "<TextField label=\"a\" field=@{«title»} />",
                mismatch("Field<string>", "string"),
            ),
            (
                "<TextField label=\"a\" field=@{«amount»} />",
                mismatch("Field<string>", "Field<number>"),
            ),
        ],
    );
}

/// "Read where a `T` is expected, it gives the field's value" (API reference → 11.1).
#[test]
fn a_field_of_a_form_gives_its_value_in_every_other_attribute() {
    let page = Around {
        before: "\
component Label(string text) { <b>@{text}</b> }
component Edit(Field<string> name, Field<Upload> photo, Field<boolean> agreed, Field<Pii<string>> email) {
",
        ..EDIT
    };
    assert_rows_alone(
        page,
        &[
            ("<p title=@{name}>a</p>", &["name: string"]),
            ("<p title=\"Hi @{name}\">a</p>", &["name: string"]),
            ("<img src=@{photo} alt=\"a\" />", &["photo: Upload?"]),
            (
                "<button disabled=@{agreed}>a</button>",
                &["agreed: boolean"],
            ),
            ("<p class:on=@{agreed}>a</p>", &["agreed: boolean"]),
            ("<Label text=@{name} />", &["name: string"]),
        ],
        vec![(
            "<p title=@{«email»}>a</p>",
            vec![
                T026::Private {
                    attribute: "title",
                    found: "Pii<string>",
                }
                .into(),
            ],
        )],
    );
}

/// Its control can be empty, and there's no `Upload` for that as there's an empty text.
#[test]
fn a_field_whose_control_can_be_empty_gives_its_value_or_null() {
    let page = Around {
        before: "\
component Preview(Upload photo) { <img src=@{photo} alt=\"a\" /> }
component Edit(Field<Upload> photo) {
",
        ..EDIT
    };
    assert_rows_alone(
        page,
        &[(
            "<div>@if (photo is Upload) { <Preview photo=@{photo} /> }</div>",
            &[
                "photo: Upload?",
                "photo is Upload: boolean",
                "photo: Upload",
            ],
        )],
        vec![(
            "<Preview photo=@{«photo»} />",
            mismatch("Upload", "Upload?"),
        )],
    );
}
