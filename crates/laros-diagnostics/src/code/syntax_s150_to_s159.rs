//! The code table's S rows S150 to S159 — Syntax: the statements of a body.
//!
//! One link of the chain `code/mod.rs` calls `define_codes!` through: this file's rows are
//! appended to the rows before them, in table order, and handed to the next macro named.

macro_rules! syntax_codes_s150_to_s159 {
    ($next:ident $(, $rest:ident)* ; $($rows:tt)*) => {
        $next! {
            $($rest),* ;
            $($rows)*
            S150 {
                meaning: "word that's no type where a value's declaration starts, like `int`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` isn't a type, and a declaration starts with its type",
                fix: "Write it like `{1}`.",
                explain: "A value is declared by its type and then its name: `number count = 0`. What changes has `mut` before them, and no other word goes there but `url`, `local`, `derived` and `source`. The language's own types are `number`, `string` and `boolean`, and every other type starts with an uppercase letter.",
            }
            S151 {
                meaning: "value's modifiers in the wrong order, or `url` or `local` with no `mut`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "a value can't be declared with `{0}`",
                fix: "Write `{1}`.",
                explain: "What stands before a value's type says how it's kept: nothing for a constant, `mut` for a value that changes, `url mut` for one kept in the page's address, `local mut` for one the browser remembers, `derived` for one computed from others, and `source` for one read from outside. They're written in that order, and never combined in another way.",
            }
            S152 {
                meaning: "type written as TypeScript writes it: `T[]` or `T | null`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` is how TypeScript writes this type",
                fix: "{1}",
                explain: "A list's type is `List`, with the type of its items between `<` and `>`: `List<string>`. A type whose value may be missing ends in a `?`: `string?` holds a string or `null`.",
            }
            S153 {
                meaning: "types joined with `|`, or a type made out of another's fields, like `Pick<User, \"id\">`, where one type goes",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` isn't a type: {1}",
                fix: "{2}",
                explain: "A value that may be one of several types has the type of a union, which is declared and has a name: `union Id = string | number`, then `Id id = 1`. A `match` tells which member the value is. TypeScript's `Partial`, `Pick` and `Omit` make a type out of the fields of another. In Laros a record lists its own fields, so one with only some of them is a record too: `record UserName { string name }`.",
            }
            S154 {
                meaning: "assignment to something other than a variable, or a field or an item of one",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` can't be assigned to",
                fix: "Assign to a variable, or to a field or an item of one, like `todos[0].done = true`.",
                explain: "An assignment's target starts with a name, and goes on with fields and items: `count`, `profile.address.city`, `todos[i].done`. A call's result, a literal, an operator's value and a list are values, and so is a name in parentheses: nothing keeps what would be assigned to one.",
            }
            S155 {
                meaning: "`?.` in what an assignment changes",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` can't be assigned to: where `{1}` is `null`, there's nothing to change",
                fix: "Test the value first, like `if ({2} != null)`, and write `.` there.",
                explain: "`user?.name` reads a field or gives `null`. An assignment has to have a field to change, so its target can't step through a value that may be missing. Inside `if (user != null) { … }`, the value isn't nullable, and `user.name = \"Asha\"` assigns.",
            }
            S156 {
                meaning: "declaration written as in another language, like `let`, `enum` or `int f() { … }`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "Laros has no `{0}`",
                fix: "{1}",
                explain: "Laros has its own form for each declaration of TypeScript, Java and the like. `let`, `const` and `var` are the value's type: `number x = 3`, or `mut number x = 3` for one that changes. A `type` is a `record` when it lists fields, a `union` when it joins types with `|`, and a `newtype` otherwise. An `enum` is a `union` of its names. A `class` is a `record` for its data and an `impl` for its methods. Nothing is taken apart where it's declared: each field or item is read on its own, `string id = todo.id`. A function starts with the word `function`, then the type it returns and its name: `function number area() { … }`. No `fn`, `def`, `async` or `static` stands for that word or before it. There's no `private` or `public` either: other files can import whatever a file declares, and only a function in a server file needs an `export` or an `expose` for that.",
            }
            S157 {
                meaning: "`import`, `export` or a top-level declaration in a body",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` can't stand in a body: only a file's top level holds it",
                fix: "Move it out of the body, to the file's top level.",
                explain: "A body declares values, a `ref`, a `mount`, an `effect` and functions. A record, a union, a component, a page and every other declaration belong to the file, as `import`, `export` and `expose` do, so they stand at its top level.",
            }
            S158 {
                meaning: "`assert`, `mock` or `provide` outside a `test`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` works only in a `test`",
                fix: "Move it into a `test`, or remove it.",
                explain: "`assert` checks something in a test, `mock` replaces a function for a test, and `provide` hands a test a value its components require. Anywhere else the three are ordinary names. For a state that can't happen, `panic(\"…\")` stops with a message.",
            }
            S159 {
                meaning: "statement of another language, like `switch` or `throw`, or a keyword spelled wrong",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "Laros has no `{0}`",
                fix: "{1}",
                explain: "Laros's statements are `if` and `else`, `for`, which goes over a list, `while`, `match`, `return`, `break` and `continue`. Every branch and every body stands in braces. Errors are values: a function that can fail returns a `Result`, its caller decides with a `match` or a `?`, and nothing is thrown or caught.",
            }
        }
    };
}
