//! What the errors of settings that don't go together say to write, and that of an icon that's no PNG
//! (`docs/errors.md` → The config file).

use laros_diagnostics::Code;

use super::Piece::{Theirs, Write};
use super::settings::{CONFIG, IN_CONFIG, SERVER};
use super::{Row, row};

pub(super) const ROWS: &[Row] = &[
    row(
        Code::G003,
        CONFIG,
        "import appIcon from \"./app-icon.svg\"\nconfig { app { name: \"Shop\", icon: appIcon } }",
        &[Write(
            "import appIcon from \"./app-icon.png\"",
            CONFIG,
            "import appIcon from \"./app-icon.png\"\nconfig { app { name: \"Shop\", icon: appIcon } }",
        )],
    ),
    row(
        Code::G009,
        IN_CONFIG,
        "offline { enabled: true }",
        &[Write(
            "offline { enabled: true, fallback: \"/offline\" }",
            IN_CONFIG,
            "offline { enabled: true, fallback: \"/offline\" }",
        )],
    ),
    row(
        Code::G009,
        IN_CONFIG,
        "target: Static\n  storage: Memory",
        &[
            // Without `storage`, and with it.
            Theirs("storage"),
            Write(
                "storage",
                IN_CONFIG,
                "target: Node(port: 3000)\n  storage: Memory",
            ),
            Write(
                "target: Node(port: 3000)",
                IN_CONFIG,
                "target: Node(port: 3000)\n  storage: Memory",
            ),
        ],
    ),
    row(
        Code::G009,
        IN_CONFIG,
        "destinations { stripe: Destination { url: \"https://api.stripe.com\", credentials: Bearer(env.stripeKey), packages: [\"stripe\"] } }\n  env { @masked string stripeKey }",
        &[
            Theirs("credentials"),
            Write(
                "Stripe(env.stripeKey)",
                SERVER,
                "import Stripe from \"stripe\"\nStripe stripe = Stripe(env.stripeKey)",
            ),
            Theirs("http"),
            Theirs("packages"),
        ],
    ),
    row(
        Code::G009,
        IN_CONFIG,
        "storage: Redis(env.redisUrl)\n  coordination: Redis(env.redisUrl)\n  env { @masked string redisUrl }",
        &[
            Theirs("coordination"),
            Write(
                "storage: Redis(env.cacheRedisUrl)",
                IN_CONFIG,
                "storage: Redis(env.cacheRedisUrl)\n  env { @masked string cacheRedisUrl }",
            ),
            Write(
                "coordination: Redis(env.coordinationRedisUrl)",
                IN_CONFIG,
                "storage: Redis(env.cacheRedisUrl)\n  coordination: Redis(env.coordinationRedisUrl)\n  env { @masked string cacheRedisUrl; @masked string coordinationRedisUrl }",
            ),
        ],
    ),
];
