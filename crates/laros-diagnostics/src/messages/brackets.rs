//! Brackets, quotes and tags. What stays open, and what closes too much.

messages! {
    S004 {
        holes: [],
        text: "This comment never ends, so the rest of the file is part of it",
        help: ["Add `-->` where the comment ends. If there's another comment inside it, each of the two needs its own `-->`."],
    }
    S007 {
        MissingQuote {
            holes: [],
            text: "This string never ends, because its second `\"` is missing",
            help: [
                "If the text ends on this line, add a `\"` after it.",
                "To write text over several lines, put `\"\"\"` on a line above it and on a line below it.",
                "To put a line break into a short text, write `\\n`, for example: `\"first\\nsecond\"`.",
            ],
            quick_fix: 0 => "writes `\"` at the line's end, where nothing but the text follows",
        }
        EndsInABackslash {
            holes: [],
            text: "This string never ends, because `\\\"` writes a `\"` into the text",
            help: [
                "To end the text with a `\\`, write two, for example: `\"C:\\\\temp\\\\\"`.",
                "To write a `\"` into the text, the string still needs its own `\"` at the end, for example: `\"She said \\\"hi\\\"\"`.",
            ],
            quick_fix: 0 => "writes the second `\\` in front of the last `\"`",
        }
    }
    S021 {
        Brace {
            holes: [],
            text: "This `{` is never closed",
            help: ["Add the missing `}` where the block ends. If this one looks fine, check the other blocks nearby: Laros goes by how the lines are indented."],
        }
        Bracket {
            holes: [open, close],
            text: "This `«open»` is never closed",
            help: ["Add the missing `«close»`."],
            quick_fix: 0 => "writes it",
        }
        BracketSomeLinesAbove {
            holes: [open, close, line],
            text: "This `«open»` is never closed",
            help: ["Add the missing `«close»` somewhere before line «line»."],
        }
        Types {
            holes: [],
            text: "This `<` is never closed",
            help: ["Add the missing `>` after the type inside, for example: `List<string>`."],
        }
        Value {
            holes: [],
            text: "This `@{` is never closed",
            help: [
                "To insert a value, add the missing `}` after the value, for example: `@{name}`.",
                "To write the text `@{` itself, put a `\\` in front: `\\@{`.",
            ],
            quick_fix: 1 => "writes `\\` in front",
        }
        LongString {
            holes: [],
            text: "This `\"\"\"` is never closed",
            help: ["Add another `\"\"\"` below the text, on a line of its own."],
        }
        Tag {
            holes: [],
            text: "This tag is never closed",
            help: [
                "If there's something inside it, add the missing `>`, for example: `<p class=\"note\">`.",
                "If there's nothing inside it, write `/>`, for example: `<Card title=\"News\" />`.",
            ],
        }
        Attribute {
            holes: [],
            text: "This `\"` is never closed",
            help: ["Add the missing `\"` where the value ends, for example: `class=\"note\"`."],
        }
        AddressInAStyle {
            holes: [],
            text: "This `url(` is never closed",
            help: ["Add the missing `)` after the address, on the same line."],
            quick_fix: 0 => "writes `)` where the address ends",
        }
    }
    S022 {
        holes: [close, open],
        text: "This `«close»` doesn't close anything",
        help: [
            "If it's one too many, take it out.",
            "If the start is missing, add the `«open»` that it should close.",
        ],
        quick_fix: 0 => "takes it out",
    }
    S030 {
        SeveralLines {
            holes: [],
            text: "The two `\"\"\"` each need a line without any text",
            help: ["Start the text on the line below the first `\"\"\"`, and put the last one on a line of its own."],
        }
        OneLine {
            holes: [],
            text: "The two `\"\"\"` each need a line without any text",
            help: [
                "For a text on one line, use a single `\"` at both ends, for example: `\"Hello\"`.",
                "For a text over several lines, start it on the line below the first `\"\"\"`, and put the last one on a line of its own.",
            ],
            quick_fix: 0 => "writes a single `\"` at both ends",
        }
    }
    S046 {
        holes: [],
        text: "The code after this `@{` has to end on the same line",
        help: ["If it's too long for that, work it out in a variable first, and use only the name here, for example: `@{total}`."],
    }
    S061 {
        Named {
            holes: [name],
            text: "`</«name»>` doesn't close anything, because no `<«name»>` is open here",
            help: [
                "If it's left over, take it out.",
                "If the start is missing, add `<«name»>` in front of what it should hold.",
            ],
        }
        NoName {
            holes: [],
            text: "`</>` doesn't close anything",
            help: ["Take it out."],
        }
    }
    S064 {
        holes: [],
        text: "Some lines of this text start with tabs, and others with spaces",
        help: ["Use the same for all of them. Laros takes away what they have in common, and it can't tell how many spaces a tab stands for."],
    }
    S082 {
        holes: [name],
        text: "`<«name»>` is never closed",
        help: [
            "If there's something inside it, add `</«name»>` after that.",
            "If there's nothing inside it, end the tag itself with `/>`: `<«name» />`.",
        ],
    }
    S083 {
        StillOpen {
            holes: [name, outer],
            text: "`<«name»>` is still open here, where `</«outer»>` ends the tag around it",
            help: [
                "If there's something inside it, add `</«name»>` after that.",
                "If there's nothing inside it, end the tag itself with `/>`: `<«name» />`.",
            ],
        }
        WrongWayRound {
            holes: [name, outer],
            text: "`</«outer»>` comes too early, because the `<«name»>` inside it is still open",
            help: ["Swap `</«outer»>` and `</«name»>`. The tag that starts last ends first."],
        }
    }
    S122 {
        holes: [name, open],
        text: "`</«name»>` doesn't match `<«open»>`, the tag it should close",
        help: ["Write `</«open»>` instead."],
    }
    S123 {
        HoldsNothing {
            holes: [name],
            text: "`<«name»>` doesn't need a closing tag, because nothing can be inside it",
            help: ["Take out the `</«name»>`."],
        }
        LineBreak {
            holes: [],
            text: "`<br>` doesn't have a closing tag",
            help: ["Write `<br>` instead."],
        }
    }
    S144 {
        holes: [open, right, wrong, other],
        text: "This `«wrong»` can't close a `«open»`",
        help: [
            "To close the `«open»`, write `«right»` instead.",
            "If the `«wrong»` is right, add the `«other»` that it should close.",
        ],
        quick_fix: 0 => "writes `«right»`",
    }
    S148 {
        holes: [close],
        text: "There's one `«close»` too many here",
        help: ["Take it out."],
        quick_fix: 0 => "takes it out",
    }
}
