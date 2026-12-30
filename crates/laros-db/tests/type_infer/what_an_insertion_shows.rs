//! What `@{ }` between tags can show (Language specification → Markup → Inserting values): text, markup and a list of
//! texts. Everything else says how to make a text of it.

use laros_diagnostics::messages::{T011, T014, T018, T019, T028};

use crate::rows_in_a_project::InProject;

const SHOWN: InProject<'_> = InProject {
    path: "ui/a.component.lr",
    item: "Shown",
    before: "\
record User { string name; number age; string? nickname; Pii<string>? phone }
record Missing { string what }
union Plan = Free | Pro
union Contact = Phone(string digits) | Letter(string street)
newtype Slug(string)
newtype Points(number)
function Result<string, Missing> find() { return Ok(\"tea\") }
function string today() { return \"Monday\" }
component Card(Markup children) { <div>@{children}</div> }
component Named(string? name) { <p>@{name ?? \"nobody\"}</p> }
component Shown(
  User user, List<User> users, List<string> names, List<number> sizes, List<Slug> slugs, Set<string> tags,
  Map<string, number> counts, boolean done, Plan plan, Contact contact, Slug slug, Points points, Url site,
  Markup greeting, List<Markup> parts, SafeHtml bio, Pii<string> email, Pii<number> pin, Pii<PlainDate> born,
  Async<string> title, PlainDate day, PlainTime opening, PlainDateTime meeting, ZonedDateTime start, Instant placed, Instant now,
  Duration pause, Size upload, Percent share, Money<Inr> price, string label(),
  string? nickname, number? left, Markup? footer, List<string>? toppings, SafeHtml? html, Pii<number>? amount,
  Pii<string>? phone, Async<string?> motto
) {",
    after: "}\n",
    beside: &[],
    without_a_type: &[],
};

#[test]
fn text_markup_and_a_list_of_texts_are_shown() {
    SHOWN.assert_types(&[
        ("<p>@{user.name}</p>", &["user: User", "user.name: string"]),
        ("<p>@{user.age}</p>", &["user: User", "user.age: number"]),
        ("<p>@{\"a\"} @{1}</p>", &["\"a\": string", "1: number"]),
        (
            "<p>@{slug} @{points}</p>",
            &["slug: Slug", "points: Points"],
        ),
        ("<p>@{greeting}</p>", &["greeting: Markup"]),
        ("<p>@{nothing}</p>", &["nothing: Markup"]),
        ("<p>@{bio}</p>", &["bio: SafeHtml"]),
        (
            "<p>@{email} @{pin}</p>",
            &["email: Pii<string>", "pin: Pii<number>"],
        ),
        // One after another, with nothing between them.
        (
            "<p>@{names} @{sizes} @{slugs}</p>",
            &[
                "names: List<string>",
                "sizes: List<number>",
                "slugs: List<Slug>",
            ],
        ),
    ]);
}

#[test]
fn a_value_with_several_parts_is_shown_by_one_of_them() {
    let not_shown = |found| T028::NotShown { found }.into();
    SHOWN.assert_mistakes(vec![
        ("<p>@{«user»}</p>", not_shown("User"), "<p>@{user.name}</p>"),
        (
            "<p>@{«users»}</p>",
            not_shown("List<User>"),
            "<p>@{users.length}</p>",
        ),
        (
            "<p>@{«tags»}</p>",
            not_shown("Set<string>"),
            "<p>@{tags.items}</p>",
        ),
        (
            "<p>@{«counts»}</p>",
            not_shown("Map<string, number>"),
            "<p>@{counts.keys}</p>",
        ),
        (
            "<p>@{«site»}</p>",
            T028::HasText {
                found: "Url",
                shown: "site",
            }
            .into(),
            "<p>@{site.text}</p>",
        ),
        // Between the tags of a component, in a tag inside a branch, and in a row.
        (
            "<Card>@{«user»}</Card>",
            not_shown("User"),
            "<Card>@{user.name}</Card>",
        ),
        (
            "if (done) { <p>@{«user»}</p> }",
            not_shown("User"),
            "if (done) { <p>@{user.name}</p> }",
        ),
        (
            "<ul>@for (User one of users; key one.name) { <li>@{«one»}</li> }</ul>",
            not_shown("User"),
            "<ul>@for (User one of users; key one.name) { <li>@{one.name}</li> }</ul>",
        ),
    ]);
}

#[test]
fn a_boolean_and_a_union_are_shown_as_the_text_that_says_what_they_mean() {
    let of_union = |found| T028::CaseShown { found }.into();
    SHOWN.assert_mistakes(vec![
        (
            "<p>@{«done»}</p>",
            T028::BooleanShown {}.into(),
            "<p>@{if (done) \"yes\" else \"no\"}</p>",
        ),
        (
            "<p>Adult: @{«user.age > 17»}</p>",
            T028::BooleanShown {}.into(),
            "<p>Adult: @{if (user.age > 17) \"yes\" else \"no\"}</p>",
        ),
        // The value of several lines is the last one.
        (
            "<p>@{\n  number older = user.age + 1\n  «older > 17»\n}</p>",
            T028::BooleanShown {}.into(),
            "<p>@{\n  number older = user.age + 1\n  older\n}</p>",
        ),
        (
            "<p>@{«plan»}</p>",
            of_union("Plan"),
            "<p>@{if (plan is Free) \"Free\" else \"Pro\"}</p>",
        ),
        // Its cases hold something, which has a name.
        (
            "<p>@{«contact»}</p>",
            T028::NotShown { found: "Contact" }.into(),
            "<p>@{if (contact is Phone) contact.digits else \"By letter\"}</p>",
        ),
    ]);
}

/// The function that's named takes a value of this type.
#[test]
fn a_date_an_amount_and_a_measure_need_a_function_of_format() {
    let format = |found, function| T028::NeedsFormat { found, function }.into();
    SHOWN.assert_mistakes(vec![
        (
            "<p>@{«day»}</p>",
            format("PlainDate", "date"),
            "<p>@{format.date(day)}</p>",
        ),
        (
            "<p>@{«opening»}</p>",
            format("PlainTime", "time"),
            "<p>@{format.time(opening)}</p>",
        ),
        (
            "<p>@{«meeting»}</p>",
            format("PlainDateTime", "date"),
            "<p>@{format.date(meeting)}</p>",
        ),
        (
            "<p>@{«start»}</p>",
            format("ZonedDateTime", "date"),
            "<p>@{format.dateTime(start)}</p>",
        ),
        // A moment has no date without a zone, so `format.date` doesn't take it.
        (
            "<p>@{«placed»}</p>",
            format("Instant", "relative"),
            "<p>@{format.relative(placed, from: now)}</p>",
        ),
        (
            "<p>@{«pause»}</p>",
            format("Duration", "duration"),
            "<p>@{format.duration(pause)}</p>",
        ),
        (
            "<p>@{«upload»}</p>",
            format("Size", "size"),
            "<p>@{format.size(upload)}</p>",
        ),
        (
            "<p>@{«share»}</p>",
            format("Percent", "percent"),
            "<p>@{format.percent(share)}</p>",
        ),
        (
            "<p>@{«price»}</p>",
            format("Money<Inr>", "money"),
            "<p>@{format.money(price)}</p>",
        ),
        // The label isn't what stops it: a text with one is shown.
        (
            "<p>@{«born»}</p>",
            format("PlainDate", "date"),
            "<p>@{email}</p>",
        ),
        // What a sum gives.
        (
            "<p>@{«price * 2»}</p>",
            format("Money<Inr>", "money"),
            "<p>@{format.money(price * 2)}</p>",
        ),
    ]);
}

/// As in React.
#[test]
fn a_list_of_tags_is_a_loop_in_the_markup() {
    let as_a_loop = "<ul>@for (string name of names; key name) { <li>@{name}</li> }</ul>";
    SHOWN.assert_mistakes(vec![
        (
            "<ul>@{«names.map((string name) => <li>@{name}</li>)»}</ul>",
            T028::ListOfTags {}.into(),
            as_a_loop,
        ),
        (
            "<div>@{«parts»}</div>",
            T028::ListOfTags {}.into(),
            as_a_loop,
        ),
        // Its items are texts.
        (
            "<p>@{«users.map((User one) => <b>@{one.name}</b>)»}</p>",
            T028::ListOfTags {}.into(),
            "<p>@{users.map((User one) => one.name)}</p>",
        ),
    ]);
}

#[test]
fn a_function_is_called_first() {
    let not_called = || T028::FunctionShown {}.into();
    SHOWN.assert_mistakes(vec![
        ("<p>@{«label»}</p>", not_called(), "<p>@{label()}</p>"),
        ("<p>@{«today»}</p>", not_called(), "<p>@{today()}</p>"),
        (
            "function number total() { return sizes.length }\n<p>@{«total»}</p>",
            not_called(),
            "function number total() { return sizes.length }\n<p>@{total()}</p>",
        ),
        (
            "<p>@{«() => user.name»}</p>",
            not_called(),
            "<p>@{user.name}</p>",
        ),
    ]);
}

/// "`@{ }` never turns `null` into empty text by itself, so a value that's missing is always handled on purpose."
#[test]
fn a_value_that_may_be_null_says_what_shows_instead() {
    let maybe_null = |shown, ty| {
        let instead = "nothing";
        T028::MaybeNull { shown, ty, instead }.into()
    };
    SHOWN.assert_mistakes(vec![
        (
            "<p>@{«nickname»}</p>",
            maybe_null("nickname", "string?"),
            "<p>@{nickname ?? nothing}</p>",
        ),
        (
            "<p>@{«left»} left</p>",
            maybe_null("left", "number?"),
            "<p>@{left ?? 0} left</p>",
        ),
        (
            "<footer>@{«footer»}</footer>",
            maybe_null("footer", "Markup?"),
            "<footer>@{footer ?? nothing}</footer>",
        ),
        (
            "<p>@{«toppings»}</p>",
            maybe_null("toppings", "List<string>?"),
            "<p>@{toppings ?? nothing}</p>",
        ),
        // Tested first.
        (
            "<div>@{«nickname»}</div>",
            maybe_null("nickname", "string?"),
            "<div>@if (nickname is string) { <b>@{nickname}</b> }</div>",
        ),
        (
            "<p>Hi @{«user.nickname»}!</p>",
            maybe_null("user.nickname", "string?"),
            "if (user.nickname != null) { <p>Hi @{user.nickname}!</p> }",
        ),
        (
            "<Card>@{«footer»}</Card>",
            maybe_null("footer", "Markup?"),
            "<Card>@{footer ?? nothing}</Card>",
        ),
        (
            "<p>@{«names[0]»}</p>",
            maybe_null("names[0]", "string?"),
            "<p>@{names[0] ?? \"nobody\"}</p>",
        ),
        // What stands there in place of private data has its label too, which markup can't have.
        (
            "<p>@{«user.phone»}</p>",
            T028::MaybeNull {
                shown: "user.phone",
                ty: "string?",
                instead: "\"\"",
            }
            .into(),
            "<p>@{user.phone ?? \"\"}</p>",
        ),
        // On an attribute, `null` leaves it out, and a prop takes what its type says.
        (
            "<p>@{«nickname»}</p>",
            maybe_null("nickname", "string?"),
            "<p class=@{nickname}>a</p>",
        ),
        (
            "<p>@{«nickname»}</p>",
            maybe_null("nickname", "string?"),
            "<Named name=@{nickname} />",
        ),
        // On a line of its own.
        (
            "«nickname»",
            maybe_null("nickname", "string?"),
            "if (nickname is string) { nickname }",
        ),
        (
            "«footer»",
            maybe_null("footer", "Markup?"),
            "footer ?? nothing",
        ),
    ]);
}

/// `nothing` is markup, and `""` a text. Neither has one type with a `SafeHtml` or with private data that's a number, so
/// the advice is only to test the value.
#[test]
fn a_value_that_may_be_null_is_tested_first_where_nothing_can_stand_for_it() {
    let to_test = |shown, ty| T028::MaybeNullToTest { shown, ty }.into();
    SHOWN.assert_mistakes(vec![
        (
            "<div>@{«html»}</div>",
            to_test("html", "SafeHtml?"),
            "<div>@if (html != null) { <b>@{html}</b> }</div>",
        ),
        (
            "<p>@{«amount»}</p>",
            to_test("amount", "number?"),
            "<div>@if (amount != null) { <p>@{amount}</p> }</div>",
        ),
        // Of its own kind, something can stand there.
        (
            "<p>@{«amount»} left</p>",
            to_test("amount", "number?"),
            "<p>@{amount ?? 0} left</p>",
        ),
    ]);
}

/// The test that the advice names works for each kind of value, private data too, where `is string` is an error.
#[test]
fn a_value_thats_tested_for_null_is_shown() {
    for (value, ty) in [
        ("nickname", "string"),
        ("left", "number"),
        ("footer", "Markup"),
        ("toppings", "List<string>"),
        ("html", "SafeHtml"),
        ("amount", "Pii<number>"),
        ("phone", "Pii<string>"),
    ] {
        SHOWN.assert_types(&[(
            &format!("<div>@if ({value} != null) {{ <p>@{{{value}}}</p> }}</div>"),
            &[
                &format!("{value}: {ty}?"),
                &format!("null: {ty}?"),
                &format!("{value} != null: boolean"),
                &format!("{value}: {ty}"),
            ],
        )]);
    }
}

/// "In a `match` that produces markup, an arm without braces is one markup statement."
#[test]
fn an_arm_that_may_give_null_says_what_shows_instead() {
    let maybe_null = |shown, ty| {
        let instead = "nothing";
        T028::MaybeNull { shown, ty, instead }.into()
    };
    SHOWN.assert_mistakes(vec![
        (
            "match (plan) {\n  Free => «nickname»\n  Pro => \"Pro\"\n}",
            maybe_null("nickname", "string?"),
            "match (plan) {\n  Free => nickname ?? nothing\n  Pro => \"Pro\"\n}",
        ),
        (
            "<p>@match (plan) {\n  Free => «user.nickname»\n  Pro => \"Pro\"\n}</p>",
            maybe_null("user.nickname", "string?"),
            "<p>@match (plan) {\n  Free => user.nickname ?? \"Free\"\n  Pro => \"Pro\"\n}</p>",
        ),
        // Nothing in the arm says that the value of the read may be `null`.
        (
            "match (motto) {\n  Pending => nothing\n  Failed => raise\n  Done(text) => «text»\n}",
            maybe_null("text", "string?"),
            "match (motto) {\n  Pending => nothing\n  Failed => raise\n  Done(null) => nothing\n  Done(string text) => text\n}",
        ),
    ]);
}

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

#[test]
fn a_read_and_a_result_say_how_to_get_at_their_value() {
    SHOWN.assert_mistakes(vec![
        (
            "<p>@{«title»}</p>",
            T018::NotHereYet { value: "string" }.into(),
            "match (title) {\n  Pending => <p>Wait</p>\n  Failed => raise\n  Done(text) => <p>@{text}</p>\n}",
        ),
        (
            "<p>@{«find()»}</p>",
            T019::StillInResult { value: "string" }.into(),
            "match (find()) {\n  Ok(text) => <p>@{text}</p>\n  Err(_) => <p>Nothing</p>\n}",
        ),
    ]);
}

/// Nobody knows what its value is, so nothing is said about showing it.
#[test]
fn a_value_with_an_error_of_its_own_has_no_second_one() {
    let near = T014::Near {
        ty: "User",
        name: "nmae",
        near: "name",
    };
    SHOWN.assert_mistakes(vec![(
        "<p>@{«user.nmae»}</p>",
        near.into(),
        "<p>@{user.name}</p>",
    )]);
}

#[test]
fn markup_in_a_function_shows_the_same() {
    let in_a_function = InProject {
        item: "line",
        before: "\
record User { string name; number age }
function Markup line(User user, boolean done) {",
        ..SHOWN
    };
    in_a_function.assert_mistakes(vec![
        (
            "<p>@{«user»}</p>",
            T028::NotShown { found: "User" }.into(),
            "<p>@{user.name}</p>",
        ),
        (
            "return <p>@{«done»}</p>",
            T028::BooleanShown {}.into(),
            "return <p>@{if (done) \"yes\" else \"no\"}</p>",
        ),
    ]);
}

/// A `T` can be anything, a record too.
#[test]
fn a_value_of_a_type_parameter_isnt_shown() {
    let of_any_type = InProject {
        item: "Rows",
        before: "component Rows<T>(List<T> items, Markup row(T item), string label(T item)) {",
        ..SHOWN
    };
    of_any_type.assert_mistakes(vec![(
        "for (T item of items; key label(item)) { <li>@{«item»}</li> }",
        T028::NotShown { found: "T" }.into(),
        "for (T item of items; key label(item)) { <li>@{row(item)}</li> }",
    )]);
}
