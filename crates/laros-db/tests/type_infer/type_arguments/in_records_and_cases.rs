//! A generic record's literal and a case of a generic union: from the expected type, where that is this record or
//! union, and from their fields otherwise (Language specification → Types → Generics, rule 5).

use laros_diagnostics::messages::T013;

use super::{IN_SHOW, mismatch, users_for_accounts};
use crate::programs::{Around, assert_rows};

#[test]
fn a_generic_record_and_a_generic_case_get_the_types_that_are_expected_or_else_those_of_their_fields()
 {
    assert_rows(
        IN_SHOW,
        &[
            (
                "Page<User> page = Page { items: users }",
                &["users: List<User>", "Page { items: users }: Page<User>"],
            ),
            (
                "Page<User> page = Page { items: [] }",
                &["[]: List<User>", "Page { items: [] }: Page<User>"],
            ),
            (
                "Page<Account> page = Page { items: [account], first: admin }",
                &[
                    "account: Account",
                    "[account]: List<Account>",
                    "admin: Admin",
                    "Page { items: [account], first: admin }: Page<Account>",
                ],
            ),
            (
                "for (User each of Page { items: users }.items) {}",
                &[
                    "users: List<User>",
                    "Page { items: users }: Page<User>",
                    "Page { items: users }.items: List<User>",
                ],
            ),
            (
                "Found<User> found = Hit(user)",
                &["user: User", "Hit(user): Found<User>"],
            ),
            ("Found<User> found = Miss", &["Miss: Found<User>"]),
            // Each value goes into its case of `Account`, or fits the `?`.
            (
                "Page<Account> page = Page { items: [admin] }",
                &[
                    "admin: Admin",
                    "[admin]: List<Account>",
                    "Page { items: [admin] }: Page<Account>",
                ],
            ),
            (
                "Found<Account> found = Hit(user)",
                &["user: User", "Hit(user): Found<Account>"],
            ),
            (
                "Result<Account, string>? found = Ok(user)",
                &["user: User", "Ok(user): Result<Account, string>"],
            ),
            (
                "Result<number?, string> found = Ok(5)",
                &["5: number", "Ok(5): Result<number?, string>"],
            ),
        ],
        vec![
            (
                "Page<User> page = Page { items: «3» }",
                vec![mismatch("number", "List<User>")],
            ),
            (
                "Page<User> page = Page { items: «names» }",
                vec![mismatch("List<string>", "List<User>")],
            ),
            // A list that exists already stays what it is.
            (
                "Page<Account> page = Page { items: «users» }",
                vec![users_for_accounts("users")],
            ),
            (
                "Found<Account> found = Hit(«3»)",
                vec![mismatch("number", "Account")],
            ),
            // Another type is expected, so the fields say what it is.
            (
                "User found = «Page { items: users }»",
                vec![mismatch("Page<User>", "User")],
            ),
            (
                "User found = «Found.Hit(user)»",
                vec![mismatch("Found<User>", "User")],
            ),
            // `Ok` is `Result`'s here, and nothing says what an error would be.
            (
                "log.info(\"saved\", user: «Ok(user)»)",
                vec![
                    T013::OpenTypeArg {
                        param: "E",
                        of: "Result<User, E>",
                        code: "Ok(user)",
                    }
                    .into(),
                ],
            ),
        ],
    );
}

const IN_SAVE: Around = Around {
    path: "lib/a.lr",
    item: "save",
    before: "\
record User { string name }
record Admin { string name; number level }
union Account = type User | type Admin
union SaveError = TooLong | Offline
union AppError = type SaveError | Broken
function Result<Account, AppError> save(User user, SaveError problem, boolean ready, Result<User, AppError> found) {
  ",
    after: "\n}\n",
};

#[test]
fn a_function_returns_ok_and_err_of_what_fits_its_result() {
    assert_rows(
        IN_SAVE,
        &[
            (
                "return Ok(user)",
                &["user: User", "Ok(user): Result<Account, AppError>"],
            ),
            (
                "return Err(problem)",
                &[
                    "problem: SaveError",
                    "Err(problem): Result<Account, AppError>",
                ],
            ),
            (
                "return if (ready) Ok(user) else Err(problem)",
                &[
                    "ready: boolean",
                    "user: User",
                    "Ok(user): Result<Account, AppError>",
                    "problem: SaveError",
                    "Err(problem): Result<Account, AppError>",
                    "if (ready) Ok(user) else Err(problem): Result<Account, AppError>",
                ],
            ),
        ],
        vec![
            ("return Ok(«3»)", vec![mismatch("number", "Account")]),
            ("return Err(«user»)", vec![mismatch("User", "AppError")]),
            // This `Result` was built somewhere else, for a `User`.
            (
                "return «found»",
                vec![mismatch(
                    "Result<User, AppError>",
                    "Result<Account, AppError>",
                )],
            ),
        ],
    );
}
