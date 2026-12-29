//! The names in a setting's value (API reference → 17. Configuration, setting by setting). A setting takes
//! no code, so a name in one is told what the setting takes ([`super::config_errors`]). Where code may
//! stand, in `vite { }` and in a default of `env`, a name is looked up like any other, and the config makes
//! none itself. The records only a setting takes, `Destination`, `Allow` and `Breaker`, are known in the
//! config alone.

use laros_diagnostics::messages::{F007, F046, G003};

use crate::{assert_errors, assert_no_errors, error, no_type, no_type_near, unknown_or_text};

/// "A `config`'s values are code too" (Compiler → 10. The front end → Bodies), at every depth: a plugin
/// and what it's given, also in a text's `@{}`, a variable of `env`, and the default of an entry of `env`.
/// Anywhere else a text with a `@{}` is wrong as a whole, and that's its one error.
#[test]
fn a_wrong_name_inside_a_settings_value_and_in_a_default_is_an_error() {
    assert_errors(
        &[(
            "app.config.lr",
            concat!(
                "import tailwindcss from \"@tailwindcss/vite\"\n",
                "config {\n",
                "  publicUrl: «\"https://@{wrong}\"»\n",
                "  vite { plugins: [«wrong1»(), tailwindcss(«wrong2», \"@{«wrong3»}\")] }\n",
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
            error(G003::Value {
                name: "publicUrl",
                takes: "an address in quotes that starts with `https://` and has no path, or a `public` variable from `env`",
                example: "publicUrl: \"https://todos.example\"",
            }),
            error(F007::FromAPackage { name: "wrong1" }),
            unknown_or_text("wrong2"),
            error(F007::FromAPackage { name: "wrong3" }),
            error(F007::EnvDefault { name: "wrong4" }).rewritten_to_do("\"wrong4\""),
            error(F007::EnvDefault { name: "wrong5" }),
            error(F046::Near {
                name: "stripeKye",
                near: "stripeKey",
            })
            .rewritten_to_do("stripeKey"),
        ],
    );
}

/// A misspelled record is an unknown type, and the config's records are offered for it.
#[test]
fn a_misspelled_settings_record_is_offered_the_right_one() {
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
            no_type_near("Destinaton", "Destination"),
            no_type_near("Alow", "Allow"),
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
