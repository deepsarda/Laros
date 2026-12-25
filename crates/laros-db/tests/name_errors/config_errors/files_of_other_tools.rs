//! Whole config files as somebody writes them who forgot how Laros's looks: another tool's file
//! under Laros's name, the settings with no block around them, and a `config` block filled in from
//! memory. One mistake is one error.

use super::{assert_files, assert_files_at};

/// The error at the first word of a file that isn't a `config` block.
const NO_BLOCK: &str = "\n! S190 settings in `app.config.lr` stand in one `config { … }` block\n\
                        ! Write them like `config { target: Node() }`.\n";

/// Asserts that each of `files` has that one error.
#[track_caller]
fn assert_no_block(files: &str) {
    let with_the_error = files
        .trim_start()
        .split("\n== ")
        .map(|file| format!("{}{NO_BLOCK}", file.trim_end()));
    assert_files(&with_the_error.collect::<Vec<_>>().join("\n== "));
}

#[test]
fn a_file_of_another_tool_is_one_error_however_much_it_holds() {
    assert_no_block(
        r##"
== Next.js
«const» nextConfig = {
  reactStrictMode: true, // finds what isn't pure
  /* Next's own */
  env: { greeting: 'hello', path: `/${process.env.BASE}/`, pattern: /^[a-z"]+$/i },
  images: { domains: ["a.example"] },
  async redirects() {
    return [{ source: "/old", destination: "/new", permanent: true }]
  },
}

module.exports = nextConfig

== Next.js in TypeScript
import { withAnalyzer } from "@next/bundle-analyzer"

«const» nextConfig: NextConfig = {
  output: "standalone",
  experimental: { ppr: true },
}

export default withAnalyzer(nextConfig)

== Vite
import { defineConfig } from "vite"
import react from "@vitejs/plugin-react"

«export» default defineConfig({
  plugins: [react()],
  server: { port: 3000 },
})

== Vite, as a function
import { defineConfig, loadEnv } from "vite"

«export» default defineConfig(({ mode }) => {
  const env = loadEnv(mode, process.cwd(), "")
  if (mode === "development") {
    return { base: "/" }
  }
  return { base: env.BASE }
})

== Nuxt
«export» default defineNuxtConfig({
  runtimeConfig: { public: { apiBase: process.env.API_BASE ?? "/api" } },
})

== Astro
import { defineConfig } from "astro/config"
«export» default defineConfig({ site: "https://a.example", output: "server" })

== CommonJS
«module».exports = {
  port: process.env.PORT || 3000,
  site: "https://a.example",
}

== tsconfig.json
«{»
  "compilerOptions": { "strict": true, "paths": { "~/*": ["./*"] } },
  "include": ["**/*.lr"]
}

== a .env file
# «The» database, and the address
DATABASE_URL=file:local.db
PUBLIC_URL=http://localhost:3000
STRIPE_KEY="sk_test_1"

== TOML
«[»build]
command = "npm run build"
publish = "dist"

== TOML with settings first
«name» = "shop"

# The port that isn't the default
[server]
port = 3000

== YAML
«target»: node
# What it reads
env:
  - DATABASE_URL
  - STRIPE_KEY
"##,
    );
}

/// What stands above another tool's file is that file's too. Above a block that is right, a comment is
/// the one mistake.
#[test]
fn a_comment_of_another_language_is_an_error_of_its_own_only_beside_a_right_block() {
    assert_files(
        r##"
== Next.js
/** @type {import('next').NextConfig} */
«const» nextConfig = { reactStrictMode: true }
! S190 settings in `app.config.lr` stand in one `config { … }` block
! Write them like `config { target: Node() }`.

== above a block that is right
«// The shop's settings»
config { publicUrl: "https://todos.example" }
! S003 `//` doesn't start a comment. A comment is written <!-- -->, in code, markup and styles alike
! Put the text between <!-- and -->. `laros fix` does this. [writes <!-- The shop's settings -->]

== a `#` below a block that is right
config { publicUrl: "https://todos.example" }
# «more» settings to come
! S190 settings in `app.config.lr` stand in one `config { … }` block
! Write them like `config { target: Node() }`.
"##,
    );
}

#[test]
fn the_right_settings_without_their_block_are_one_error() {
    assert_no_block(
        r##"
== with colons
«target»: Vercel(plan: Pro)
publicUrl: "https://todos.example"
navigation { keptPages: 5 }

== with commas
«publicUrl»: "https://todos.example",
serverFiles: ["drizzle"],

== a block for each
«env» {
  @masked string stripeKey
}

db { packages: ["postgres"] }

== beside a block that is right
config { publicUrl: "https://todos.example" }

«navigation» { keptPages: 5 }
offline { enabled: true, fallback: "/offline" }

== in an object that is exported
«export» default {
  target: Static,
  publicUrl: "https://todos.example",
}

== in a constant
«const» config = {
  publicUrl: "https://todos.example",
}

export default config
"##,
    );
}

#[test]
fn a_block_whose_first_line_has_another_shape_is_one_error() {
    assert_no_block(
        r##"
== with an equals sign
«config» = {
  publicUrl: "https://todos.example"
}

== with a colon
«config»: {
  publicUrl: "https://todos.example"
}

== as a call
«config»({
  publicUrl: "https://todos.example",
})

== with an uppercase letter
«Config» {
  publicUrl: "https://todos.example"
}

== with a name of its own
«settings» {
  publicUrl: "https://todos.example"
}
"##,
    );
}

/// The settings of the block are still checked, and what's declared beside it is known in it.
#[test]
fn a_declaration_beside_the_block_is_one_error_and_its_use_is_none() {
    assert_files(
        r##"
== a constant in TypeScript's words
«const» host = "https://todos.example"
config {
  publicUrl: host
  navigation { «keptPage»: 5 }
}
! S190 settings in `app.config.lr` stand in one `config { … }` block
! Write them like `config { target: Node() }`.
! G001 `navigation` has no setting `keptPage`
! Did you mean `keptPages`? [writes keptPages]

== Laros's own declarations, of which the first is told
«string» host = "https://todos.example"
function string address() { return host }
config { publicUrl: "https://todos.example" }
! S190 settings in `app.config.lr` stand in one `config { … }` block
! Write them like `config { target: Node() }`.

== a second block
config { publicUrl: "https://todos.example" }
«config» { navigation { keptPages: 5 } }
! S190 settings in `app.config.lr` stand in one `config { … }` block
! Put its settings in the first one.
"##,
    );
}

#[test]
fn imports_comments_and_tests_may_stand_beside_the_block() {
    assert_files(
        r##"
== around it
import appIcon from "./app-icon.png"
import tailwindcss from "@tailwindcss/vite"

<!-- Asha's shop -->
config {
  <!-- What the phone shows -->
  app { name: "Shop", icon: appIcon }
  vite { plugins: [tailwindcss()] }
}

test "adds up" {
  assert 1 + 1 == 2
}

== an empty block
config { }
"##,
    );
}

#[test]
fn a_config_block_filled_in_from_memory_has_one_error_for_each_mistake() {
    assert_files(
        r##"
== as an object of JavaScript, with a comma after each setting
config {
  target: «"vercel"»,
  «siteUrl»: "https://todos.example",
  «port»: 3000,
  «plugins»: [],
}
! G003 `target` takes `Node(…)`, `Vercel(…)`, `Static` or `Custom(…)`
! Write it like `target: Vercel(plan: Hobby)`.
! G001 `config` has no setting `siteUrl`
! In Laros it's `publicUrl`, like `publicUrl: "https://todos.example"`.
! G002 `port` belongs in `Node`
! Write it like `target: Node(port: 3000)`.
! G002 `plugins` belongs in `vite`
! Write it like `vite { plugins: [tailwindcss()] }`.

== a colon before every block, `env` too
config {
  «env»: {
    string databaseUrl
  }
  db: «{ packages: ["postgres"] }»
  locales: «{ default: "hi" }»
}
! G003 `env` takes a block, with no `:`
! Write it like `env { string databaseUrl }`. [writes  over 14..15]
! G003 `db` takes a block, with no `:`
! Write it like `db { packages: ["drizzle-orm"] }`. [writes  over 49..50]
! G003 `locales` takes a block, with no `:`
! Write it like `locales { default: "en" }`. [writes  over 87..88]

== names nearly right, and what other tools call them
config {
  «enviroment» { string databaseUrl }
  «database» { packages: ["postgres"] }
  «redirect» { "/old": "/new" }
  «publicurl»: "https://todos.example"
}
! G001 `config` has no setting `enviroment`
! In Laros it's `env`, like `env { string databaseUrl }`.
! G001 `config` has no setting `database`
! In Laros it's `db`, like `db { packages: ["drizzle-orm"] }`.
! G001 `config` has no setting `redirect`
! In Laros it's `redirects`, like `redirects { "/old-blog/[slug]": "/blog/[slug]" }`.
! G001 `config` has no setting `publicurl`
! Did you mean `publicUrl`? [writes publicUrl]

== keys written into the file
config {
  cookies { passphrases: [«"correct horse battery staple, twice over"»] }
  destinations {
    stripe: Destination { url: "https://api.stripe.com", credentials: Bearer(«"sk_live_1"») }
  }
}
! G003 `passphrases` takes a list of `@masked string` variables from `env`
! Write it like `cookies { passphrases: [env.cookiePassphrase] }`.
! G003 `Bearer` takes a `@masked string` variable from `env`
! Write it like `destinations { rates: Destination { url: "https://api.rates.example", credentials: Bearer(env.ratesKey) } }`.

== variables read as in Node
config {
  publicUrl: «process.env.PUBLIC_URL»
  target: Node(port: «process.env.PORT»)
}
! G003 `publicUrl` takes an `https://` address with no path
! Write it like `publicUrl: "https://todos.example"`.
! G003 `port` takes a whole number from 1 to 65535
! Write it like `target: Node(port: 3000)`.

== nothing closes a block, and nothing the file
config «{»
  navigation «{»
    keptPages: 5
! S021 this `{` is never closed
! Close it with `}`.
! S021 this `{` is never closed
! Close it with `}`.
"##,
    );
}

/// The one other file that holds one block, its design tokens. Themes may stand beside it.
#[test]
fn the_tokens_file_of_another_tool_is_one_error_too() {
    let not_tokens = "! S190 design tokens in `tokens.lr` stand in one `tokens { … }` block\n\
                      ! Write them like `tokens { color { brand: \"#0a7\" } }`.\n";
    let files = r##"
== the groups with no block
«color» { brand: "#0a7" }
space { small: 4px }

== CSS
«:»root {
  --brand: #0a7;
  --small: 4px;
}

== a constant of TypeScript
«export» const colors = { brand: "#0a7", text: { light: "#fff" } }

== Tailwind
«module».exports = {
  theme: { extend: { colors: { brand: "#0a7" } } },
}

== JSON
«{»
  "color": { "brand": { "$value": "#0a7", "$type": "color" } }
}
"##;
    let with_the_error = files
        .trim_start()
        .split("\n== ")
        .map(|file| format!("{}\n{not_tokens}", file.trim_end()));
    let with_the_error: Vec<String> = with_the_error.collect();
    assert_files_at("tokens.lr", &with_the_error.join("\n== "));
    assert_files_at(
        "tokens.lr",
        r##"
== a second block
tokens { color { brand: "#0a7" } }
«tokens» { space { small: 4px } }
! S190 design tokens in `tokens.lr` stand in one `tokens { … }` block
! Put its tokens in the first one.

== a constant of Laros beside the block
string «brand» = "#0a7"
tokens { color { brand: "#0a7" } }
! F057 `tokens.lr` only holds your tokens and themes
! Move `brand` to another file, for example `lib/words.lr`, and import it where you need it.

== what may stand beside it
<!-- Asha's shop -->
tokens { color { brand: "#0a7"; text: "#111" } }

theme Dark { color { text: "#eee" } }

test "adds up" {
  assert 1 + 1 == 2
}
"##,
    );
}
