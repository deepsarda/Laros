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
    // What a browser's parser builds in another way than it's written. `what` is the thing that doesn't fit, as
    // in "This `<div>`" or "The `<div>` that `Badge` starts with", `it` is the same in the middle of a sentence, and
    // `around` is the element that can't hold it, as in "the `<p>` around it".
    H003 {
        Paragraph {
            holes: [what, around, it, paragraph],
            text: "«what» can't go in «around», so a browser ends the `<p>` too early",
            help: [
                "Use a `<div>` in place of «paragraph».",
                "To keep the `<p>`, move «it» out of it.",
            ],
        }
        ParagraphAroundAUse {
            holes: [what, around, paragraph, component],
            text: "«what» can't go in «around», so a browser ends the `<p>` too early",
            help: [
                "Use a `<div>` in place of «paragraph».",
                "To use `«component»` in a `<p>`, let it start with something smaller, for example: `<span>`.",
            ],
        }
        // A link in a link, a button in a button, a form in a form.
        OneInAnother {
            holes: [what, around, does],
            text: "«what» can't go in «around», so a browser «does»",
            help: ["Move this one out, so that the two stand side by side."],
        }
        Table {
            holes: [what, around, it],
            text: "«what» isn't in a cell of «around», so a browser moves it in front of the table",
            help: [
                "To show it in the table, put «it» in a `<td>` or a `<th>`.",
                "To use it as the title of the table, put it in a `<caption>`.",
                "To show it beside the table, move it there.",
            ],
        }
        Drawing {
            holes: [what, around, does, it],
            text: "«what» can't go in «around», so a browser «does»",
            help: [
                "To show it in the drawing, put «it» in a `<foreignObject>`.",
                "To show it beside the drawing, move it out of the `<svg>`.",
            ],
        }
        OnlyText {
            holes: [what, around, it, tag],
            text: "«what» can't go in «around», which holds only text",
            help: ["Move «it» out of the `<«tag»>`, or write a text there."],
        }
        AnythingElse {
            holes: [what, around, does, it, tag],
            text: "«what» can't go in «around», so a browser «does»",
            help: ["Move «it» out of the `<«tag»>`."],
        }
    }
    H004 {
        TablePart {
            holes: [what],
            text: "«what» only works in a `<table>`, so a browser leaves out its tag",
            help: [
                "Write all of the table around it, for example: `<table><tbody><tr><td>Total</td></tr></tbody></table>`.",
                "If it isn't part of a table, use a `<div>` instead.",
            ],
        }
        DrawingPart {
            holes: [what],
            text: "«what» only works in an `<svg>`, so a browser doesn't show it",
            help: ["Put it in one, for example: `<svg viewBox=\"0 0 8 8\"><circle cx=\"4\" cy=\"4\" r=\"4\" /></svg>`."],
        }
    }
    H005 {
        Rows {
            holes: [what],
            text: "«what» needs a `<tbody>` around it, and a browser adds one if it's missing",
            help: ["Write one around all of the rows, for example: `<table><tbody><tr><td>Total</td></tr></tbody></table>`."],
            quick_fix: 0 => "writes it, where the rows stand right in the `<table>`",
        }
        RowsOfALoop {
            holes: [what],
            text: "«what» needs a `<tbody>` around it, and a browser adds one if it's missing",
            help: ["Write one around the whole `@for`, for example: `<tbody>@for (Task task of tasks; key task.id) { <tr><td>@{task.name}</td></tr> }</tbody>`."],
            quick_fix: 0 => "writes it, where the `@for` stands right in the `<table>`",
        }
        Cells {
            holes: [what],
            text: "«what» needs a `<tr>` around it, and a browser adds one if it's missing",
            help: ["Write one around the cells of each row, for example: `<table><tbody><tr><td>Total</td></tr></tbody></table>`."],
        }
        Columns {
            holes: [what],
            text: "«what» needs a `<colgroup>` around it, and a browser adds one if it's missing",
            help: ["Write one around all of the columns, for example: `<colgroup><col /></colgroup>`."],
        }
    }
    H006 {
        Image {
            holes: [what],
            text: "«what» becomes an `<img>` in a browser",
            help: ["Write an `<img>` instead, for example: `<img src=\"/cat.jpg\" alt=\"A cat\" />`."],
        }
        ShadowRoot {
            holes: [what],
            text: "«what» has a `shadowrootmode`, so a browser hides everything beside it",
            help: ["Take out the `shadowrootmode`."],
        }
        SelectedContent {
            holes: [it],
            text: "A browser puts the chosen `<option>` in place of what's in «it»",
            help: ["Leave it empty: `<selectedcontent></selectedcontent>`."],
        }
        AnythingElse {
            holes: [what],
            text: "«what» means nothing here, so a browser leaves out its tag",
            help: ["Take out the tag, and keep what's in it."],
        }
    }
    S015 {
        Sign {
            holes: [],
            text: "A `<` starts a tag on a page, and this one doesn't",
            help: ["To show the sign itself, write `&lt;` instead."],
        }
        Space {
            holes: [],
            text: "A `<` starts a tag on a page, and this one doesn't",
            help: [
                "To show the sign itself, write `&lt;` instead.",
                "To start a tag, leave out the space after the `<`, for example: `<div>`.",
            ],
        }
    }
    S025 {
        holes: [word, example],
        text: "This `@«word»` isn't complete",
        help: [
            "To use it, write its parentheses and its braces, for example: `«example»`.",
            "To show it on the page as it is, put a `\\` in front of it, and of each brace behind it: `\\@«word»`, `\\{` and `\\}`.",
        ],
    }
    S027 {
        Misplaced {
            holes: [],
            text: "The `head` goes at the very top of a page or a layout",
            help: ["Move it there, above everything else between the braces."],
        }
        InAComponent {
            holes: [],
            text: "A component can't have a `head`",
            help: ["Move it to the page or the layout that shows the component."],
        }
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
    S078 {
        holes: [],
        text: "This doesn't belong in a tag",
        help: [
            "To add an attribute, write a name, a `=` and its value, for example: `class=\"note\"` or `title=@{name}`.",
            "To add an attribute only sometimes, put the `if` in its value, for example: `class=@{if (open) \"wide\" else null}`.",
            "To show something between the tags, move it behind the `>`.",
            "If it's left over, take it out.",
        ],
    }
    S097 {
        Title {
            holes: [],
            text: "A `head` only holds fields, and lines with `meta(…)` or `link(…)`",
            help: ["To set the title, write `title: \"Home\"`."],
        }
        Description {
            holes: [],
            text: "A `head` only holds fields, and lines with `meta(…)` or `link(…)`",
            help: ["To set the text that search engines show, write `description: \"All your todos.\"`."],
        }
        AnythingElse {
            holes: [],
            text: "A `head` only holds fields, and lines with `meta(…)` or `link(…)`",
            help: [
                "For a stylesheet or a font, use `app.css`. Laros uses that file by itself.",
                "For another `<meta>` or `<link>`, write it without the `<` and the `>`, for example: `meta(name: \"author\", content: \"Asha\")`.",
                "To run some code on the page, put it in an `effect` of a component. To use a library, import its package there.",
            ],
        }
    }
    S120 {
        Braces {
            holes: [],
            text: "The value of an attribute needs an `@` in front of its braces",
            help: [
                "Write it there, for example: `title=@{name}`.",
            ],
        }
        NoQuotes {
            holes: [],
            text: "The value of an attribute needs double quotes or `@{ }`",
            help: [
                "To write a text, put it in double quotes, for example: `title=\"News\"`.",
                "To use a variable or a number, put it in `@{ }`, for example: `title=@{name}`.",
            ],
        }
        SingleQuotes {
            holes: [words],
            text: "The value of an attribute goes in double quotes in Laros, not in «words»",
            help: [
                "Write a `\"` at both ends instead, for example: `title=\"News\"`.",
            ],
        }
        NameInSingleQuotes {
            holes: [words, name],
            text: "The value of an attribute goes in double quotes or in `@{ }`, not in «words»",
            help: [
                "To use a value, write it without the quotes, and with an `@`: `@{«name»}`.",
                "To keep the braces as text, use double quotes, and put a `\\` in front of each brace: `title=\"\\{name\\}\"`.",
            ],
        }
        ValueInAText {
            holes: [],
            text: "The value of an attribute needs double quotes or `@{ }`",
            help: [
                "To insert a value into a text, use both, for example: `title=\"Hello @{name}\"`.",
                "To keep the braces as text, use double quotes, and put a `\\` in front of each brace: `title=\"Hello \\{name\\}\"`.",
            ],
        }
        CodeInQuotes {
            holes: [name, words],
            text: "The value of `«name»` is always code, so it goes in `@{ }`, not in «words»",
            help: [
                "Write `«name»=@{ }` instead, with your code between the braces.",
            ],
        }
    }
    S121 {
        Dot {
            holes: [],
            text: "The name of a tag can't have a `.` in it",
            help: ["Give the component a name in one word, for example: `<CardTitle>`."],
        }
        Colon {
            holes: [],
            text: "The name of a tag can't have a `:` in it",
            help: [
                "For a part of a drawing, leave out what's in front of the `:`, for example: `<rect>`.",
                "For a component of your own, write its name in one word, for example: `<CardTitle>`.",
            ],
        }
    }
    S126 {
        holes: [word],
        text: "This `«word»` needs a `key`, so that Laros can tell its items apart when the list changes",
        help: ["Write what's different for each of them after a `;`, for example: `«word» (Todo todo of todos; key todo.id) { … }`."],
    }
    S127 {
        holes: [],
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
        Class {
            holes: [],
            text: "This tag already has a `class`",
            help: [
                "To have both, put them into one, for example: `class=\"card wide\"`.",
                "To have one of them only sometimes, write it beside the other this way, for example: `class:wide=@{open}`.",
            ],
        }
        AnyOther {
            holes: [name],
            text: "This tag already has a `«name»`",
            help: ["Keep one of them."],
        }
    }
    S191 {
        Name {
            holes: [name],
            text: "Without an `@` in front, these braces would just be text",
            help: [
                "To insert a value, write `@{«name»}` instead.",
                "To keep the braces as text, put a `\\` in front of each: `\\{` and `\\}`.",
            ],
        }
        AnythingElse {
            holes: [],
            text: "This brace would show up on your page",
            help: [
                "To show a value, put an `@` in front, for example: `@{price * 2}`.",
                "To show something only sometimes, use `@if`, for example: `@if (open) { <p>Open</p> }`. An `else` can go right behind it.",
                "To show a list, use `@for` and give each item a key, for example: `@for (Todo todo of todos; key todo.id) { <li>@{todo.title}</li> }`.",
                "To show the braces themselves, put a `\\` in front of each: `\\{` and `\\}`.",
                "To show a longer piece of code, put it in a string, for example: `@{\"p { color: red }\"}`.",
                "If it's left over, take it out.",
            ],
        }
        BehindAnEscapedWord {
            holes: [word],
            text: "Behind `\\@«word»`, the braces need a `\\` too",
            help: [
                "Put one in front of each: `\\{` and `\\}`.",
            ],
        }
        // A `}` with no `{` in front of it, or any brace in a text of `runtimeText` or a check's `message:`.
        OneBrace {
            holes: [],
            text: "This brace would show up on your page",
            help: [
                "If it's left over, take it out.",
                "If it belongs to a value, write all of the value, for example: `@{name}`.",
                "To show the brace itself, put a `\\` in front: `\\{` or `\\}`.",
            ],
        }
        WholeValue {
            holes: [name],
            text: "Between the quotes of an attribute, a value needs an `@` in front of its braces",
            help: [
                "To use a value, write it without the quotes, and with an `@`: `@{«name»}`.",
                "To keep the braces as text, put a `\\` in front of each: `\\{` and `\\}`.",
            ],
        }
        // JSX's `{children}` outside of a tag, where a component's body holds code.
        AroundCode {
            holes: [],
            text: "You don't need these braces, because this is code already",
            help: [
                "To show a value, write only what's inside them, on a line of its own, for example: `children`.",
                "To show something only sometimes, use `if`, for example: `if (open) { <p>Open</p> }`.",
                "To show a list, use `for` and give each item a key, for example: `for (Todo todo of todos; key todo.id) { <li>@{todo.title}</li> }`.",
                "To make a map, give each value a key, for example: `{ \"title\": title }`.",
            ],
            quick_fix: 0 => "takes the braces out, where they hold nothing but a name",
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
