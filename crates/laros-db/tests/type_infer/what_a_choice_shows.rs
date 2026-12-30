//! What `@{stock ?? "none"}` shows, in page text and in a text in quotes: "In a choice, each value is asked by itself: the
//! branches of an `if`, the arms of a `match` and both sides of a `??`" (Language specification → Markup → Inserting
//! values). "The branches need no one type" there, and one that can't be shown "has its error at that branch" (Types → The
//! expected type, rule 3).
//!
//! What a value that stands alone says is in `what_an_insertion_shows` and `what_a_text_in_quotes_shows`.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{T010, T011, T014, T019, T028};

use crate::rows_in_a_project::InProject;

const IN_THE_PAGE: InProject<'_> = InProject {
    path: "ui/a.component.lr",
    item: "Shown",
    before: "\
record User { string name; number age }
record Missing { string what }
union Plan = Free | Trial(number days) | Paid
function Result<string, Missing> find() { return Ok(\"tea\") }
function string shout(string text) { return text.toUpperCase() }
component Shown(
  boolean isNew, number count, number? stock, string name, string? nickname, PlainDate? due, List<string>? toppings,
  Markup? footer, SafeHtml bio, SafeHtml? html, Pii<string>? phone, Pii<number>? salary, User user, User? boss, Plan plan
) {",
    after: "}\n",
    beside: &[],
    without_a_type: &[],
};

/// The same values in the code of a function.
const IN_CODE: InProject<'_> = InProject {
    path: "lib/a.lr",
    item: "write",
    before: "\
record User { string name; number age }
union Plan = Free | Trial(number days) | Paid
function void write(
  boolean isNew, number count, number? stock, string name, string? nickname, PlainDate? due, List<string>? toppings,
  Pii<string> email, Pii<number>? salary, User user, User? boss, Plan plan
) {",
    ..IN_THE_PAGE
};

#[test]
fn page_text_shows_a_number_in_one_branch_and_a_word_in_the_other() {
    IN_THE_PAGE.assert_types(&[
        (
            "<p>@{stock ?? \"none\"}</p>",
            &[
                "stock: number?",
                "\"none\": string",
                "stock ?? \"none\": string",
            ],
        ),
        (
            "<p>@{if (isNew) \"new\" else count}</p>",
            &[
                "isNew: boolean",
                "\"new\": string",
                "count: number",
                "if (isNew) \"new\" else count: string",
            ],
        ),
        (
            "<p>@{match (plan) { Free => \"free\"; Trial(days) => days; Paid => name }}</p>",
            &[
                "plan: Plan",
                "\"free\": string",
                "days: number",
                "name: string",
                "match (plan) { Free => \"free\"; Trial(days) => days; Paid => name }: string",
            ],
        ),
        // One inside the other.
        (
            "<p>@{if (isNew) \"new\" else stock ?? \"none\"}</p>",
            &[
                "isNew: boolean",
                "\"new\": string",
                "stock: number?",
                "\"none\": string",
                "stock ?? \"none\": string",
                "if (isNew) \"new\" else stock ?? \"none\": string",
            ],
        ),
        (
            "<p>@{match (plan) { Free => if (isNew) \"new\" else count; Trial(_) => stock ?? name; Paid => 1 }}</p>",
            &[
                "plan: Plan",
                "isNew: boolean",
                "\"new\": string",
                "count: number",
                "if (isNew) \"new\" else count: string",
                "stock: number?",
                "name: string",
                "stock ?? name: string",
                "1: number",
                "match (plan) { Free => if (isNew) \"new\" else count; Trial(_) => stock ?? name; Paid => 1 }: string",
            ],
        ),
        // The value of several lines is the last one.
        (
            "<p>@{\n  number half = count / 2\n  if (isNew) \"new\" else half\n}</p>",
            &[
                "count: number",
                "2: number",
                "count / 2: number",
                "isNew: boolean",
                "\"new\": string",
                "half: number",
                "if (isNew) \"new\" else half: string",
                "@{ number half = count / 2 if (isNew) \"new\" else half }: string",
            ],
        ),
        // A branch that never goes on shows nothing.
        (
            "<p>@{match (plan) { Free => \"free\"; Trial(days) => days; Paid => panic(\"Not here\") }}</p>",
            &[
                "plan: Plan",
                "\"free\": string",
                "days: number",
                "\"Not here\": string",
                "panic(\"Not here\"): never",
                "match (plan) { Free => \"free\"; Trial(days) => days; Paid => panic(\"Not here\") }: string",
            ],
        ),
    ]);
}

/// Each row of the table in Inserting values, beside a text.
#[test]
fn page_text_shows_markup_html_or_a_list_of_texts_in_one_branch_and_a_text_in_the_other() {
    IN_THE_PAGE.assert_types(&[
        (
            "<p>@{if (isNew) <b>New</b> else count}</p>",
            &[
                "isNew: boolean",
                "<b>New</b>: Markup",
                "count: number",
                "if (isNew) <b>New</b> else count: Markup",
            ],
        ),
        // As before.
        (
            "<footer>@{footer ?? nothing}</footer>",
            &[
                "footer: Markup?",
                "nothing: Markup",
                "footer ?? nothing: Markup",
            ],
        ),
        (
            "<div>@{html ?? \"none\"}</div>",
            &[
                "html: SafeHtml?",
                "\"none\": string",
                "html ?? \"none\": Markup",
            ],
        ),
        (
            "<div>@{html ?? nothing}</div>",
            &[
                "html: SafeHtml?",
                "nothing: Markup",
                "html ?? nothing: Markup",
            ],
        ),
        (
            "<div>@{match (plan) { Free => bio; Trial(days) => days; Paid => <b>Paid</b> }}</div>",
            &[
                "plan: Plan",
                "bio: SafeHtml",
                "days: number",
                "<b>Paid</b>: Markup",
                "match (plan) { Free => bio; Trial(days) => days; Paid => <b>Paid</b> }: Markup",
            ],
        ),
        (
            "<p>@{toppings ?? \"none\"}</p>",
            &[
                "toppings: List<string>?",
                "\"none\": string",
                "toppings ?? \"none\": Markup",
            ],
        ),
    ]);
}

/// A choice on a line of its own in a component takes what `@{ }` takes. A single number there is most likely left over,
/// and so is a choice between two numbers.
#[test]
fn a_choice_on_a_line_of_its_own_shows_what_page_text_shows() {
    IN_THE_PAGE.assert_types(&[
        (
            "phone ?? nothing",
            &[
                "phone: Pii<string>?",
                "nothing: Markup",
                "phone ?? nothing: Markup",
            ],
        ),
        (
            "stock ?? \"none\"",
            &[
                "stock: number?",
                "\"none\": string",
                "stock ?? \"none\": string",
            ],
        ),
    ]);
    IN_THE_PAGE.assert_mistakes(vec![
        (
            "«boss» ?? nothing",
            T028::NotShown { found: "User" }.into(),
            "boss?.name ?? nothing",
        ),
        (
            "«count»",
            T028::NotOnItsOwn { found: "number" }.into(),
            "<p>@{count}</p>",
        ),
        (
            "«stock ?? 0»",
            T028::NotOnItsOwn { found: "number" }.into(),
            "<p>@{stock ?? 0}</p>",
        ),
    ]);
}

/// "A label follows text built from the value" (Types → Labels, rule 2), whichever branch it's in.
#[test]
fn a_label_in_one_branch_is_on_the_whole_text() {
    IN_THE_PAGE.assert_types(&[
        (
            "<p>@{salary ?? \"none\"}</p>",
            &[
                "salary: Pii<number>?",
                "\"none\": string",
                "salary ?? \"none\": Pii<string>",
            ],
        ),
        (
            "<p>@{phone ?? count}</p>",
            &[
                "phone: Pii<string>?",
                "count: number",
                "phone ?? count: Pii<string>",
            ],
        ),
    ]);
    IN_CODE.assert_types(&[(
        "Pii<string> text = \"For @{if (isNew) email else count}\"",
        &[
            "isNew: boolean",
            "email: Pii<string>",
            "count: number",
            "if (isNew) email else count: Pii<string>",
            "\"For @{if (isNew) email else count}\": Pii<string>",
        ],
    )]);
    let labeled = || T010::LabelNeedsReveal { inner: "string" }.into();
    IN_CODE.assert_mistakes(vec![
        (
            "string text = «\"Pay: @{salary ?? \"none\"}\"»",
            labeled(),
            "Pii<string> text = \"Pay: @{salary ?? \"none\"}\"",
        ),
        (
            "string text = «\"For @{if (isNew) count else email}\"»",
            labeled(),
            "string text = \"For @{if (isNew) count else name}\"",
        ),
    ]);
}

/// "The result of `html.render` on markup that shows one" has the label too, and so it does where the choice that shows it
/// is markup itself.
#[test]
fn a_label_in_one_branch_beside_markup_is_on_the_text_that_html_render_gives() {
    IN_THE_PAGE.assert_types(&[(
        "<p>@{salary ?? nothing}</p>",
        &[
            "salary: Pii<number>?",
            "nothing: Markup",
            "salary ?? nothing: Markup",
        ],
    )]);
    let labeled = || T010::LabelNeedsReveal { inner: "string" }.into();
    IN_CODE.assert_mistakes(vec![
        (
            "string mail = «html.render(<p>@{salary ?? nothing}</p>)»",
            labeled(),
            "Pii<string> mail = html.render(<p>@{salary ?? nothing}</p>)",
        ),
        (
            "string mail = «html.render(<p>@{if (isNew) <b>New</b> else salary ?? 0}</p>)»",
            labeled(),
            "string mail = html.render(<p>@{if (isNew) <b>New</b> else stock ?? 0}</p>)",
        ),
        (
            "string mail = «html.render(<p>@{match (plan) { Free => <b>Free</b>; Trial(days) => days; Paid => email }}</p>)»",
            labeled(),
            "string mail = html.render(<p>@{match (plan) { Free => <b>Free</b>; Trial(days) => days; Paid => name }}</p>)",
        ),
    ]);
}

#[test]
fn a_text_in_quotes_takes_a_number_in_one_branch_and_a_word_in_the_other() {
    IN_CODE.assert_types(&[
        (
            "string text = \"Left: @{stock ?? \"none\"}\"",
            &[
                "stock: number?",
                "\"none\": string",
                "stock ?? \"none\": string",
                "\"Left: @{stock ?? \"none\"}\": string",
            ],
        ),
        (
            "string text = \"It's @{match (plan) { Free => if (isNew) \"new\" else count; Trial(days) => days; Paid => name }}\"",
            &[
                "plan: Plan",
                "isNew: boolean",
                "\"new\": string",
                "count: number",
                "if (isNew) \"new\" else count: string",
                "days: number",
                "name: string",
                "match (plan) { Free => if (isNew) \"new\" else count; Trial(days) => days; Paid => name }: string",
                "\"It's @{match (plan) { Free => if (isNew) \"new\" else count; Trial(days) => days; Paid => name }}\": string",
            ],
        ),
    ]);
    // An address takes a date too, which is written in one way there.
    IN_CODE.assert_right(&["Link page = \"/days/@{due ?? \"all\"}\""]);
}

#[test]
fn a_branch_that_page_text_cant_show_has_the_error_and_no_other_one() {
    let not_shown = |found| T028::NotShown { found }.into();
    let maybe_null = |shown| {
        let ty = "string?";
        T028::MaybeNull { shown, ty }.into()
    };
    IN_THE_PAGE.assert_mistakes(vec![
        (
            "<p>@{if (isNew) «user» else \"none\"}</p>",
            not_shown("User"),
            "<p>@{if (isNew) user.name else \"none\"}</p>",
        ),
        (
            "<p>@{«boss» ?? \"nobody\"}</p>",
            not_shown("User"),
            "<p>@{boss?.name ?? \"nobody\"}</p>",
        ),
        (
            "<p>@{match (plan) { Free => if (isNew) «user» else 1; Trial(days) => days; Paid => \"paid\" }}</p>",
            not_shown("User"),
            "<p>@{match (plan) { Free => if (isNew) user.age else 1; Trial(days) => days; Paid => \"paid\" }}</p>",
        ),
        (
            "<p>@{«due» ?? \"none\"}</p>",
            T028::NeedsFormat {
                found: "PlainDate",
                function: "date",
            }
            .into(),
            "<p>@{if (due != null) format.date(due) else \"none\"}</p>",
        ),
        // A `null` that's left.
        (
            "<p>@{if (isNew) «nickname» else count}</p>",
            maybe_null("nickname"),
            "<p>@{if (isNew) nickname ?? \"new\" else count}</p>",
        ),
        (
            "<p>@{stock ?? «nickname»}</p>",
            maybe_null("nickname"),
            "<p>@{stock ?? nickname ?? \"none\"}</p>",
        ),
        (
            "<p>@{if (isNew) «find()» else count}</p>",
            T019::StillInResult { value: "string" }.into(),
            "<p>@{match (find()) { Ok(text) => text; Err(_) => count }}</p>",
        ),
        // Nobody knows what the misspelled one is.
        (
            "<p>@{if (isNew) «user.nmae» else count}</p>",
            T014::Near {
                ty: "User",
                name: "nmae",
                near: "name",
            }
            .into(),
            "<p>@{if (isNew) user.name else count}</p>",
        ),
    ]);
}

/// As in React, where `null` shows nothing.
#[test]
fn a_null_thats_written_in_a_branch_says_what_shows_nothing() {
    let null_shown = |instead| T028::NullShown { instead }.into();
    IN_THE_PAGE.assert_mistakes(vec![
        (
            "<p>@{if (isNew) name else «null»}</p>",
            null_shown("nothing"),
            "<p>@{if (isNew) name else nothing}</p>",
        ),
        (
            "<p>@{match (plan) { Free => «null»; Trial(days) => days; Paid => \"paid\" }}</p>",
            null_shown("nothing"),
            "<p>@{match (plan) { Free => nothing; Trial(days) => days; Paid => \"paid\" }}</p>",
        ),
    ]);
    IN_CODE.assert_mistakes(vec![(
        "string text = \"Hi @{if (isNew) name else «null»}\"",
        null_shown("\"\""),
        "string text = \"Hi @{if (isNew) name else \"\"}\"",
    )]);
}

/// "In a string, the value must be a text value": no list, no markup and no date.
#[test]
fn a_branch_that_a_text_in_quotes_cant_hold_has_the_error_and_no_other_one() {
    let not_text = |found| T011::NotTextInterp { found }.into();
    let maybe_null: Message = T011::MaybeNullInText {
        shown: "nickname",
        ty: "string?",
    }
    .into();
    IN_CODE.assert_mistakes(vec![
        (
            "string text = \"By @{if (isNew) «user» else \"nobody\"}\"",
            not_text("User"),
            "string text = \"By @{if (isNew) user.name else \"nobody\"}\"",
        ),
        (
            "string text = \"By @{«boss» ?? \"nobody\"}\"",
            not_text("User"),
            "string text = \"By @{boss?.name ?? \"nobody\"}\"",
        ),
        (
            "string text = \"With @{«toppings» ?? \"nothing\"}\"",
            not_text("List<string>"),
            "string text = \"With @{toppings?.join(\", \") ?? \"nothing\"}\"",
        ),
        (
            "string text = \"Due: @{«due» ?? \"never\"}\"",
            not_text("PlainDate"),
            "string text = \"Due: @{if (due != null) format.date(due) else \"never\"}\"",
        ),
        // As it's right in page text.
        (
            "string text = \"Left: @{stock ?? «nothing»}\"",
            not_text("Markup"),
            "string text = \"Left: @{stock ?? \"\"}\"",
        ),
        (
            "string text = \"Left: @{if (isNew) «<b>New</b>» else count}\"",
            not_text("Markup"),
            "string text = \"Left: @{if (isNew) \"New\" else count}\"",
        ),
        (
            "string text = \"Hi @{if (isNew) «nickname» else count}\"",
            maybe_null.into(),
            "string text = \"Hi @{if (isNew) nickname ?? \"you\" else count}\"",
        ),
    ]);
}

/// Only what's shown itself needs no one type. What a call takes and what stands in front of a `.` still do.
#[test]
fn a_choice_that_something_else_uses_still_has_one_type() {
    let two_types = || {
        let (first, second) = ("number", "string");
        T010::BranchJoinMismatch { first, second }.into()
    };
    IN_THE_PAGE.assert_mistakes(vec![
        (
            "<p>@{shout(if (isNew) name else «count»)}</p>",
            T010::NumberForText {}.into(),
            "<p>@{shout(if (isNew) name else \"old\")}</p>",
        ),
        (
            "<p>@{(«stock ?? \"none\"»).length}</p>",
            two_types(),
            "<p>@{(nickname ?? \"none\").length}</p>",
        ),
    ]);
    IN_CODE.assert_mistakes(vec![(
        "string text = \"@{(«stock ?? \"none\"»).length} letters\"",
        two_types(),
        "string text = \"@{(nickname ?? \"none\").length} letters\"",
    )]);
}
