//! What another entry of `app.config.lr` checks again (Compiler → 9. Incremental builds and the 50 ms target → Every
//! kind of edit, and where it stops → The config file). The types of the `env` entries are in the `signature` of the
//! `config`, and no other setting is. An entry with another type or another default is in `variables_of_env`.

use crate::CONFIG;
use crate::after_an_edit::{CHECKED, Edit, Files, Runs, assert_edits};

const PROJECT: &Files = &[
    (
        CONFIG,
        "\
config {
  destinations {
    rates: Destination { url: \"https://rates.example.com\" }
  }
  env {
    string paymentKey
    public string appUrl = \"https://shop.example\"
  }
}
",
    ),
    (
        "lib/keys.server.lr",
        "\
function string paymentKey() { return env.paymentKey }
@reads(rates)
function Result<string, HttpError> load() { return Ok(http.get<string>(\"https://rates.example/latest\")?) }
function number one() { return 1 }
",
    ),
];

fn edit(from: &'static str, to: &'static str, runs: Runs, equal: &'static [&'static str]) -> Edit {
    Edit {
        path: CONFIG,
        from,
        to,
        runs,
        equal,
        says: vec![],
    }
}

#[test]
fn another_entry_of_env_checks_each_body_that_names_env_again() {
    assert_edits(
        PROJECT,
        &[
            edit(
                "    string paymentKey\n",
                "    string paymentKey\n    string mailKey\n",
                vec![
                    ("config", &["signature", "decl_checks", "infer"]),
                    ("paymentKey", &["infer"]),
                ],
                &["config", "paymentKey"],
            ),
            // Its type is the same, and a server may still read it.
            edit(
                "public string appUrl",
                "string appUrl",
                vec![("config", &["signature", "decl_checks"])],
                &[],
            ),
        ],
    );
}

/// `load` names a destination, whose name is still there.
#[test]
fn another_destination_checks_the_config_alone() {
    assert_edits(
        PROJECT,
        &[
            edit(
                "//rates.example.com",
                "//eu.rates.example.com",
                vec![("config", CHECKED)],
                &["config"],
            ),
            edit(
                "  destinations {\n",
                "  destinations {\n    mail: Destination { url: \"https://mail.example.com\" }\n",
                vec![
                    ("config", &["signature", "decl_checks"]),
                    ("config", CHECKED),
                ],
                &[],
            ),
        ],
    );
}
