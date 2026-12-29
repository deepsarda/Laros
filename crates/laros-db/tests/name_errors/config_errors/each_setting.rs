//! The settings of `config` with the values that each takes and doesn't: the "Valid values" of every row
//! of API reference → 17, 15.2, 15.5, 15.6 and 18.1. [`super::values`] tries them.

/// Each setting, with a `§` where its value goes. Then a line each:
///
/// - `right`: values it takes. When none of them is a variable, `env.…` is an error there.
/// - `wrong`: values it doesn't take, one error each: at the value, or at the part marked `«…»`.
///   After `=>`, what `laros fix` writes: the value without its quotes.
/// - `code`: what has to be worked out first, so it's wrong as a whole.
/// - `secret`, `public` and `picture`: the same, for texts whose error has a text of its own.
/// - `takes`: what the error says of it, and `like`, the example it shows.
/// - `env`: the setting takes no variable, and what `env.…` is told there is tried in the file it names.
pub(super) const SETTINGS: &str = r##"
target: §
  right Node() | Node(instances: 3, proxies: 1, port: 8080) | Static | Vercel(plan: Pro)
  wrong "vercel" | "node" | true | vercel(plan: Pro) | Vercell(plan: Pro) | Memory | Docker("shop") | Static(«true»)
  takes `Node(…)`, `Vercel(…)`, `Static` or `Custom(…)`
  like target: Vercel(plan: Hobby)

target: Vercel(plan: §)
  right Hobby | Pro | Enterprise | VercelPlan.Pro
  wrong "pro" | Free | pro | 1
  wrong "Hobby" => Hobby
  takes `Hobby`, `Pro` or `Enterprise`
  like target: Vercel(plan: Hobby)

target: Node(instances: §)
  right 1 | 40
  wrong 0 | -1 | 1.5 | Many
  wrong "3" => 3
  takes a whole number, 1 or more
  like target: Node(instances: 3)

target: Node(proxies: §)
  right 0 | 2 | "Fly-Client-IP"
  wrong -1 | 0.5 | true
  takes a whole number, 0 or more, or text in quotes
  like target: Node(proxies: 1)

target: Node(port: §)
  right 1 | 3000 | 65535 | env.serverPort
  wrong 0 | 65536 | -3000 | 3000.5 | null
  code 3000 + 1 | parseInt("3000")
  wrong "3000" => 3000
  takes a whole number from 1 to 65535
  like target: Node(port: 3000)

target: Custom(instances: 1, cdn: NoCdn, stream: true, timeLimit: null, requestBody: null, nodeApis: true, scheduledJobs: true, preset: §)
  right "./deploy/fly" | "node-server"
  wrong true | 5
  takes the name of a Nitro preset, or a path that starts with `./`, in quotes
  like CUSTOM

target: Custom(preset: "bun", cdn: NoCdn, stream: true, timeLimit: null, requestBody: null, nodeApis: true, scheduledJobs: true, instances: §)
  right 1 | 2 | Many
  wrong 0 | "many" | Several
  takes a whole number, 1 or more, or `Many`
  like CUSTOM

target: Custom(preset: "bun", instances: 1, cdn: NoCdn, stream: true, timeLimit: null, requestBody: null, nodeApis: true, scheduledJobs: true, proxies: §)
  right 0 | 2 | "Fly-Client-IP"
  wrong -1 | 0.5 | true
  takes a whole number, 0 or more, or text in quotes
  like target: Custom(preset: "./my-host", instances: Many, proxies: 1, cdn: Cdn(purgeByTag: true), stream: true, timeLimit: 60s, requestBody: 10MB, nodeApis: true, scheduledJobs: false)

target: Custom(preset: "bun", instances: 1, stream: true, timeLimit: null, requestBody: null, nodeApis: true, scheduledJobs: true, cdn: §)
  right NoCdn | Cdn(purgeByTag: true) | Cdn(purgeByTag: false)
  wrong true | false | null | "cloudfront"
  takes `NoCdn` or `Cdn(…)`
  like CUSTOM

target: Custom(preset: "bun", instances: 1, cdn: NoCdn, timeLimit: null, requestBody: null, nodeApis: true, scheduledJobs: true, stream: §)
  right true | false
  wrong 1 | null
  wrong "true" => true
  takes `true` or `false`
  like CUSTOM

target: Custom(preset: "bun", instances: 1, cdn: NoCdn, stream: true, requestBody: null, nodeApis: true, scheduledJobs: true, timeLimit: §)
  right 30s | 15m | null
  wrong 30 | true | 5MB
  takes a length of time, `0s` or longer, or `null`
  like CUSTOM

target: Custom(preset: "bun", instances: 1, cdn: NoCdn, stream: true, timeLimit: null, nodeApis: true, scheduledJobs: true, requestBody: §)
  right 10MB | null
  wrong 10 | 10s
  takes a size with its unit, for example `64MB`, or `null`
  like CUSTOM

target: Custom(preset: "bun", instances: 1, cdn: NoCdn, stream: true, timeLimit: null, requestBody: null, scheduledJobs: true, nodeApis: §)
  right true | false
  wrong 1
  takes `true` or `false`
  like CUSTOM

target: Custom(preset: "bun", instances: 1, cdn: NoCdn, stream: true, timeLimit: null, requestBody: null, nodeApis: true, scheduledJobs: §)
  right true | false
  wrong 1
  takes `true` or `false`
  like CUSTOM

publicUrl: §
  right "https://todos.example" | "https://todos.example:8443" | "https://www.todos.co.uk" | "https://todos.example/" | "https://todos.example:8443/" | env.siteUrl
  wrong "todos.example" | "http://localhost:3000" | "https://" | "https://todos.example//" | "https://todos.example/app" | "https://todos.example/app/" | "https://todos.example?a=1" | "https://me@todos.example" | "https://todos example" | "/" | "" | 3000 | null
  code "https://todos.example" + "/shop" | "https://@{host}" | host | env.siteUrl ?? "https://todos.example"
  takes an address in quotes that starts with `https://` and has no path, or a `public` variable from `env`
  like publicUrl: "https://todos.example"

locales { default: § }
  right "en" | "hi" | "fil" | "en-IN" | "zh-Hant-TW" | "es-419"
  wrong "english" | "hindi" | "e" | "en_US" | "en-" | "" | 1 | English | ["en", "hi"]
  takes the short name of a language in quotes, for example `"en"` or `"en-US"`
  like locales { default: "hi" }

runtimeText { failed: § }
  right "Kuch gadbad ho gayi."
  wrong true | null | 5
  takes text in quotes
  like runtimeText { failed: "Something broke." }

runtimeText { reference: "a", notFound: "a", forbidden: "a", serverError: "a", formNotSent: "a", recoverNotice: "a", recover: "a", recovered: "a", conflict: "a", tooLong: "a", tooFew: "a", tooMany: "a", notAnEmail: "a", notAnId: "a", fileTooLarge: "a", wrongFileType: "a", filesTooLarge: "a", tooLarge: "a", notReadable: "a", required: "a", tooShort: § }
  right "Too short." | "Use at least @{min} letters." | plural(min, one: "Use at least @{min} letter.", other: "Use at least @{min} letters.")
  wrong 5 | null
  takes text in quotes, or `plural(…)`
  like runtimeText { tooShort: "Write more." }

runtimeText { tooShort: plural(§, zero: "a", one: "a", two: "a", few: "a", many: "a", other: "a") }
  right min
  env values_in_fixed_texts.rs
  like runtimeText { tooShort: plural(min, one: "Use at least @{min} letter.", other: "Use at least @{min} letters.") }

runtimeText { tooLong: plural(max, one: "At most @{max} letter.", other: §) }
  right "At most @{max} letters."
  wrong 5 | null
  takes text in quotes
  like runtimeText { tooShort: plural(min, one: "Use at least @{min} letter.", other: "Use at least @{min} letters.") }

app { icon: appIcon, name: § }
  right "Asha's Shop"
  wrong 5 | null
  takes text in quotes
  like app { name: "Asha's Shop", icon: appIcon }

app { name: "Shop", icon: appIcon, shortName: § }
  right "Shop" | "Twelve chars" | "बारह"
  wrong "Thirteen char" | 5
  takes a text of at most 12 characters, or `null`
  like app { name: "Asha's Shop", icon: appIcon, shortName: "Shop" }

app { name: "Shop", icon: appIcon, description: § }
  right "Handmade notebooks."
  wrong true
  takes text in quotes, or `null`
  like app { name: "Asha's Shop", icon: appIcon, description: "Fresh bread, every day." }

app { name: "Shop", icon: § }
  right appIcon
  wrong null
  picture "./app-icon.png" | "/app-icon.png"
  takes an imported image, like `import appIcon from "./app-icon.png"`
  like app { name: "Asha's Shop", icon: appIcon }

app { name: "Shop", icon: appIcon, maskableIcon: § }
  right appIcon
  picture "./app-icon.png"
  takes an imported image, like `import appIcon from "./app-icon.png"`, or `null`
  like app { name: "Asha's Shop", icon: appIcon, maskableIcon: roundIcon }

app { name: "Shop", icon: appIcon, themeColor: § }
  right "#1a1a1a" | "#fff" | "#1a1a1a80" | "tomato" | "rgb(26 26 26)" | "oklch(70% 0.1 200)"
  wrong "1a1a1a" | "#12345" | "" | true | Tomato
  takes a CSS color in quotes
  like app { name: "Asha's Shop", icon: appIcon, themeColor: "#1a1a1a" }

app { name: "Shop", icon: appIcon, backgroundColor: § }
  right "#ffffff"
  wrong "#ggg"
  takes a CSS color in quotes
  like app { name: "Asha's Shop", icon: appIcon, backgroundColor: "#ffffff" }

app { name: "Shop", icon: appIcon, display: § }
  right Standalone | MinimalUi | Browser
  wrong "standalone" | Fullscreen | standalone
  takes `Standalone`, `MinimalUi` or `Browser`
  like app { name: "Asha's Shop", icon: appIcon, display: MinimalUi }

app { name: "Shop", icon: appIcon, start: § }
  right "/" | "/todos"
  wrong "todos" | "https://todos.example" | "//todos.example" | "/\\todos.example" | ""
  takes a path of your app in quotes, and it has to start with `/`
  like app { name: "Asha's Shop", icon: appIcon, start: "/todos" }

push { publicKey: env.pushKey, privateKey: env.key, contact: § }
  right "mailto:ops@shop.example" | "https://shop.example/contact"
  wrong "ops@shop.example" | "http://shop.example" | "tel:+911" | null
  takes an email address that starts with `mailto:`, or a page that starts with `https://`, in quotes
  like push { contact: "mailto:ops@shop.example", publicKey: env.pushPublicKey, privateKey: env.pushPrivateKey }

push { contact: "mailto:ops@shop.example", privateKey: env.key, publicKey: § }
  right env.pushKey
  wrong null
  public "BPnJ2x"
  takes a variable from `env` that's declared as `public string`
  like push { contact: "mailto:ops@shop.example", publicKey: env.pushPublicKey, privateKey: env.pushPrivateKey }

push { contact: "mailto:ops@shop.example", publicKey: env.pushKey, privateKey: § }
  right env.key
  secret "BPnJ2x"
  takes a variable from `env` that's declared as `@masked string`
  like push { contact: "mailto:ops@shop.example", publicKey: env.pushPublicKey, privateKey: env.pushPrivateKey }

push { contact: "mailto:ops@shop.example", publicKey: env.pushKey, privateKey: env.key, services: § }
  right [] | ["https://push.example.org"] | ["https://*.push.example.org", "https://b.example"] | [env.apiHost]
  wrong "https://push.example.org" | env.apiHost | [«"push.example.org"»] | [«"https://push.example.org/send"»]
  takes a list of addresses, each with its `https://` and no path, in quotes or as a variable from `env`
  like push { contact: "mailto:ops@shop.example", publicKey: env.pushPublicKey, privateKey: env.pushPrivateKey, services: ["https://push.example.org"] }

db { packages: § }
  right [] | ["drizzle-orm"] | ["drizzle-orm", "@libsql/client"]
  wrong "drizzle-orm" | { "drizzle-orm": "1.0" } | ["drizzle-orm", «5»] | true
  takes a list of names in quotes
  like db { packages: ["drizzle-orm"] }

db { packages: ["postgres"], databases: § }
  right {} | { "postgres": "our own Postgres" }
  wrong ["postgres"] | "postgres" | { "postgres": "" } | { "postgres": true } | { postgres: "our own Postgres" }
  takes braces with a name and a reason in them, both in quotes
  like db { databases: { "pg": "our own server" } }

packagePlaces { "tiny-id": § }
  right [Server] | [Browser, Worker] | [Server, Browser, Worker]
  wrong Browser | [«"browser"»] | [Browser, «Edge»] | "both"
  takes a list with `Server`, `Browser` or `Worker` in it
  like packagePlaces { "tiny-id": [Browser, Worker] }

destinations { rates: § }
  right Destination { url: "https://rates.example" }
  wrong "https://rates.example" | { "url": "https://rates.example" } | Allow { wasm: true }
  takes the word `Destination` with braces after it
  like destinations { stripe: Destination { url: "https://api.stripe.com" } }

destinations { rates: Destination { url: § } }
  right "https://rates.example" | "https://rates.example:8443/v1" | "http://localhost:4010"
  wrong "rates.example" | "/v1" | "https://" | "https://rates.example?key=1" | "https://me:pw@rates.example" | "https://rates.example/#a" | null
  takes an address in quotes that starts with `https://` or the like. It can't have a `?` or a password in it
  like destinations { stripe: Destination { url: "https://api.stripe.com" } }

destinations { rates: Destination { url: "https://rates.example", credentials: § } }
  right Bearer(env.key) | Basic(user: env.key, password: env.key) | Header(name: "X-Key", value: env.key) | Query(name: "appid", value: env.key)
  wrong "sk_live_1" | Token(env.key) | bearer(env.key) | true
  takes `Bearer(…)`, `Basic(…)`, `Header(…)` or `Query(…)`
  like destinations { rates: Destination { url: "https://api.rates.example", credentials: Bearer(env.ratesKey) } }

destinations { rates: Destination { url: "https://rates.example", credentials: Bearer(§) } }
  right env.key
  secret "sk_live_1"
  takes a variable from `env` that's declared as `@masked string`
  like destinations { rates: Destination { url: "https://api.rates.example", credentials: Bearer(env.ratesKey) } }

destinations { rates: Destination { url: "https://rates.example", credentials: Basic(password: env.key, user: §) } }
  right env.key
  secret "asha"
  takes a variable from `env` that's declared as `@masked string`
  like destinations { rates: Destination { url: "https://api.rates.example", credentials: Basic(user: env.ratesUser, password: env.ratesPassword) } }

destinations { rates: Destination { url: "https://rates.example", credentials: Basic(user: env.key, password: §) } }
  right env.key
  secret "secret"
  takes a variable from `env` that's declared as `@masked string`
  like destinations { rates: Destination { url: "https://api.rates.example", credentials: Basic(user: env.ratesUser, password: env.ratesPassword) } }

destinations { rates: Destination { url: "https://rates.example", credentials: Header(value: env.key, name: §) } }
  right "X-Api-Key"
  wrong 5
  takes text in quotes
  like destinations { rates: Destination { url: "https://api.rates.example", credentials: Header(name: "X-Api-Key", value: env.ratesKey) } }

destinations { rates: Destination { url: "https://rates.example", credentials: Header(name: "X-Api-Key", value: §) } }
  right env.key
  secret "secret"
  takes a variable from `env` that's declared as `@masked string`
  like destinations { rates: Destination { url: "https://api.rates.example", credentials: Header(name: "X-Api-Key", value: env.ratesKey) } }

destinations { rates: Destination { url: "https://rates.example", credentials: Query(value: env.key, name: §) } }
  right "appid"
  wrong null
  takes text in quotes
  like destinations { maps: Destination { url: "https://api.maps.example", credentials: Query(name: "key", value: env.mapsKey) } }

destinations { rates: Destination { url: "https://rates.example", credentials: Query(name: "appid", value: §) } }
  right env.key
  secret "secret"
  takes a variable from `env` that's declared as `@masked string`
  like destinations { maps: Destination { url: "https://api.maps.example", credentials: Query(name: "key", value: env.mapsKey) } }

destinations { rates: Destination { url: "https://rates.example", timeout: § } }
  right 1s | 1000ms | 2m | null
  wrong 999ms | 0s | 5 | 5MB | "5s" | true
  takes a length of time, `1s` or longer, or `null`
  like destinations { rates: Destination { url: "https://api.rates.example", timeout: 5s } }

destinations { rates: Destination { url: "https://rates.example", packages: § } }
  right [] | ["stripe"]
  wrong "stripe"
  takes a list of names in quotes
  like destinations { stripe: Destination { url: "https://api.stripe.com", packages: ["stripe"] } }

destinations { rates: Destination { url: "https://rates.example", idempotencyHeader: § } }
  right "Idempotency-Key" | null
  wrong true
  takes text in quotes, or `null`
  like destinations { rates: Destination { url: "https://api.rates.example", idempotencyHeader: "Idempotency-Key" } }

storage: §
  right Memory | Memory(limit: 128MB) | Redis(env.key)
  wrong "redis" | "memory" | Postgres(env.key) | true | null
  takes `Memory(…)` or `Redis(…)`
  like storage: Redis(env.cacheRedisUrl)

storage: Memory(limit: §)
  right 64MB | 1GB
  wrong 64 | 64s | null | "64MB"
  takes a size with its unit, for example `64MB`
  like storage: Memory(limit: 128MB)

storage: Redis(§)
  right "redis://localhost:6379" | "rediss://cache.example:6380" | "redis://localhost" | "redis://localhost:6379/0" | "https://cache.example" | env.key
  wrong "localhost:6379" | "redis://:secret@localhost:6379" | "redis://user:secret@localhost:6379" | "redis://user@localhost"
  wrong "redis://" | "" | 6379 | null
  takes a `@masked string` from `env`, for example `env.cacheRedisUrl`. Only an address without a user name and a password can be written here, in quotes
  like storage: Redis(env.cacheRedisUrl)

coordination: §
  right Memory | Redis(env.key) | Redis("redis://localhost:6379")
  wrong "redis" | Static | Memory(«limit»: 64MB)
  takes `Memory` or `Redis(…)`
  like coordination: Redis(env.coordinationRedisUrl)

idempotency { retention: § }
  right 1h | 60m | 3600s | 24h | 7d
  wrong 59m | 0h | 24 | null | "24h"
  takes a length of time, `1h` or longer
  like idempotency { retention: 48h }

cookies { passphrases: § }
  right [env.key] | [env.key, env.key]
  wrong env.key | "secret"
  secret [«"correct horse battery staple, twice over"»] | [env.key, «"old"»]
  takes a list of variables from `env`, each one a `@masked string`
  like cookies { passphrases: [env.cookiePassphrase] }

auth { login: § }
  right "/login" | "/account/sign-in"
  wrong "login" | "" | true | null
  takes a path of your app in quotes, and it has to start with `/`
  like auth { login: "/login" }

redirects { "/old-blog/[slug]": § }
  right "/blog/[slug]" | "/" | "https://blog.example"
  wrong 5 | null | "blog" | "//blog.example"
  code if (true) "/a" else "/b" | address()
  takes a path that starts with `/`, or a whole address, in quotes
  like redirects { "/old-blog/[slug]": "/blog/[slug]" }

navigation { keptPages: § }
  right 0 | 3 | 10
  wrong 11 | -1 | 2.5 | null | false | 3s
  wrong "3" => 3
  takes a whole number from 0 to 10
  like navigation { keptPages: 5 }

offline { fallback: "/offline", enabled: § }
  right true | false
  wrong 1 | yes | null
  wrong "true" => true
  takes `true` or `false`
  like offline { enabled: true, fallback: "/offline" }

offline { enabled: true, fallback: § }
  right "/offline"
  wrong "offline" | "offline.html" | true
  takes a path of your app in quotes, and it has to start with `/`
  like offline { enabled: true, fallback: "/offline" }

contentPolicy { a: § }
  right Allow { wasm: true } | Allow { images: ["blob:"] }
  wrong ["https://a.example"] | "https://a.example" | Destination { url: "https://a.example" }
  takes the word `Allow` with braces after it
  like contentPolicy { tiles: Allow { images: ["https://tile.openstreetmap.org"] } }

contentPolicy { a: Allow { connections: § } }
  right [] | ["https://a.example"] | ["https://*.a.example:8443", "http://localhost:9000"] | ["wss://live.example"] | ["https://a.example", env.apiHost]
  wrong "https://a.example" | env.apiHost | [«"*"»] | [«"a.example"»] | [«"https://a.example/"»] | [«"https://a.example/v1"»] | [«"'unsafe-inline'"»] | [«"'unsafe-eval'"»] | [«"'self'"»] | [«"data:"»] | ["https://a.example", «5»]
  takes a list of addresses, each with its `https://` and no path, in quotes or as a variable from `env`
  like contentPolicy { stripe: Allow { connections: ["https://api.stripe.com"] } }

contentPolicy { a: Allow { frames: § } }
  right ["https://js.stripe.com", "https://*.js.stripe.com"] | [env.apiHost]
  wrong [«"js.stripe.com"»]
  takes a list of addresses, each with its `https://` and no path, in quotes or as a variable from `env`
  like contentPolicy { stripe: Allow { frames: ["https://js.stripe.com"] } }

contentPolicy { a: Allow { forms: § } }
  right ["https://secure.payments.example"] | [env.apiHost]
  wrong [«"https://secure.payments.example/pay"»]
  takes a list of addresses, each with its `https://` and no path, in quotes or as a variable from `env`
  like contentPolicy { pay: Allow { forms: ["https://secure.payments.example"] } }

contentPolicy { a: Allow { images: § } }
  right ["https://a.example", "data:", "blob:"] | ["data:", env.apiHost]
  wrong [«"*"»] | "blob:" | [«"a.example"»]
  takes a list of addresses, each with its `https://` and no path, in quotes or as a variable from `env`. `"data:"` and `"blob:"` work too
  like contentPolicy { tiles: Allow { images: ["https://tile.openstreetmap.org"] } }

contentPolicy { a: Allow { media: § } }
  right ["https://a.example", "data:", "blob:"] | ["data:", env.apiHost]
  wrong [«"blob"»]
  takes a list of addresses, each with its `https://` and no path, in quotes or as a variable from `env`. `"data:"` and `"blob:"` work too
  like contentPolicy { clips: Allow { media: ["blob:"] } }

contentPolicy { a: Allow { fonts: § } }
  right ["https://fonts.gstatic.com", "data:"] | [env.apiHost]
  wrong [«"blob:"»] | [«"Inter"»]
  takes a list of addresses, each with its `https://` and no path, in quotes or as a variable from `env`. `"data:"` works too
  like contentPolicy { type: Allow { fonts: ["https://fonts.gstatic.com"] } }

contentPolicy { a: Allow { styles: § } }
  right ["https://fonts.googleapis.com", "sha256-47DEQpj8HBSa+/TImW+5JCeuQeRkm5NMpJWZG3hSuFU="] | [env.apiHost]
  wrong [«"'unsafe-inline'"»] | [«"data:"»]
  takes a list of addresses, each with its `https://` and no path, in quotes or as a variable from `env`. `"sha256-…"` works too
  like contentPolicy { type: Allow { styles: ["https://fonts.googleapis.com"] } }

contentPolicy { a: Allow { wasm: § } }
  right true | false
  wrong 1
  takes `true` or `false`
  like contentPolicy { video: Allow { wasm: true } }

contentPolicy { a: Allow { wasm: true, packages: § } }
  right [] | ["@ffmpeg/ffmpeg"]
  wrong "@ffmpeg/ffmpeg"
  takes a list of names in quotes
  like contentPolicy { tiles: Allow { images: ["https://tile.openstreetmap.org"], packages: ["leaflet"] } }

budgets { labelCombinations: § }
  right 100 | 2000
  wrong 1.5 | -1 | null
  wrong "100" => 100
  takes a whole number, 0 or more
  like budgets { labelCombinations: 200 }

observability { sampling: § }
  right 0pct | 12.5pct | 100pct | env.share
  wrong 101pct | -1pct | 0.1 | 10 | "10%" | null | "10pct"
  takes a percentage from `0pct` to `100pct`
  like observability { sampling: 10pct }

observability { logLevel: § }
  right Debug | Info | Warn | Error | LogLevel.Warn | env.level
  wrong "info" | info | Warning | Trace | LogLevel.Trace | 2
  wrong "Warn" => Warn
  takes `Debug`, `Info`, `Warn` or `Error`
  like observability { logLevel: Warn }

observability { stripBelow: § }
  right Debug | Info | Warn | Error
  wrong "debug"
  takes `Debug`, `Info`, `Warn` or `Error`
  like observability { stripBelow: Debug }

destinations { tracing: Destination { url: "https://otlp.example" } }; observability { export: § }
  right tracing
  wrong otlp | "tracing" | "https://otlp.example" | true
  takes the name of one of your `destinations`
  like observability { export: tracing }

observability { reactionMetrics: § }
  right true | false
  wrong 0
  takes `true` or `false`
  like observability { reactionMetrics: false }

vite { plugins: § }
  right [] | [tailwindcss()] | [tailwindcss({ "optimize": true })] | [if (true) tailwindcss() else tailwindcss(1 + 1)] | tailwindcss()
  wrong "tailwindcss" | true
  takes a list of plugins
  like vite { plugins: [tailwindcss()] }

serverFiles: §
  right [] | ["drizzle"] | ["drizzle", "templates/mail"]
  wrong "drizzle" | [«"/etc/shop"»] | [«"../shared/templates"»] | [«"C:/shop/templates"»] | ["drizzle", «5»]
  takes a list of files or folders of your project, each in quotes
  like serverFiles: ["drizzle"]
"##;

/// The example of everything that `Custom` takes, `CUSTOM` in [`SETTINGS`].
pub(super) const CUSTOM: &str = r#"target: Custom(preset: "./my-host", instances: Many, cdn: Cdn(purgeByTag: true), stream: true, timeLimit: 60s, requestBody: 10MB, nodeApis: true, scheduledJobs: false)"#;
