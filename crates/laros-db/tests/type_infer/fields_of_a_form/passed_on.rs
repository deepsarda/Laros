//! A component takes a field as a prop of type `Field<T>`, and any other prop gets the field's value.

use crate::rows_in_a_project::InProject;

use super::{BESIDE, FORM, SHOWN, mismatch};

#[test]
fn a_component_takes_a_field_as_a_prop_or_its_value() {
    SHOWN.assert_types(&[
        (
            "<TextField field=@{form.title} />",
            &[FORM, "form.title: Field<string>"],
        ),
        (
            "<DayField field=@{form.day} />",
            &[FORM, "form.day: Field<PlainDate>"],
        ),
        (
            "<PasswordField field=@{form.password} />",
            &[FORM, "form.password: Field<Password>"],
        ),
        (
            "<MaybeField field=@{form.title} />",
            &[FORM, "form.title: Field<string>"],
        ),
        ("<MaybeField field=@{null} />", &["null: Field<string>?"]),
        // What `T` is comes from the field.
        (
            "<Checked field=@{form.title} check=@{form.title.check} />",
            &[
                FORM,
                "form.title: Field<string>",
                FORM,
                "form.title: Field<string>",
                "form.title.check: FieldCheck?",
            ],
        ),
        (
            "<Checked field=@{form.photos} check=@{null} />",
            &[
                FORM,
                "form.photos: Field<List<Upload>>",
                "null: FieldCheck?",
            ],
        ),
        (
            "<Words text=@{form.title} />",
            &[FORM, "form.title: string"],
        ),
        (
            "<MaybeDay day=@{form.day} />",
            &[FORM, "form.day: PlainDate?"],
        ),
        // A test narrows the value, and the field stays the field.
        (
            "if (form.day != null) { <Day day=@{form.day} />; <DayField field=@{form.day} /> }",
            &[
                FORM,
                "form.day: PlainDate?",
                "null: PlainDate?",
                "form.day != null: boolean",
                FORM,
                "form.day: PlainDate",
                FORM,
                "form.day: Field<PlainDate>",
            ],
        ),
    ]);
}

#[test]
fn a_field_of_another_type_or_a_plain_value_for_a_prop_that_takes_a_field() {
    SHOWN.assert_mistakes(vec![
        (
            "<TextField field=@{«form.password»} />",
            mismatch("Field<Password>", "Field<string>"),
            "<PasswordField field=@{form.password} />",
        ),
        (
            "<PasswordField field=@{«form.title»} />",
            mismatch("Field<string>", "Field<Password>"),
            "<TextField field=@{form.title} />",
        ),
        (
            "<TextField field=@{«form.email»} />",
            mismatch("Field<Pii<string>>", "Field<string>"),
            "<TextField field=@{form.title} />",
        ),
        (
            "<MaybeField field=@{«form.day»} />",
            mismatch("Field<PlainDate>", "Field<string>?"),
            "<MaybeField field=@{form.title} />",
        ),
        (
            "<TextField field=@{«\"tea\"»} />",
            mismatch("string", "Field<string>"),
            "<Words text=\"tea\" />",
        ),
        // `field=` on an `<input>` takes the state itself, and a component's prop doesn't.
        (
            "mut string word = \"\"\n<TextField field=@{«word»} />",
            mismatch("string", "Field<string>"),
            "mut string word = \"\"\n<input field=@{word} />",
        ),
        (
            "<Words text=@{«form.day»} />",
            mismatch("PlainDate?", "string"),
            "<Words text=@{form.title} />",
        ),
        (
            "<Day day=@{«form.day»} />",
            mismatch("PlainDate?", "PlainDate"),
            "<MaybeDay day=@{form.day} />",
        ),
    ]);
}

/// The component that got a field, by any name.
const GOT: InProject<'static> = InProject {
    path: "ui/got.component.lr",
    item: "Got",
    before: "\
import { Checked, Day, DayField, MaybeDay, MaybeField, TextField, Words } from \"./fields.component\"

component Got(Field<string> title, Field<PlainDate> day) {",
    after: "}\n",
    beside: BESIDE,
    without_a_type: &[],
};

#[test]
fn a_component_reads_the_field_that_it_got_and_passes_it_on() {
    GOT.assert_types(&[
        ("<p>@{title}</p>", &["title: string"]),
        ("<Words text=@{title} />", &["title: string"]),
        ("<TextField field=@{title} />", &["title: Field<string>"]),
        ("<MaybeField field=@{title} />", &["title: Field<string>"]),
        ("<DayField field=@{day} />", &["day: Field<PlainDate>"]),
        (
            "<Checked field=@{day} check=@{day.check} />",
            &[
                "day: Field<PlainDate>",
                "day: Field<PlainDate>",
                "day.check: FieldCheck?",
            ],
        ),
        (
            "derived number length = title.length",
            &["title: string", "title.length: number"],
        ),
        ("<MaybeDay day=@{day} />", &["day: PlainDate?"]),
        (
            "if (day != null) { <Day day=@{day} /> }",
            &[
                "day: PlainDate?",
                "null: PlainDate?",
                "day != null: boolean",
                "day: PlainDate",
            ],
        ),
    ]);
    GOT.assert_mistakes(vec![
        (
            "<TextField field=@{«day»} />",
            mismatch("Field<PlainDate>", "Field<string>"),
            "<DayField field=@{day} />",
        ),
        (
            "<Day day=@{«day»} />",
            mismatch("PlainDate?", "PlainDate"),
            "if (day != null) { <Day day=@{day} /> }",
        ),
    ]);
}

/// "`nickname != null` narrows `nickname`" (Language specification → Expressions → is, rule 3), and a text is never
/// `null` itself, so the test can only ask whether there's a field.
#[test]
fn a_field_that_may_be_left_out_is_passed_on_behind_a_test() {
    let got = InProject {
        before: "\
import { TextField } from \"./fields.component\"

component Got(Field<string>? title) {",
        ..GOT
    };
    got.assert_mistakes(vec![(
        "<TextField field=@{«title»} />",
        mismatch("Field<string>?", "Field<string>"),
        "if (title != null) { <TextField field=@{title} /> }",
    )]);
}

/// A component for a field of any type.
#[test]
fn a_generic_component_passes_its_field_on_with_the_same_type() {
    let any = InProject {
        path: "ui/any.component.lr",
        item: "Any",
        before: "\
import { Checked, TextField } from \"./fields.component\"

component Any<T>(Field<T> field, Field<string> title) {",
        after: "}\n",
        beside: BESIDE,
        without_a_type: &[],
    };
    any.assert_types(&[
        (
            "<Checked field=@{field} check=@{field.check} />",
            &[
                "field: Field<T>",
                "field: Field<T>",
                "field.check: FieldCheck?",
            ],
        ),
        (
            "derived boolean edited = field.edited",
            &["field: Field<T>", "field.edited: boolean"],
        ),
    ]);
    any.assert_mistakes(vec![(
        "<TextField field=@{«field»} />",
        mismatch("Field<T>", "Field<string>"),
        "<TextField field=@{title} />",
    )]);
}
