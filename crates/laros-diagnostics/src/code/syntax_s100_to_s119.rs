//! The code table's S rows S100 to S119 — Syntax: the declarations of a file's top level and
//! their members.
//!
//! One link of the chain `code/mod.rs` calls `define_codes!` through: this file's rows are
//! appended to the rows before them, in table order, and handed to the next macro named.

macro_rules! syntax_codes_s100_to_s119 {
    ($next:ident $(, $rest:ident)* ; $($rows:tt)*) => {
        $next! {
            $($rest),* ;
            $($rows)*
            S100 {
                meaning: "function with no body",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` has no body",
                fix: "Write its body after its header, between `{{` and `}}`.",
                explain: "A function's header is followed by its body, a block in `{ }`: `function void f() { … }`. Only a function an `interface` lists has none, since it says what the types that implement it must have.",
            }
            S101 {
                meaning: "function in an `interface` with more than its signature",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "a function in an interface is a signature, so it can't have {0}",
                fix: "Write only `function`, its return type, its name and its parameters.",
                explain: "An `interface` lists the functions a type must have, each as a signature: a function declaration with no body, no attributes, no type parameters and no clauses. Each `impl` of the interface writes the body, and its attributes.",
            }
            S102 {
                meaning: "`void` written as the type of a variable, a parameter or a field",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` can't have the type `void`: there would be nothing to put in it",
                fix: "Write the type of the value it holds, or remove `{0}`.",
                explain: "`void` is the return type of a function that gives nothing back. A variable, a field or a parameter holds a value, so it can't have it.",
            }
            S103 {
                meaning: "declared name with no type before it",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` has no {1}",
                fix: "Write it before the name, like `{2}`.",
                explain: "A parameter, a field and a constant are a type and then a name, `string title`, and a function's return type stands before its name: `function void save()`. Nothing guesses a type that isn't written.",
            }
            S104 {
                meaning: "type written after the name it's for, as in TypeScript",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` is in TypeScript's order: in Laros the type comes first",
                fix: "Write `{1}`.",
                explain: "Laros writes a type before the name it's for, with no `:` between them: `string title`, and `function void save()`. A value that may be missing has a `?` after its type: `string? note`.",
            }
            S105 {
                meaning: "more than one `?` after a type",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` has a `?` too many: a type takes one",
                fix: "Write `{1}?`.",
                explain: "`?` after a type says its value may be `null`. A type either allows `null` or doesn't, so a second `?` would add nothing.",
            }
            S106 {
                meaning: "constant's name that starts with an uppercase letter",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "constant names start with a lowercase letter",
                fix: "Rename `{0}` to `{1}`.",
                explain: "The name of a function, a constant or a field you declare starts with a lowercase letter, and the name of a type starts with an uppercase one, so a name says which it is wherever it's used.",
            }
            S107 {
                meaning: "`_` or a number written where a name goes",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` isn't a name: {1}",
                fix: "Write a name that starts with a letter.",
                explain: "A name starts with a letter or `_`, and holds letters, digits and `_`. A `_` on its own isn't one: it's the wildcard in patterns.",
            }
            S108 {
                meaning: "parameter taken apart in braces, as JavaScript does",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` can't stand in for a parameter, which is a type and a name",
                fix: "Write a type and a name, like `Point point`, and read its fields in the body, like `point.x`.",
                explain: "JavaScript takes an argument apart in the parameter list, `function f({ a }) { … }`. In Laros a parameter is a type and a name, and the body reads the fields it needs: `point.x`.",
            }
            S109 {
                meaning: "field, or parameter of a `tag` or a lambda, with a default value or parameters it can't have",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0} is a type and a name, so it can't have {1}",
                fix: "{2}",
                explain: "A field, and a parameter of a `tag` or a lambda, are a type and a name: `Circle(number radius)`, `(number n) => n * 2`. Of these, only a field of a record or a `collection` may have a default value, and none is written as a function's signature: a function held in one has a function type, `(number) => void changed`.",
            }
            S110 {
                meaning: "attribute on a parameter of a function, a component, a page or a layout",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "a parameter of {0} takes no attributes",
                fix: "Remove `{1}`. A record's fields take attributes, so a record can hold a value that needs one.",
                explain: "Attributes stand before a declaration, a field of a record or a `collection`, a union's member, a case's field, a `tag`'s parameter and a variable of `env`. A parameter of a function, a component, a page or a layout takes none.",
            }
            S111 {
                meaning: "empty parentheses after the name of a union's case or a `tag`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "the parentheses of `{0}` have nothing in them",
                fix: "Write `{0}` without them.",
                explain: "A union's case with no fields, and a `tag` with no parameters, are written with no parentheses: `union Size = Small | Large`, `tag Catalog`.",
            }
            S112 {
                meaning: "type arguments where only a type's name goes",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "only a type's name goes here, so `{0}` can't follow it",
                fix: "Write `{1}` alone.",
                explain: "`session`, and the `requires` and `uses` clauses, name a type and nothing more, and a `where` clause names a type parameter before its `is`, so no type arguments follow the name.",
            }
            S113 {
                meaning: "type arguments in a record literal",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "a record is built by its name alone, so `{0}` can't stand between `{1}` and its fields",
                fix: "Declare the value with its type instead, like `{1}{0} value = {1} {{ … }}`.",
                explain: "A record literal is the record's name and its fields: `Page { items: [] }`. What its type parameters stand for comes from the fields' values, or from the type the value is declared with: `Page<Todo> page = Page { items: [] }`.",
            }
            S114 {
                meaning: "type parameters on a declaration that takes none",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0} takes no type parameters",
                fix: "{1}",
                explain: "A record, a union, a function and a component you declare can have type parameters. No other declaration can, like a page, a store, an `interface` or a `theme`, and neither can an `impl` or the type in one. A generic function does what a method on every `Paged<T>` would: `function boolean isEmpty<T>(Paged<T> page)`.",
            }
            S115 {
                meaning: "attribute, `export` or `expose` with no declaration after it",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` has no declaration after it",
                fix: "Remove it, or write the declaration it belongs to after it.",
                explain: "An attribute, `export` and `expose` are parts of the declaration that follows them. An import and a setup statement are no declarations, so nothing stands before them.",
            }
            S116 {
                meaning: "keyword of markup written as an attribute",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` belongs to markup, so it can't stand before a declaration",
                fix: "Remove it, or move it into a component's markup.",
                explain: "`@if`, `@else`, `@for`, `@match` and `@catch` switch from markup to code. Before a declaration an `@` starts an attribute, and none of the five is one.",
            }
            S117 {
                meaning: "`import` below a declaration or a setup statement",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "an import can't stand below a declaration: imports come first",
                fix: "Move it to the top of the file, above every declaration.",
                explain: "A file starts with its imports, and its declarations and setup statements follow, so what a file uses is read in one place.",
            }
            S118 {
                meaning: "line of a `store` that's neither a value nor a function",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "a store holds values and functions, so `{0}` can't stand in it",
                fix: "{1}",
                explain: "A `store` declares values, `mut number count = 0`, and functions that change them. A `ref` names an element, and `mount` and `effect` run after their component's markup first appears, so all three need markup of their own, and a store has none. A statement runs only when a function that holds it is called.",
            }
            S119 {
                meaning: "design token's value that's neither a string nor a number with a CSS unit",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` isn't a token's value, which is a string, or a number with or without a CSS unit",
                fix: "Write `{1}`.",
                explain: "In `tokens` and `theme`, a value is a string whose text is the CSS value, `\"#1a1a1a\"` or `\"0 1px 2px black\"`, or a number with or without a CSS unit, touching it: `4px`, `1.5rem`, `700`.",
            }
        }
    };
}
