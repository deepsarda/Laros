//! The code table's S rows from S190 to S199.
//!
//! One link of the chain `code/mod.rs` calls `define_codes!` through: this file's rows are
//! appended to the rows before them, in table order, and handed to the next macro named.

macro_rules! syntax_codes_s190_to_s199 {
    ($next:ident $(, $rest:ident)* ; $($rows:tt)*) => {
        $next! {
            $($rest),* ;
            $($rows)*
            S190 {
                meaning: "something outside the one block of `app.config.lr` or `tokens.lr`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0} stand in one `{1} {{ … }}` block",
                fix: "{2}",
                explain: "`app.config.lr` holds one `config { … }` block, with all the settings in it, and only imports and tests stand beside it. So `export default { target: … }` and `target: Node()` alone are wrong, and `config { target: Node() }` is right. A helper, like a function, goes in a file of its own. In the same way, `tokens.lr` holds one `tokens { … }` block, with its themes beside it.",
            }
            S191 {
                meaning: "bare `{` or `}` in page text, like `<h1>Hello {name}</h1>`, or a name in braces between the quotes of an attribute, like `title=\"Hello {name}\"`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0}",
                fix: "{1}",
                explain: "Text in a tag is shown as it's written, so `<h1>Hello {name}</h1>` would show the braces to your visitors. A value goes in `@{ }`: `<h1>Hello @{name}</h1>`. For a brace that's meant to be seen, write `\\{` or `\\}`, and for a piece of code with many of them a string: `@{\"\"\"…\"\"\"}`. Between the quotes of an attribute, only a name in braces is a mistake: `title=\"Hello {name}\"` was most likely meant for the value, `title=\"Hello @{name}\"`. Any other brace is text there, as in JSON or in the pattern `[0-9]{4}`. A pattern that needs a name in braces writes `\\p\\{L\\}`.",
            }
            S192 {
                meaning: "`if`, `for` or `match` in page text without its `@`, like `<p>if (late) { … }</p>`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` in page text needs an @",
                fix: "Write @{0} (…) {{ … }}.",
                explain: "Text in a tag is shown as it's written, and an `@` switches to code: `<p>@if (late) { <b>Hurry!</b> }</p>`. The `else` after its block takes none, and neither does an `if` that stands outside a tag's content, where you're in code already. To show the word and its braces as text, write the braces as `\\{` and `\\}`.",
            }
            S193 {
                meaning: "JavaScript's `${…}` in a string, in page text or between the quotes of an attribute, like `\"Hello ${name}\"`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "In Laros, a value goes in `@{{ }}`, not in `${{ }}`",
                fix: "{0}\n{1}",
                explain: "There's one sign for a value in a text: `@{…}`. It's the same in a string, `\"Hello @{name}\"`, in page text, `<p>Hello @{name}</p>`, and between the quotes of an attribute, `href=\"/blog/@{slug}\"`. JavaScript's `${…}` would be read as plain text there, and your visitors would see the code. So it's an error. A `$` in front of a value is no part of the sign, so a price is `$@{price}`. The text `${name}` itself is written `$\\{name\\}`.",
            }
        }
    };
}
