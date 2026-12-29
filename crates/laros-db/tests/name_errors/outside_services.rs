//! "A destination's name is a tag with no parameters, declared by the config file: `@writes(stripe)`" (API
//! reference → 7. Other services). So a lowercase name in a `@reads` or a `@writes` stands in `destinations` in
//! the `config` of `app.config.lr`, or is `push`, "the built-in tag for the push services" (API reference → 8.
//! Data). Any other one is an error, unless the config has a mistake that may be why it's missing there.

use laros_diagnostics::{
    Message, NoSource, NoteId,
    messages::{F007, G001, G003, S020, S021, S190},
};
use laros_syntax::parse_file;

use crate::{
    Expected, assert_errors, error, fp, not_in_file, unknown, unknown_tag, unmark, wrong_letter,
};

const CONFIG: &str = "app.config.lr";
const SERVER: &str = "lib/a.server.lr";

/// A config whose one destination is `resend`.
const WITH_RESEND: &str =
    "config { destinations { resend: Destination { url: \"https://api.resend.com\" } } }\n";

/// [`assert_errors`], for files that each come back from their tree byte for byte too.
#[track_caller]
fn assert_files(files: &[(&str, &str)], expected: &[Expected]) {
    for (path, marked) in files {
        let text = unmark(marked).0;
        let tree = parse_file(&fp(path), &text).syntax();
        assert_eq!(tree.text().to_string(), text);
    }
    assert_errors(files, expected);
}

/// A file with a tag of its own, and a function with `attribute`.
fn with(attribute: &str) -> String {
    format!("tag Orders\n{attribute}\nfunction void send() {{ }}\n")
}

/// `F007`, for a lowercase tag that's no destination and near no other tag.
fn no_service(name: &str) -> Expected {
    error(F007::Destination { name })
}

#[test]
fn a_lowercase_tag_that_is_no_destination_of_the_config_is_one_error() {
    for (attribute, expected) in [
        ("@writes(«resnd»)", unknown("resnd", Some("resend"))),
        ("@writes(«Resend»)", unknown("Resend", Some("resend"))),
        ("@reads(«orders»)", unknown("orders", Some("Orders"))),
        ("@writes(«mail»)", no_service("mail")),
        ("@reads(«mail»)", no_service("mail")),
        ("@writes(Orders, resend, «mail»)", no_service("mail")),
        // With a capital letter it's a tag of the project's own.
        ("@writes(«Mail»)", unknown_tag("Mail")),
    ] {
        println!("{attribute}");
        assert_files(
            &[(CONFIG, WITH_RESEND), (SERVER, &with(attribute))],
            &[expected],
        );
    }
}

#[test]
fn a_destination_of_the_config_or_a_tag_of_the_file_is_no_error() {
    for attribute in ["@writes(resend)", "@writes(Orders, resend)"] {
        println!("{attribute}");
        assert_files(&[(CONFIG, WITH_RESEND), (SERVER, &with(attribute))], &[]);
    }
}

/// "Two kinds of name keep the spelling they come with: … and a destination's name used as a tag" (Lexical
/// structure → Names, rule 7).
#[test]
fn a_destination_with_a_capital_letter_is_a_tag_where_the_config_lists_it() {
    let paypal =
        "config { destinations { PayPal: Destination { url: \"https://api.paypal.com\" } } }\n";
    let (listed, not_listed) = (with("@writes(PayPal)"), with("@writes(«PayPal»)"));
    assert_files(&[(CONFIG, paypal), (SERVER, &listed)], &[]);
    let misspelled = with("@writes(«Paypal»)");
    assert_files(
        &[(CONFIG, paypal), (SERVER, &misspelled)],
        &[unknown("Paypal", Some("PayPal"))],
    );
    assert_files(
        &[(CONFIG, WITH_RESEND), (SERVER, &not_listed)],
        &[unknown_tag("PayPal")],
    );
}

/// "Without a config file, your app runs on Node as a single instance" (Guide → Configuration), so the file may
/// be missing. It lists no service then, and neither does one without `destinations`.
#[test]
fn without_destinations_in_the_config_only_push_is_an_outside_service() {
    let without = (CONFIG, "config { navigation { keptPages: 3 } }\n");
    let (wrong, right) = (with("@writes(«mail»)"), with("@writes(push)"));
    assert_files(&[(SERVER, &wrong)], &[no_service("mail")]);
    assert_files(&[without, (SERVER, &wrong)], &[no_service("mail")]);
    assert_files(&[(SERVER, &right)], &[]);
    assert_files(&[without, (SERVER, &right)], &[]);
}

/// The line stands in the `config` block as it's shown.
#[test]
fn the_config_line_that_the_error_shows_makes_the_service_known() {
    let help = Message::from(F007::Destination { name: "mail" }).help(&NoSource);
    let (_, line) = help.split_once("for example: `").expect("an example");
    let (line, _) = line.split_once("`.").expect("the example's end");
    assert_eq!(
        line,
        "destinations { mail: Destination { url: \"https://api.example.com\" } }"
    );
    let config = format!("config {{\n  {line}\n}}\n");
    assert_files(&[(CONFIG, &config), (SERVER, &with("@writes(mail)"))], &[]);
}

#[test]
fn a_function_with_the_services_name_does_not_make_it_a_service() {
    let file = "@writes(«mail»)\nfunction void mail() { }\n";
    assert_files(&[(SERVER, file)], &[no_service("mail")]);
}

/// Each config has `mail` in it, and one mistake. That's the only error: with the mistake mended, `mail` is a
/// service.
#[test]
fn a_mistake_in_the_config_is_told_there_and_not_at_the_tag() {
    let example = "destinations { stripe: Destination { url: \"https://api.stripe.com\" } }";
    let cases = [
        (
            "a lost `}` above `destinations`",
            concat!(
                "config {\n",
                "  env «{»\n",
                "    string siteName\n",
                "  destinations {\n",
                "    mail: Destination { url: \"https://api.mail.example\" }\n",
                "  }\n",
                "}\n",
            ),
            error(S021::Brace {}),
        ),
        (
            "no `:` behind the name",
            concat!(
                "config {\n",
                "  destinations {\n",
                "    mail«» Destination { url: \"https://api.mail.example\" }\n",
                "  }\n",
                "}\n",
            ),
            error(S020::Colon {
                place: NoteId::AfterWord.with(["mail"]),
            })
            .rewritten_as(":"),
        ),
        (
            "`export default` instead of the word `config`",
            concat!(
                "«export» default {\n",
                "  destinations {\n",
                "    mail: Destination { url: \"https://api.mail.example\" }\n",
                "  }\n",
                "}\n",
            ),
            error(S190::Config {}),
        ),
        (
            "`destinations` without its last letter",
            concat!(
                "config {\n",
                "  «destination» {\n",
                "    mail: Destination { url: \"https://api.mail.example\" }\n",
                "  }\n",
                "}\n",
            ),
            error(G001::Near {
                block: "config",
                name: "destination",
                near: "destinations",
            })
            .rewritten_as("destinations"),
        ),
        (
            "a `:` in front of the block",
            concat!(
                "config {\n",
                "  destinations: «{\n",
                "    mail: Destination { url: \"https://api.mail.example\" }\n",
                "  }»\n",
                "}\n",
            ),
            error(G003::ColonBeforeABlock {
                name: "destinations",
                example,
            })
            .rewriting(":", ""),
        ),
        (
            "an address alone",
            concat!(
                "config {\n",
                "  destinations {\n",
                "    mail: «\"https://api.mail.example\"»\n",
                "  }\n",
                "}\n",
            ),
            error(G003::Value {
                name: "mail",
                takes: "the word `Destination` with braces after it",
                example,
            }),
        ),
    ];
    let server = with("@writes(mail)");
    for (what, config, expected) in cases {
        println!("{what}");
        assert_files(&[(CONFIG, config), (SERVER, &server)], &[expected]);
    }
}

/// The same for a tag of the project's own that has its error where it's declared or imported: "a name with the
/// wrong first letter is one error, where it's declared" (Lexical structure → Names, rule 7).
#[test]
fn a_lowercase_tag_with_an_error_of_its_own_has_none_where_it_is_used() {
    let declared = "tag «orders»\n@reads(orders)\nfunction number all() { return 1 }\n";
    let wrong = wrong_letter("a tag", "Orders").rewritten_as("Orders");
    assert_files(&[(SERVER, declared)], &[wrong]);

    let other = ("lib/b.server.lr", "tag Catalog\n");
    let imported = concat!(
        "import { «orders» } from \"./b.server\"\n",
        "@reads(orders)\n",
        "function number all() { return 1 }\n",
    );
    let missing = not_in_file("lib/b.server.lr", "orders", &["Catalog"]);
    assert_files(&[other, (SERVER, imported)], &[missing]);
}
