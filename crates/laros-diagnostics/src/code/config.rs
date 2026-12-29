//! The code table's G rows — Configuration.
//!
//! One link of the chain `code/mod.rs` calls `define_codes!` through: this file's rows are
//! appended to the rows before them, in table order, and handed to the next macro named.

macro_rules! config_codes {
    ($next:ident $(, $rest:ident)* ; $($rows:tt)*) => {
        $next! {
            $($rest),* ;
            $($rows)*
            G001 {
                meaning: "a name in the config that's no setting of its block",
                severity: Error,
                explain: "Each block of `app.config.lr` has settings of its own, and so has each built-in value, like `Node(…)` and `Destination { … }`. A name that's none of them would do nothing, so it's an error: `navigation { keptPage: 5 }` is wrong, and `navigation { keptPages: 5 }` is right.",
            }
            G002 {
                meaning: "a setting in a block that it doesn't belong in",
                severity: Error,
                explain: "A setting works only in its own block. `config { keptPages: 5 }` is wrong, and `config { navigation { keptPages: 5 } }` is right.",
            }
            G003 {
                meaning: "a setting's value of the wrong kind, or out of its range",
                severity: Error,
                explain: "Each setting takes one kind of value, and many take only some of them. `navigation { keptPages: 50 }` is wrong, since `keptPages` goes from 0 to 10. `auth: { login: \"/login\" }` is wrong too: a block has no `:` before its `{`.",
            }
            G004 {
                meaning: "a setting or a target that ships later",
                severity: Error,
                explain: "Some settings and some targets are designed and not built yet, and their names are kept for them. Writing one does nothing in this version, so it's an error.",
            }
            G005 {
                meaning: "`env.x` for a setting that can't come from a variable",
                severity: Error,
                explain: "Most settings decide what's built, so their values stand in `app.config.lr`. Only what a running server reads may come from a variable, like `storage: Redis(env.cacheRedisUrl)`. So `auth { login: env.loginPath }` is wrong, and `auth { login: \"/login\" }` is right.",
            }
            G006 {
                meaning: "a setting's variable that isn't declared as the setting needs",
                severity: Error,
                explain: "A variable has the type of the setting that reads it. A key is `@masked`, so that no log shows it, and what pages hold is `public`: `@masked string ratesKey`, `public string publicUrl`, `number port`.",
            }
            G007 {
                meaning: "a block or a value of the config without something that it needs",
                severity: Error,
                explain: "Where no value is safe to assume, the setting has no default and must be written. `target: Vercel()` is wrong, because the plan sets the limits that the build checks, and `target: Vercel(plan: Hobby)` is right.",
            }
            G008 {
                meaning: "an environment variable with a type that has no text form",
                severity: Error,
                explain: "The environment holds only text, and Laros reads a variable's value from it: `3000` for a `number`, `10pct` for a `Percent`, `Warn` for a `LogLevel`. A list, a map or an amount of money has no such form. `env { List<string> hosts }` is wrong, and `env { string host }` is right.",
            }
            G009 {
                meaning: "settings that don't go together, or one that needs another",
                severity: Error,
                explain: "Each setting may be right by itself, and still not work beside another. `target: Static` builds an app with no server, so `storage`, which only a server reads, would do nothing there. And an app that starts offline needs a page to show where another can't open: `offline { enabled: true }` is wrong, and `offline { enabled: true, fallback: \"/offline\" }` is right.",
            }
        }
    };
}
