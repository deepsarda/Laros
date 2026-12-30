//! The body that made a form or a draft sets its fields, from handler code. A component that got one can't.

use laros_diagnostics::messages::T016;

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

use super::{BESIDE, FORM, SHOWN, mismatch, near_member, not_a_field};

/// The body that made the form, with a function that a handler calls.
const MADE: InProject<'static> = InProject {
    path: "ui/edit-profile.component.lr",
    item: "EditProfile",
    before: "\
import { Plan, Profile, Saved, save } from \"~/lib/profile\"

component EditProfile() {
  Form<Profile, Saved> form = formFor(save)
  function void change(Upload picked, PlainDate today) {",
    after: "  }\n  <p>@{form.title}</p>\n}\n",
    beside: BESIDE,
    without_a_type: &["save", "formFor(save)"],
};

fn prop(name: &'static str, component: &'static str) -> Says {
    T016::Prop { name, component }.into()
}

#[test]
fn the_body_that_made_a_form_sets_its_fields() {
    let set = |types: &[&'static str]| [&[FORM], types, &[FORM, "form.title: string"]].concat();
    let rows = [
        (
            "form.title = \"\"",
            set(&["form.title: string", "\"\": string"]),
        ),
        ("form.age = 3", set(&["form.age: number?", "3: number"])),
        (
            "form.day = today",
            set(&["form.day: PlainDate?", "today: PlainDate"]),
        ),
        (
            "form.photo = picked",
            set(&["form.photo: Upload?", "picked: Upload"]),
        ),
        ("form.plan = Pro", set(&["form.plan: Plan?", "Pro: Plan"])),
        // `null` where reading the field may give it.
        (
            "form.day = null",
            set(&["form.day: PlainDate?", "null: PlainDate?"]),
        ),
        (
            "form.plan = null",
            set(&["form.plan: Plan?", "null: Plan?"]),
        ),
        (
            "form.nick = null",
            set(&["form.nick: string?", "null: string?"]),
        ),
        (
            "form.title = \"@{form.title}!\"",
            set(&[
                "form.title: string",
                FORM,
                "form.title: string",
                "\"@{form.title}!\": string",
            ]),
        ),
        (
            "form.photos.append(picked)",
            set(&[
                "form.photos: List<Upload>",
                "picked: Upload",
                "form.photos.append(picked): void",
            ]),
        ),
    ];
    MADE.assert_types(&rows.each_ref().map(|(row, types)| (*row, &types[..])));
}

#[test]
fn a_field_takes_no_value_of_another_type() {
    MADE.assert_mistakes(vec![
        (
            "form.title = «1»",
            mismatch("number", "string"),
            "form.title = \"1\"",
        ),
        (
            "form.title = «null»",
            mismatch("null", "string"),
            "form.nick = null",
        ),
        (
            "form.photos = «null»",
            mismatch("null", "List<Upload>"),
            "form.photos = []",
        ),
        (
            "form.day = «2026»",
            mismatch("number", "PlainDate?"),
            "form.day = \"2026-12-30\"",
        ),
        (
            "form.photos.append(«today»)",
            mismatch("PlainDate", "Upload"),
            "form.photos.append(picked)",
        ),
    ]);
}

/// The name is the mistake. That `form` isn't `mut` is none, since the body that made it sets its fields.
#[test]
fn a_slip_in_the_name_of_a_field_that_is_set_has_one_error() {
    MADE.assert_mistakes(vec![(
        "«form.titel» = \"\"",
        near_member("Form<Profile, Saved>", "titel", "title"),
        "form.title = \"\"",
    )]);
}

#[test]
fn only_a_fields_value_is_set() {
    MADE.assert_mistakes(vec![
        (
            "«form.title.check» = null",
            not_a_field("check"),
            "form.title = \"\"",
        ),
        (
            "«form.title.edited» = false",
            not_a_field("edited"),
            "form.title = \"\"",
        ),
        (
            "«form.title.length» = 0",
            not_a_field("length"),
            "form.title = \"\"",
        ),
        (
            "«form.edited» = false",
            not_a_field("edited"),
            "form.title = \"\"",
        ),
        (
            "«form.status» = null",
            not_a_field("status"),
            "form.title = \"\"",
        ),
        (
            "«form» = formFor(save)",
            T016::NotMutable { name: "form" }.into(),
            "form.title = \"\"",
        ),
    ]);
}

#[test]
fn a_handler_in_markup_sets_a_field_too() {
    let made = InProject {
        before: "\
import { Profile, Saved, save } from \"~/lib/profile\"

component EditProfile() {
  Form<Profile, Saved> form = formFor(save)",
        after: "}\n",
        ..MADE
    };
    made.assert_types(&[
        (
            "<button on:click=@{() => form.title = \"\"}>Clear</button>",
            &[
                FORM,
                "form.title: string",
                "\"\": string",
                "() => form.title = \"\": () => void",
            ],
        ),
        (
            "<button on:click=@{() => { form.day = null }}>Clear</button>",
            &[
                FORM,
                "form.day: PlainDate?",
                "null: PlainDate?",
                "() => { form.day = null }: () => void",
            ],
        ),
    ]);
}

#[test]
fn the_body_that_made_a_draft_sets_its_fields() {
    let made = InProject {
        path: "ui/edit-note.component.lr",
        item: "EditNote",
        before: "\
import { Note } from \"~/lib/profile\"
import { getNote } from \"~/lib/notes.server\"

component EditNote() {
  derived Async<Note> note = getNote()
  derived Async<Draft<Note>> edit = draftOf(note)
  match (edit) {
    Pending | Failed => nothing
    Done(draft) =>",
        after: "  }\n}\n",
        beside: &[
            BESIDE[0],
            (
                "lib/notes.server.lr",
                "\
import { Note } from \"./profile\"
@public
expose function Note getNote() { return Note { title: \"Tea\", day: \"2026-10-03\" } }
",
            ),
        ],
        without_a_type: &[],
    };
    let button = |change: &str| format!("<button on:click=@{{() => {change}}}>Change</button>");
    let [clear, no_day, to_a_number, to_null, edited] = [
        "draft.title = \"\"",
        "draft.day = null",
        "draft.title = «1»",
        "draft.title = «null»",
        "«draft.edited» = false",
    ]
    .map(button);
    made.assert_mistakes(vec![
        (&to_a_number, mismatch("number", "string"), &clear),
        (&to_null, mismatch("null", "string"), &no_day),
        (&edited, not_a_field("edited"), &clear),
    ]);
}

#[test]
fn a_component_that_got_a_form_a_draft_or_a_field_cant_set_it() {
    let button = |change: &str| format!("<button on:click=@{{() => {change}}}>Change</button>");
    let [title, day, draft, photos] = [
        "«form.title» = \"\"",
        "«form.day» = null",
        "«draft.title» = \"\"",
        "«form.photos».removeAt(0)",
    ]
    .map(button);
    // Reading it is fine, and so is an event that asks the owner.
    let read = button("log.info(\"title\", title: form.title)");
    SHOWN.assert_mistakes(vec![
        (&title, prop("form", "Shown"), &read),
        (&day, prop("form", "Shown"), &read),
        (&draft, prop("draft", "Shown"), &read),
        (&photos, prop("form", "Shown"), &read),
    ]);

    let got = InProject {
        path: "ui/got.component.lr",
        item: "Got",
        before: "component Got(Field<string> title, void clear()) {",
        after: "  <input field=@{title} />\n}\n",
        beside: &[],
        without_a_type: &[],
    };
    let [title, ask] = ["«title» = \"\"", "clear()"].map(button);
    got.assert_mistakes(vec![(&title, prop("title", "Got"), &ask)]);
}
