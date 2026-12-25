//! The code table's S rows S140 to S149 — Syntax: expressions, patterns and literals.
//!
//! One link of the chain `code/mod.rs` calls `define_codes!` through: this file's rows are
//! appended to the rows before them, in table order, and handed to the next macro named.

macro_rules! syntax_codes_s140_to_s149 {
    ($next:ident $(, $rest:ident)* ; $($rows:tt)*) => {
        $next! {
            $($rest),* ;
            $($rows)*
            S140 {
                meaning: "type arguments after a value that isn't a name",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` can't stand here: type arguments go right after a function's name",
                fix: "Call the function by its name, like `name{0}(…)`, or remove `{0}`.",
                explain: "Type arguments say what a generic function's type parameters are, and only a function's own name can be generic: `firstN<number>(scores, count: 3)`. A function that a value holds, or that a call gives back, has no type parameters left to fill.",
            }
            S141 {
                meaning: "rate whose number isn't in decimal, or that has no duration after its `per`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0}",
                fix: "{1}",
                explain: "A rate is a decimal number, the word `per` and a duration: `10 per 1m`. A duration has a number and a unit, so ten in a minute are `10 per 1m`, and ten in a week are `10 per 7d`. Hex, binary and octal numbers stand anywhere else a `number` does.",
            }
            S142 {
                meaning: "case in a pattern whose name starts lowercase",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` isn't a case: a case's name starts with an uppercase letter",
                fix: "Write it as its union declares it, like `{1}`.",
                explain: "A pattern's first letter says what it is: `Circle(r)` and `Shape.Circle(r)` name a case, and a lowercase name on its own, `x`, matches anything and names it.",
            }
            S143 {
                meaning: "`@{ }` in a pattern's string",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "A case of a `match` has to be a fixed text, so you can't insert a value into it",
                fix: "To compare with a text that has a value in it, use an `if`, for example: `if (name == fullName) {{ … }}`.\nTo write the braces as text, put a `\\` in front of each: `\\{{` and `\\}}`.",
                explain: "The patterns of a `match` are compared with its value as they're written, so the compiler can tell which arms can match. A string worked out as the page runs is compared with `==`, in the arm of a name: `other => if (other == \"@{a}-@{b}\") … else …`.",
            }
            S144 {
                meaning: "`)`, `]` or `}` where a bracket of another kind closes",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` closes with `{1}`, and this is `{2}`",
                fix: "Write `{1}` here, or the `{3}` that this `{2}` closes.",
                explain: "Each bracket closes with its own kind: `(` with `)`, `[` with `]` and `{` with `}`. Where one of another kind stands and no bracket of that kind is open, it closes the innermost bracket, so the code after it is still read.",
            }
            S145 {
                meaning: "lambda with no `=>` after its parameters",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "a lambda's parameters are followed by `=>`, and here `{0}` follows them",
                fix: "Write {1} => {2}.",
                explain: "A lambda is its parameters, a `=>` and what it gives, which is a value, an assignment or a block: `(number n) => n * 2`, `() => { save() }`.",
            }
            S146 {
                meaning: "statement after a `match` arm's `=>`, with no braces",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` is a statement, which an arm holds only in braces",
                fix: "Put it in braces, like: => {{ {0} }}",
                explain: "After its `=>`, an arm holds a value, or an `if` or a `for` where the `match` allows a statement. Anything else goes in braces.",
            }
            S147 {
                meaning: "more than one thing after a `match` arm's `=>`, with no braces",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "an arm without braces holds one thing, and `{0}` is left over",
                fix: "{1}",
                explain: "An arm without braces is one value, or one statement where the `match` allows one, and it ends at its line's end. An arm with braces is a block, which holds any number of statements.",
            }
            S148 {
                meaning: "`)`, `]` or `}` too many, before the ones that close what's open",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "this `{0}` is one too many",
                fix: "Remove it.",
                explain: "Each `)`, `]` and `}` closes one bracket. The brackets open here have their own closes after this one, so it closes nothing.",
            }
            S149 {
                meaning: "word or operator of another language inside an expression, like `new`, `typeof` or `??=`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "Laros has no `{0}`",
                fix: "{1}",
                explain: "Some of what other languages write as a word or an operator, Laros writes in one way of its own. A class's name is called as it is, with no `new`. `is` tests a value's type, so there's no `typeof` and no `instanceof`, and no `as` claims a type that isn't tested. A type is all that `is` takes: a value is compared, as in `x == null` and `x != null`, and what isn't an `Admin` is `!(x is Admin)`. No `!` after a value claims that it isn't `null`: test it, or say why it's there, as in `user.orBug(\"signed in above\")`. A `?.` stands before a member's name alone. The boolean operators are `!`, `&&` and `||`. An assignment is `=`, `+=`, `-=`, `*=`, `/=` or `%=`, and any other operation is written out: `name = name ?? \"Guest\"`.",
            }
        }
    };
}
