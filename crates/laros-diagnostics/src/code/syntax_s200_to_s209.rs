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
                explain: "A `match` compares a value with fixed values, types and the cases of a union. It doesn't look inside a list. The length of a list is a number, which a `match` can compare, and `names.first` and `names[0]` give you its items.",
            }
            S201 {
                meaning: "field or key without its value, like `Point { x, y }`",
                severity: Error,
                explain: "JavaScript fills a field from the variable of the same name. In Laros each field has its name, a `:` and its value, so you see where a value comes from. Braces with no type in front of them make a map, whose key is a value too: the key of `{ \"x\": 1 }` is the text, and that of `{ (x): 1 }` is what the variable `x` holds.",
            }
            S202 {
                meaning: "page, component or function without the `()` after its name, like `page Home { … }`",
                severity: Error,
                explain: "What a page, a component or a function takes stands in parentheses behind its name. They're there when it takes nothing, too, so everybody sees that `save()` can be called and `Cart` can't.",
            }
            S203 {
                meaning: "test in front of a `match` arm's `=>`, like `n if n > 1 =>` or `>= 90 =>`",
                severity: Error,
                explain: "The first case that fits runs, and no other case gets a turn after it. So a case has no test of its own in front of its arrow, as it has in Rust. An `if` behind the arrow says the same, with an `else` for when the test doesn't hold.",
            }
            S204 {
                meaning: "union written as in another language, like `union Shape { Circle, Square }`",
                severity: Error,
                explain: "A union has a `=` after its name and a `|` between its cases: `union Shape = Circle(number radius) | Square`. Each case is a name, and what it holds stands in parentheses behind it. Texts and numbers are no cases, so `\"open\" | \"closed\"` becomes `Open | Closed`. Neither is `null`: `Shape` always has a value, and where there may be none, you write `Shape?`.",
            }
            S205 {
                meaning: "`await` outside of a `derived`, like `Post post = await getPost(slug)`",
                severity: Error,
                explain: "A call to your server takes a moment. In a component, a page or a layout, a `derived` with an `await` waits for it: `derived Post post = await getPost(slug)`. What shows `post` appears once it's there, and it's loaded again when `slug` changes. A handler never waits: what a click starts there is an action, and its `status` says how far it is. In a function outside of them, each line waits for the one before it anyway, so there's no `await`.",
            }
            S206 {
                meaning: "`@` with a name that's no attribute, like `@pubic`, or an attribute in front of something else than it goes on, like `@length` on a page, or an `@allow` with a name that no warning has, or one that ships later, like `@queue`",
                severity: Error,
                explain: "An attribute stands in front of a declaration or a field and says something more about it: `@public` lets everybody call a function, and `@email` checks what's typed into a field. Each goes on certain ones only: `@email` on a field or a newtype, `@owner` on a tag's parameter. Laros has a fixed list of them, and you can't write your own, as you can in TypeScript, Java or C#. To run some code around a function, call it in there.",
            }
            S207 {
                meaning: "`requires` on a component, or with a `?`, like `requires Viewer?`",
                severity: Error,
                explain: "`requires Viewer` lets in only people who are signed in. It goes on a page, a layout or a function that the browser can call. A component can't turn anyone away, since the page around it is shown already. With a `?` it would let everyone in, and that's what `uses Viewer?` says: the value may be missing, and your code decides what happens then.",
            }
            S208 {
                meaning: "declaration or `<slot>` in a place that can't have it, like an `effect` inside an `if`",
                severity: Error,
                explain: "A component, a page or a layout has its state, its effects and its refs once, for as long as it's on the page. So `mut`, `derived`, `source`, `url mut`, `local mut`, `ref`, `mount` and `effect` stand directly in its body, outside of every `if`, `match` and `for`. What's inside of those comes and goes. A row that needs state of its own becomes a component. A layout shows its page there too, with one `children`: without it no page would show. A function runs from top to bottom and is done, so of these it can only have a `mut`. A `<slot>` fills a prop of the component that it's in, so it stands directly between the tags of one.",
            }
            S209 {
                meaning: "`requires` or `uses` on a function that can't have one",
                severity: Error,
                explain: "`requires` and `uses` go where a request comes in: on an exposed function, a raw route and a provider, and on pages and layouts. So the first line of each says who may come in and what it depends on. Any other function takes what it needs as a parameter: the exposed function reads `Viewer`, and passes `Viewer.id` on.",
            }
        }
    };
}
