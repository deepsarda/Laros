//! The errors of the config as a reader sees them, whole: each with its line, its mark, and what to do.

use laros_db::placed_diagnostics;
use laros_diagnostics::{CommandKind, render_terminal};

use crate::project;

/// What `laros check` prints for a project whose config is `text`.
fn printed(text: &str) -> String {
    let mut files = super::BESIDE.to_vec();
    files.push(("app.config.lr", text));
    let (db, _) = project(&files);
    render_terminal(&placed_diagnostics(&db, CommandKind::Check))
}

/// Someone who fills in the file the first time makes these. Each error says why, and what to write.
#[test]
fn settings_that_do_not_go_together_say_why_and_what_to_do() {
    let on_a_server = "\
import appIcon from \"./app-icon.svg\"
config {
  app { name: \"Shop\", icon: appIcon }
  offline { enabled: true }
  storage: Redis(env.redisUrl)
  coordination: Redis(env.redisUrl)
  destinations {
    stripe: Destination {
      url: \"https://api.stripe.com\"
      credentials: Bearer(env.stripeKey)
      packages: [\"stripe\"]
    }
  }
  env { @masked string redisUrl; @masked string stripeKey }
}
";
    assert_eq!(
        printed(on_a_server),
        r#"error[G003]: `icon` needs a PNG picture, and `app-icon.svg` isn't one (app.config.lr:3).
           3 |   app { name: "Shop", icon: appIcon }
             |                             ^^^^^^^
             Save your icon as a square PNG, at least 512 pixels wide, and import that file, for
             example: `import appIcon from "./app-icon.png"`.
error[G009]: `offline` needs a `fallback` when it's on (app.config.lr:4).
           4 |   offline { enabled: true }
             |   ^^^^^^^
             Some pages can't open without a connection, and people see this page instead. Add it,
             for example: `offline { enabled: true, fallback: "/offline" }`.
error[G009]: `storage` and `coordination` can't share one Redis (app.config.lr:6).
           6 |   coordination: Redis(env.redisUrl)
             |   ^^^^^^^^^^^^
             A cache may throw things away when it's full, and what `coordination` keeps must never
             get lost. Give each its own, for example: `storage: Redis(env.cacheRedisUrl)` and
             `coordination: Redis(env.coordinationRedisUrl)`.
error[G009]: `credentials` and `packages` don't go together, because a package makes its own calls, and Laros can't add your key to them (app.config.lr:10).
          10 |       credentials: Bearer(env.stripeKey)
             |       ^^^^^^^^^^^
             - If the package calls this service, take `credentials` out, and give the key to the
               package, for example: `Stripe(env.stripeKey)`.
             - If you call it yourself with `http`, take `packages` out.
4 errors
Read more: laros explain G003
"#
    );

    let without_a_server = "\
config {
  target: Static
  redirects { \"/old\": \"/new\" }
}
";
    assert_eq!(
        printed(without_a_server),
        r#"error[G009]: `redirects` only works on a server, and `target: Static` doesn't have one (app.config.lr:3).
           3 |   redirects { "/old": "/new" }
             |   ^^^^^^^^^
             - To host your app without a server, take `redirects` out.
             - To keep `redirects`, choose a target with a server, for example:
               `target: Node(port: 3000)`.
1 error
Read more: laros explain G009
"#
    );
}
