//! Read where a `T` is expected, a field gives its value: a `T`, or a `T?` where an empty control has no `T`. It has
//! `check` and `edited`, and the members of its value.

use laros_diagnostics::messages::{T016, T025};

use super::{DRAFT, FORM, SHOWN, may_be_null, mismatch, near_member, no_member};

#[test]
fn a_field_gives_a_value_of_its_type_or_null_where_an_empty_control_has_none() {
    SHOWN.assert_types(&[
        (
            "derived string title = form.title",
            &[FORM, "form.title: string"],
        ),
        (
            "derived Pii<string> email = form.email",
            &[FORM, "form.email: Pii<string>"],
        ),
        (
            "derived boolean empty = form.password.isEmpty",
            &[
                FORM,
                "form.password: Password",
                "form.password.isEmpty: boolean",
            ],
        ),
        (
            "derived boolean news = form.news",
            &[FORM, "form.news: boolean"],
        ),
        (
            "derived Set<string> tags = form.tags",
            &[FORM, "form.tags: Set<string>"],
        ),
        (
            "derived List<Upload> photos = form.photos",
            &[FORM, "form.photos: List<Upload>"],
        ),
        // Each of the others is `null` until there's a value.
        (
            "derived number? age = form.age",
            &[FORM, "form.age: number?"],
        ),
        (
            "derived PlainDate? day = form.day",
            &[FORM, "form.day: PlainDate?"],
        ),
        (
            "derived Duration? pause = form.pause",
            &[FORM, "form.pause: Duration?"],
        ),
        (
            "derived Plan? plan = form.plan",
            &[FORM, "form.plan: Plan?"],
        ),
        (
            "derived Slug? slug = form.slug",
            &[FORM, "form.slug: Slug?"],
        ),
        (
            "derived Upload? photo = form.photo",
            &[FORM, "form.photo: Upload?"],
        ),
        (
            "derived Pii<PlainDate>? born = form.born",
            &[FORM, "form.born: Pii<PlainDate>?"],
        ),
        (
            "derived string? nick = form.nick",
            &[FORM, "form.nick: string?"],
        ),
        ("<p>@{form.title}</p>", &[FORM, "form.title: string"]),
        // A draft's are the same.
        (
            "derived string title = draft.title",
            &[DRAFT, "draft.title: string"],
        ),
        (
            "derived PlainDate? day = draft.day",
            &[DRAFT, "draft.day: PlainDate?"],
        ),
        (
            "derived Note? note = draft.value",
            &[DRAFT, "draft.value: Note?"],
        ),
    ]);
    SHOWN.assert_mistakes(vec![
        (
            "derived PlainDate day = «form.day»",
            mismatch("PlainDate?", "PlainDate"),
            "derived PlainDate? day = form.day",
        ),
        (
            "derived PlainDate day = «draft.day»",
            mismatch("PlainDate?", "PlainDate"),
            "derived PlainDate? day = draft.day",
        ),
        (
            "derived number title = «form.title»",
            mismatch("string", "number"),
            "derived string title = form.title",
        ),
        (
            "<p>@{«form.day.year»}</p>",
            may_be_null("PlainDate", "year"),
            "<p>@{form.day?.year ?? nothing}</p>",
        ),
    ]);
}

/// Nothing in these asks for a `Field`, so each gets the value.
#[test]
fn a_field_stands_for_its_value_in_every_kind_of_expression() {
    SHOWN.assert_types(&[
        (
            "derived boolean empty = form.title == \"\"",
            &[
                FORM,
                "form.title: string",
                "\"\": string",
                "form.title == \"\": boolean",
            ],
        ),
        (
            "derived PlainDate day = form.day ?? \"2026-12-30\"",
            &[
                FORM,
                "form.day: PlainDate?",
                "\"2026-12-30\": PlainDate",
                "form.day ?? \"2026-12-30\": PlainDate",
            ],
        ),
        (
            "derived boolean quiet = !form.news",
            &[FORM, "form.news: boolean", "!form.news: boolean"],
        ),
        (
            "derived string text = \"By @{form.title}\"",
            &[FORM, "form.title: string", "\"By @{form.title}\": string"],
        ),
        (
            "derived List<string> all = [form.title, draft.title]",
            &[
                FORM,
                "form.title: string",
                DRAFT,
                "draft.title: string",
                "[form.title, draft.title]: List<string>",
            ],
        ),
        (
            "derived Saved saved = Saved { title: form.title }",
            &[
                FORM,
                "form.title: string",
                "Saved { title: form.title }: Saved",
            ],
        ),
        // The type parameter of a function is the value's type, too.
        (
            "derived string title = same(form.title)",
            &[FORM, "form.title: string", "same(form.title): string"],
        ),
        (
            "derived List<string> names = form.photos.map((Upload photo) => photo.name)",
            &[
                FORM,
                "form.photos: List<Upload>",
                "photo: Upload",
                "photo.name: string",
                "(Upload photo) => photo.name: (Upload) => string",
                "form.photos.map((Upload photo) => photo.name): List<string>",
            ],
        ),
        (
            "if (form.news) { <p>News</p> }",
            &[FORM, "form.news: boolean"],
        ),
        (
            "for (Upload photo of form.photos; key photo.name) { <p>@{photo.name}</p> }",
            &[
                FORM,
                "form.photos: List<Upload>",
                "photo: Upload",
                "photo.name: string",
                "photo: Upload",
                "photo.name: string",
            ],
        ),
    ]);
}

#[test]
fn a_field_has_a_check_and_edited_and_the_members_of_its_value() {
    SHOWN.assert_types(&[
        (
            "derived FieldCheck? check = form.title.check",
            &[
                FORM,
                "form.title: Field<string>",
                "form.title.check: FieldCheck?",
            ],
        ),
        (
            "derived boolean edited = form.day.edited",
            &[
                FORM,
                "form.day: Field<PlainDate>",
                "form.day.edited: boolean",
            ],
        ),
        (
            "derived boolean edited = draft.title.edited",
            &[
                DRAFT,
                "draft.title: Field<string>",
                "draft.title.edited: boolean",
            ],
        ),
        (
            "derived boolean edited = form.edited",
            &[FORM, "form.edited: boolean"],
        ),
        (
            "derived boolean edited = draft.edited",
            &[DRAFT, "draft.edited: boolean"],
        ),
        (
            "derived number length = form.title.length",
            &[FORM, "form.title: string", "form.title.length: number"],
        ),
        (
            "derived string title = form.title.toUpperCase()",
            &[
                FORM,
                "form.title: string",
                "form.title.toUpperCase(): string",
            ],
        ),
        (
            "derived number? year = form.day?.year",
            &[FORM, "form.day: PlainDate?", "form.day?.year: number?"],
        ),
        // A `Slug` has a `check()` of its own, and the field's counts.
        (
            "derived FieldCheck? check = form.slug.check",
            &[
                FORM,
                "form.slug: Field<Slug>",
                "form.slug.check: FieldCheck?",
            ],
        ),
    ]);
}

#[test]
fn a_slip_in_the_name_of_a_field_or_of_its_member() {
    SHOWN.assert_mistakes(vec![
        (
            "<p>@{«form.titel»}</p>",
            near_member("Form<Profile, Saved>", "titel", "title"),
            "<p>@{form.title}</p>",
        ),
        (
            "<p>@{«draft.titel»}</p>",
            near_member("Draft<Note>", "titel", "title"),
            "<p>@{draft.title}</p>",
        ),
        (
            "<p>@{«form.colour»}</p>",
            no_member("Form<Profile, Saved>", "colour"),
            "<p>@{form.nick ?? nothing}</p>",
        ),
        (
            "derived FieldCheck? check = «form.title.chek»",
            near_member("string", "chek", "check"),
            "derived FieldCheck? check = form.title.check",
        ),
        (
            "derived boolean edited = «form.title.editd»",
            near_member("string", "editd", "edited"),
            "derived boolean edited = form.title.edited",
        ),
        (
            "derived number length = «form.title.lenght»",
            near_member("string", "lenght", "length"),
            "derived number length = form.title.length",
        ),
    ]);
}

#[test]
fn a_test_in_markup_and_in_an_initializer_narrows_a_field() {
    SHOWN.assert_types(&[
        (
            "if (form.photo is Upload) { <p>@{form.photo.name}</p> }",
            &[
                FORM,
                "form.photo: Upload?",
                "form.photo is Upload: boolean",
                FORM,
                "form.photo: Upload",
                "form.photo.name: string",
            ],
        ),
        (
            "if (form.day == null) { <p>No day</p> } else { <p>@{form.day.year}</p> }",
            &[
                FORM,
                "form.day: PlainDate?",
                "null: PlainDate?",
                "form.day == null: boolean",
                FORM,
                "form.day: PlainDate",
                "form.day.year: number",
            ],
        ),
        (
            "derived number year = if (draft.day != null) draft.day.year else 0",
            &[
                DRAFT,
                "draft.day: PlainDate?",
                "null: PlainDate?",
                "draft.day != null: boolean",
                DRAFT,
                "draft.day: PlainDate",
                "draft.day.year: number",
                "0: number",
                "if (draft.day != null) draft.day.year else 0: number",
            ],
        ),
        // What a test says of the value takes nothing from the field.
        (
            "if (form.day != null) { <button disabled=@{!form.day.edited}>Save</button> }",
            &[
                FORM,
                "form.day: PlainDate?",
                "null: PlainDate?",
                "form.day != null: boolean",
                FORM,
                "form.day: Field<PlainDate>",
                "form.day.edited: boolean",
                "!form.day.edited: boolean",
            ],
        ),
        (
            "if (form.title.check != null) { <p>@{if (form.title.check is Invalid) form.title.check.error.message else \"\"}</p> }",
            &[
                FORM,
                "form.title: Field<string>",
                "form.title.check: FieldCheck?",
                "null: FieldCheck?",
                "form.title.check != null: boolean",
                FORM,
                "form.title: Field<string>",
                "form.title.check: FieldCheck",
                "form.title.check is Invalid: boolean",
                FORM,
                "form.title: Field<string>",
                "form.title.check: FieldCheck",
                "form.title.check.error: FieldError",
                "form.title.check.error.message: string",
                "\"\": string",
                "if (form.title.check is Invalid) form.title.check.error.message else \"\": string",
            ],
        ),
        // One test says both that there's an answer and which one it is.
        (
            "if (form.title.check is Invalid) { <p>@{form.title.check.error.message}</p> }",
            &[
                FORM,
                "form.title: Field<string>",
                "form.title.check: FieldCheck?",
                "form.title.check is Invalid: boolean",
                FORM,
                "form.title: Field<string>",
                "form.title.check: FieldCheck",
                "form.title.check.error: FieldError",
                "form.title.check.error.message: string",
            ],
        ),
    ]);
    SHOWN.assert_mistakes(vec![
        (
            "if (form.day != null) { <p>A day</p> }\n<p>@{«form.day.year»}</p>",
            may_be_null("PlainDate", "year"),
            "if (form.day != null) { <p>@{form.day.year}</p> }",
        ),
        // Another field, and the same one of the draft.
        (
            "if (form.day != null) { <p>@{«form.until.year»}</p> }",
            may_be_null("PlainDate", "year"),
            "if (form.until != null) { <p>@{form.until.year}</p> }",
        ),
        (
            "if (form.day != null) { <p>@{«draft.day.year»}</p> }",
            may_be_null("PlainDate", "year"),
            "if (draft.day != null) { <p>@{draft.day.year}</p> }",
        ),
    ]);
}

/// The variable is a constant, and the field behind it changes while the page is open (Language specification →
/// Expressions → How long a narrowing lasts, rule 3).
#[test]
fn a_test_in_markup_says_nothing_in_a_handler_there() {
    let ended = |name| T016::NarrowingEndedByHandler { name }.into();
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

#[test]
fn a_match_unpacks_the_value_of_a_field() {
    SHOWN.assert_types(&[
        (
            "match (form.plan) {\n  null => nothing\n  Free | Pro => <p>A plan</p>\n}",
            &[
                FORM,
                "form.plan: Plan?",
                "nothing: Markup",
                "<p>A plan</p>: Markup",
                "match (form.plan) { null => nothing Free | Pro => <p>A plan</p> }: Markup",
            ],
        ),
        (
            "match (form.day) {\n  null => nothing\n  PlainDate day => <p>@{day.year}</p>\n}",
            &[
                FORM,
                "form.day: PlainDate?",
                "nothing: Markup",
                "day: PlainDate",
                "day.year: number",
                "<p>@{day.year}</p>: Markup",
                "match (form.day) { null => nothing PlainDate day => <p>@{day.year}</p> }: Markup",
            ],
        ),
        (
            "match (form.title.check) {\n  null | Valid => nothing\n  Invalid(e) => <p>@{e.message}</p>\n}",
            &[
                FORM,
                "form.title: Field<string>",
                "form.title.check: FieldCheck?",
                "nothing: Markup",
                "e: FieldError",
                "e.message: string",
                "<p>@{e.message}</p>: Markup",
                "match (form.title.check) { null | Valid => nothing Invalid(e) => <p>@{e.message}</p> }: Markup",
            ],
        ),
    ]);
    let left_out = T025::LeftOut {
        cases: "`null`",
        example: "null",
    };
    SHOWN.assert_mistakes(vec![(
        "«match (form.plan) {\n  Free => <p>Free</p>\n  Pro => <p>Pro</p>\n}»",
        left_out.into(),
        "match (form.plan) {\n  Free => <p>Free</p>\n  Pro => <p>Pro</p>\n  null => nothing\n}",
    )]);
}
