//! A setting's value is a value of its setting's type (API reference → 17. Configuration,
//! setting by setting): a case or a call that the type finds, or a record literal, as in
//! `stripe: Destination { … }` and `tiles: Allow { … }`. Name resolution finds the records and
//! waits for the rest, so a config of nothing but the chapter's own values has no error.

use laros_diagnostics::Code;

use crate::{assert_errors, assert_no_errors, error, no_type, unknown};

/// Each of 17's settings, with the values its rows and examples write.
#[test]
fn a_config_with_every_setting_has_no_error() {
    assert_no_errors(&[(
        "app.config.lr",
        concat!(
            "config {\n",
            "  target: Vercel(plan: Pro)\n",
            "  publicUrl: env.publicUrl\n",
            "  locales { default: \"hi\" }\n",
            "  runtimeText { tryAgain: \"Try again\" }\n",
            "  env {\n",
            "    public string publicUrl\n",
            "    @masked string cookiePassphrase\n",
            "    @masked string cacheRedisUrl\n",
            "    @masked string stripeKey\n",
            "    @masked string weatherKey\n",
            "    LogLevel logLevel = Info\n",
            "  }\n",
            "  db { packages: [\"drizzle-orm\", \"postgres\"], databases: [\"postgres\"] }\n",
            "  packagePlaces { \"tiny-id\": [Browser, Worker] }\n",
            "  destinations {\n",
            "    stripe: Destination { url: \"https://api.stripe.com\", packages: [\"stripe\"] }\n",
            "    rates: Destination {\n",
            "      url: \"https://api.rates.example\"\n",
            "      credentials: Bearer(env.stripeKey)\n",
            "      timeout: 5s\n",
            "      idempotencyHeader: \"Idempotency-Key\"\n",
            "    }\n",
            "    weather: Destination {\n",
            "      url: \"https://api.weather.example\"\n",
            "      credentials: Query(name: \"appid\", value: env.weatherKey)\n",
            "    }\n",
            "  }\n",
            "  storage: Redis(env.cacheRedisUrl)\n",
            "  coordination: Memory\n",
            "  idempotency { retention: 48h }\n",
            "  cookies { passphrases: [env.cookiePassphrase] }\n",
            "  auth { login: \"/sign-in\" }\n",
            "  redirects { \"/old-blog/[slug]\": \"/blog/[slug]\" }\n",
            "  navigation { keptPages: 5 }\n",
            "  offline { enabled: true, fallback: \"/offline\" }\n",
            "  contentPolicy {\n",
            "    stripe: Allow {\n",
            "      connections: [\"https://api.stripe.com\"]\n",
            "      packages: [\"@stripe/stripe-js\"]\n",
            "    }\n",
            "    video: Allow { wasm: true, packages: [\"@ffmpeg/ffmpeg\"] }\n",
            "  }\n",
            "}\n",
        ),
    )]);
}

/// The names inside a setting's record are looked up like any other's: the record being known
/// quiets nothing.
#[test]
fn a_wrong_name_inside_a_settings_record_is_its_own_error() {
    assert_errors(
        &[(
            "app.config.lr",
            concat!(
                "config {\n",
                "  destinations {\n",
                "    a: Destination { url: «nope», credentials: Bearer(env.«stripeKye») }\n",
                "  }\n",
                "  contentPolicy {\n",
                "    b: Allow { images: [«nope»] }\n",
                "  }\n",
                "  env { @masked string stripeKey }\n",
                "}\n",
            ),
        )],
        &[
            unknown("nope", None),
            error(
                Code::F046,
                "env has no stripeKye",
                "Did you mean stripeKey?",
            ),
            unknown("nope", None),
        ],
    );
}

/// "A `config`'s values are code too" (Compiler → 10. The front end → Bodies), at every depth: a
/// setting's value, one in a block of settings, one in a block of a block, a key in quotes, and
/// the default of an entry of `env`.
#[test]
fn a_wrong_name_in_any_setting_and_in_a_default_is_an_error() {
    assert_errors(
        &[(
            "app.config.lr",
            concat!(
                "config {\n",
                "  publicUrl: «wrong1»\n",
                "  navigation { keptPages: «wrong2» }\n",
                "  images { sizes { small: «wrong3» } }\n",
                "  redirects { \"/old\": «wrong4» }\n",
                "  env { string region = «wrong5»; string zone; number retries = f(«wrong6») }\n",
                "  publicName: «wrong7»\n",
                "}\n",
                "function number f(number n) { return n }\n",
            ),
        )],
        &["1", "2", "3", "4", "5", "6", "7"].map(|n| unknown(&format!("wrong{n}"), None)),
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
    assert_no_errors(&[(
        "app.config.lr",
        concat!(
            "config {\n",
            "  destinations {\n",
            "    a: Destination {\n",
            "      url: \"https://a.example\"\n",
            "      breaker: Breaker { failures: 5, cooldown: 30s }\n",
            "    }\n",
            "  }\n",
            "}\n",
        ),
    )]);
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
