//! The code table's L rows — Labels (personal data).
//!
//! One link of the chain `code/mod.rs` calls `define_codes!` through.

macro_rules! label_codes {
    ($next:ident $(, $rest:ident)* ; $($rows:tt)*) => {
        $next! {
            $($rest),* ;
            $($rows)*
            L001 {
                meaning: "`Pii<T?>` written with `?` inside `Pii` instead of outside",
                severity: Error,
                explain: "Write `Pii<T>?` instead of `Pii<T?>`. A missing personal value is `null`, not a hidden `null`, so code can test for `null` without revealing anything.",
            }
            L002 {
                meaning: "personal data in what a `@public` function gives back, like the `email` of a post's author",
                severity: Error,
                explain: "`@public` lets everyone on the internet call a function, also someone who isn't signed in and never opened your page. What it gives back is sent to them as it is, with every field, even one that no page shows. So a `Pii` can't be in there. Give back a record that only has what the page needs, or write `requires Viewer` in place of `@public`. A function with `uses Viewer?` can answer both: `if (Viewer == null) { return null }` gives a guest nothing, and what's behind it only runs for somebody who's signed in. If the data is meant for everyone, take the label off with `reveal` and a reason: `author.email.reveal(\"authors show it on their page\")`.",
            }
            L003 {
                meaning: "live key of a service typed into the source",
                severity: Warning,
                lint: "keyInSource",
                explain: "A key in the source is in every copy of the repository, so it belongs in an `@masked` environment variable. Laros looks for the shapes of well-known live keys in every text of your project: Stripe's `sk_live_…` and `rk_live_…`, AWS's `AKIA…`, GitHub's `ghp_…` and `github_pat_…`, and a PEM private key. Test keys, and keys that are meant for the browser, have no warning. A key with no shape of its own goes unseen. If a text isn't a key, say so with `@allow(keyInSource, \"your reason\")`.",
            }
        }
    };
}
