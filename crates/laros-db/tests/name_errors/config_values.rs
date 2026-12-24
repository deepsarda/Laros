//! The names in a setting's value (API reference → 17. Configuration, setting by setting). A name that
//! stands for the whole value is told what the setting takes ([`super::config_errors`]); one inside a
//! larger value is looked up like any other. The records only a setting takes, `Destination`, `Allow`
//! and `Breaker`, are known in the config alone.

use laros_diagnostics::Code;

use crate::{assert_errors, assert_no_errors, error, no_type, unknown};

/// "A `config`'s values are code too" (Compiler → 10. The front end → Bodies), at every depth: in a
/// text's `${}`, a plugin and what it's given, a variable of `env`, and the default of an entry of
/// `env`.
#[test]
fn a_wrong_name_inside_a_settings_value_and_in_a_default_is_an_error() {
    assert_errors(
        &[(
            "app.config.lr",
            concat!(
                "import tailwindcss from \"@tailwindcss/vite\"\n",
                "config {\n",
                "  publicUrl: \"https://${«wrong1»}\"\n",
                "  vite { plugins: [«wrong2»(), tailwindcss(«wrong3»)] }\n",
                "  env {\n",
                "    @masked string stripeKey\n",
                "    string region = «wrong4»\n",
                "    number retries = math.max(«wrong5», 1)\n",
                "  }\n",
                "  destinations {\n",
                "    a: Destination { url: \"https://a.example\", credentials: Bearer(env.«stripeKye») }\n",
                "  }\n",
                "}\n",
            ),
        )],
        &[
            unknown("wrong1", None),
            unknown("wrong2", None),
            unknown("wrong3", None),
            unknown("wrong4", None),
            unknown("wrong5", None),
            error(
                Code::F046,
                "env has no stripeKye",
                "Did you mean stripeKey?",
            ),
        ],
    );
}

/// A misspelled record is an unknown type, and the config's records are offered for it.
#[test]
fn a_misspelled_settings_record_is_offered_the_right_one() {
    let no_type = |name: &str, near: &str| {
        error(
            Code::F034,
            &format!("no type named {name} is declared or imported"),
            &format!(
                "Check the spelling, or import it: import {{ {name} }} from \"…\". Did you mean {near}?"
            ),
        )
    };
    assert_errors(
        &[(
            "app.config.lr",
            concat!(
                "config {\n",
                "  destinations { a: «Destinaton» { url: \"https://a.example\" } }\n",
                "  contentPolicy { b: «Alow» { wasm: true } }\n",
                "}\n",
            ),
        )],
        &[
            no_type("Destinaton", "Destination"),
            no_type("Alow", "Allow"),
        ],
    );
}

/// "The records only a setting takes, `Allow`, `Destination` and `Breaker`, are in scope only
/// inside `config { }`" (Language specification → Declarations → Scope, rule 5): each is
/// declared nowhere for the code of any other file, as a type and as a record literal.
#[test]
fn a_settings_records_are_unknown_types_outside_the_config() {
    for name in ["Allow", "Destination", "Breaker"] {
        println!("{name}");
        let file = format!(
            concat!(
                "record Service {{ «{0}» it }}\n",
                "function List<«{0}»> all(«{0}» one) {{ return [one, «{0}» {{ url: \"a\" }}] }}\n",
            ),
            name
        );
        for path in ["lib/a.lr", "lib/a.server.lr", "lib/a.test.lr"] {
            assert_errors(&[(path, &file)], &vec![no_type(name); 4]);
        }
    }
}

/// "Anywhere else these names are yours", like any other name nothing has taken.
#[test]
fn a_record_of_your_own_can_have_the_name_of_a_settings_record() {
    assert_no_errors(&[
        (
            "app.config.lr",
            "config { destinations { a: Destination { url: \"https://a.example\" } } }\n",
        ),
        (
            "lib/trips.lr",
            concat!(
                "record Destination { string city }\n",
                "union Allow = Always | Never\n",
                "newtype Breaker(string)\n",
                "function Destination home(Allow a, Breaker b) { return Destination { city: \"Pune\" } }\n",
            ),
        ),
        (
            "ui/trip.component.lr",
            concat!(
                "import { Destination, Allow } from \"~/lib/trips\"\n",
                "component Trip(Destination to, Allow a) { <p>@{to.city}</p> }\n",
            ),
        ),
    ]);
}
