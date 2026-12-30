//! "Anywhere but a `test` block or a `.test.lr` file it's a compile error" (API reference → 4.2 `Password`, and 19.1
//! Writing a test): a password, a file and an install prompt made by the code. In an app, a person gives them.

use laros_diagnostics::messages::T015;

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

const IN_AN_APP: InProject<'_> = InProject {
    path: "lib/sign-in.lr",
    item: "make",
    before: "\
record SignIn { string name; Password password }
newtype UserId(string)
function void make(SignIn signIn, Upload photo, InstallPrompt prompt) {",
    after: "}\n",
    beside: &[],
    without_a_type: &["Upload", "InstallPrompt"],
};

/// In the same file, and so beside the code of an app.
const IN_A_TEST_BLOCK: InProject<'_> = InProject {
    item: "a person signs in",
    before: "\
record SignIn { string name; Password password }
test \"a person signs in\" {",
    ..IN_AN_APP
};

/// A function that the tests in the same file share.
const IN_A_FILE_OF_TESTS: InProject<'_> = InProject {
    path: "lib/sign-in.test.lr",
    before: "record SignIn { string name; Password password }\nfunction void make() {",
    ..IN_AN_APP
};

fn only_in_tests(function: &str) -> Says {
    T015::OnlyInTests { function }.into()
}

#[test]
fn an_app_cannot_make_what_a_person_gives_it() {
    IN_AN_APP.assert_mistakes(vec![
        (
            "Password typed = «Password»(\"hunter2\")",
            only_in_tests("Password"),
            "Password typed = signIn.password",
        ),
        (
            "SignIn it = SignIn { name: \"Asha\", password: «Password»(\"hunter2\") }",
            only_in_tests("Password"),
            "SignIn it = SignIn { name: \"Asha\", password: signIn.password }",
        ),
        (
            "Upload picked = «Upload.forTest»(\"me.png\", \"image/png\")",
            only_in_tests("Upload.forTest"),
            "Upload picked = photo",
        ),
        (
            "InstallPrompt asked = «InstallPrompt.forTest»(accept: false)",
            only_in_tests("InstallPrompt.forTest"),
            "InstallPrompt asked = prompt",
        ),
        // A type of the project's own around a text.
        (
            "Password typed = «Password»(\"u1\")",
            only_in_tests("Password"),
            "UserId user = UserId(\"u1\")",
        ),
    ]);
}

#[test]
fn a_test_and_a_function_in_a_file_of_tests_can_make_each() {
    let rows: [(&str, &[&str]); 4] = [
        (
            "Password typed = Password(\"hunter2\")",
            &["\"hunter2\": string", "Password(\"hunter2\"): Password"],
        ),
        (
            "SignIn it = SignIn { name: \"Asha\", password: Password(\"hunter2\") }",
            &[
                "\"Asha\": string",
                "\"hunter2\": string",
                "Password(\"hunter2\"): Password",
                "SignIn { name: \"Asha\", password: Password(\"hunter2\") }: SignIn",
            ],
        ),
        (
            "Upload picked = Upload.forTest(\"a.csv\", \"text/csv\", text: \"name\")",
            &[
                "\"a.csv\": string",
                "\"text/csv\": string",
                "\"name\": string",
                "Upload.forTest(\"a.csv\", \"text/csv\", text: \"name\"): Upload",
            ],
        ),
        (
            "InstallPrompt asked = InstallPrompt.forTest(accept: false)",
            &[
                "false: boolean",
                "InstallPrompt.forTest(accept: false): InstallPrompt",
            ],
        ),
    ];
    IN_A_TEST_BLOCK.assert_types(&rows);
    IN_A_FILE_OF_TESTS.assert_types(&rows);
}

/// An app sends a notification, and only a test asks what was sent (19.3 The world around the code).
#[test]
fn an_app_cannot_ask_what_was_sent() {
    IN_AN_APP.assert_mistakes(vec![(
        "number got = «push.sent»().length",
        only_in_tests("push.sent"),
        "number got = photo.name.length",
    )]);
}
