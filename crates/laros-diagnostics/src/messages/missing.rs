//! Something that's missing. What Laros expects where something else stands, or nothing.

messages! {
    F050 {
        holes: [fix],
        text: "this import's path is empty",
        help: ["«fix»."],
    }
    F051 {
        holes: [],
        text: "this imported name is empty",
        help: ["Write the export's name between the quotes."],
    }
    S020 {
        holes: [expected, found, fix],
        text: "expected «expected», found «found»",
        help: ["«fix»"],
    }
    S032 {
        holes: [declaration, start, value],
        text: "`«declaration»` has no starting value",
        help: ["Give it one, like «start» = «value»."],
    }
    S065 {
        holes: [sign, what],
        text: "a «what» is missing after `«sign»`",
        help: ["Write the «what», or remove the `«sign»`."],
    }
    S066 {
        holes: [word],
        text: "a value is missing: `«word»` tests a condition, and there's none here",
        help: ["Write the condition between the parentheses, like `«word» (done)`."],
    }
    S067 {
        holes: [word, what],
        text: "`«word»` starts «what» on this line, and nothing ends the one before it: a line break or a `;` does",
        help: ["Put `«word»` on a line of its own, or write `;` before it."],
    }
    S074 {
        holes: [word],
        text: "`«word»` declares nothing: its line ends before the name",
        help: ["Write the name on the same line, like `«word» total = 0`."],
    }
    S076 {
        holes: [],
        text: "`mock` names the function it replaces, and there's none here",
        help: ["Write the function after `mock`, like `mock api.fetch => value`."],
    }
    S077 {
        holes: [found],
        text: "`«found»` can't start a statement",
        help: ["Remove it, or complete the statement it belongs to."],
    }
    S079 {
        holes: [found],
        text: "unexpected `«found»` in markup",
        help: ["Remove it."],
    }
    S085 {
        holes: [name],
        text: "`«name»` has no starting value",
        help: ["Give it one: write `= value` after `«name»`."],
    }
    S087 {
        holes: [word],
        text: "a value is missing: `«word»` tests a value, and there's none here",
        help: ["Write the value between the parentheses, like `«word» (status)`."],
    }
    S088 {
        holes: [],
        text: "a value is missing: an `if` gives a value, and there's none after its condition",
        help: ["Write the value, like `if (ok) 1 else 0`."],
    }
    S089 {
        holes: [],
        text: "a value is missing: an index goes between `[` and `]`, and there's none here",
        help: ["Write the index, like `items[0]`."],
    }
    S090 {
        holes: [],
        text: "a value is missing: a map entry starts with its key, and there's none here",
        help: ["Write the key before `:`, like `\"name\": value`."],
    }
    S098 {
        holes: [],
        text: "a `,` can't join two statements or two values: Laros has no comma operator",
        help: ["Write each statement on a line of its own, without the `,`."],
    }
    S110 {
        holes: [of, attribute],
        text: "a parameter of «of» takes no attributes",
        help: ["Remove `«attribute»`. A record's fields take attributes, so a record can hold a value that needs one."],
    }
    S116 {
        holes: [attribute],
        text: "`«attribute»` belongs to markup, so it can't stand before a declaration",
        help: ["Remove it, or move it into a component's markup."],
    }
    S125 {
        holes: [],
        text: "this @{ } is empty, and it inserts the value written in it",
        help: ["Write a value between its braces, or remove it."],
    }
}
