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
                explain: "`app.config.lr` holds one `config { … }` block, with all the settings in it, and only imports and tests stand beside it. So `export default { target: … }` and `target: Node()` alone are wrong, and `config { target: Node() }` is right. A helper, like a function, goes in a file of its own. In the same way, `tokens.lr` holds one `tokens { … }` block, with its themes beside it.",
            }
            S191 {
                meaning: "bare `{` or `}` in page text, like `<h1>Hello {name}</h1>`, or a name in braces between the quotes of an attribute, like `title=\"Hello {name}\"`",
                severity: Error,
                lint: None,
                count_in_text: false,
                explain: "Text in a tag is shown as it's written, so `<h1>Hello {name}</h1>` would show the braces to your visitors. A value goes in `@{ }`: `<h1>Hello @{name}</h1>`. For a brace that's meant to be seen, write `\\{` or `\\}`, and for a piece of code with many of them a string: `@{\"\"\"…\"\"\"}`. Between the quotes of an attribute, only a name in braces is a mistake: `title=\"Hello {name}\"` was most likely meant for the value, `title=\"Hello @{name}\"`. Any other brace is text there, as in JSON or in the pattern `[0-9]{4}`. A pattern that needs a name in braces writes `\\p\\{L\\}`.",
            }
            S192 {
                meaning: "`if`, `for` or `match` in page text without its `@`, like `<p>if (late) { … }</p>`",
                severity: Error,
                lint: None,
                count_in_text: false,
                explain: "Text in a tag is shown as it's written, and an `@` switches to code: `<p>@if (late) { <b>Hurry!</b> }</p>`. The `else` after its block takes none, and neither does an `if` that stands outside a tag's content, where you're in code already. To show the word and its braces as text, write the braces as `\\{` and `\\}`.",
            }
            S193 {
                meaning: "JavaScript's `${…}` in a string, in page text or between the quotes of an attribute, like `\"Hello ${name}\"`",
                severity: Error,
                lint: None,
                count_in_text: false,
                explain: "There's one sign for a value in a text: `@{…}`. It's the same in a string, `\"Hello @{name}\"`, in page text, `<p>Hello @{name}</p>`, and between the quotes of an attribute, `href=\"/blog/@{slug}\"`. JavaScript's `${…}` would be read as plain text there, and your visitors would see the code. So it's an error. A `$` in front of a value is no part of the sign, so a price is `$@{price}`. The text `${name}` itself is written `$\\{name\\}`.",
            }
            S194 {
                meaning: "`if`, `for`, `while` or `match` without its parentheses or its braces, or a record's fields without theirs",
                severity: Error,
                lint: None,
                count_in_text: false,
                explain: "The test of an `if` or a `while` and the value of a `match` stand in parentheses, and the parentheses go around all of it: `if ((open || ready) && count > 1) { … }`. What an `if`, an `else`, a `for` or a `while` runs stands in braces, also when it's a single line: `if (count > 1) { save() }`. So a second line that's added later is never left out by accident. A `record` has its fields in braces too, and not in parentheses as in Java or C#: `record Point { number x; number y }`. Only an `if` that gives a value needs no braces: `string label = if (count == 1) \"item\" else \"items\"`.",
            }
            S195 {
                meaning: "loop written as in another language, like `for (let i = 0; i < 3; i++)` or `for x in xs`",
                severity: Error,
                lint: None,
                count_in_text: false,
                explain: "A loop goes through a list, one item at a time: `for (string name of names) { … }`. Its parentheses hold the item's type and name, the word `of` and the list. To count, go through the numbers, `List.range(0, 3)`. For anything else there's `while`. A loop that shows tags also needs a `key`, which tells its items apart when the list changes: `for (Todo todo of todos; key todo.id) { … }`.",
            }
            S196 {
                meaning: "function without the word `function` in front, like `number total(number price) { … }`, one kept in a variable, like `const add = (a, b) => a + b`, or one with its code behind a `=>`",
                severity: Error,
                lint: None,
                count_in_text: false,
                explain: "In Laros, a function starts with the word `function`, then comes the type of what it gives back, and then its name: `function number add(number a, number b) { return a + b }`. Its code always stands in braces, and so does that of a component, a page or a layout. One that gives nothing back has `void` there. It can be used above the line that declares it, and it may stand in another function or in a component. A lambda like `(number price) => price * 2` is for a place that takes a function, as in `prices.map((number price) => price * 2)`.",
            }
            S197 {
                meaning: "statements in braces where a value goes, like `on:click=@{{ open = true }}`",
                severity: Error,
                lint: None,
                count_in_text: false,
                explain: "Braces where a value goes make a map, whose entries have a `:` each, so nothing in them can run. What runs later is a function, and a short one is written with an arrow in front of its braces: `on:click=@{() => { open = true }}`.",
            }
            S198 {
                meaning: "type that builds on another one, or says what its `T` can be, like `record Admin extends User`",
                severity: Error,
                lint: None,
                count_in_text: false,
                explain: "No type in Laros builds on another one, so there's no `extends` and no `implements`. A record that needs the fields of another writes them out, or holds the other one as a field: `record Admin { User user; string role }`. That a type has certain functions is said beside it, with an `impl` of the `interface`: `impl Shape for Circle { … }`. What a `T` can be is only said by a function, behind its parentheses: `where T is Comparable`.",
            }
            S199 {
                meaning: "`?` behind a name and not behind its type, like `string name?`",
                severity: Error,
                lint: None,
                count_in_text: false,
                explain: "A `?` belongs to a type and says that there may be no value: `string? name` holds a text or `null`. TypeScript writes it behind the name, `name?: string`, for something that may be left out. A parameter that a call may leave out has a default in Laros, like `string name = \"\"`, and one with a `?` behind its type and no default gets `null` from the call.",
            }
        }
    };
}
