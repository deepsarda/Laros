//! What the errors of `app.config.lr` say to write, and that of `tokens.lr` (`docs/errors.md` → The
//! config file). The example of each setting has a test of its own, `doc_examples/settings.rs`.

use laros_diagnostics::Code;

use super::Piece::{Theirs, Write};
use super::{FILE, Place, Row, row};

const CONFIG: Place = ("app.config.lr", "§\n");
const IN_CONFIG: Place = ("app.config.lr", "config {\n  §\n}\n");
const IN_PLUGINS: Place = (
    "app.config.lr",
    "import tailwindcss from \"@tailwindcss/vite\"\nconfig {\n  §\n}\n",
);
const TOKENS: Place = ("tokens.lr", "§\n");

/// A host of your own, whole.
const CUSTOM: &str = "target: Custom(preset: \"bun\", instances: 1, cdn: NoCdn, stream: true, \
                      timeLimit: null, requestBody: null, nodeApis: true, scheduledJobs: true)";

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
        &[
            Write("publicUrl", IN_CONFIG, "publicUrl: \"https://a.dev\""),
            Write(
                "publicUrl: \"https://todos.example\"",
                IN_CONFIG,
                "publicUrl: \"https://todos.example\"",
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
        Code::G003,
        IN_CONFIG,
        "navigation { keptPages: 50 }",
        &[Write(
            "navigation { keptPages: 5 }",
            IN_CONFIG,
            "navigation { keptPages: 5 }",
        )],
    ),
    row(Code::G004, IN_CONFIG, "versioning { }", &[]),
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
        "target: Node(port: env.serverPort)\n  env { string serverPort }",
        &[
            Write("env", IN_CONFIG, "env { number serverPort }"),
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
            Write("union", FILE, "union Mode = Dev | Prod"),
            Write("union Mode = Dev | Prod", FILE, "union Mode = Dev | Prod"),
        ],
    ),
];
