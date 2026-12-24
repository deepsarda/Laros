//! The messages about the variables of `env`: how one is declared, by itself and for the setting that
//! reads it (API reference → 17.2 Environment variables).

use super::assert_files;

#[test]
fn a_variable_declared_wrongly_for_its_setting_is_told_how_to_declare_it() {
    assert_files(
        r##"
== the type
config {
  target: Node(port: «env.serverPort»)
  storage: Redis(«env.cachePort»)
  observability {
    sampling: «env.share»
    logLevel: «env.level»
  }
  contentPolicy { api: Allow { connections: [«env.apiHost»] } }
  env {
    string serverPort
    number cachePort
    number share
    string level
    number apiHost
  }
}
! G006 `port` takes a `number` variable, and `serverPort` isn't one
! Declare it `number serverPort`.
! G006 `Redis` takes a `@masked string` variable, and `cachePort` isn't one
! Declare it `@masked string cachePort`.
! G006 `sampling` takes a `Percent` variable, and `share` isn't one
! Declare it `Percent share`.
! G006 `logLevel` takes a `LogLevel` variable, and `level` isn't one
! Declare it `LogLevel level`.
! G006 `connections` takes a `string` variable, and `apiHost` isn't one
! Declare it `string apiHost`.

== a key or a Redis address that isn't `@masked`, in each place where it's required
config {
  storage: Redis(«env.h»)
  coordination: Redis(«env.i»)
  cookies { passphrases: [env.a, «env.b»] }
  push { contact: "mailto:ops@shop.example", publicKey: env.p, privateKey: «env.c» }
  destinations {
    bearer: Destination { url: "https://a.example", credentials: Bearer(«env.d») }
    header: Destination { url: "https://b.example", credentials: Header(name: "X-Key", value: «env.e») }
    query: Destination { url: "https://c.example", credentials: Query(name: "key", value: «env.f») }
    basic: Destination { url: "https://d.example", credentials: Basic(user: env.a, password: «env.g») }
  }
  env {
    @masked string a
    string b
    string c
    string d
    public string e
    string f
    string g
    string h = "redis://localhost:6379"
    public string i
    public string p
  }
}
! G006 `Redis` takes a `@masked string` variable, and `h` isn't one
! Declare it `@masked string h`.
! G006 `Redis` takes a `@masked string` variable, and `i` isn't one
! Declare it `@masked string i`.
! G006 `passphrases` takes a `@masked string` variable, and `b` isn't one
! Declare it `@masked string b`.
! G006 `privateKey` takes a `@masked string` variable, and `c` isn't one
! Declare it `@masked string c`.
! G006 `Bearer` takes a `@masked string` variable, and `d` isn't one
! Declare it `@masked string d`.
! G006 `value` takes a `@masked string` variable, and `e` isn't one
! Declare it `@masked string e`.
! G006 `value` takes a `@masked string` variable, and `f` isn't one
! Declare it `@masked string f`.
! G006 `password` takes a `@masked string` variable, and `g` isn't one
! Declare it `@masked string g`.

== an address and a key that pages read, which aren't `public`
config {
  publicUrl: «env.siteUrl»
  push { contact: "mailto:ops@shop.example", publicKey: «env.pushKey», privateKey: env.key }
  env {
    string siteUrl
    @masked string pushKey
    @masked string key
  }
}
! G006 `publicUrl` takes a `public string` variable, and `siteUrl` isn't one
! Declare it `public string siteUrl`.
! G006 `publicKey` takes a `public string` variable, and `pushKey` isn't one
! Declare it `public string pushKey`.
"##,
    );
}

#[test]
fn a_variable_whose_type_or_name_is_not_known_yet_is_not_said_to_be_declared_wrongly() {
    assert_files(
        r##"
== a type of the app's, which waits for type checking
import { Port } from "~/lib/port"
config {
  target: Node(port: env.serverPort)
  env { Port serverPort }
}

== a variable that isn't declared, or misspelled, which has its own error
config {
  storage: Redis(env.«cacheUrl»)
  target: Node(port: env.«serverPrt»)
  env { number serverPort }
}
! F046 env has no cacheUrl
! Check the spelling, or declare it in the env block of app.config.lr.
! F046 env has no serverPrt
! Did you mean serverPort?

== an address as a `Url`, which is as good as a `string`
config {
  publicUrl: env.siteUrl
  env { public Url siteUrl }
}

== a `Url` that isn't `public`
config {
  publicUrl: «env.siteUrl»
  env { Url siteUrl }
}
! G006 `publicUrl` takes a `public string` variable, and `siteUrl` isn't one
! Declare it `public string siteUrl`.

== more than the setting asks for
config {
  contentPolicy { api: Allow { connections: [env.apiHost] } }
  env { public string apiHost = "https://api.example" }
}
"##,
    );
}

/// API reference → 5.2 The text-form rule.
#[test]
fn a_variable_has_a_type_that_text_can_be_read_as() {
    let mut cases = String::from("== types with no text form\nconfig {\n  env {\n");
    let refused = [
        ("List<string>", "List"),
        ("Set<string>", "Set"),
        ("Map<string, string>", "Map"),
        ("Money<Inr>", "Money"),
        // The type inside isn't told too: it goes with the list.
        ("List<int>", "List"),
        ("Map<string, Ordr>", "Map"),
        ("Password", "Password"),
        ("Bytes", "Bytes"),
    ];
    for (n, (ty, _)) in refused.iter().enumerate() {
        cases += &format!("    «{ty}» a{n}\n");
    }
    // What `public`, `@masked`, a `?` and a default stand beside changes nothing.
    cases += "    public «List<string>» b\n    @masked «Password» c\n  }\n}\n";
    for name in refused
        .map(|(_, name)| name)
        .into_iter()
        .chain(["List", "Password"])
    {
        cases += &format!(
            "! G008 an environment variable holds text, so it can't be a `{name}`\n\
             ! Write a type like `string`, `number` or `boolean`.\n"
        );
    }
    assert_files(&cases);
    assert_files(
        r##"
== every type with a text form
import { Port } from "~/lib/port"
config {
  env {
    string name
    number? retries = null
    public boolean beta = false
    LogLevel level = Info
    Currency currency = Inr
    PlainDate opening = "2026-10-03"
    PlainTime noon
    PlainDateTime start
    Instant since
    ZonedDateTime launch
    TimeZone zone
    Duration wait = 5s
    Size limit = 5MB
    Percent share = 10pct
    Url api
    Link home = "/"
    Port port
  }
}
"##,
    );
}

#[test]
fn a_variable_with_no_type_is_told_to_have_one() {
    assert_files(
        r##"
== as a `.env` file has them
config {
  env {
    «API_KEY»=abc
    «DATABASE_URL» = "file:local.db"
    «STRIPE_KEY»
    public «SITE_URL»
  }
}
! S103 `API_KEY` has no type
! Write `string apiKey`: it reads the variable `API_KEY`.
! S103 `DATABASE_URL` has no type
! Write `string databaseUrl`: it reads the variable `DATABASE_URL`.
! S103 `STRIPE_KEY` has no type
! Write `string stripeKey`: it reads the variable `STRIPE_KEY`.
! S103 `SITE_URL` has no type
! Write `string siteUrl`: it reads the variable `SITE_URL`.

== under Laros's names
config {
  env {
    «port»
    public «siteUrl»
    @masked «stripeKey» = "x"
  }
}
! S103 `port` has no type
! Write it before the name, like `string port`.
! S103 `siteUrl` has no type
! Write it before the name, like `string siteUrl`.
! S103 `stripeKey` has no type
! Write it before the name, like `string stripeKey`.

== with a value after the name, as YAML has them, or with Zod
config {
  env {
    «API_KEY»: "x"
    «PORT»: 3000
    «apiKey»: z.string()
    «serverPort»: z.coerce.number().default(3000)
  }
}
! S103 `API_KEY` has no type
! Write `string apiKey`: it reads the variable `API_KEY`.
! S103 `PORT` has no type
! Write `string port`: it reads the variable `PORT`.
! S103 `apiKey` has no type
! Write it before the name, like `string apiKey`.
! S103 `serverPort` has no type
! Write it before the name, like `string serverPort`.
"##,
    );
}

/// "`databaseUrl` reads `DATABASE_URL`: an underscore before each capital that follows a lowercase letter
/// or digit, and before a capital that starts a word inside a run" (API reference → 17.2 Environment
/// variables). A name that's told to be another reads what the message says it does.
#[test]
fn a_variable_under_the_name_it_has_outside_is_told_its_name_in_laros() {
    assert_files(
        r##"
== after its type
config {
  env {
    string «DATABASE_URL»
    @masked string «STRIPE_KEY»
    public string «RatesUrl» = "https://rates.example"
    string «MY_HTTP_SERVER»
    string «SMTP_2_HOST»
  }
}
! S106 names in `env` start with a lowercase letter
! Write `databaseUrl`: it reads the variable `DATABASE_URL`.
! S106 names in `env` start with a lowercase letter
! Write `stripeKey`: it reads the variable `STRIPE_KEY`.
! S106 names in `env` start with a lowercase letter
! Write `ratesUrl`: it reads the variable `RATES_URL`.
! S106 names in `env` start with a lowercase letter
! Write `myHttpServer`: it reads the variable `MY_HTTP_SERVER`.
! S106 names in `env` start with a lowercase letter
! Write `smtp2Host`: it reads the variable `SMTP2_HOST`.

== before its type
config {
  env {
    «DATABASE_URL: string»
    «PORT: number»
    «siteUrl: string»
    «const» API_KEY = "x"
  }
}
! S104 `DATABASE_URL: string` is in TypeScript's order: in Laros the type comes first
! Write `string databaseUrl`: it reads the variable `DATABASE_URL`.
! S104 `PORT: number` is in TypeScript's order: in Laros the type comes first
! Write `number port`: it reads the variable `PORT`.
! S104 `siteUrl: string` is in TypeScript's order: in Laros the type comes first
! Write `string siteUrl`.
! S156 Laros has no `const`
! Write `string apiKey`: it reads the variable `API_KEY`.

== a word of Laros, which it can't be renamed to
config {
  env { string «NUMBER» }
}
! S106 names in `env` start with a lowercase letter
! Choose a name that starts with a lowercase letter and isn't a keyword, as `number` is.

== names that are right
config {
  env {
    string databaseUrl
    string myHTTPServer
    string smtp2Host
    string _internal
  }
}
"##,
    );
}

#[test]
fn a_variable_outside_env_is_told_where_it_belongs() {
    assert_files(
        r##"
== in `config`, where the first says it for all of them
config {
  string «databaseUrl»
  @masked string stripeKey
  publicUrl: "https://todos.example"
}
! G002 `databaseUrl` belongs in `env`
! Write it like `env { string databaseUrl }`.

== in another block
config {
  db {
    packages: ["postgres"]
    string «databaseUrl»
  }
}
! G002 `databaseUrl` belongs in `env`
! Write it like `env { string databaseUrl }`.

== under the name it has outside, which is told once it stands in `env`
config {
  string «DATABASE_URL»
}
! G002 `DATABASE_URL` belongs in `env`
! Write it like `env { string databaseUrl }`.
"##,
    );
}
