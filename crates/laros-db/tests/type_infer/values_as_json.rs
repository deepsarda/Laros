//! `json.parse<T>(text)` and `json.stringify(value)` (API reference → 3.7).

use laros_diagnostics::messages::{T010, T013, T015, T019};

use crate::programs::{Around, Says, assert_rows, does_not_fit};
use crate::rows_in_a_project::InProject;

const TYPES: &str = "\
record Config { string name; number size }
record User { string name; Pii<string> email }
record Team { string name; List<User> members }
";

/// The function that a row's lines stand in, with a value of each kind.
const IN_SHOW: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "\
record Config { string name; number size }
record User { string name; Pii<string> email }
record Team { string name; List<User> members }
record Guest { string name }
union Account = type User | type Guest
union Shown = type Config | type Guest
newtype Email(Pii<string>)
newtype Slug(string)
record Lead { Email email }
record Post { Slug slug }
function void show(string text, Config config, User user, Team team, Pii<string> email, List<Config> all, Account who, Shown shown, Lead lead, Post post) {
  ",
    after: "\n}\n",
};

/// Whole functions.
const FUNCTIONS: InProject<'_> = InProject {
    path: "lib/a.lr",
    item: "show",
    before: TYPES,
    after: "",
    beside: &[],
    without_a_type: &["json"],
};

fn mismatch(expected: &str, found: &str) -> Vec<Says> {
    vec![does_not_fit(found, expected).into()]
}

#[test]
fn parse_gives_the_type_in_its_angle_brackets_or_a_decode_error() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "Result<Config, DecodeError> got = json.parse<Config>(text)",
                &[
                    "json: no type",
                    "text: string",
                    "json.parse<Config>(text): Result<Config, DecodeError>",
                ],
            ),
            (
                "Result<List<Config>, DecodeError> got = json.parse<List<Config>>(text)",
                &[
                    "json: no type",
                    "text: string",
                    "json.parse<List<Config>>(text): Result<List<Config>, DecodeError>",
                ],
            ),
            // Any JSON.
            (
                "Result<Json, DecodeError> got = json.parse<Json>(text)",
                &[
                    "json: no type",
                    "text: string",
                    "json.parse<Json>(text): Result<Json, DecodeError>",
                ],
            ),
        ],
        vec![
            (
                "Config got = «json.parse<Config>(text)»",
                vec![T019::StillInResult { value: "Config" }.into()],
            ),
            (
                "Result<Config, DecodeError> got = «json.parse<List<Config>>(text)»",
                mismatch(
                    "Result<Config, DecodeError>",
                    "Result<List<Config>, DecodeError>",
                ),
            ),
            (
                "Result<Config, DecodeError> got = json.parse<Config>(«config»)",
                mismatch("string", "Config"),
            ),
            // `JSON.parse(text)` in JavaScript. Nothing here says what it is.
            (
                "boolean isRight = «json.parse(text)» is Ok",
                vec![
                    T013::UninferredTypeParam {
                        callee: "parse",
                        param: "T",
                    }
                    .into(),
                ],
            ),
        ],
    );
}

#[test]
fn a_question_mark_behind_parse_leaves_the_value() {
    FUNCTIONS.assert_types(&[(
        "function Result<Config, DecodeError> show(string text) { return Ok(json.parse<Config>(text)?) }",
        &[
            "text: string",
            "json.parse<Config>(text): Result<Config, DecodeError>",
            "json.parse<Config>(text)?: Config",
            "Ok(json.parse<Config>(text)?): Result<Config, DecodeError>",
        ],
    )]);
    FUNCTIONS.assert_mistakes(vec![(
        "union SaveError = Full\nfunction Result<Config, SaveError> show(string text) { return Ok(«json.parse<Config>(text)?») }",
        T019::ErrMismatch {
            found: "DecodeError",
            expected: "SaveError",
        }
        .into(),
        "union SaveError = Full | type DecodeError\nfunction Result<Config, SaveError> show(string text) { return Ok(json.parse<Config>(text)?) }",
    )]);
}

#[test]
fn stringify_gives_a_text_from_any_value() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "string sent = json.stringify(config)",
                &[
                    "json: no type",
                    "config: Config",
                    "json.stringify(config): string",
                ],
            ),
            (
                "string sent = json.stringify(all, indent: 2)",
                &[
                    "json: no type",
                    "all: List<Config>",
                    "2: number",
                    "json.stringify(all, indent: 2): string",
                ],
            ),
        ],
        vec![
            (
                "string sent = json.stringify(config, indent: «\"  \"»)",
                mismatch("number", "string"),
            ),
            // JavaScript's third argument.
            (
                "string sent = json.stringify(config, «2»)",
                vec![
                    T015::OptionOfModule {
                        name: "indent",
                        callee: "stringify",
                        form: "json.stringify(value, indent: …)",
                    }
                    .into(),
                ],
            ),
        ],
    );
}

/// "A `Pii` value gives a `Pii<string>`", and so does one that holds a label further in.
#[test]
fn the_text_of_a_value_with_personal_data_is_personal_data() {
    let has_a_label = || vec![T010::LabelNeedsReveal { inner: "string" }.into()];
    assert_rows(
        IN_SHOW,
        &[
            (
                "Pii<string> sent = json.stringify(email)",
                &[
                    "json: no type",
                    "email: Pii<string>",
                    "json.stringify(email): Pii<string>",
                ],
            ),
            (
                "Pii<string> sent = json.stringify(user)",
                &[
                    "json: no type",
                    "user: User",
                    "json.stringify(user): Pii<string>",
                ],
            ),
            (
                "Pii<string> sent = json.stringify(team, indent: 2)",
                &[
                    "json: no type",
                    "team: Team",
                    "2: number",
                    "json.stringify(team, indent: 2): Pii<string>",
                ],
            ),
            // A member of a union has it, and the base type of a newtype.
            (
                "Pii<string> sent = json.stringify(who)",
                &[
                    "json: no type",
                    "who: Account",
                    "json.stringify(who): Pii<string>",
                ],
            ),
            (
                "Pii<string> sent = json.stringify(lead)",
                &[
                    "json: no type",
                    "lead: Lead",
                    "json.stringify(lead): Pii<string>",
                ],
            ),
            // The same two without one.
            (
                "string sent = json.stringify(shown)",
                &[
                    "json: no type",
                    "shown: Shown",
                    "json.stringify(shown): string",
                ],
            ),
            (
                "string sent = json.stringify(post)",
                &[
                    "json: no type",
                    "post: Post",
                    "json.stringify(post): string",
                ],
            ),
            // Only the part without one.
            (
                "string sent = json.stringify(user.name)",
                &[
                    "json: no type",
                    "user: User",
                    "user.name: string",
                    "json.stringify(user.name): string",
                ],
            ),
        ],
        vec![
            ("string sent = «json.stringify(email)»", has_a_label()),
            ("string sent = «json.stringify(user)»", has_a_label()),
            ("string sent = «json.stringify(who)»", has_a_label()),
            ("string sent = «json.stringify(lead)»", has_a_label()),
            (
                "string sent = «json.stringify(team.members)»",
                has_a_label(),
            ),
        ],
    );
}
