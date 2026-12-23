//! The code table's H rows — Markup and accessibility.
//!
//! One link of the chain `code/mod.rs` calls `define_codes!` through: this file's rows are
//! appended to the rows before them, in table order, and handed to the next macro named.

macro_rules! markup_codes {
    ($next:ident $(, $rest:ident)* ; $($rows:tt)*) => {
        $next! {
            $($rest),* ;
            $($rows)*
            H002 {
                meaning: "an <img> has no alt (useAltText)",
                severity: Error,
                lint: Some("useAltText"),
                count_in_text: false,
                text: "this <img> has no alt",
                fix: "Add alt=\"...\" that describes the image, or alt=\"\" if it's purely decorative.",
                explain: "Every `<img>`, `<Image>`, and imported SVG must carry an `alt` attribute (`alt=\"\"` for decorative images).",
            }
        }
    };
}
