//! `href="/members/@{user.email}"`: an address is logged and shared, so it takes personal data only after `reveal`
//! (API reference → 4.1 `Pii<T>`). The error stands at each such value in it, and is the only one there.

use laros_diagnostics::messages::{T010, T011, T039};

use crate::programs::{Around, Says, assert_rows, assert_rows_alone};

const IN_MARKUP: Around = Around {
    path: "ui/show.component.lr",
    item: "Show",
    before: "\
record User { number id; string name; Pii<string> email }
component Card(Link to) { <a href=@{to}>a</a> }
component Show(User user, Pii<string>? phone, Password password) {
",
    after: "\n}\n",
};

const IN_CODE: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "\
record User { number id; string name; Pii<string> email }
record Page { Link to }
function void open(Url at) {}
function void show(User user, Pii<string> email, Pii<string>? phone, boolean isOpen) {
  ",
    after: "\n}\n",
};

fn personal() -> Vec<Says> {
    vec![T039::PersonalData {}.into()]
}

#[test]
fn an_address_in_markup_takes_no_personal_data() {
    assert_rows_alone(
        IN_MARKUP,
        &[
            (
                "<a href=\"/members/@{user.id}\">a</a>",
                &["user: User", "user.id: number"],
            ),
            (
                "<a href=\"mailto:@{user.email.reveal(\"Members write to each other\")}\">a</a>",
                &[
                    "user: User",
                    "user.email: Pii<string>",
                    "\"Members write to each other\": string",
                    "user.email.reveal(\"Members write to each other\"): string",
                ],
            ),
            (
                "<Card to=\"/members/@{user.id}\" />",
                &["user: User", "user.id: number"],
            ),
        ],
        vec![
            ("<a href=\"/members/@{«user.email»}\">a</a>", personal()),
            // The most common use of an email address in a link.
            ("<a href=\"mailto:@{«user.email»}\">a</a>", personal()),
            ("<a href=@{\"/members/@{«user.email»}\"}>a</a>", personal()),
            (
                "<img src=\"/photos/@{«user.email»}.png\" alt=\"a\" />",
                personal(),
            ),
            (
                "<img src=\"/a.png\" srcset=\"/photos/@{«user.email»}.png 2x\" alt=\"a\" />",
                personal(),
            ),
            ("<Card to=\"/members/@{«user.email»}\" />", personal()),
            // Each value has its own.
            (
                "<a href=\"/members/@{«user.email»}/@{user.id}/@{«phone»}\">a</a>",
                vec![T039::PersonalData {}.into(), T039::PersonalData {}.into()],
            ),
            // A `Password` has no text at all.
            (
                "<a href=\"/sign-in?with=@{«password»}\">a</a>",
                vec![T011::NotTextInterp { found: "Password" }.into()],
            ),
        ],
    );
}

#[test]
fn an_address_in_code_takes_no_personal_data() {
    assert_rows(
        IN_CODE,
        &[
            (
                "Url one = \"https://api.example.com/users/@{user.id}\"",
                &[
                    "user: User",
                    "user.id: number",
                    "\"https://api.example.com/users/@{user.id}\": Url",
                ],
            ),
            (
                "Link to = \"/members/@{email.reveal(\"Their own page\")}\"",
                &[
                    "email: Pii<string>",
                    "\"Their own page\": string",
                    "email.reveal(\"Their own page\"): string",
                    "\"/members/@{email.reveal(\"Their own page\")}\": Link",
                ],
            ),
            // The address has the label itself, so it goes no further than the email does.
            (
                "Pii<Url> photo = \"https://example.com/@{email}\"",
                &[
                    "email: Pii<string>",
                    "\"https://example.com/@{email}\": Pii<Url>",
                ],
            ),
            (
                "Pii<string> path = \"/members/@{email}\"",
                &["email: Pii<string>", "\"/members/@{email}\": Pii<string>"],
            ),
        ],
        vec![
            (
                "Url one = \"https://api.example.com/users/@{«email»}\"",
                personal(),
            ),
            (
                "Url one = Url(\"https://api.example.com/users/@{«email»}\")",
                personal(),
            ),
            ("Link to = \"/members/@{«user.email»}\"", personal()),
            ("Link? to = \"/members/@{«email»}\"", personal()),
            (
                "Link to = if (isOpen) \"/members/@{«email»}\" else \"/\"",
                personal(),
            ),
            (
                "List<Link> all = [\"/\", \"/members/@{«email»}\"]",
                personal(),
            ),
            (
                "Page page = Page { to: \"/members/@{«email»}\" }",
                personal(),
            ),
            ("open(\"https://example.com/@{«email»}\")", personal()),
            // One that may be missing: only the label counts.
            ("Link to = \"/members/@{«phone»}\"", personal()),
            // No address: the text as a whole has the label.
            (
                "string path = «\"/members/@{email}\"»",
                vec![T010::LabelNeedsReveal { inner: "string" }.into()],
            ),
        ],
    );
}
