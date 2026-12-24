//! The code table's S rows S170 to S179 — Syntax: expressions, patterns, literals and
//! types, continued.
//!
//! One link of the chain `code/mod.rs` calls `define_codes!` through: this file's rows are
//! appended to the rows before them, in table order, and handed to the next macro named.

macro_rules! syntax_codes_s170_to_s179 {
    ($next:ident $(, $rest:ident)* ; $($rows:tt)*) => {
        $next! {
            $($rest),* ;
            $($rows)*
            S170 {
                meaning: "pattern after `is`, like `shape is Circle(r)`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "a pattern can't follow `is`",
                fix: "To look inside a case, use `match`. To compare with a whole value, use `==`.",
                explain: "On the right of `is` goes a type, or a union's case without its fields: `plan is Free`. It answers yes or no, and names nothing inside the value. An arm of a `match` does both: `Circle(r) => r * 2`.",
            }
            S171 {
                meaning: "blank between a number and its unit (`5 s`, `5 seconds`)",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "a unit touches its number, and `{0}` has a blank between them",
                fix: "Write `{1}`.",
                explain: "A duration, a size and a percentage are one word each: `300ms`, `1kB`, `50pct`. After a blank, a unit's letters are an ordinary name, and so is `seconds`. The units are `ms`, `s`, `m`, `h` and `d`, then `B`, `kB`, `MB` and `GB`, and `pct`. A week is `7d`.",
            }
            S172 {
                meaning: "record or tuple written where one type goes, like `{ name: string }`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` isn't a type: a record is declared, and has a name",
                fix: "Declare it at the file's top level, like `{1}`, and write `{2}` here.",
                explain: "A type is a name, so what a value holds is written once, where its record is declared, and every message, page and file calls it by that name. Two values that go together are a record too: each has a name of its own, which says more than its place in a list.",
            }
            S173 {
                meaning: "`=` or `+=` after a value, where no assignment can stand, like `if (a = b)`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0}",
                fix: "{1}",
                explain: "An assignment is a statement. It gives a variable its value and has none itself, so nothing can use one as a value. A comparison is written `==`. A `:` stands between a name and its value in a call, a record and a map: `save(title: \"Tea\")`. Where the assignment is meant, it goes on a line of its own above, and its variable is used here.",
            }
            S174 {
                meaning: "type written before a name and again after it, like `number a: number`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "the type of `{0}` is written twice",
                fix: "{1}",
                explain: "A name's type stands before it, once: `number a = 1`. Other languages write it after the name, behind a `:`, and Laros has no such place for it.",
            }
            S175 {
                meaning: "field in an `interface`, like `name: string`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "an interface holds only functions, and `{0}` is a field",
                fix: "{1}",
                explain: "In TypeScript an `interface` lists what a value holds. In Laros a `record` does that: `record User { string name; number age }`. Nothing inherits, so a record has the fields of a type that the `interface` extends written in it too. An `interface` lists the functions a type has, each as its signature, and an `impl` writes them for one type.",
            }
            S176 {
                meaning: "variable declared in a condition, like `if (let user = find())`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "a condition can't declare a variable",
                fix: "Declare `{0}` on the line above, and test it here.",
                explain: "A condition is a value that's true or false, and a declaration is a statement. With the variable on a line of its own above, the condition says what it tests about it: `User? user = find()`, then `if (user != null)`.",
            }
            S177 {
                meaning: "name of a type, a case, a component, a page, a store, a tag or a theme that starts with a lowercase letter",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0} start with an uppercase letter",
                fix: "{1}",
                explain: "The first letter of a name says what it is wherever it's used: `<Card>` is a component and `<div>` an element, and a bare `Pro` is a case of a union. So the names of types, cases, components, pages, layouts, stores, tags and themes start with an uppercase letter, and all others with a lowercase one.",
            }
            S178 {
                meaning: "newtype with its base type after an `=`, like `newtype Email = string`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0}",
                fix: "{1}",
                explain: "A newtype is a type of its own with the same value as its base type, and it's written as the call that makes one: `newtype Email(string)`, and then `Email(\"ana@example.com\")`. It isn't another name for the base type, as `type Email = string` is in TypeScript.",
            }
            S179 {
                meaning: "component, page or layout written as in React, like `function Card({ title }) { return <p>…</p> }`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` is {1}, written as in React",
                fix: "Write `{2} {{ … }}`, with {3}its markup in the body and no `return`{4}.",
                explain: "A component is no function and no class: it starts with its own word, and each of its props is a parameter with a type and a name, as in `component Card(string title) { <p>@{title}</p> }`. Its body shows its markup where it stands, and shows it again when a value in it changes, so there's nothing to return. A page and a layout are written the same way, with `page` and `layout`.",
            }
        }
    };
}
