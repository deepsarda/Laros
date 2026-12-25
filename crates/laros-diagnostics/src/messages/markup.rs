//! Tags and page text. What a tag, an attribute and the text between them are made of.

messages! {
    H002 {
        holes: [],
        text: "this <img> has no alt",
        help: ["Add alt=\"...\" that describes the image, or alt=\"\" if it's purely decorative."],
    }
    S015 {
        holes: [or],
        text: "a < in text always starts a tag or a comment, and this one starts neither",
        help: ["Write &lt; for the character«or»."],
    }
    S025 {
        holes: [found, word, missing, fix, text, escaped],
        text: "`«found»` looks like «word» without «missing»",
        help: ["«fix» To show the text \"«text»\", write `«escaped»`."],
    }
    S027 {
        holes: [],
        text: "head must come first in a page's or a layout's body, and here something stands above it",
        help: ["Move head { … } to the top of the body."],
    }
    S028 {
        holes: [],
        text: "style must come last in a body, and here something stands below it",
        help: ["Move style { … } to the end of the body, and keep one style block per body."],
    }
    S029 {
        holes: [],
        text: "a page or layout can have only one `head` block",
        help: ["Merge the entries into a single `head { ... }` block at the top of the body."],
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
        text: "`«found»` can't stand among a tag's attributes",
        help: ["Remove it, or write an attribute: name=\"text\" or name=@{value}."],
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
        text: "this @for shows a row per item, and it has no key",
        help: ["Add one, like: «example»."],
    }
    S127 {
        holes: [right],
        text: "a @catch takes two names, for the failure and its context, and no types",
        help: ["Write `«right»`."],
    }
    S128 {
        holes: [],
        text: "@catch stands only inside a <Boundary>, as its last child",
        help: ["Move it to the end of a <Boundary>, or remove it."],
    }
    S129 {
        holes: [name],
        text: "`«name»` is on this tag already",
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
        text: "`«word»` in page text needs an @",
        help: ["Write @«word» (…) { … }."],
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
