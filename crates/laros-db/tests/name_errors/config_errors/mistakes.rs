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
! G001.near  block: config, name: publicURL, near: publicUrl [writes publicUrl]
! G001.near  block: config, name: servrFiles, near: serverFiles [writes serverFiles]
! G001.near  block: navigation, name: keptPage, near: keptPages [writes keptPages]
! G001.near  block: runtimeText, name: notfound, near: notFound [writes notFound]
! G001.near  block: Destination, name: timeOut, near: timeout [writes timeout]
! G001.near  block: Allow, name: image, near: images [writes images]
! G001.near  block: Node, name: instance, near: instances [writes instances]

== a name that is required
config {
  target: Vercel(«plna»: Pro)
}
! G001.near  block: Vercel, name: plna, near: plan [writes plan]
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
! G001.none-like-it-in-a-block  block: db, name: foo, names: `packages` and `databases`
! G001.none-like-it-in-a-block  block: db, name: if, names: `packages` and `databases`
! G001.only-one  block: auth, name: foo, only: login
! G001.none-like-it-in-a-block  block: Node, name: foo, names: `port`, `instances` and `proxies`
! G001.only-one  block: Memory, name: foo, only: limit
! G001.only-one  block: cookies, name: foo, only: passphrases
! G001.only-one  block: cookies, name: domain, only: passphrases
! G001.only-one  block: locales, name: routing, only: default

== a first argument that may go without its name, offered only where a call has nothing else
config {
  storage: Redis(«host»: "redis://localhost")
  coordination: Redis(url: env.key)
  runtimeText { tooShort: plural(min, «foo»: "a", other: "b") }
  env { @masked string key }
}
! G001.only-one  block: Redis, name: host, only: url
! G001.none-like-it-in-a-block  block: plural, name: foo, names: `zero`, `one`, `two`, `few`, `many` and `other`

== a setting of the calls that hold a password, and one that ships later, neither where it goes
config {
  db { «password»: "x" }
  navigation { «missing»: BuildWarns }
}
! G001.none-like-it-in-a-block  block: db, name: password, names: `packages` and `databases`
! G001.only-one  block: navigation, name: missing, only: keptPages

== `navigation`, whose later setting isn't offered
config {
  navigation { «foo»: 1 }
}
! G001.only-one  block: navigation, name: foo, only: keptPages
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
! G001.other-tools-name  example: publicUrl: "https://todos.example", name: siteUrl, ours: publicUrl
! G003.value  example: serverFiles: ["drizzle"], name: serverFiles, takes: a list of files or folders of your project, each in quotes
! G001.near  block: navigation, name: keptPage, near: keptPages [writes keptPages]

== `env`, which is no setting but a word of the block
config {
  «"env"» { string databaseUrl }
}
! G003.value  example: env { string databaseUrl }, name: env, takes: a block, with no quotes around its name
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
! G002.one-home  example: observability { export: tracing }, home: observability, name: export
! G002.one-home  example: runtimeText { notFound: "No such page." }, home: runtimeText, name: notFound
! S173.setting [writes :]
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
! G001.other-tools-name  example: publicUrl: "https://todos.example", name: siteUrl, ours: publicUrl
! G001.other-tools-name  example: publicUrl: "https://todos.example", name: metadataBase, ours: publicUrl
! G001.other-tools-name  example: locales { default: "en" }, name: i18n, ours: locales

== in a block of it
import appIcon from "./app-icon.png"
config {
  locales { «defaultLocale»: "hi" }
  app { name: "Shop", icon: appIcon, «theme_color»: "#1a1a1a" }
  contentPolicy { a: Allow { «connectSrc»: ["https://a.example"] } }
  destinations { tracing: Destination { url: "https://otlp.example" } }
  observability { «exporter»: tracing }
}
! G001.other-tools-name  example: locales { default: "hi" }, name: defaultLocale, ours: default
! G001.other-tools-name  example: app { name: "Asha's Shop", icon: appIcon, themeColor: "#1a1a1a" }, name: theme_color, ours: themeColor
! G001.other-tools-name  example: contentPolicy { stripe: Allow { connections: ["https://api.stripe.com"] } }, name: connectSrc, ours: connections
! G001.other-tools-name  example: observability { export: tracing }, name: exporter, ours: export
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
! G002.one-home  example: navigation { keptPages: 5 }, home: navigation, name: keptPages
! G002.one-home  example: auth { login: "/login" }, home: auth, name: login
! G002.one-home  example: vite { plugins: [tailwindcss()] }, home: vite, name: plugins
! G002.one-home  example: observability { logLevel: Warn }, home: observability, name: logLevel
! G002.one-home  example: locales { default: "hi" }, home: locales, name: default

== settings of a call, and of more than one place
config {
  «port»: 3000
  «plan»: Pro
  «packages»: ["drizzle-orm"]
}
! G002.one-home  example: target: Node(port: 3000), home: Node, name: port
! G002.one-home  example: target: Vercel(plan: Hobby), home: Vercel, name: plan
! G002.packages

== settings in a block, a call and a record that aren't theirs
config {
  auth { «publicUrl»: "https://todos.example" }
  offline { «env» { string siteUrl } }
  target: Vercel(plan: Pro, «port»: 3000)
  destinations { a: Destination { url: "https://a.example", «images»: ["https://a.example"] } }
}
! G002.one-home  example: publicUrl: "https://todos.example", home: config, name: publicUrl
! G002.env-block
! G002.one-home  example: target: Node(port: 3000), home: Node, name: port
! G002.one-home  example: contentPolicy { tiles: Allow { images: ["https://tile.openstreetmap.org"] } }, home: Allow, name: images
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
! G001.other-tools-name  example: publicUrl: "https://todos.example", name: siteUrl, ours: publicUrl
! G002.one-home  example: target: Node(port: 3000), home: Node, name: port
! G004.setting  name: versioning
! G003.value  example: publicUrl: "https://todos.example", name: publicUrl, takes: an address in quotes that starts with `https://` and has no path, or a `public` variable from `env`
! F007.near  name: tailwindcs, near: tailwindcss [writes tailwindcss] [changes what the code does]

== a name of another file, where that file isn't found
import { host } from «"~/lib/missing"»
config {
  publicUrl: host
  auth { login: "/" + host }
}
! F002.unknown  file: lib/missing.lr, found: ~/lib/missing
"##,
    );
}

/// The config makes nothing, so a name in it can only be imported.
#[test]
fn a_name_declared_nowhere_is_told_to_be_imported_where_an_import_can_go() {
    assert_files(
        r##"
== pictures, each the whole value of a setting
config {
  app {
    name: "Shop"
    icon: «appIcon»
    maskableIcon: «roundIcon»
  }
}
! F007.image  name: appIcon
! F007.image  name: roundIcon

== a plugin in a list, behind the name of its package
config {
  vite { plugins: [«tools».visualizer()] }
}
! F007.from-a-package  name: tools

== a plugin without its list
config {
  vite { plugins: «visualizer»() }
}
! F007.from-a-package  name: visualizer
"##,
    );
}

#[test]
fn a_name_that_is_nearly_right_or_is_to_come_from_env_is_not_told_to_be_imported() {
    assert_files(
        r##"
== a picture that is imported, and names where only a variable goes
import appIcon from "./app-icon.png"
config {
  app { name: "Shop", icon: «appIcn» }
  storage: Redis(«cacheRedisUrl»)
  cookies { passphrases: [«cookiePassphrase»] }
  destinations { rates: Destination { url: "https://rates.example", credentials: Bearer(«ratesKey») } }
}
! F007.near  name: appIcn, near: appIcon [writes appIcon] [changes what the code does]
! G003.value  example: storage: Redis(env.cacheRedisUrl), name: Redis, takes: a `@masked string` from `env`, for example `env.cacheRedisUrl`. Only an address without a user name and a password can be written here, in quotes
! G003.value  example: cookies { passphrases: [env.cookiePassphrase] }, name: passphrases, takes: a list of variables from `env`, each one a `@masked string`
! G003.value  example: destinations { rates: Destination { url: "https://api.rates.example", credentials: Bearer(env.ratesKey) } }, name: Bearer, takes: a variable from `env` that's declared as `@masked string`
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
! G004.setting  name: versioning
! G004.fonts
! G004.environments  name: production
! G004.environments  name: development
! G004.setting  name: viewTransitions
! G004.languages  name: supported
! G004.languages  name: missing
! G004.breaker

== variables inside of a block
config {
  «production» { env { string siteUrl } }
}
! G004.environments  name: production
"##,
    );
}

/// "For a host that runs Node 26 or later, the error suggests `Custom`. For a host with a runtime of its
/// own, like Cloudflare, it says that host waits for its target" (API reference → 18.1 Targets).
#[test]
fn a_later_host_is_told_what_to_use_until_then() {
    let case = |target: &str, name: &str, message: &str| {
        format!("== {target}\nconfig {{\n  target: {target}\n}}\n! {message}  name: {name}\n\n")
    };
    let on_node = "G004.target-on-node";
    let mut cases = String::new();
    cases += &case("«Netlify»", "Netlify", on_node);
    cases += &case("«AWS»", "AWS", on_node);
    cases += &case("«Netlify»(edge: true)", "Netlify", on_node);
    for name in ["Cloudflare", "Bun", "Deno"] {
        cases += &case(&format!("«{name}»"), name, "G004.target-of-its-own");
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
! G007  example: app { name: "Asha's Shop", icon: appIcon }, missing: `name` and `icon`, name: app
! G007  example: push { contact: "mailto:ops@shop.example", publicKey: env.pushPublicKey, privateKey: env.pushPrivateKey }, missing: `contact` and `privateKey`, name: push
! G007  example: destinations { stripe: Destination { url: "https://api.stripe.com" } }, missing: `url`, name: Destination

== a target with no plan
config {
  target: «Vercel»
}
! G007  example: target: Vercel(plan: Hobby), missing: `plan`, name: Vercel

== a target of your own
config {
  target: «Custom»(preset: "bun", instances: 1, proxies: 1, cdn: «Cdn», stream: true)
}
! G007  example: target: Custom(preset: "./my-host", instances: Many, cdn: Cdn(purgeByTag: true), stream: true, timeLimit: 60s, requestBody: 10MB, nodeApis: true, scheduledJobs: false), missing: `timeLimit`, `requestBody`, `nodeApis` and `scheduledJobs`, name: Custom
! G007  example: target: Custom(preset: "./my-host", instances: Many, cdn: Cdn(purgeByTag: true), stream: true, timeLimit: 60s, requestBody: 10MB, nodeApis: true, scheduledJobs: false), missing: `purgeByTag`, name: Cdn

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
! G007  example: storage: Redis(env.cacheRedisUrl), missing: `url`, name: Redis
! G007  example: storage: Redis(env.cacheRedisUrl), missing: `url`, name: Redis
! G007  example: destinations { rates: Destination { url: "https://api.rates.example", credentials: Bearer(env.ratesKey) } }, missing: `value`, name: Bearer
! G007  example: destinations { rates: Destination { url: "https://api.rates.example", credentials: Header(name: "X-Api-Key", value: env.ratesKey) } }, missing: `name`, name: Header
! G007  example: destinations { rates: Destination { url: "https://api.rates.example", credentials: Basic(user: env.ratesUser, password: env.ratesPassword) } }, missing: `password`, name: Basic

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
! G003.no-name  example: target: Node(port: 3000), name: Node
! G003.no-name  example: storage: Memory(limit: 128MB), name: Memory

== a plan, which isn't missing too
config {
  target: Vercel(«Pro»)
}
! G003.no-name  example: target: Vercel(plan: Hobby), name: Vercel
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
! G003.colon-before-a-block  example: navigation { keptPages: 5 }, name: navigation [writes  over 21..22]
! G003.colon-before-a-block  example: redirects { "/old-blog/[slug]": "/blog/[slug]" }, name: redirects [writes  over 51..52]

== the one value of a block for the block
config {
  offline: «true»
  auth: «"/login"»
  locales: «["en", "hi"]»
  db: «["drizzle-orm"]»
}
! G003.value-for-a-block  example: offline { enabled: true, fallback: "/offline" }, name: offline
! G003.value-for-a-block  example: auth { login: "/login" }, name: auth
! G003.value-for-a-block  example: locales { default: "en" }, name: locales
! G003.value-for-a-block  example: db { packages: ["drizzle-orm"] }, name: db

== a block for a value
config {
  «publicUrl» { production: "https://todos.example" }
  «serverFiles» { drizzle: true }
  navigation { «keptPages» { max: 5 } }
}
! G003.value  example: publicUrl: "https://todos.example", name: publicUrl, takes: an address in quotes that starts with `https://` and has no path, or a `public` variable from `env`
! G003.value  example: serverFiles: ["drizzle"], name: serverFiles, takes: a list of files or folders of your project, each in quotes
! G003.value  example: navigation { keptPages: 5 }, name: keptPages, takes: a whole number from 0 to 10

== a block for a record, and a field where its name goes
config {
  destinations { «stripe» { url: "https://api.stripe.com" } }
  contentPolicy { images: «["https://a.example"]» }
}
! G003.value  example: destinations { stripe: Destination { url: "https://api.stripe.com" } }, name: stripe, takes: the word `Destination` with braces after it
! G003.value  example: contentPolicy { tiles: Allow { images: ["https://tile.openstreetmap.org"] } }, name: images, takes: the word `Allow` with braces after it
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
! S173.setting [writes :]
! S173.setting [writes :]
! S173.field  kind: named value [writes :]

== before a block
config {
  navigation «=» { keptPages: 3 }
}
! S173.setting-with-a-block  name: navigation [writes  over 21..23]

== before the default of a variable, where it's right
config {
  env { LogLevel level = Info; number? retries = null }
}
"##,
    );
}
