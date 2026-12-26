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
! G006  name: port, type: number, variable: serverPort
! G006  name: Redis, type: @masked string, variable: cachePort
! G006  name: sampling, type: Percent, variable: share
! G006  name: logLevel, type: LogLevel, variable: level
! G006  name: connections, type: string, variable: apiHost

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
! G006  name: Redis, type: @masked string, variable: h
! G006  name: Redis, type: @masked string, variable: i
! G006  name: passphrases, type: @masked string, variable: b
! G006  name: privateKey, type: @masked string, variable: c
! G006  name: Bearer, type: @masked string, variable: d
! G006  name: value, type: @masked string, variable: e
! G006  name: value, type: @masked string, variable: f
! G006  name: password, type: @masked string, variable: g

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
! G006  name: publicUrl, type: public string, variable: siteUrl
! G006  name: publicKey, type: public string, variable: pushKey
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
! F046.unknown  line: string cacheUrl, name: cacheUrl
! F046.near  name: serverPrt, near: serverPort [writes serverPort] [changes what the code does]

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
! G006  name: publicUrl, type: public string, variable: siteUrl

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
        cases += &format!("! G008  type: {name}\n");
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
! S103  fix: Write `string apiKey`: it reads the variable `API_KEY`., name: API_KEY, what: type
! S103  fix: Write `string databaseUrl`: it reads the variable `DATABASE_URL`., name: DATABASE_URL, what: type
! S103  fix: Write `string stripeKey`: it reads the variable `STRIPE_KEY`., name: STRIPE_KEY, what: type
! S103  fix: Write `string siteUrl`: it reads the variable `SITE_URL`., name: SITE_URL, what: type

== under Laros's names
config {
  env {
    «port»
    public «siteUrl»
    @masked «stripeKey» = "x"
  }
}
! S103  fix: Write it before the name, like `string port`., name: port, what: type
! S103  fix: Write it before the name, like `string siteUrl`., name: siteUrl, what: type
! S103  fix: Write it before the name, like `string stripeKey`., name: stripeKey, what: type

== with a value after the name, as YAML has them, or with Zod
config {
  env {
    «API_KEY»: "x"
    «PORT»: 3000
    «apiKey»: z.string()
    «serverPort»: z.coerce.number().default(3000)
  }
}
! S103  fix: Write `string apiKey`: it reads the variable `API_KEY`., name: API_KEY, what: type
! S103  fix: Write `string port`: it reads the variable `PORT`., name: PORT, what: type
! S103  fix: Write it before the name, like `string apiKey`., name: apiKey, what: type
! S103  fix: Write it before the name, like `string serverPort`., name: serverPort, what: type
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
! S106  fix: Write `databaseUrl`: it reads the variable `DATABASE_URL`., kind: names in `env`
! S106  fix: Write `stripeKey`: it reads the variable `STRIPE_KEY`., kind: names in `env`
! S106  fix: Write `ratesUrl`: it reads the variable `RATES_URL`., kind: names in `env`
! S106  fix: Write `myHttpServer`: it reads the variable `MY_HTTP_SERVER`., kind: names in `env`
! S106  fix: Write `smtp2Host`: it reads the variable `SMTP2_HOST`., kind: names in `env`

== before its type
config {
  env {
    «DATABASE_URL: string»
    «PORT: number»
    «siteUrl: string»
    «const» API_KEY = "x"
  }
}
! S104  fix: Write `string databaseUrl`: it reads the variable `DATABASE_URL`., found: DATABASE_URL: string
! S104  fix: Write `number port`: it reads the variable `PORT`., found: PORT: number
! S104  fix: Write `string siteUrl`., found: siteUrl: string
! S156  fix: Write `string apiKey`: it reads the variable `API_KEY`., word: const

== a word of Laros, which it can't be renamed to
config {
  env { string «NUMBER» }
}
! S106  fix: Choose a name that starts with a lowercase letter and isn't a keyword, as `number` is., kind: names in `env`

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
! G002  example: env { string databaseUrl }, home: `env`, name: databaseUrl

== in another block
config {
  db {
    packages: ["postgres"]
    string «databaseUrl»
  }
}
! G002  example: env { string databaseUrl }, home: `env`, name: databaseUrl

== under the name it has outside, which is told once it stands in `env`
config {
  string «DATABASE_URL»
}
! G002  example: env { string databaseUrl }, home: `env`, name: DATABASE_URL
"##,
    );
}
