//! `@queue`, `@confidential` and `@deprecated` ship later (Language specification → Attributes → The attributes). Each
//! is an error until then, and never the word that a misspelled attribute is corrected to.

use laros_diagnostics::messages::S206;

use crate::{assert_errors, assert_no_errors, error};

const FUNCTION: (&str, &str) = (
    "lib/a.server.lr",
    "§\nfunction void sendMail() { log.info(\"sent\") }\n",
);
const PAGE: (&str, &str) = ("routes/page.lr", "§\npage Home() { <p>Tea</p> }\n");

/// Each one has its one error, also in front of something that it won't go on, and with arguments that it won't take:
/// there's nothing to mend but to take it out.
#[test]
fn an_attribute_that_ships_later_has_one_error_wherever_it_stands() {
    let later = |name| error(S206::Later { name });
    let queue = || error(S206::Queue {});
    for ((path, text), attribute, expected) in [
        (FUNCTION, "@«queue»", queue()),
        (PAGE, "@«queue»", queue()),
        (FUNCTION, "@«queue»(retries: 5)", queue()),
        (PAGE, "@«confidential»", later("confidential")),
        (FUNCTION, "@«confidential»", later("confidential")),
        (
            FUNCTION,
            "@«deprecated»(\"Use sendAll.\", replacedBy: sendAll)",
            later("deprecated"),
        ),
        (FUNCTION, "@«deprecated»", later("deprecated")),
        (FUNCTION, "@«deprecated»(\"\")", later("deprecated")),
    ] {
        println!("{attribute} in {path}");
        assert_no_errors(&[(
            path,
            &text.replace('§', "@allow(missingOwner, \"It's public.\")"),
        )]);
        assert_errors(&[(path, &text.replace('§', attribute))], &[expected]);
    }
}

/// What the error of `@queue` offers in its place.
#[test]
fn work_that_follows_a_save_goes_in_after_response() {
    assert_no_errors(&[
        (
            "lib/a.server.lr",
            "function void sendMail() { log.info(\"sent\") }\n@public expose function void save() {\n  db.mails.add()?\n  after response { sendMail() }\n}\n",
        ),
        (
            "db/mails.lr",
            "tag Mails\n@writes(Mails)\nfunction void add() { log.info(\"a mail\") }\n",
        ),
    ]);
}

#[test]
fn a_misspelled_attribute_is_never_corrected_to_one_that_ships_later() {
    for name in ["queu", "confidental", "depricated"] {
        println!("{name}");
        let (path, text) = FUNCTION;
        let unknown = error(S206::Unknown { name });
        assert_errors(
            &[(path, &text.replace('§', &format!("@«{name}»")))],
            &[unknown],
        );
    }
}
