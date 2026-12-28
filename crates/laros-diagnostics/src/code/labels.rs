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
        }
    };
}
