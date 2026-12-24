//! The code table's S rows S120 to S139 — Syntax: tags, attributes and content.
//!
//! One link of the chain `code/mod.rs` calls `define_codes!` through: this file's rows are
//! appended to the rows before them, in table order, and handed to the next macro named.

macro_rules! syntax_codes_s120_to_s139 {
    ($next:ident $(, $rest:ident)* ; $($rows:tt)*) => {
        $next! {
            $($rest),* ;
            $($rows)*
            S120 {
                meaning: "attribute's value written neither in double quotes nor in `@{ }`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "an attribute's value goes in double quotes, or in @{{ }} when it's code",
                fix: "Write `{0}`.",
                explain: "An attribute is `name=\"text\"`, `name=@{value}` or a bare `name`. HTML's unquoted and single-quoted values, and the `{…}`, `${…}` and `#{…}` of other languages, aren't Laros's.",
            }
            S121 {
                meaning: "tag's name with a `:` or a `.` in it",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` can't name a tag: a tag's name is made of letters, digits, `_` and `-`",
                fix: "{1}",
                explain: "A tag names an element or a component with one name: `<rect>`, `<my-widget>`, `<CardHeader>`. It has no namespace before a `:`, and no part after a `.`. React's `<React.Fragment>` needs nothing in its place: markup holds any number of children side by side.",
            }
            S122 {
                meaning: "closing tag that misspells or leaves out the name of the element it closes",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "</{0}> doesn't match the <{1}> it closes",
                fix: "Write </{1}>.",
                explain: "An element closes with its own name, in the same letter case: `<div>` with `</div>`.",
            }
            S123 {
                meaning: "closing tag of an element that never has one, like `br`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "</{0}> closes nothing: no <{0}> is open here",
                fix: "Remove it.",
                explain: "HTML's void elements, like `<br>`, `<img>` and `<input>`, hold nothing and count as closed straight away, so they have no closing tag.",
            }
            S124 {
                meaning: "`<>`, a tag with no name, as JSX writes a fragment",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "a tag needs a name, and `<>` has none",
                fix: "Remove it and its `</>`: markup holds any number of children side by side.",
                explain: "JSX groups children in `<>…</>`. In Laros an element, a block and a component's body each take any number of children, so there's nothing to group.",
            }
            S125 {
                meaning: "`@{ }` in markup with nothing in it",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "this @{{ }} is empty, and it inserts the value written in it",
                fix: "Write a value between its braces, or remove it.",
                explain: "An insertion holds constants, if it needs any, and then the value it inserts: `@{product.name}`.",
            }
            S126 {
                meaning: "`@for` with no `key`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "this @for shows a row per item, and it has no key",
                fix: "Add one, like: {0}.",
                explain: "A row's `key` tells its item from every other, so a row keeps its element and its state when the list changes.",
            }
            S127 {
                meaning: "`@catch` whose parentheses hold anything but two names",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "a @catch takes two names, for the failure and its context, and no types",
                fix: "Write `{0}`.",
                explain: "`@catch (err, ctx) { … }` names the failure that reached the `<Boundary>` and what's known about it. Their types are always the same, so neither is written.",
            }
            S128 {
                meaning: "`@catch` anywhere but as a `<Boundary>`'s last child",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "@catch stands only inside a <Boundary>, as its last child",
                fix: "Move it to the end of a <Boundary>, or remove it.",
                explain: "A `<Boundary>` shows its `@catch` in place of its other children when one of them fails, so it has one, after them all.",
            }
            S129 {
                meaning: "attribute written more than once on one tag",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` is on this tag already",
                fix: "Keep one of them.",
                explain: "A tag sets each attribute once, so there's never a question which value counts.",
            }
            S130 {
                meaning: "`else` straight after the block of an `@if`'s last `else`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "this else follows the last else of its @if, so there's nothing for it to continue",
                fix: "Put its block before the last `else {{ … }}`, or remove it. To show the text \"else\", write `@{{\"else\"}}`.",
                explain: "An `@if` has one block, any number of `else if` blocks, and then one last `else`, which shows whenever nothing before it does.",
            }
            S131 {
                meaning: "closing tag with no name, where there's nothing for it to close",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "this closing tag has no name, and there's nothing here for it to close",
                fix: "Remove it.",
                explain: "A closing tag names the element it closes. One without a name is taken for the innermost element's, unless none is open or that one's own closing tag follows.",
            }
        }
    };
}
