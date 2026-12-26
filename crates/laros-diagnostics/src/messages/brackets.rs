//! Brackets, quotes and tags. What stays open, and what closes too much.

messages! {
    S004 {
        holes: [],
        text: "This comment never ends, so the rest of the file is part of it",
        help: ["Add `-->` where the comment ends. If there's another comment inside it, each of the two needs its own `-->`."],
    }
    S005 {
        holes: [],
        text: "--> ends a comment, and no comment is open here",
        help: ["Remove it, or add the <!-- it was meant to close."],
    }
    S007 {
        holes: [],
        text: "This string never ends, because its second `\"` is missing",
        help: [
            "If the text ends on this line, add a `\"` after it.",
            "To write text over several lines, put `\"\"\"` on a line above it and on a line below it.",
            "To put a line break into a short text, write `\\n`, for example: `\"first\\nsecond\"`.",
        ],
    }
    S016 {
        holes: [example],
        text: "this url( is never closed, so it ends at the end of its line",
        help: ["Close it with ) on the same line: «example»."],
    }
    S021 {
        holes: [open, close],
        text: "this `«open»` is never closed",
        help: ["Close it with «close»."],
    }
    S022 {
        holes: [close, open],
        text: "this `«close»` closes nothing: no `«open»` is open here",
        help: ["Remove it, or add the `«open»` it was meant to close."],
    }
    S030 {
        holes: [],
        text: "The two `\"\"\"` each need a line without any text",
        help: ["Start the text on the line below the first `\"\"\"`, and put the last one on a line of its own."],
    }
    S046 {
        holes: [sign],
        unsaid: "«sign»",
        text: "The code after this `@{` has to end on the same line",
        help: ["If it's too long for that, work it out in a variable first, and use only the name here, for example: `@{total}`."],
    }
    S047 {
        holes: [],
        text: "this attribute value is never closed",
        help: ["Close it with `\"`."],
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
    S063 {
        holes: [],
        text: "text precedes the closing \"\"\" on its line, and a \"\"\" closing delimiter starts its line",
        help: ["Put the closing \"\"\" on its own line."],
    }
    S064 {
        holes: [line, indent, other_line, other_indent],
        unsaid: "«line» «indent» «other_line» «other_indent»",
        text: "Some lines of this text start with tabs, and others with spaces",
        help: ["Use the same for all of them. Laros takes away what they have in common, and it can't tell how many spaces a tab stands for."],
    }
    S081 {
        holes: [],
        text: "this `(` is never closed, so the case's fields end at the `=>`",
        help: ["Close it with `)` after the case's fields."],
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
    S105 {
        holes: [found, right],
        text: "`«found»` has a `?` too many: a type takes one",
        help: ["Write `«right»?`."],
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
        text: "`«open»` closes with `«right»`, and this is `«wrong»`",
        help: ["Write `«right»` here, or the `«other»` that this `«wrong»` closes."],
    }
    S148 {
        holes: [close],
        text: "this `«close»` is one too many",
        help: ["Remove it."],
    }
}
