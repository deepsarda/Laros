//! The code table's S rows S180 to S189 — Syntax: a `return` where there's none, imports, names that
//! share a declaration, addresses without quotes or in a `url(…)`, and strings in backticks over several
//! lines or behind a value.
//!
//! One link of the chain `code/mod.rs` calls `define_codes!` through: this file's rows are
//! appended to the rows before them, in table order, and handed to the next macro named.

macro_rules! syntax_codes_s180_to_s189 {
    ($next:ident $(, $rest:ident)* ; $($rows:tt)*) => {
        $next! {
            $($rest),* ;
            $($rows)*
            S180 {
                meaning: "`return` in the body of a component, a page or a layout, like `component Card() { return <p>…</p> }`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0}'s body has no `return`: its markup stands in it",
                fix: "{1}",
                explain: "The body of a component, a page or a layout shows the markup that stands in it, in the order it's written, as in `component Card(string title) { <p>@{title}</p> }`. So it returns nothing, and neither does an `if`, a `for`, a `while` or an arm of a `match` in it. A block whose value is used, like an `if` after a `=`, gives its last line. Where there's nothing to show in some case, the markup goes in an `if`, which needs no `else`. A function, a lambda and a handler inside the body return their values as anywhere.",
            }
            S181 {
                meaning: "two of JavaScript's imports in one, like `import React, { useState } from \"react\"`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "an import has one form, and this has two at once",
                fix: "Write two imports: `{0}` and `{1}`.",
                explain: "An import brings in one thing: what a file or a package exports by default, as in `import React from \"react\"`, the names in its braces, as in `import { useState } from \"react\"`, or everything under one name, as in `import * as All from \"react\"`. JavaScript lets the first stand before either of the others, behind a `,`. In Laros each is an import of its own.",
            }
            S182 {
                meaning: "one declaration of several names, like `int a = 1, b = 2`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "a declaration declares one name, and this one declares several",
                fix: "{0}",
                explain: "Java, C# and C let several names share a type, as in `int a = 1, b = 2`. In Laros each name has a declaration of its own, with its type, on a line of its own: `number a = 1`, and `number b = 2` below it. Each has a value to start with, too. A `,` separates the items of a list, a map or a record, and a call's arguments or a function's parameters.",
            }
            S183 {
                meaning: "an address without its quotes in code or CSS, like `https://example.com`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` is a text, and its quotes are missing",
                fix: "Write {1}.",
                explain: "An address is a text like any other, so in code it stands in double quotes: `string home = \"https://example.com\"`. In a `style` block it stands in a `url(\"…\")`. In page text, as in `<p>See https://example.com</p>`, it needs none. A `//` starts no comment anywhere: a comment is written `<!-- -->`.",
            }
            S184 {
                meaning: "`return` in an `after response` block, like `after response { return }`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "an `after response` block has no `return`: it runs once the answer has gone",
                fix: "{0}",
                explain: "The block of an `after response` runs once the function has returned and its answer has gone, so there's nothing left to return, and no function to leave. What runs in one case only goes in an `if`, with an `else` for the rest, and `break` leaves a loop. A lambda or a function inside the block has its own `return`.",
            }
            S185 {
                meaning: "a `var(…)` in an unquoted CSS `url(…)`, like `url(var(--hero))`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0} doesn't read `{1}`: a url(…) takes its address as it's written",
                fix: "Put the whole `url(\"…\")` in the property, `{1}: url(\"…\")`, and write `var({1})` here.",
                explain: "A CSS `url(…)` holds an address and nothing else. CSS reads no `var(…)` in it, with quotes or without, so the browser would ask for a file of that name. The property holds the whole `url(\"…\")` instead, as in `--hero: url(\"/img/hero.png\")`, and the rule reads it with `background: var(--hero)`.",
            }
            S186 {
                meaning: "string in backticks over several lines",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "a string over several lines stands between `\"\"\"`, and this one between backticks",
                fix: "Write {0}: the first ends its line, and the last stands on a line of its own. The indentation that all the lines share isn't part of the text.{1}{2}{3}",
                explain: "In JavaScript, a string in backticks may go on over several lines. In Laros a string in `\"` ends on its line, and one over several lines stands between `\"\"\"`, with its text on the lines between them. The text leaves out the indentation that all its lines and the last `\"\"\"` share, so it can be indented like the code around it: to keep some, put the last `\"\"\"` further left. In JavaScript that indentation is part of the text, so `laros fix` leaves the string to you.",
            }
            S187 {
                meaning: "string in backticks behind a member or a call, like ``styled.button`color: red` ``",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "strings use double quotes, and {0} uses backticks",
                fix: "Write a call, {1}: only a single name tags a string.",
                explain: "In JavaScript any value can tag a string, as in ``styled.button`color: red` ``. In Laros only a single name does, as in `sql\"select 1\"`, so behind a member or a call the string is an argument: `styled.button(\"color: red\")`. JavaScript hands a tag the text and the values in it apart, and a call hands over one string, so `laros fix` leaves it to you.",
            }
            S188 {
                meaning: "`self` in a function's list of parameters, like `function string label(self)`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` isn't written as a parameter",
                fix: "Leave it out: a method in an `impl` has `self` already. Anywhere else, write a type and a name, like `Todo todo`.",
                explain: "Inside an `impl`, `self` is the value the method was called on, as in `function string label() { return self.name }`. It's in no list of parameters, as it is in Python and Rust, and a call gives none. A function outside an `impl` is called on no value: what it works on is a parameter with a type and a name, like `Todo todo`.",
            }
        }
    };
}
