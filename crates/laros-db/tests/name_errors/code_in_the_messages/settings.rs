//! What the errors of `app.config.lr` say to write, and that of `tokens.lr` (`docs/errors.md` → The
//! config file). The example of each setting has a test of its own, `doc_examples/settings.rs`.

use laros_diagnostics::Code;

use super::Piece::{Theirs, Write};
use super::{FILE, Place, Row, row};

pub(super) const CONFIG: Place = ("app.config.lr", "§\n");
pub(super) const IN_CONFIG: Place = ("app.config.lr", "config {\n  §\n}\n");
const IN_PLUGINS: Place = (
    "app.config.lr",
    "import tailwindcss from \"@tailwindcss/vite\"\nconfig {\n  §\n}\n",
);
const TOKENS: Place = ("tokens.lr", "§\n");

const WITH_AN_ICON: Place = (
    "app.config.lr",
    "import appIcon from \"./app-icon.png\"\nconfig {\n  §\n}\n",
);
pub(super) const SERVER: Place = ("lib/a.server.lr", "§\n");

/// A host of your own, whole.
const CUSTOM: &str = "target: Custom(preset: \"bun\", instances: Many, proxies: 1, cdn: NoCdn, \
                      stream: true, timeLimit: null, requestBody: null, nodeApis: true, \
                      scheduledJobs: true)";

pub(super) const ROWS: &[Row] = &[
    row(
        Code::S190,
        CONFIG,
        "target = \"node\"",
        &[
            Theirs("config"),
            Write(
                "config { target: Node(port: 3000) }",
                CONFIG,
                "config { target: Node(port: 3000) }",
            ),
        ],
    ),
    row(Code::S190, CONFIG, "config { }\nconfig { }", &[]),
    row(
        Code::S190,
        TOKENS,
        "color { brand: \"#0a7\" }",
        &[
            Theirs("tokens"),
            Write(
                "tokens { color { brand: \"#0a7\" } }",
                TOKENS,
                "tokens { color { brand: \"#0a7\" } }",
            ),
        ],
    ),
    row(
        Code::S190,
        TOKENS,
        "tokens { }\ntokens { }",
        &[Write(
            "theme Dark { color { brand: \"#0fa\" } }",
            TOKENS,
            "tokens { color { brand: \"#0a7\" } }\ntheme Dark { color { brand: \"#0fa\" } }",
        )],
    ),
    row(
        Code::S190,
        CONFIG,
        "config = { }",
        &[
            Theirs("="),
            Write(
                "config { target: Node(port: 3000) }",
                CONFIG,
                "config { target: Node(port: 3000) }",
            ),
        ],
    ),
    row(
        Code::S190,
        CONFIG,
        "config { }\nport: 3000",
        &[
            Write(
                "publicUrl: \"https://todos.example\"",
                IN_CONFIG,
                "publicUrl: \"https://todos.example\"",
            ),
            Write("env", IN_CONFIG, "env { string databaseUrl }"),
            Write(
                "env { string databaseUrl }",
                IN_CONFIG,
                "env { string databaseUrl }",
            ),
            Write("vite", IN_PLUGINS, "vite { plugins: [tailwindcss()] }"),
            Write(
                "vite { plugins: [tailwindcss()] }",
                IN_PLUGINS,
                "vite { plugins: [tailwindcss()] }",
            ),
        ],
    ),
    row(
        Code::G001,
        IN_CONFIG,
        "db { foo: 1 }",
        &[
            Write("packages", IN_CONFIG, "db { packages: [\"pg\"] }"),
            Write(
                "databases",
                IN_CONFIG,
                "db { databases: { \"pg\": \"our own\" } }",
            ),
        ],
    ),
    row(
        Code::G001,
        IN_CONFIG,
        "auth { foo: 1 }",
        &[Write("login", IN_CONFIG, "auth { login: \"/login\" }")],
    ),
    row(
        Code::G001,
        IN_CONFIG,
        "siteUrl: \"https://a.dev\"",
        &[Write(
            "publicUrl: \"https://todos.example\"",
            IN_CONFIG,
            "publicUrl: \"https://todos.example\"",
        )],
    ),
    row(
        Code::G001,
        IN_CONFIG,
        "headers { }",
        &[
            Write("contentPolicy", IN_CONFIG, "contentPolicy { }"),
            Write(
                "contentPolicy { tiles: Allow { images: [\"https://tile.openstreetmap.org\"] } }",
                IN_CONFIG,
                "contentPolicy { tiles: Allow { images: [\"https://tile.openstreetmap.org\"] } }",
            ),
        ],
    ),
    row(
        Code::G002,
        IN_CONFIG,
        "keptPages: 5",
        &[Write(
            "navigation { keptPages: 5 }",
            IN_CONFIG,
            "navigation { keptPages: 5 }",
        )],
    ),
    row(
        Code::G002,
        IN_CONFIG,
        "packages: []",
        &[
            Theirs("db"),
            Write(
                "db { packages: [\"drizzle-orm\"] }",
                IN_CONFIG,
                "db { packages: [\"drizzle-orm\"] }",
            ),
            Theirs("Destination"),
            Write(
                "Destination { url: \"https://api.stripe.com\", packages: [\"stripe\"] }",
                IN_CONFIG,
                "destinations { stripe: Destination { url: \"https://api.stripe.com\", packages: [\"stripe\"] } }",
            ),
            Theirs("Allow"),
            Write(
                "Allow { images: [\"https://tile.openstreetmap.org\"], packages: [\"leaflet\"] }",
                IN_CONFIG,
                "contentPolicy { tiles: Allow { images: [\"https://tile.openstreetmap.org\"], packages: [\"leaflet\"] } }",
            ),
        ],
    ),
    row(
        Code::G002,
        IN_CONFIG,
        "url: \"https://a.dev\"",
        &[
            Theirs("publicUrl"),
            Write(
                "publicUrl: \"https://todos.example\"",
                IN_CONFIG,
                "publicUrl: \"https://todos.example\"",
            ),
            Theirs("Destination"),
            Write(
                "Destination { url: \"https://api.stripe.com\" }",
                IN_CONFIG,
                "destinations { stripe: Destination { url: \"https://api.stripe.com\" } }",
            ),
            Theirs("Redis"),
            Write(
                "storage: Redis(env.cacheRedisUrl)",
                IN_CONFIG,
                "storage: Redis(env.cacheRedisUrl)\n  env { @masked string cacheRedisUrl }",
            ),
        ],
    ),
    row(
        Code::G002,
        IN_CONFIG,
        "name: \"Shop\"",
        &[
            Theirs("app"),
            Write(
                "app { name: \"Asha's Shop\", icon: appIcon }",
                WITH_AN_ICON,
                "app { name: \"Asha's Shop\", icon: appIcon }",
            ),
            Theirs("Header"),
            Write(
                "credentials: Header(name: \"X-Api-Key\", value: env.ratesKey)",
                IN_CONFIG,
                "destinations { a: Destination { url: \"https://a.example\", credentials: Header(name: \"X-Api-Key\", value: env.ratesKey) } }\n  env { @masked string ratesKey; @masked string mapsKey }",
            ),
            Theirs("Query"),
            Write(
                "credentials: Query(name: \"key\", value: env.mapsKey)",
                IN_CONFIG,
                "destinations { a: Destination { url: \"https://a.example\", credentials: Query(name: \"key\", value: env.mapsKey) } }\n  env { @masked string ratesKey; @masked string mapsKey }",
            ),
        ],
    ),
    row(
        Code::G002,
        IN_CONFIG,
        "value: \"x\"",
        &[
            Theirs("Bearer"),
            Write(
                "credentials: Bearer(env.ratesKey)",
                IN_CONFIG,
                "destinations { a: Destination { url: \"https://a.example\", credentials: Bearer(env.ratesKey) } }\n  env { @masked string ratesKey; @masked string mapsKey }",
            ),
            Theirs("Header"),
            Write(
                "credentials: Header(name: \"X-Api-Key\", value: env.ratesKey)",
                IN_CONFIG,
                "destinations { a: Destination { url: \"https://a.example\", credentials: Header(name: \"X-Api-Key\", value: env.ratesKey) } }\n  env { @masked string ratesKey; @masked string mapsKey }",
            ),
            Theirs("Query"),
            Write(
                "credentials: Query(name: \"key\", value: env.mapsKey)",
                IN_CONFIG,
                "destinations { a: Destination { url: \"https://a.example\", credentials: Query(name: \"key\", value: env.mapsKey) } }\n  env { @masked string ratesKey; @masked string mapsKey }",
            ),
        ],
    ),
    row(
        Code::G002,
        IN_CONFIG,
        "instances: 3",
        &[
            Theirs("Node"),
            Write(
                "target: Node(instances: 3)",
                IN_CONFIG,
                "target: Node(instances: 3)",
            ),
            Theirs("Custom"),
            Write("instances: Many", IN_CONFIG, CUSTOM),
        ],
    ),
    row(
        Code::G002,
        IN_CONFIG,
        "proxies: 1",
        &[
            Theirs("Node"),
            Write(
                "target: Node(proxies: 1)",
                IN_CONFIG,
                "target: Node(proxies: 1)",
            ),
            Theirs("Custom"),
            Write("proxies: 1", IN_CONFIG, CUSTOM),
        ],
    ),
    row(
        Code::G002,
        IN_CONFIG,
        "string databaseUrl",
        &[
            Write(
                "env { string databaseUrl }",
                IN_CONFIG,
                "env { string databaseUrl }",
            ),
            Write("env", IN_CONFIG, "env { string databaseUrl }"),
        ],
    ),
    row(
        Code::G002,
        IN_CONFIG,
        "db { env { string databaseUrl } }",
        &[Write(
            "config { env { string databaseUrl } }",
            CONFIG,
            "config { env { string databaseUrl } }",
        )],
    ),
    row(
        Code::G003,
        IN_CONFIG,
        "navigation { keptPages: 50 }",
        &[Write(
            "navigation { keptPages: 5 }",
            IN_CONFIG,
            "navigation { keptPages: 5 }",
        )],
    ),
    row(
        Code::G003,
        IN_CONFIG,
        "navigation { keptPages: \"3\" }",
        &[Write("3", IN_CONFIG, "navigation { keptPages: 3 }")],
    ),
    row(
        Code::G003,
        IN_CONFIG,
        "auth: { login: \"/login\" }",
        &[
            Theirs(":"),
            Write(
                "auth { login: \"/login\" }",
                IN_CONFIG,
                "auth { login: \"/login\" }",
            ),
        ],
    ),
    row(
        Code::G003,
        IN_CONFIG,
        "offline: true",
        &[Write(
            "offline { enabled: true, fallback: \"/offline\" }",
            IN_CONFIG,
            "offline { enabled: true, fallback: \"/offline\" }",
        )],
    ),
    row(
        Code::G003,
        IN_CONFIG,
        "target: Vercel(Pro)",
        &[Write(
            "target: Vercel(plan: Hobby)",
            IN_CONFIG,
            "target: Vercel(plan: Hobby)",
        )],
    ),
    row(
        Code::G003,
        IN_CONFIG,
        "destinations { a: Destination { url: \"https://a.example\", credentials: Bearer(\"sk_live_1\") } }\n  env { @masked string ratesKey; @masked string mapsKey }",
        &[
            Theirs("env"),
            Write(
                "@masked string ratesKey",
                IN_CONFIG,
                "destinations { a: Destination { url: \"https://a.example\", credentials: Bearer(env.ratesKey) } }\n  env { @masked string ratesKey; @masked string mapsKey }",
            ),
            Write(
                "env.ratesKey",
                IN_CONFIG,
                "destinations { a: Destination { url: \"https://a.example\", credentials: Bearer(env.ratesKey) } }\n  env { @masked string ratesKey; @masked string mapsKey }",
            ),
        ],
    ),
    row(
        Code::G003,
        IN_CONFIG,
        "push { contact: \"mailto:a@a.example\", publicKey: \"BPnJ2x\", privateKey: env.key }\n  env { @masked string key }",
        &[
            Theirs("env"),
            Write(
                "public string pushPublicKey",
                IN_CONFIG,
                "push { contact: \"mailto:a@a.example\", publicKey: env.pushPublicKey, privateKey: env.key }\n  env { public string pushPublicKey; @masked string key }",
            ),
            Write(
                "env.pushPublicKey",
                IN_CONFIG,
                "push { contact: \"mailto:a@a.example\", publicKey: env.pushPublicKey, privateKey: env.key }\n  env { public string pushPublicKey; @masked string key }",
            ),
        ],
    ),
    row(
        Code::G003,
        IN_CONFIG,
        "app { name: \"Shop\", icon: \"./app-icon.png\" }",
        &[
            Write(
                "import appIcon from \"./app-icon.png\"",
                CONFIG,
                "import appIcon from \"./app-icon.png\"\nconfig { app { name: \"Shop\", icon: appIcon } }",
            ),
            Write(
                "appIcon",
                WITH_AN_ICON,
                "app { name: \"Shop\", icon: appIcon }",
            ),
        ],
    ),
    row(Code::G004, IN_CONFIG, "versioning { }", &[]),
    row(
        Code::G004,
        IN_CONFIG,
        "fonts { }",
        &[Theirs("static/"), Theirs("@font-face"), Theirs("app.css")],
    ),
    row(
        Code::G004,
        IN_CONFIG,
        "locales { supported: [\"hi\"] }",
        &[],
    ),
    row(
        Code::G004,
        IN_CONFIG,
        "production { }",
        &[Write("env", IN_CONFIG, "env { string databaseUrl }")],
    ),
    row(
        Code::G004,
        IN_CONFIG,
        "destinations { a: Destination { url: \"https://a.example\", breaker: Breaker { } } }",
        &[],
    ),
    row(
        Code::G004,
        IN_CONFIG,
        "target: Netlify",
        &[Write("Custom(…)", IN_CONFIG, CUSTOM)],
    ),
    row(
        Code::G004,
        IN_CONFIG,
        "target: Bun",
        &[
            Write(
                "target: Node(port: 3000)",
                IN_CONFIG,
                "target: Node(port: 3000)",
            ),
            Write(
                "target: Vercel(plan: Hobby)",
                IN_CONFIG,
                "target: Vercel(plan: Hobby)",
            ),
        ],
    ),
    row(
        Code::G005,
        IN_CONFIG,
        "auth { login: env.path }\n  env { string path }",
        &[Write(
            "auth { login: \"/login\" }",
            IN_CONFIG,
            "auth { login: \"/login\" }",
        )],
    ),
    row(
        Code::G006,
        IN_CONFIG,
        "storage: Redis(env.cacheRedisUrl)\n  env { string cacheRedisUrl }",
        &[
            Theirs("env"),
            Write(
                "@masked string cacheRedisUrl",
                IN_CONFIG,
                "storage: Redis(env.cacheRedisUrl)\n  env { @masked string cacheRedisUrl }",
            ),
        ],
    ),
    row(
        Code::G006,
        IN_CONFIG,
        "push { contact: \"mailto:a@a.example\", publicKey: env.shown, privateKey: env.key }\n  env { string shown; @masked string key }",
        &[
            Theirs("env"),
            Write(
                "public string shown",
                IN_CONFIG,
                "push { contact: \"mailto:a@a.example\", publicKey: env.shown, privateKey: env.key }\n  env { public string shown; @masked string key }",
            ),
        ],
    ),
    row(
        Code::G006,
        IN_CONFIG,
        "publicUrl: env.siteUrl\n  env { string siteUrl }",
        &[
            Theirs("env"),
            Write(
                "public string siteUrl",
                IN_CONFIG,
                "publicUrl: env.siteUrl\n  env { public string siteUrl }",
            ),
        ],
    ),
    row(
        Code::G006,
        IN_CONFIG,
        "target: Node(port: env.serverPort)\n  env { string serverPort }",
        &[
            Theirs("env"),
            Write(
                "number serverPort",
                IN_CONFIG,
                "target: Node(port: env.serverPort)\n  env { number serverPort }",
            ),
        ],
    ),
    row(
        Code::G007,
        IN_CONFIG,
        "target: Vercel",
        &[Write(
            "target: Vercel(plan: Hobby)",
            IN_CONFIG,
            "target: Vercel(plan: Hobby)",
        )],
    ),
    row(
        Code::G008,
        IN_CONFIG,
        "env { List<string> hosts }",
        &[
            Write("string", IN_CONFIG, "env { string hosts }"),
            Write("number", IN_CONFIG, "env { number hosts }"),
            Write("boolean", IN_CONFIG, "env { boolean hosts }"),
            Write("string host", IN_CONFIG, "env { string host }"),
            Theirs("string"),
            Write(
                "env.hosts.split(\",\")",
                SERVER,
                "function List<string> hosts() { return env.hosts.split(\",\") }",
            ),
        ],
    ),
    row(
        Code::G008,
        IN_CONFIG,
        "env { Money<Inr> price }",
        &[
            Write("string", IN_CONFIG, "env { string hosts }"),
            Write("number", IN_CONFIG, "env { number hosts }"),
            Write("boolean", IN_CONFIG, "env { boolean hosts }"),
            Write("string host", IN_CONFIG, "env { string host }"),
            Theirs("union"),
            Write("union Mode = Dev | Prod", FILE, "union Mode = Dev | Prod"),
        ],
    ),
    row(
        Code::F007,
        IN_CONFIG,
        "env { string region = frankfurt }",
        &[
            Write(
                "\"frankfurt\"",
                IN_CONFIG,
                "env { string region = \"frankfurt\" }",
            ),
            Write("3", IN_CONFIG, "env { number retries = 3 }"),
        ],
    ),
    row(
        Code::F007,
        IN_CONFIG,
        "vite { plugins: [tailwindcss] }",
        &[Write(
            "import { tailwindcss } from \"some-package\"",
            CONFIG,
            "import { tailwindcss } from \"some-package\"\nconfig { vite { plugins: [tailwindcss] } }",
        )],
    ),
    row(
        Code::S103,
        IN_CONFIG,
        "env { COOKIE_PASSPHRASE }",
        &[
            Write(
                "@masked string cookiePassphrase",
                IN_CONFIG,
                "cookies { passphrases: [env.cookiePassphrase] }\n  env { @masked string cookiePassphrase }",
            ),
            Theirs("COOKIE_PASSPHRASE"),
            Theirs(".env"),
        ],
    ),
];
