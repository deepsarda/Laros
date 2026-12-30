//! "The message is a string literal with no `@{}`; values go in fields" (API reference → 16.1 `log`).

use laros_diagnostics::messages::T015;

use crate::programs::{Around, Says, assert_rows};

const IN_SHOW: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "\
record User { string name }
function void show<T>(User user, string email, number count, T value) {
  ",
    after: "\n}\n",
};

#[test]
fn a_log_line_begins_with_a_plain_text() {
    let not_written =
        |call: &'static str| -> Vec<Says> { vec![T015::MessageNotWritten { call }.into()] };
    assert_rows(
        IN_SHOW,
        &[
            (
                "log.info(\"signed up\", user: user, email: email)",
                &[
                    "log: no type",
                    "\"signed up\": string",
                    "user: User",
                    "email: string",
                    "log.info(\"signed up\", user: user, email: email): void",
                ],
            ),
            // With a `\` in front, it's the text `@{`.
            (
                "log.info(\"write \\@{name}\")",
                &[
                    "log: no type",
                    "\"write \\@{name}\": string",
                    "log.info(\"write \\@{name}\"): void",
                ],
            ),
        ],
        vec![
            // As with `console.log(user)`. It isn't a text either, and has the one error.
            ("log.info(«user»)", not_written("log.info")),
            ("log.info(«email»)", not_written("log.info")),
            ("log.info(email: «email»)", not_written("log.info")),
            ("log.warn(«\"left @{email}\"»)", not_written("log.warn")),
            (
                "log.error(«user.name», count: count)",
                not_written("log.error"),
            ),
            // A type parameter's value has this one error too.
            ("log.info(«value»)", not_written("log.info")),
            ("«log.info()»", not_written("log.info")),
        ],
    );
}
