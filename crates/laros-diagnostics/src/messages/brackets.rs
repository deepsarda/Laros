//! Brackets, quotes and tags. What stays open, and what closes too much.

messages! {
    S004 {
        holes: [],
        text: "this <!-- is never closed, so the comment runs to the end of the file",
        help: ["Close it with -->. A <!-- inside a comment opens another one, which needs its own -->."],
    }
    S005 {
        holes: [],
        text: "--> ends a comment, and no comment is open here",
        help: ["Remove it, or add the <!-- it was meant to close."],
    }
    S007 {
        holes: [],
        text: "this string isn't closed before the end of its line",
        help: ["Close it with `\"`, or use `\\n` or a `\"\"\"` string for text that spans lines."],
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
        text: "text follows the opening \"\"\" on its line, and a \"\"\" string starts on the next line",
        help: ["Move the text to the line below the \"\"\"."],
    }
    S046 {
        holes: [sign],
        text: "this `«sign»` isn't closed on its line",
        help: ["Put the expression on one line, or compute it into a constant first."],
    }
    S047 {
        holes: [],
        text: "this attribute value is never closed",
        help: ["Close it with `\"`."],
    }
    S061 {
        holes: [name],
        text: "</«name»> closes nothing: no <«name»> is open here",
        help: ["Remove it, or add the <«name»> it was meant to close."],
    }
    S063 {
        holes: [],
        text: "text precedes the closing \"\"\" on its line, and a \"\"\" closing delimiter starts its line",
        help: ["Put the closing \"\"\" on its own line."],
    }
    S064 {
        holes: [line, indent, other_line, other_indent],
        text: "line «line» of this string is indented with «indent», and line «other_line» with «other_indent», so they share no indentation",
        help: ["Indent every line of the string the same way: all tabs, or all spaces."],
    }
    S081 {
        holes: [],
        text: "this `(` is never closed, so the case's fields end at the `=>`",
        help: ["Close it with `)` after the case's fields."],
    }
    S082 {
        holes: [name],
        text: "<«name»> is never closed",
        help: ["Close it with `</«name»>`."],
    }
    S083 {
        holes: [name, outer, before],
        text: "<«name»> is never closed: </«outer»> closes the <«outer»> around it first",
        help: ["Close it before the </«outer»>: «before»</«name»></«outer»>."],
    }
    S084 {
        holes: [name, outer],
        text: "<«name»> is never closed: </«outer»> closes the <«outer»> around it first",
        help: ["Close it with `</«name»>` before the </«outer»>."],
    }
    S105 {
        holes: [found, right],
        text: "`«found»` has a `?` too many: a type takes one",
        help: ["Write `«right»?`."],
    }
    S122 {
        holes: [name, open],
        text: "</«name»> doesn't match the <«open»> it closes",
        help: ["Write </«open»>."],
    }
    S123 {
        holes: [name],
        text: "</«name»> closes nothing: no <«name»> is open here",
        help: ["Remove it."],
    }
    S131 {
        holes: [],
        text: "this closing tag has no name, and there's nothing here for it to close",
        help: ["Remove it."],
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
