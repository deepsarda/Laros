//! Attributes: the props of a component, and what an attribute of an element takes.

messages! {
    T023 {
        UnknownProp {
            holes: [component, prop, left],
            text: "`«component»` has no prop called `«prop»`",
            help: ["You can still pass «left»."],
        }
        NoPropLeft {
            holes: [component, prop],
            text: "`«component»` has no prop called `«prop»`",
            help: ["There's nothing left that you can pass as an attribute."],
        }
        // As in React, where the prop is `onSave`, and the tag here writes `on:save`.
        EventIsCalled {
            holes: [component, event, prop],
            text: "`«component»` calls this event `«prop»`",
            help: [
                "Call the prop `«event»` in `«component»`, and `on:«event»` is right.",
                "Or write `on:«prop»` here.",
            ],
        }
        // As in React, where an event is a prop like any other.
        EventWithoutOn {
            holes: [component, event],
            text: "`«event»` is an event of `«component»`, so it's written with `on:`",
            help: ["Write `on:«event»=@{…}`."],
            quick_fix: 0 => "writes `on:«event»`",
        }
        // As in Vue and Svelte, where a component passes it on by itself, or can.
        NotPassedOn {
            holes: [component, event],
            text: "`«component»` has no prop called `«event»`",
            help: ["A component passes no `«event»` on by itself. Give `«component»` a prop for it, `void «event»()`, and call it from its own `on:«event»`."],
        }
        // As in Svelte's `class:done`, which only an element has there too.
        OnlyOnAnElement {
            holes: [component, binding],
            text: "`«binding»` only works on an element, and `«component»` is a component",
            help: [
                "To give it a class, pass one as a prop, for example: `class=@{if (done) \"done\" else null}`. A component of yours needs a `string? class` for that, and `class=@{class}` on its outer element.",
                "To give it a color or a size, set a CSS variable on an element around it, for example: `<div style:--card-color=@{color}>`. The component uses it in its styles, as `var(--card-color, blue)`.",
            ],
        }
        BuiltInTakesOnlyEvents {
            holes: [component, prop],
            text: "`«component»` has no prop called `«prop»`",
            help: ["`«component»` takes no props, only events, for example: `<«component» on:keydown=@{…} />`."],
        }
        TakesNoContent {
            holes: [component],
            text: "`«component»` takes no content between its tags",
            help: [
                "For it to show what's there, write `Markup children` in its parentheses, and `@{children}` in its markup.",
                "Or write it as `<«component» … />`, without anything between the tags.",
            ],
        }
        // For a component with a `Markup` prop that nothing fills yet.
        ContentWithoutSlot {
            holes: [component, prop],
            text: "`«component»` takes no content between its tags",
            help: [
                "For it to show what's there, write `Markup children` in its parentheses, and `@{children}` in its markup.",
                "To fill `«prop»`, put it in `<slot «prop»>…</slot>`.",
            ],
        }
        BuiltInTakesNoContent {
            holes: [component],
            text: "`«component»` takes no content between its tags",
            help: ["Write it as `<«component» … />`, without anything between the tags."],
        }
        NearProp {
            holes: [component, prop, near],
            text: "`«component»` has no prop called `«prop»`",
            help: ["Did you mean `«near»`?"],
            quick_fix: 0 => "writes `«near»`",
        }
        NotAStartingValue {
            holes: [store, name],
            text: "`«store»` has no plain `mut` called `«name»`, so an attribute can't set it",
            help: [
                "An attribute gives a `mut` of the store its first value, for example: `<Theme mode=\"dark\">`.",
                "To give the store something else, add a `mut` for it to the store.",
            ],
        }
        MissingProp {
            holes: [component, prop],
            text: "`«component»` requires prop `«prop»`",
            help: ["Pass `«prop»=@{...}` on the `<«component»>` tag."],
        }
        MissingChildren {
            holes: [component],
            text: "`«component»` needs `children`, and this tag has none",
            help: [
                "Put content between `<«component»>` and `</«component»>`.",
                "If it may be empty, declare the prop as `Markup? children`.",
            ],
        }
        // As in HTML, which writes `<slot name="header">`.
        SlotWithoutAProp {
            holes: [prop],
            text: "This `<slot>` doesn't say which prop it fills",
            help: ["Write the prop's name in the tag, for example: `<slot «prop»>…</slot>`."],
        }
        FilledTwice {
            holes: [component, prop],
            text: "`«component»` already has its `«prop»`",
            help: ["Keep one of the two, or put both into one."],
        }
        BuiltInNeedsContent {
            holes: [component],
            text: "`«component»` needs `children`, and this tag has none",
            help: ["Put content between `<«component»>` and `</«component»>`."],
        }
        PropIsNoText {
            holes: [component, prop, expected],
            text: "`«prop»` of `«component»` is a `«expected»`, and a value in quotes is always text",
            help: ["Put the value in `@{ }` instead, for example: `«prop»=@{…}`."],
        }
    }
    T026 {
        BooleanAsText {
            holes: [attribute],
            text: "`«attribute»` takes a text, and this is a `boolean`",
            help: [
                "To have one text or another, write both, for example: `«attribute»=@{if (open) \"yes\" else \"no\"}`.",
                "To leave it out sometimes, use `null`, for example: `«attribute»=@{if (open) \"yes\" else null}`.",
            ],
        }
        Class {
            holes: [found],
            text: "`class` takes a text, and this is a `«found»`",
            help: [
                "To add a class only sometimes, write `class:` and its name, for example: `class:open=@{open}`.",
                "To put several together, write one text, for example: `class=\"card @{size}\"`.",
            ],
        }
        NotAText {
            holes: [attribute, found],
            text: "`«attribute»` takes a text or a number, and this is a `«found»`",
            help: [
                "To use one part of it, name that part, for example: `user.name`.",
                "For a date or an amount of money, use `format`, for example: `format.money(price)`.",
                "For one of several cases, say the text for each with `match`.",
            ],
        }
        NotASource {
            holes: [attribute, found],
            text: "`«attribute»` takes an address, an imported file or an `Upload`, and this is a `«found»`",
            help: [
                "For an address from your data, write `«attribute»=@{Url.parse(user.photo)}`, or make the field a `Url`.",
                "For a file of your project, import it, for example: `import hero from \"./hero.jpg\"`, then write `«attribute»=@{hero}`.",
                "For a path of your app, write it as text, for example: `«attribute»=\"/photos/@{id}.jpg\"`.",
            ],
        }
        FormAction {
            holes: [found],
            text: "`action` on a `<form>` takes the form that `formFor` gives, and this is a `«found»`",
            help: ["Make the form first, for example: `Form<NewTodo, Todo, AddError> form = formFor(addTodo)`, then write `action=@{form}`."],
        }
        Private {
            holes: [attribute, found],
            text: "`«attribute»` ends up in the page's HTML, and this is a `«found»`",
            help: [
                "To show it to the person it belongs to, say why, for example: `@{user.email.reveal(\"shown on their own profile\")}`.",
                "To let someone type it, bind it to an input, for example: `<input type=\"password\" field=@{form.password} />`.",
            ],
        }
        NotAFunction {
            holes: [event, found],
            text: "`«event»` takes a function, and this is a `«found»`",
            help: [
                "A call like `add()` runs right away, not when it's clicked. Write it without the `( )`, for example: `«event»=@{add}`.",
                "With a value to pass, write an arrow in front, for example: `«event»=@{() => add(1)}`.",
            ],
        }
        HandlerParameters {
            holes: [found],
            text: "A handler takes the event or nothing, and this one takes «found»",
            help: ["Call it from a lambda, for example: `on:click=@{() => move(1, 2)}`."],
        }
        NothingChosen {
            holes: [expected],
            text: "`value=\"\"` stands for nothing chosen, and `«expected»` has no `null`",
            help: [
                "Write the variable's type with a `?`: `«expected»?`.",
                "Or give this option a value, for example: `value=@{Red}`.",
            ],
        }
        NotARef {
            holes: [],
            text: "`ref` takes the name of a `ref` that this component declares",
            help: ["Declare one at the top of the component, for example: `ref dom.HTMLInputElement box`. Then write `ref=@{box}`."],
        }
        SetByLaros {
            holes: [attribute],
            text: "Laros sets `«attribute»` by itself while a newer value is on its way, so you can't write it",
            help: ["To style the wait, use it in your styles, for example: `[«attribute»] { opacity: 0.6 }`."],
        }
        FromTheSettings {
            holes: [attribute],
            text: "Laros writes the `«attribute»` of `<html>` by itself, from the language of your app",
            help: [
                "Take this one out.",
                "To choose the language, write it in the `config` of `app.config.lr`, for example: `locales { default: \"hi\" }`.",
            ],
        }
        OffInQuotes {
            holes: [attribute],
            text: "`«attribute»` is on as soon as it's there, also with `\"false\"`",
            help: ["Take it out, or give it a value, for example: `«attribute»=@{saving}`."],
        }
    }
    T027 {
        OtherType {
            holes: [control, expected, found],
            text: "`field` on `«control»` needs a `«expected»`, and this is a `«found»`",
            help: ["Change the variable's type to `«expected»`, or use a control that gives a `«found»`."],
        }
        PasswordInTheOpen {
            holes: [],
            text: "This box shows what's typed, and `field` holds a `Password`",
            help: [
                "To hide it, write `type=\"password\"`.",
                "For a one-time code, write `autocomplete=\"one-time-code\"`.",
            ],
        }
        NotAControl {
            holes: [tag],
            text: "`field` goes on an `<input>`, a `<select>` or a `<textarea>`, and this is a `<«tag»>`",
            help: ["Move it to the control inside."],
        }
        NoVariable {
            holes: [],
            text: "`field` needs a variable that it can change",
            help: ["Write its name in `@{ }`, for example: `field=@{title}`."],
        }
    }
    T039 {
        LeadsNowhere {
            holes: [address, path],
            text: "`«address»` doesn't say where it leads from",
            help: [
                "For a page of your app, begin with a `/`, for example: `/«path»`.",
                "For another site, write all of it, for example: `https://example.com`.",
            ],
        }
        OneValue {
            holes: [],
            text: "This address is one value, so it doesn't go in quotes",
            help: [
                "Write it without them, for example: `href=@{link}`.",
                "If it's a text with a path in this app, make a `Link` of it first, for example: `Link.parse(text)`.",
                "For another site, write `Link.from(…)` with a `Url`.",
            ],
        }
        // `<img src="@{user.photo}">`
        OneSource {
            holes: [attribute],
            text: "This address is one value, so it doesn't go in quotes",
            help: [
                "Write it without them, for example: `«attribute»=@{photo}`.",
                "If it's a text from your data, write `«attribute»=@{Url.parse(user.photo)}`, or make the field a `Url`.",
            ],
        }
        RunsCode {
            holes: [],
            text: "A link can't run code",
            help: ["To do something on a click, use a button: `<button on:click=@{save}>`."],
        }
        PersonalData {
            holes: [],
            text: "This address would have personal data in it, and everyone who sees the link can read it",
            help: [
                "Use something that says nothing about the person, like an id, for example: `/members/@{user.id}`.",
                "If it has to be in there, say why, for example: `@{user.email.reveal(\"…\")}`.",
            ],
        }
    }
}
