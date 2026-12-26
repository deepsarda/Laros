//! Tags and page text. What a tag, an attribute and the text between them are made of.

messages! {
    H002 {
        holes: [],
        text: "This picture doesn't have an `alt`, the text for people who can't see it",
        help: [
            "If the picture shows something, say what, for example: `alt=\"A red bicycle\"`.",
            "If it's only decoration, write `alt=\"\"`. Then screen readers skip it.",
        ],
    }
    S015 {
        holes: [or],
        unsaid: "«or»",
        text: "A `<` starts a tag on a page, and this one doesn't",
        help: ["To show the sign itself, write `&lt;` instead."],
    }
    S025 {
        holes: [found, word, missing, fix, text, escaped],
        text: "`«found»` looks like «word» without «missing»",
        help: ["«fix» To show the text \"«text»\", write `«escaped»`."],
    }
    S027 {
        holes: [],
        text: "The `head` goes at the very top of a page or a layout",
        help: ["Move it there, above everything else between the braces."],
    }
    S028 {
        holes: [],
        text: "The `style` goes at the very end, below everything else",
        help: ["Move it there, just above the last `}`. If there's one already, put these rules into it."],
    }
    S029 {
        holes: [],
        text: "There's already a `head` above, and a page can only have one",
        help: ["Move these lines into the first one."],
    }
    S033 {
        holes: [r#where],
        text: "head can only stand at the top of a page's or a layout's body, and this one is inside «where»",
        help: ["Move head { … } to the top of a page's or a layout's body."],
    }
    S036 {
        holes: [r#where],
        text: "style can only stand at the end of a component's, a page's or a layout's body, and this one is inside «where»",
        help: ["Move style { … } to the end of a component's, a page's or a layout's body."],
    }
    S078 {
        holes: [found],
        unsaid: "«found»",
        text: "This doesn't belong in a tag",
        help: [
            "To add an attribute, write a name, a `=` and its value, for example: `class=\"note\"` or `title=@{name}`.",
            "To add an attribute only sometimes, put the `if` in its value, for example: `class=@{if (open) \"wide\" else null}`.",
            "To show something between the tags, move it behind the `>`.",
            "If it's left over, take it out.",
        ],
    }
    S097 {
        holes: [found],
        text: "`«found»` can't stand in head, which holds fields and meta(…) and link(…) lines",
        help: ["Write a field, like title: …, or a meta(…) or link(…) line."],
    }
    S120 {
        holes: [right],
        text: "an attribute's value goes in double quotes, or in @{ } when it's code",
        help: ["Write `«right»`."],
    }
    S121 {
        holes: [name, fix],
        text: "`«name»` can't name a tag: a tag's name is made of letters, digits, `_` and `-`",
        help: ["«fix»"],
    }
    S126 {
        holes: [example],
        unsaid: "«example»",
        text: "This `@for` needs a `key`, so that Laros can tell its items apart when the list changes",
        help: ["Write what's different for each of them after a `;`, for example: `@for (Todo todo of todos; key todo.id) { … }`."],
    }
    S127 {
        holes: [right],
        unsaid: "«right»",
        text: "A `@catch` always has two names in its parentheses, without types",
        help: ["Write it this way, for example: `@catch (error, ctx) { … }`. The first is what went wrong. With the second, you can offer to try again: `ctx.retry()`."],
    }
    S128 {
        holes: [],
        text: "A `@catch` only works as the last thing inside a `<Boundary>`",
        help: [
            "To show something else when a part of the page fails, put that part and the `@catch` in one, for example: `<Boundary><Cart />@catch (error, ctx) { <p>Something broke.</p> }</Boundary>`.",
            "To handle an error in code, use a `match`, for example: `match (load()) { Ok(todo) => todo.title; Err(error) => \"failed\" }`.",
        ],
    }
    S129 {
        holes: [name],
        text: "This tag already has a `«name»`",
        help: ["Keep one of them."],
    }
    S191 {
        InPageText {
            holes: [brace],
            text: "braces in page text show up on the page as written",
            help: ["Write @{name} for a value, or «brace» for a real brace."],
        }
        BehindAnEscapedWord {
            holes: [word],
            text: "Behind `\\@«word»`, the braces need a `\\` too",
            help: ["Put one in front of each: `\\{` and `\\}`."],
        }
        BesideOtherText {
            holes: [fix],
            text: "Without an `@` in front, these braces would just be text",
            help: ["«fix»"],
        }
        WholeValue {
            holes: [fix],
            text: "Between the quotes of an attribute, a value needs an `@` in front of its braces",
            help: ["«fix»"],
        }
        TwoPairs {
            holes: [value],
            text: "`«value»` only needs one pair of braces",
            help: [
                "To insert the value, write it without the inner braces: `@{«value»}`.",
                "To show braces around the value, put a `\\` in front of each: `\\{@{«value»}\\}`.",
            ],
        }
    }
    S192 {
        holes: [word],
        text: "This `«word»` would show up on your page as text",
        help: [
            "If it's code, put an `@` in front: `@«word»`.",
            "If it's part of your text, put a `\\` in front of each brace: `\\{` and `\\}`.",
        ],
    }
    S193 {
        DollarSign {
            holes: [],
            text: "In Laros, a value goes in `@{ }`, not in `${ }`",
            help: [
                "To insert a value, write an `@` in place of the `$`, for example: `Hello @{name}`.",
                "To write a `$` in front of the value, use both signs, for example: `$@{price}`.",
                "To write the text `${` itself, put a `\\` in front of each brace: `$\\{` and `\\}`.",
            ],
        }
        BehindABackslash {
            holes: [],
            text: "In Laros, a value goes in `@{ }`, not in `${ }`",
            help: [
                "To write the text `${` itself, put a `\\` in front of each brace: `$\\{` and `\\}`.",
                "To insert a value, write `@{ }` instead, for example: `@{name}`.",
                "To write a `\\` and then a value, double the `\\`, for example: `\\\\@{name}`.",
            ],
        }
    }
}
