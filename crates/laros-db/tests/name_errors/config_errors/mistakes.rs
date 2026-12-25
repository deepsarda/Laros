//! The messages about settings: their names, blocks and signs, each with its variants, and beside
//! them the correct code that looks like the mistake. What a wrong value is told stands in
//! [`super::values`], and what a variable is in [`super::variables`].

use super::assert_files;

#[test]
fn a_misspelled_setting_is_offered_the_nearest_one_at_every_depth() {
    assert_files(
        r##"
== in the block, in a block of it, in a call and in a record
config {
  «publicURL»: "https://todos.example"
  «servrFiles»: ["drizzle"]
  navigation { «keptPage»: 5 }
  runtimeText { «notfound»: "No such page." }
  destinations { rates: Destination { url: "https://rates.example", «timeOut»: 5s } }
  contentPolicy { tiles: Allow { «image»: ["https://a.example"] } }
  target: Node(«instance»: 2)
}
! G001 `config` has no setting `publicURL`
! Did you mean `publicUrl`? [writes publicUrl]
! G001 `config` has no setting `servrFiles`
! Did you mean `serverFiles`? [writes serverFiles]
! G001 `navigation` has no setting `keptPage`
! Did you mean `keptPages`? [writes keptPages]
! G001 `runtimeText` has no setting `notfound`
! Did you mean `notFound`? [writes notFound]
! G001 `Destination` has no setting `timeOut`
! Did you mean `timeout`? [writes timeout]
! G001 `Allow` has no setting `image`
! Did you mean `images`? [writes images]
! G001 `Node` has no setting `instance`
! Did you mean `instances`? [writes instances]

== a name that is required
config {
  target: Vercel(«plna»: Pro)
}
! G001 `Vercel` has no setting `plna`
! Did you mean `plan`? [writes plan]
"##,
    );
}

/// What a value should be is known once its name is.
#[test]
fn the_value_of_a_misspelled_setting_is_told_only_when_its_name_is_right() {
    let (path, vercel) = ("app.config.lr", "config { target: Vercel(§: \"pro\") }\n");
    let codes = |name| {
        let errors = super::errors_at(path, &vercel.replace('§', name));
        let codes = errors.iter().map(|(_, words)| words[..4].to_owned());
        codes.collect::<Vec<_>>()
    };
    assert_eq!(codes("plna"), ["G001"]);
    assert_eq!(codes("plan"), ["G003"]);
}

#[test]
fn a_name_with_no_near_one_is_told_which_settings_its_block_has() {
    assert_files(
        r##"
== blocks and calls, with one setting and with several
config {
  db { «foo»: 1; «if»: 1 }
  auth { «foo»: 1 }
  target: Node(«foo»: 1)
  storage: Memory(«foo»: 1)
  cookies { «foo» { bar: 1 }; «domain»: "todos.example" }
  locales { «routing»: "prefix" }
}
! G001 `db` has no setting `foo`
! Its settings are `packages` and `databases`.
! G001 `db` has no setting `if`
! Its settings are `packages` and `databases`.
! G001 `auth` has no setting `foo`
! Its one setting is `login`.
! G001 `Node` has no setting `foo`
! Its settings are `instances`, `proxies` and `port`.
! G001 `Memory` has no setting `foo`
! Its one setting is `limit`.
! G001 `cookies` has no setting `foo`
! Its one setting is `passphrases`.
! G001 `cookies` has no setting `domain`
! Its one setting is `passphrases`.
! G001 `locales` has no setting `routing`
! Its one setting is `default`.

== `navigation`, whose later setting isn't offered
config {
  navigation { «foo»: 1 }
}
! G001 `navigation` has no setting `foo`
! Its one setting is `keptPages`.
"##,
    );
}

/// `Setting = ( identifier | reserved_keyword | string_lit ) ":" Expression` (Language specification →
/// Declarations → Other declarations).
#[test]
fn a_setting_whose_name_stands_in_quotes_is_checked_like_any_other() {
    assert_files(
        r##"
== as in JSON
config {
  "publicUrl": "https://todos.example"
  navigation { "keptPages": 5 }
}

== a name and a value that are wrong
config {
  «"siteUrl"»: "https://todos.example"
  "serverFiles": «"drizzle"»
  navigation { «"keptPage"»: 5 }
}
! G001 `config` has no setting `siteUrl`
! In Laros it's `publicUrl`, like `publicUrl: "https://todos.example"`.
! G003 `serverFiles` takes a list of paths in the project, each in quotes
! Write it like `serverFiles: ["drizzle"]`.
! G001 `navigation` has no setting `keptPage`
! Did you mean `keptPages`? [writes keptPages]

== `env`, which is no setting but a word of the block
config {
  «"env"» { string databaseUrl }
}
! G003 `env` takes a block, with no quotes around its name
! Write it like `env { string databaseUrl }`.
"##,
    );
}

/// "**A setting's name in `app.config.lr`** may be a reserved word" (Language specification → Keywords).
#[test]
fn a_setting_named_by_a_word_of_laros_is_checked_like_any_other() {
    assert_files(
        r##"
== where it goes, on a line of its own
config {
  destinations { tracing: Destination { url: "https://otlp.example" } }
  observability {
    sampling: 10pct
    export: tracing
    logLevel: Warn
  }
  runtimeText {
    notFound: "No such page."
  }
}

== in another block, and with an equals sign
config {
  destinations { tracing: Destination { url: "https://otlp.example" } }
  «export»: tracing
  navigation { «notFound»: "No such page." }
  observability {
    export «=» tracing
  }
}
! G002 `export` belongs in `observability`
! Write it like `observability { export: tracing }`.
! G002 `notFound` belongs in `runtimeText`
! Write it like `runtimeText { notFound: "No such page." }`.
! S173 a setting takes `:`, not `=`
! Write `:`. [writes :]
"##,
    );
}

#[test]
fn a_name_of_another_tool_is_told_the_setting_of_laros() {
    assert_files(
        r##"
== in the block itself
config {
  «siteUrl»: "https://todos.example"
  «metadataBase»: "https://todos.example"
  «i18n»: { "defaultLocale": "hi" }
}
! G001 `config` has no setting `siteUrl`
! In Laros it's `publicUrl`, like `publicUrl: "https://todos.example"`.
! G001 `config` has no setting `metadataBase`
! In Laros it's `publicUrl`, like `publicUrl: "https://todos.example"`.
! G001 `config` has no setting `i18n`
! In Laros it's `locales`, like `locales { default: "en" }`.

== in a block of it
import appIcon from "./app-icon.png"
config {
  locales { «defaultLocale»: "hi" }
  app { name: "Shop", icon: appIcon, «theme_color»: "#1a1a1a" }
  contentPolicy { a: Allow { «connectSrc»: ["https://a.example"] } }
  destinations { tracing: Destination { url: "https://otlp.example" } }
  observability { «exporter»: tracing }
}
! G001 `locales` has no setting `defaultLocale`
! In Laros it's `default`, like `locales { default: "hi" }`.
! G001 `app` has no setting `theme_color`
! In Laros it's `themeColor`, like `app { name: "Asha's Shop", icon: appIcon, themeColor: "#1a1a1a" }`.
! G001 `Allow` has no setting `connectSrc`
! In Laros it's `connections`, like `contentPolicy { stripe: Allow { connections: ["https://api.stripe.com"] } }`.
! G001 `observability` has no setting `exporter`
! In Laros it's `export`, like `observability { export: tracing }`.
"##,
    );
}

#[test]
fn a_setting_in_the_wrong_block_is_told_its_own() {
    assert_files(
        r##"
== settings of a block beside the blocks
config {
  «keptPages»: 5
  «login»: "/login"
  «plugins»: []
  «logLevel»: Warn
  «default»: "hi"
}
! G002 `keptPages` belongs in `navigation`
! Write it like `navigation { keptPages: 5 }`.
! G002 `login` belongs in `auth`
! Write it like `auth { login: "/login" }`.
! G002 `plugins` belongs in `vite`
! Write it like `vite { plugins: [tailwindcss()] }`.
! G002 `logLevel` belongs in `observability`
! Write it like `observability { logLevel: Warn }`.
! G002 `default` belongs in `locales`
! Write it like `locales { default: "hi" }`.

== settings of a call, and of more than one place
config {
  «port»: 3000
  «plan»: Pro
  «packages»: ["drizzle-orm"]
}
! G002 `port` belongs in `Node`
! Write it like `target: Node(port: 3000)`.
! G002 `plan` belongs in `Vercel`
! Write it like `target: Vercel(plan: Hobby)`.
! G002 `packages` belongs in `db`, `Destination` or `Allow`
! Write it like `db { packages: ["drizzle-orm"] }`.

== settings in a block, a call and a record that aren't theirs
config {
  auth { «publicUrl»: "https://todos.example" }
  offline { «env» { string siteUrl } }
  target: Vercel(plan: Pro, «port»: 3000)
  destinations { a: Destination { url: "https://a.example", «images»: ["https://a.example"] } }
}
! G002 `publicUrl` belongs in `config`
! Write it like `publicUrl: "https://todos.example"`.
! G002 `env` belongs in `config`
! Write it like `env { string databaseUrl }`.
! G002 `port` belongs in `Node`
! Write it like `target: Node(port: 3000)`.
! G002 `images` belongs in `Allow`
! Write it like `contentPolicy { tiles: Allow { images: ["https://tile.openstreetmap.org"] } }`.
"##,
    );
}

/// The names in these blocks are the app's own.
#[test]
fn a_name_of_your_own_may_be_the_name_of_a_setting_or_of_another_tools() {
    assert_files(
        r##"
== in every block that takes names of your own
config {
  destinations {
    port: Destination { url: "https://a.example", packages: ["a"] }
    images: Destination { url: "https://b.example" }
    breaker: Destination { url: "https://c.example" }
  }
  contentPolicy { navigation: Allow { packages: ["leaflet"], wasm: true } }
  packagePlaces { "target": [Server], "fonts": [Browser] }
  redirects { "/port": "/ports"; "/fonts": "/type" }
  db { packages: ["login"], databases: { "login": "our own" } }
  env { string siteUrl; number port; string versioning; string keptPage }
}
"##,
    );
}

/// The value of a setting that isn't one can't be right or wrong, and a name where an address goes is wrong
/// whether it's declared or not.
#[test]
fn a_mistake_hides_the_errors_behind_it_but_none_beside_it() {
    assert_files(
        r##"
== names that are declared nowhere, of which only the last could have been a value
import tailwindcss from "@tailwindcss/vite"
config {
  «siteUrl»: address
  «port»: serverPort
  «versioning» { window: later }
  publicUrl: «address»
  vite { plugins: [«tailwindcs»()] }
}
! G001 `config` has no setting `siteUrl`
! In Laros it's `publicUrl`, like `publicUrl: "https://todos.example"`.
! G002 `port` belongs in `Node`
! Write it like `target: Node(port: 3000)`.
! G004 `versioning` ships later
! Leave it out for now.
! G003 `publicUrl` takes an `https://` address with no path
! Write it like `publicUrl: "https://todos.example"`.
! F007 `tailwindcs` isn't declared
! Check the spelling, or declare or import it. Did you mean `tailwindcss`?
"##,
    );
}

#[test]
fn a_setting_of_a_later_version_says_so() {
    assert_files(
        r##"
== settings and a field
config {
  «versioning» { window: 24h, revoked: [] }
  «fonts» { Inter: [400, 700] }
  «production» { navigation { keptPages: 50 } }
  «development» { }
  navigation { «viewTransitions»: true }
  locales {
    default: "en"
    «supported»: ["hi"]
    «missing»: BuildWarns
  }
  destinations {
    a: Destination {
      url: "https://a.example"
      «breaker»: Breaker { failures: 5, cooldown: 30s }
    }
  }
}
! G004 `versioning` ships later
! Leave it out for now.
! G004 `fonts` ships later
! Leave it out for now.
! G004 `production` ships later
! Leave it out for now.
! G004 `development` ships later
! Leave it out for now.
! G004 `viewTransitions` ships later
! Leave it out for now.
! G004 `supported` ships later
! Leave it out for now.
! G004 `missing` ships later
! Leave it out for now.
! G004 `breaker` ships later
! Leave it out for now.
"##,
    );
}

/// "For a host that runs Node 26 or later, the error suggests `Custom`. For a host with a runtime of its
/// own, like Cloudflare, it says that host waits for its target" (API reference → 18.1 Targets).
#[test]
fn a_later_host_is_told_what_to_use_until_then() {
    let case = |target: &str, name: &str, fix: &str| {
        format!(
            "== {target}\nconfig {{\n  target: {target}\n}}\n! G004 `{name}` ships later\n! {fix}\n\n"
        )
    };
    let custom = "Use `Custom(…)` for now, on a host that runs Node 26 or later.";
    let mut cases = String::new();
    cases += &case("«Netlify»", "Netlify", custom);
    cases += &case("«AWS»", "AWS", custom);
    cases += &case("«Netlify»(edge: true)", "Netlify", custom);
    for name in ["Cloudflare", "Bun", "Deno"] {
        let waits = format!(
            "Choose another target for now. `Custom(…)` needs Node 26, and `{name}` has a runtime of \
             its own."
        );
        cases += &case(&format!("«{name}»"), name, &waits);
    }
    assert_files(&cases);
}

#[test]
fn a_block_or_a_call_without_what_it_needs_names_all_of_it() {
    assert_files(
        r##"
== blocks and a record
import appIcon from "./app-icon.png"
config {
  «app» { shortName: "Shop" }
  «push» { publicKey: env.pushKey }
  destinations { rates: «Destination» { timeout: 5s } }
  env { public string pushKey }
}
! G007 `app` needs `name` and `icon`
! Write it like `app { name: "Asha's Shop", icon: appIcon }`.
! G007 `push` needs `contact` and `privateKey`
! Write it like `push { contact: "mailto:ops@shop.example", publicKey: env.pushPublicKey, privateKey: env.pushPrivateKey }`.
! G007 `Destination` needs `url`
! Write it like `destinations { stripe: Destination { url: "https://api.stripe.com" } }`.

== a target with no plan
config {
  target: «Vercel»
}
! G007 `Vercel` needs `plan`
! Write it like `target: Vercel(plan: Hobby)`.

== a target of your own
config {
  target: «Custom»(preset: "bun", instances: 1, proxies: 1, cdn: «Cdn», stream: true)
}
! G007 `Custom` needs `timeLimit`, `requestBody`, `nodeApis` and `scheduledJobs`
! Write it like `target: Custom(preset: "./my-host", instances: Many, cdn: Cdn(purgeByTag: true), stream: true, timeLimit: 60s, requestBody: 10MB, nodeApis: true, scheduledJobs: false)`.
! G007 `Cdn` needs `purgeByTag`
! Write it like `target: Custom(preset: "./my-host", instances: Many, cdn: Cdn(purgeByTag: true), stream: true, timeLimit: 60s, requestBody: 10MB, nodeApis: true, scheduledJobs: false)`.

== stores and credentials
config {
  storage: «Redis»
  coordination: «Redis»()
  destinations {
    a: Destination { url: "https://a.example", credentials: «Bearer»() }
    b: Destination { url: "https://b.example", credentials: «Header»(value: env.key) }
    c: Destination { url: "https://c.example", credentials: «Basic»(user: env.key) }
  }
  env { @masked string key }
}
! G007 `Redis` needs `url`
! Write it like `storage: Redis(env.cacheRedisUrl)`.
! G007 `Redis` needs `url`
! Write it like `storage: Redis(env.cacheRedisUrl)`.
! G007 `Bearer` needs `value`
! Write it like `destinations { rates: Destination { url: "https://api.rates.example", credentials: Bearer(env.ratesKey) } }`.
! G007 `Header` needs `name`
! Write it like `destinations { rates: Destination { url: "https://api.rates.example", credentials: Header(name: "X-Api-Key", value: env.ratesKey) } }`.
! G007 `Basic` needs `password`
! Write it like `destinations { rates: Destination { url: "https://api.rates.example", credentials: Basic(user: env.ratesUser, password: env.ratesPassword) } }`.

== what needs nothing
config {
  target: Node()
  locales { }
  db { }
  offline { }
  observability { }
  contentPolicy { a: Allow { } }
  runtimeText { }
}
"##,
    );
}

#[test]
fn a_call_whose_settings_have_no_names_is_told_to_name_them() {
    assert_files(
        r##"
== one value
config {
  target: Node(«3000»)
  storage: Memory(«64MB»)
}
! G003 `Node` takes its settings by name
! Write it like `target: Node(instances: 3)`.
! G003 `Memory` takes its settings by name
! Write it like `storage: Memory(limit: 128MB)`.

== a plan, which isn't missing too
config {
  target: Vercel(«Pro»)
}
! G003 `Vercel` takes its settings by name
! Write it like `target: Vercel(plan: Hobby)`.
"##,
    );
}

#[test]
fn a_block_written_as_a_value_and_a_value_written_as_a_block_are_told_which_they_are() {
    assert_files(
        r##"
== a colon before a block
config {
  navigation: «{ keptPages: 3 }»
  redirects: «{ "/old": "/new" }»
}
! G003 `navigation` takes a block, with no `:`
! Write it like `navigation { keptPages: 5 }`. [writes  over 21..22]
! G003 `redirects` takes a block, with no `:`
! Write it like `redirects { "/old-blog/[slug]": "/blog/[slug]" }`. [writes  over 51..52]

== the one value of a block for the block
config {
  offline: «true»
  auth: «"/login"»
  locales: «["en", "hi"]»
  db: «["drizzle-orm"]»
}
! G003 `offline` takes a block, with no `:`
! Write it like `offline { enabled: true, fallback: "/offline" }`.
! G003 `auth` takes a block, with no `:`
! Write it like `auth { login: "/login" }`.
! G003 `locales` takes a block, with no `:`
! Write it like `locales { default: "en" }`.
! G003 `db` takes a block, with no `:`
! Write it like `db { packages: ["drizzle-orm"] }`.

== a block for a value
config {
  «publicUrl» { production: "https://todos.example" }
  «serverFiles» { drizzle: true }
  navigation { «keptPages» { max: 5 } }
}
! G003 `publicUrl` takes an `https://` address with no path
! Write it like `publicUrl: "https://todos.example"`.
! G003 `serverFiles` takes a list of paths in the project, each in quotes
! Write it like `serverFiles: ["drizzle"]`.
! G003 `keptPages` takes a whole number from 0 to 10
! Write it like `navigation { keptPages: 5 }`.

== a block for a record, and a field where its name goes
config {
  destinations { «stripe» { url: "https://api.stripe.com" } }
  contentPolicy { images: «["https://a.example"]» }
}
! G003 `stripe` takes a `Destination { … }`
! Write it like `destinations { stripe: Destination { url: "https://api.stripe.com" } }`.
! G003 `images` takes an `Allow { … }`
! Write it like `contentPolicy { tiles: Allow { images: ["https://tile.openstreetmap.org"] } }`.
"##,
    );
}

#[test]
fn an_equals_sign_after_a_setting_is_told_to_be_a_colon() {
    assert_files(
        r##"
== before a value, at every depth
config {
  publicUrl «=» "https://todos.example"
  auth { login «=» "/login" }
  target: Node(port «=» 3000)
}
! S173 a setting takes `:`, not `=`
! Write `:`. [writes :]
! S173 a setting takes `:`, not `=`
! Write `:`. [writes :]
! S173 a named argument takes `:`, not `=`
! Write port: 3000.

== before a block
config {
  navigation «=» { keptPages: 3 }
}
! S173 a setting takes `:`, not `=`
! Write a block's `{` right after its name, and `:` before any other value.

== before the default of a variable, where it's right
config {
  env { LogLevel level = Info; number? retries = null }
}
"##,
    );
}
