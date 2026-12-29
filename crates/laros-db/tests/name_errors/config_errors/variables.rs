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
! G006.type  name: port, type: number, variable: serverPort [writes number over 222..228]
! G006.masked  variable: cachePort [writes @masked string over 244..250]
! G006.type  name: sampling, type: Percent, variable: share [writes Percent over 265..271]
! G006.type  name: logLevel, type: LogLevel, variable: level [writes LogLevel over 282..288]
! G006.type  name: connections, type: string, variable: apiHost [writes string over 299..305]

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
! G006.masked  variable: h [writes @masked string over 711..717]
! G006.masked  variable: i
! G006.masked  variable: b [writes @masked string over 626..632]
! G006.masked  variable: c [writes @masked string over 639..645]
! G006.masked  variable: d [writes @masked string over 652..658]
! G006.masked  variable: e
! G006.masked  variable: f [writes @masked string over 685..691]
! G006.masked  variable: g [writes @masked string over 698..704]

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
! G006.public-while-building  variable: siteUrl [writes public string over 137..143]
! G006.public  variable: pushKey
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
! G006.public-while-building  variable: siteUrl [writes public Url over 42..45]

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
        let message = if ["List", "Set", "Map"].contains(&name) {
            "G008.list"
        } else {
            "G008.other"
        };
        cases += &format!("! {message}  type: {name}\n");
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
! S103.server-name  line: @masked string apiKey, name: API_KEY, ours: apiKey
! S103.server-name  line: string databaseUrl, name: DATABASE_URL, ours: databaseUrl
! S103.server-name  line: @masked string stripeKey, name: STRIPE_KEY, ours: stripeKey
! S103.server-name  line: string siteUrl, name: SITE_URL, ours: siteUrl

== secrets, and a name that only starts like one
config {
  env {
    «COOKIE_PASSPHRASE»
    «MAIL_PASSWORD»
    «WEBHOOK_SECRET»
    «GITHUB_TOKEN»
    «PASSENGER_LIMIT»
  }
}
! S103.server-name  line: @masked string cookiePassphrase, name: COOKIE_PASSPHRASE, ours: cookiePassphrase
! S103.server-name  line: @masked string mailPassword, name: MAIL_PASSWORD, ours: mailPassword
! S103.server-name  line: @masked string webhookSecret, name: WEBHOOK_SECRET, ours: webhookSecret
! S103.server-name  line: @masked string githubToken, name: GITHUB_TOKEN, ours: githubToken
! S103.server-name  line: string passengerLimit, name: PASSENGER_LIMIT, ours: passengerLimit

== under Laros's names
config {
  env {
    «port»
    public «siteUrl»
    @masked «stripeKey» = "x"
  }
}
! S103.variable  name: port
! S103.variable  name: siteUrl
! S103.variable  name: stripeKey

== with a value after the name, as YAML has them, or with Zod
config {
  env {
    «API_KEY»: "x"
    «PORT»: 3000
    «apiKey»: z.string()
    «serverPort»: z.coerce.number().default(3000)
  }
}
! S103.server-name  line: @masked string apiKey, name: API_KEY, ours: apiKey
! S103.server-name  line: string port, name: PORT, ours: port
! S103.variable  name: apiKey
! S103.variable  name: serverPort
"##,
    );
}

/// The quotes only help where the whole default is a text.
#[test]
fn a_default_without_quotes_gets_them_only_as_the_whole_default_of_a_string() {
    assert_files(
        r##"
== texts
config {
  env {
    string region = «frankfurt»
    string? nearest = «mumbai»
    public string theme = «dark»
  }
}
! F007.env-default  name: frankfurt [writes "frankfurt"] [changes what the code does]
! F007.env-default  name: mumbai [writes "mumbai"] [changes what the code does]
! F007.env-default  name: dark [writes "dark"] [changes what the code does]

== a part of a text, and values of other types
config {
  env {
    string region = «eu»-«west»-1
    boolean debug = «yes»
    number retries = «three»
  }
}
! F007.env-default  name: eu
! F007.env-default  name: west
! F007.env-default  name: yes
! F007.env-default  name: three
"##,
    );
}

/// `.env` files have a level in small letters, and Laros's own are the cases of `LogLevel`.
#[test]
fn a_level_in_small_letters_is_offered_its_case_where_nothing_has_that_name() {
    assert_files(
        r##"
== a level
config { env { LogLevel logLevel = «info» } }
! F007.near  name: info, near: Info [writes Info] [changes what the code does]

== a word that's no level of Laros
config { env { LogLevel logLevel = «warning» } }
! F007.env-default  name: warning

== an import with the name of a level
import { info } from "our-levels"
config { env { LogLevel logLevel = info } }
"##,
    );
}

/// "`databaseUrl` reads `DATABASE_URL`: an underscore before each capital that follows a lowercase letter
/// or digit, and before a capital that starts a word inside a run" (API reference → 17.2 Environment
/// variables).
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
! S106.lowercase  kind: a variable, right: databaseUrl
! S106.lowercase  kind: a variable, right: stripeKey
! S106.lowercase  kind: a variable, right: ratesUrl
! S106.lowercase  kind: a variable, right: myHttpServer
! S106.lowercase  kind: a variable, right: smtp2Host

== before its type
config {
  env {
    «databaseUrl: string»
    «port: number»
    «siteUrl: string»
    «const» API_KEY = "x"
  }
}
! S104.variable  right: string databaseUrl [writes string databaseUrl]
! S104.variable  right: number port [writes number port]
! S104.variable  right: string siteUrl [writes string siteUrl]
! statement: const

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
! G002.variable  name: databaseUrl

== in another block
config {
  db {
    packages: ["postgres"]
    string «databaseUrl»
  }
}
! G002.variable  name: databaseUrl

== under the name it has outside, which is wrong wherever it stands
config {
  string ««DATABASE_URL»»
}
! G002.variable  name: DATABASE_URL
! S106.lowercase  kind: a variable, right: databaseUrl
"##,
    );
}
