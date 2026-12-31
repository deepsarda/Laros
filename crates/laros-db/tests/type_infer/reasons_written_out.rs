//! "**A way around a check takes a reason**, a string literal; `laros inspect` lists every one" (API reference → The
//! rules every API follows, rule 10). So it's written right where it's given, and it isn't empty. The reason of `orBug`
//! is for a log, and may be any text (API reference → 1.7 and 2.4).

use laros_diagnostics::messages::{T010, T015};

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

const IN_A_FUNCTION: InProject<'static> = InProject {
    path: "lib/notify.server.lr",
    item: "notify",
    before: "\
newtype UserId(string)
function void notify(Pii<string> email, Password password, UserId user, string? name, Result<number, string> answer, string why) {",
    after: "}\n",
    beside: &[],
    without_a_type: &[],
};

const ON_A_FUNCTION: InProject<'static> = InProject {
    before: "string why = \"The webhook calls it.\"",
    after: "function void notify() { log.info(\"sent\") }\n",
    ..IN_A_FUNCTION
};

const ON_A_FIELD: InProject<'static> = InProject {
    path: "lib/offer.lr",
    item: "Offer",
    before: "string why = \"The seller sets it.\"\nrecord Offer {",
    after: "number price\n}\n",
    ..IN_A_FUNCTION
};

/// What `laros inspect` can't list: nothing, or something that's only known when the code runs.
const UNWRITTEN: [&str; 4] = ["\"\"", "\"  \"", "why", "\"for @{why}\""];

fn not_written(callee: &'static str) -> Says {
    T015::ReasonNotWritten { callee }.into()
}

/// Checks each of [`UNWRITTEN`] in the place of `§`, as `callee`'s reason, and a written one there.
fn assert_reasons(place: &InProject<'_>, callee: &'static str, code: &str) {
    let right = code.replace('§', "\"it's their own page\"");
    let wrong = UNWRITTEN.map(|reason| code.replace('§', &format!("«{reason}»")));
    let rows = wrong.iter().map(|it| (&**it, not_written(callee), &*right));
    place.assert_mistakes(rows.collect());
}

#[test]
fn a_call_around_a_check_has_its_reason_written_in_it() {
    for (callee, code) in [
        ("reveal", "string shown = email.reveal(§)"),
        ("reveal", "string shown = email.reveal(reason: §)"),
        ("asOwner", "Owned<UserId> owner = user.asOwner(§)"),
        ("unsafe", "SafeHtml drawn = html.unsafe(\"<b>a</b>\", §)"),
        ("orUnavailable", "number count = answer.orUnavailable(§)?"),
    ] {
        assert_reasons(&IN_A_FUNCTION, callee, code);
    }
    // One that calls a service says that it writes.
    let writes = "@writes()\nfunction void notify(";
    let before = IN_A_FUNCTION
        .before
        .replace("function void notify(", writes);
    let around_a_request = InProject {
        before: &before,
        ..IN_A_FUNCTION
    };
    let posted = "Result<void, HttpError> got = http.post<void>(\"https://a.example\", body: password.reveal(§))";
    assert_reasons(&around_a_request, "reveal", posted);
}

#[test]
fn an_allowed_lint_has_its_reason_written_in_the_attribute() {
    assert_reasons(&ON_A_FUNCTION, "@allow", "@allow(missingOwner, §)");
    assert_reasons(&ON_A_FIELD, "@allow", "@allow(suspiciousInputField, §)");
}

/// One that personal data goes into is in `where_personal_data_may_not_go`.
#[test]
fn a_call_with_another_mistake_has_only_the_error_about_that_one() {
    IN_A_FUNCTION.assert_mistakes(vec![(
        "SafeHtml drawn = html.unsafe(«1», \"\")",
        T010::NumberForText {}.into(),
        "SafeHtml drawn = html.unsafe(\"1\", \"made by our own build step\")",
    )]);
}

#[test]
fn the_reason_of_a_bug_may_be_any_text() {
    IN_A_FUNCTION.assert_types(&[
        (
            "string sure = name.orBug(why)",
            &["name: string?", "why: string", "name.orBug(why): string"],
        ),
        (
            "string sure = name.orBug(\"nobody is without a name: @{why}\")",
            &[
                "name: string?",
                "why: string",
                "\"nobody is without a name: @{why}\": string",
                "name.orBug(\"nobody is without a name: @{why}\"): string",
            ],
        ),
        (
            "number count = answer.orBug(why)",
            &[
                "answer: Result<number, string>",
                "why: string",
                "answer.orBug(why): number",
            ],
        ),
    ]);
}
