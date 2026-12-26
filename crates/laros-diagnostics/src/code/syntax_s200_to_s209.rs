//! The code table's S rows from S200 to S209.
//!
//! One link of the chain `code/mod.rs` calls `define_codes!` through: this file's rows are
//! appended to the rows before them, in table order, and handed to the next macro named.

macro_rules! syntax_codes_s200_to_s209 {
    ($next:ident $(, $rest:ident)* ; $($rows:tt)*) => {
        $next! {
            $($rest),* ;
            $($rows)*
            S200 {
                meaning: "list as a pattern of a `match`, like `[]` or `[first, second]`",
                severity: Error,
                lint: None,
                count_in_text: false,
                explain: "A `match` compares a value with fixed values, types and the cases of a union. It doesn't look inside a list. The length of a list is a number, which a `match` can compare, and `names.first` and `names[0]` give you its items.",
            }
            S201 {
                meaning: "field or key without its value, like `Point { x, y }`",
                severity: Error,
                lint: None,
                count_in_text: false,
                explain: "JavaScript fills a field from the variable of the same name. In Laros each field has its name, a `:` and its value, so you see where a value comes from. Braces with no type in front of them make a map, whose key is a value too: `{ x: 1 }` has the key that's in the variable `x`.",
            }
            S202 {
                meaning: "page, component or function without the `()` after its name, like `page Home { … }`",
                severity: Error,
                lint: None,
                count_in_text: false,
                explain: "What a page, a component or a function takes stands in parentheses behind its name. They're there when it takes nothing, too, so everybody sees that `save()` can be called and `Cart` can't.",
            }
            S203 {
                meaning: "`if` between a `match` arm's pattern and its `=>`",
                severity: Error,
                lint: None,
                count_in_text: false,
                explain: "The first case that fits runs, and no other case gets a turn after it. So a case has no test of its own in front of its arrow, as it has in Rust. An `if` behind the arrow says the same, with an `else` for when the test doesn't hold.",
            }
            S204 {
                meaning: "union written as in another language, like `union Shape { Circle, Square }`",
                severity: Error,
                lint: None,
                count_in_text: false,
                explain: "A union has a `=` after its name and a `|` between its cases: `union Shape = Circle(number radius) | Square`. Each case is a name, and what it holds stands in parentheses behind it. Texts and numbers are no cases, so `\"open\" | \"closed\"` becomes `Open | Closed`. Neither is `null`: `Shape` always has a value, and where there may be none, you write `Shape?`.",
            }
        }
    };
}
