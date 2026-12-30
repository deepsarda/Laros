//! What markup shows, and the elements and events that there are.

messages! {
    T028 {
        NotShown {
            holes: [found],
            text: "`@{ }` can't show a `«found»`",
            help: ["Show a part of it that's a text or a number, for example: `@{user.name}`."],
        }
        HasText {
            holes: [found, shown],
            text: "`@{ }` can't show a `«found»`",
            help: ["Show its text: `@{«shown».text}`."],
        }
        MaybeNull {
            holes: [shown, ty],
            text: "`«shown»` is a `«ty»`, so it may be `null`, and `@{ }` can't show `null`",
            help: [
                "To show nothing then, add `?? nothing`, for example: `@{user.nickname ?? nothing}`.",
                "To show something else, test it first, for example: `@if (nickname != null) { … }`.",
            ],
        }
        NullShown {
            holes: [instead],
            text: "`@{ }` can't show `null`",
            help: [
                "To show nothing, write `«instead»` in its place, for example: `@{if (isNew) name else «instead»}`.",
            ],
        }
        NeedsFormat {
            holes: [found, function],
            text: "`@{ }` can't show a `«found»` by itself",
            help: ["Say how it should look: `@{format.«function»(…)}`."],
        }
        BooleanShown {
            holes: [],
            text: "`@{ }` can't show a `boolean`",
            help: ["Write what each means, for example: `@{if (done) \"yes\" else \"no\"}`."],
        }
        FunctionShown {
            holes: [],
            text: "`@{ }` can't show a function",
            help: ["Call it, for example: `@{total()}`."],
        }
        CaseShown {
            holes: [found],
            text: "`@{ }` can't show a `«found»`",
            help: ["Write a text for each case, for example: `@{if (plan is Free) \"Free\" else \"Pro\"}`."],
        }
        ListOfTags {
            holes: [],
            text: "`@{ }` can't show a list of tags",
            help: ["Write a loop in the markup, for example: `@for (Item item of items; key item.id) { <li>@{item.name}</li> }`."],
        }
        NotOnItsOwn {
            holes: [found, shown],
            text: "A `«found»` on a line of its own isn't shown",
            help: [
                "To show it, put it in a tag, for example: `<p>@{«shown»}</p>`.",
                "Otherwise take it out.",
            ],
        }
        TagNotUsed {
            holes: [],
            text: "Nothing shows this tag",
            help: ["A function gives only its last value. Put both in one `<div>`, or take this one out."],
        }
    }
    T029 {
        NearElement {
            holes: [tag, near],
            text: "There's no element called `<«tag»>`",
            help: ["Did you mean `<«near»>`?", "An element of your own has a `-` in its name."],
        }
        ComponentInLowercase {
            holes: [tag, component],
            text: "There's no element called `<«tag»>`",
            help: [
                "A component starts with a capital letter: `<«component»>`.",
                "An element of your own has a `-` in its name.",
            ],
        }
        // `kind` has its article: a record, a union.
        NotAComponent {
            holes: [name, kind],
            text: "`«name»` is «kind», not a component",
            help: [
                "To show something with a tag, make a component for it, for example: `component «name»Card(string title) { … }`.",
                "To use an element of HTML, write it in lowercase, for example: `<p>`.",
            ],
        }
        NoSuchElement {
            holes: [tag],
            text: "There's no element called `<«tag»>`",
            help: ["An element of your own has a `-` in its name."],
        }
        FromAPackage {
            holes: [tag, from],
            text: "`«tag»` comes from `«from»`, and a tag takes only a component written in Laros",
            help: [
                "Components of React and Vue don't run in Laros. Write one of your own instead, for example: `component «tag»() { … }`.",
                "A plain JavaScript library does run, in a component of your own: `ref dom.HTMLCanvasElement canvas` is the element, `mount Chart chart = Chart(canvas, options)` makes the chart, and an `effect { … }` gives it new data.",
            ],
        }
        Script {
            holes: [],
            text: "Markup can't hold a `<script>`",
            help: [
                "Run browser code in a `mount`, an `effect` or an `on:` handler.",
                "For another company's script, use its npm package.",
            ],
        }
        Style {
            holes: [],
            text: "Markup can't hold a `<style>`",
            help: ["Move these rules into the `style` block of this component."],
        }
        Stylesheet {
            holes: [],
            text: "Markup can't hold a stylesheet `<link>`",
            help: ["Import the CSS in this file, for example: `import \"leaflet/dist/leaflet.css\"`."],
        }
        OnlyInTheRootLayout {
            holes: [tag],
            text: "`<«tag»>` only works in the layout around every page, `routes/layout.lr`",
            help: [
                "Laros writes it by itself, so take this one out.",
                "To give it an attribute, write it in that layout, for example: `<«tag» data-theme=@{theme}>`.",
            ],
        }
        NoSuchEvent {
            holes: [event, near],
            text: "There's no event called `«event»`",
            help: ["Did you mean `on:«near»`?"],
        }
        // An action and a form have it.
        DoneIsNoEvent {
            holes: [],
            text: "There's no event called `done`",
            help: ["To run code when a save succeeds, give the action or the form an `onDone:`, for example: `formFor(addNote, onDone: (Note note) => last = note.id)`."],
        }
    }
}
