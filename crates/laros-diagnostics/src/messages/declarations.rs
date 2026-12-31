//! Functions, records and other declarations. What each has, and what it can't have.

messages! {
    F039 {
        Outside {
            holes: [],
            text: "`self` only works inside an `impl`, where it's the value that the function was called on",
            help: [
                "To use a value in a normal function, take it in the parentheses, for example: `function string label(Todo todo)`.",
                "To make a function that you can call with a dot, put it in an `impl`, for example: `impl Todo { function string label() { return self.title } }`.",
            ],
        }
        InAComponent {
            holes: [name],
            text: "You don't need `self` here",
            help: ["Use the name alone: `«name»`."],
            quick_fix: 0 => "takes the `self.` out",
        }
    }
    F045 {
        Type {
            holes: [file],
            text: "`db` only reaches the functions of a file",
            help: ["To use a type from `«file»`, import it, for example: `import { Todo } from \"~/db/todos\"`."],
        }
        ValueOfTheDatabase {
            holes: [name],
            text: "`«name»` can only be used in its own file, because it's a value of a file in `db/`",
            help: [
                "To use your database somewhere else, leave it there, and write a function beside it that does the work, for example: `@reads() function List<Todo> all() { … }`.",
                "If it has nothing to do with your database, move it to a file of its own, for example `lib/limits.lr`, and import it in both places.",
            ],
        }
    }
    S095 {
        holes: [name],
        text: "`«name»` is a word that Laros uses itself, so nothing else can have that name",
        help: ["Choose another one, for example: `«name»Result`."],
    }
    S100 {
        holes: [name, example],
        text: "`«name»` doesn't do anything yet, because its braces are missing",
        help: ["Write them after the parentheses, with what it does inside, for example: `«example»`."],
        quick_fix: 0 => "writes ` { }`",
    }
    S101 {
        Body {
            holes: [],
            text: "A function in an `interface` only has its first line",
            help: ["Take the rest out, for example: `function number area()`. What it does goes into the `impl` of each type."],
            quick_fix: 0 => "takes it out",
        }
        AnythingElse {
            holes: [],
            text: "In an `interface`, a function only has a type, a name and its parameters",
            help: ["Take this out. What else it needs goes into the `impl` of each type."],
            quick_fix: 0 => "takes it out, unless it's the types in `< >`",
        }
    }
    S102 {
        holes: [name],
        text: "`void` means that there's nothing, so `«name»` can't have it as its type",
        help: [
            "If it holds something, write the type of that, for example: `string «name»`.",
            "If you don't need it, take it out.",
        ],
    }
    S106 {
        Lowercase {
            holes: [kind, right],
            text: "The name of «kind» starts with a lowercase letter",
            help: ["Write `«right»` instead. Laros tells by the first letter whether something is a type."],
            quick_fix: 0 => "writes `«right»` here and wherever the name is used",
        }
        Uppercase {
            holes: [kind, right],
            text: "The name of «kind» starts with a capital letter",
            help: ["Write `«right»` instead. Laros tells by the first letter whether something is a type."],
            quick_fix: 0 => "writes `«right»` here and wherever the name is used",
        }
        UppercaseComponent {
            holes: [right],
            text: "The name of a component starts with a capital letter",
            help: ["Write `«right»` instead. Laros tells by the first letter whether a tag is one of yours or one of HTML."],
            quick_fix: 0 => "writes `«right»` here and wherever the name is used",
        }
    }
    S109 {
        Default {
            holes: [kind],
            text: "A «kind» can't have a default",
            help: ["Take it out, and give the value where you use it."],
            quick_fix: 0 => "takes it out",
        }
        Parameters {
            holes: [],
            text: "A field that holds a function has its type written another way",
            help: ["Put the types in parentheses, then an arrow and what it gives back, for example: `(number) => void changed`."],
        }
        Function {
            holes: [name, record],
            text: "A `record` only holds data, so `«name»` can't stand in it",
            help: ["Write it in an `impl` below the record, for example: `impl «record» { function string «name»() { … } }`."],
        }
        FunctionOfAnyType {
            holes: [name],
            text: "A `record` only holds data, so `«name»` can't stand in it",
            help: ["Write it below the record, which it takes in its parentheses, for example: `function T open<T>(Box<T> box) { … }`."],
        }
    }
    S111 {
        holes: [name],
        text: "`«name»` doesn't hold anything, so it doesn't need parentheses",
        help: ["Take them out and write just `«name»`."],
        quick_fix: 0 => "takes them out",
    }
    S112 {
        holes: [],
        text: "Only the name of a type goes here, without anything in `< >`",
        help: ["Take the `< >` out."],
        quick_fix: 0 => "takes it out",
    }
    S113 {
        holes: [name],
        text: "You don't need `< >` when you make a `«name»`. Laros sees the types from its fields",
        help: ["Take them out. If Laros can't tell, for example for an empty list, write the whole type in front of the variable: `Page<number> page = Page { items: [] }`."],
        quick_fix: 0 => "takes them out",
    }
    S114 {
        Kind {
            holes: [kind],
            text: "«kind» can't have types in `< >` after its name",
            help: ["Take them out, and write a real type where you used them, for example: `List<string>`."],
        }
        Impl {
            holes: [],
            text: "An `impl` can't have types in `< >` after it",
            help: ["Write a function outside of it, for example: `function boolean isLong<T>(List<T> items) { … }`."],
        }
    }
    S115 {
        holes: [found],
        text: "`«found»` has to stand in front of something, and there's nothing after it",
        help: [
            "If you're not done, write the function that it belongs to below it.",
            "If it's left over, take it out.",
        ],
        quick_fix: 1 => "takes it out",
    }
    S118 {
        ToDo {
            holes: [],
            text: "A `store` only holds values and functions, so nothing would ever run this",
            help: ["Put it in a function of the store, for example: `function void add() { count += 1 }`."],
        }
        Tag {
            holes: [],
            text: "A `store` can't show anything, so it can't have tags",
            help: ["Move them into a component that uses the store."],
        }
        Effect {
            holes: [word],
            text: "A `store` isn't on the page itself, so it can't have `«word»`",
            help: [
                "To do something with the page, move it into a component that uses the store.",
                "To work out a value from others, use `derived`, for example: `derived number total = count * 2`.",
                "To do something later, use `after` in a function of the store, for example: `after(3s) { saved = false }`.",
            ],
        }
    }
    S119 {
        holes: [],
        text: "Each of these values is a text in quotes, or a number with or without a CSS unit",
        help: [
            "For a value of its own, write it this way, for example: `\"#1a1a1a\"`, `\"red\"`, `4px` or `700`.",
            "To use a number below zero, put it in quotes too, for example: `\"-4px\"`.",
            "To use another token, for example: `\"var(--color-brand)\"`.",
        ],
        quick_fix: 0 => "writes the quotes, unless there's a space in front of a number's unit",
    }
    S151 {
        Url {
            holes: [word],
            text: "`«word»` always comes with `mut`, because the value can change",
            help: ["Write `«word» mut`, and then the type."],
            quick_fix: 0 => "writes `mut`",
        }
        Derived {
            holes: [word],
            text: "`«word»` and `mut` don't go together",
            help: [
                "To have it worked out by itself whenever something changes, keep `«word»` and take the `mut` out.",
                "To change it yourself, keep `mut` and take the `«word»` out.",
            ],
            quick_fix: 0 => "takes `mut` out",
        }
        Ref {
            holes: [word],
            text: "`«word»` and `mut` don't go together",
            help: ["Take the `mut` out. Laros puts the tag from the page in there by itself."],
            quick_fix: 0 => "takes `mut` out",
        }
        Source {
            holes: [word],
            text: "`«word»` and `mut` don't go together",
            help: [
                "To follow something outside of your app, like the size of the window, keep `«word»` and take the `mut` out.",
                "To change it yourself, make a normal variable, for example: `mut number width = 0`.",
            ],
            quick_fix: 0 => "takes `mut` out",
        }
        Order {
            holes: [word],
            text: "`«word»` goes in front of `mut`",
            help: ["Write `«word» mut` instead."],
            quick_fix: 0 => "swaps the two",
        }
    }
    S152 {
        FunctionType {
            holes: [],
            text: "The type of a function only lists types, without names",
            help: ["Take the names out, for example: `(Todo) => string`."],
            quick_fix: 0 => "takes the names out",
        }
    }
    S172 {
        holes: [],
        text: "In Laros, a group of fields is a `record`, and it needs a name",
        help: [
            "For fields that you know, make one at the top level of the file, for example: `record User { string name }`. Then write `User` here.",
            "For names that you don't know beforehand, use a map, for example: `Map<string, number>`.",
        ],
    }
    S175 {
        Fields {
            holes: [],
            text: "An `interface` only holds functions in Laros, and this one has fields",
            help: ["Make it a `record`, for example: `record User { string name }`."],
        }
        WithFunctions {
            holes: [],
            text: "An `interface` only holds functions in Laros, so a field can't go in it",
            help: [
                "For its fields, make a `record`, for example: `record User { string name }`.",
                "For a function of its own, write an `impl`, for example: `impl User { function string label() { … } }`.",
            ],
        }
    }
    S178 {
        Parentheses {
            holes: [],
            text: "The type that a `newtype` is made of goes in parentheses",
            help: ["Write it this way, for example: `newtype Email(string)`."],
            quick_fix: 0 => "writes the parentheses instead of the `=`, where nothing else stands there",
        }
        Name {
            holes: [],
            text: "A `newtype` has only a type in its parentheses, and no name",
            help: ["Take the name out. The value inside is always called `value`, for example: `email.value`."],
            quick_fix: 0 => "takes the name out",
        }
        SeveralTypes {
            holes: [],
            text: "A `newtype` is only made of one type",
            help: [
                "To say that something is one of several kinds, write a `union`, for example: `union Size = Small | Large`.",
                "To put several values together, write a `record`, for example: `record User { string name; number age }`.",
            ],
        }
    }
    S179 {
        Component {
            holes: [],
            text: "This is how React writes a component. In Laros it has a word of its own",
            help: ["Start with `component`, give each value a type and leave out the `return`, for example: `component Card(string title) { <p>@{title}</p> }`."],
        }
        Page {
            holes: [],
            text: "This is how React writes a page. In Laros it has a word of its own",
            help: ["Start with `page` and leave out the `return`, for example: `page Home() { <h1>Hello</h1> }`."],
        }
        Layout {
            holes: [],
            text: "This is how React writes a layout. In Laros it has a word of its own",
            help: ["Start with `layout` and leave out the `return`, for example: `layout Main(Markup children) { <main>@{children}</main> }`."],
        }
    }
    S196 {
        FunctionInAVariable {
            holes: [],
            text: "A function in Laros starts with the word `function`",
            help: ["Write it this way, for example: `function number total(number price) { … }`. The type of what it gives back comes in front of its name."],
        }
        FunctionWithoutItsWord {
            holes: [],
            text: "A function in Laros starts with the word `function`",
            help: ["Write it in front, for example: `function number total(number price) { … }`."],
            quick_fix: 0 => "writes `function` in front",
        }
        BodyBehindASign {
            holes: [kind, sign, example],
            text: "The code of a «kind» goes in braces, not behind a `«sign»`",
            help: ["Write it this way, for example: `«example»`."],
            quick_fix: 0 => "writes the braces, with a `return` where a function gives something back, and takes the sign out, where nothing in the value is wrong",
        }
    }
    S198 {
        Limit {
            holes: [name],
            text: "What `«name»` can be goes behind the parentheses",
            help: [
                "To allow only the types that have certain functions, write their `interface` there, for example: `function T? largest<T>(List<T> items) where T is Comparable { … }`.",
                "To allow every type, take it out.",
            ],
            quick_fix: 0 => "writes it there and takes it out here, where it's only a name",
        }
        Extends {
            holes: [],
            text: "A type in Laros can't build on another one",
            help: [
                "To use the same fields or functions, write them out again. You can also put one record in the other, for example: `record Admin { User user; string role }`.",
                "To promise that a type has certain functions, write an `impl`, for example: `impl Shape for Circle { … }`.",
                "To say that something is one of several kinds, write a `union`, for example: `union Shape = Circle | Square`.",
            ],
        }
        LimitElsewhere {
            holes: [name],
            text: "Only a function can say what its `«name»` can be",
            help: ["Take it out here, and write it in each function that needs it, for example: `function T? largest<T>(List<T> items) where T is Comparable { … }`."],
            quick_fix: 0 => "takes it out",
        }
    }
    S199 {
        QuestionMark {
            holes: [],
            text: "The `?` goes behind the type, not behind the name",
            help: ["Move it there, for example: `string? name`."],
        }
    }
    S202 {
        ParenthesesAfterAName {
            holes: [kind, name],
            text: "There should be parentheses after `«name»`",
            help: ["Add them, even when there's nothing to put inside: `«kind» «name»()`."],
            quick_fix: 0 => "writes `()`",
        }
    }
    S204 {
        EqualsSign {
            holes: [],
            text: "A `union` has a `=` after its name, and a `|` between its cases",
            help: ["Write it this way, for example: `union Shape = Circle | Square`."],
            quick_fix: 0 => "writes the `=` and each `|`, where only signs are wrong and the cases are fine",
        }
        FieldsInBraces {
            holes: [],
            text: "The fields of a case go in parentheses, not in braces",
            help: ["Write it this way, for example: `Circle(number radius)`."],
            quick_fix: 0 => "writes parentheses instead of the braces, and a `,` between two fields, where nothing else is wrong",
        }
        Values {
            holes: [],
            text: "The cases of a `union` are names, not strings or numbers",
            help: ["Give each one a name that starts with a capital letter, for example: `union Status = Open | Closed`."],
        }
        Nullable {
            holes: [found],
            text: "The cases of a `union` can't be `null` themselves",
            help: ["Take the `«found»` out. Where there may be nothing, put a `?` behind the whole type, for example: `Shape? shape`."],
            quick_fix: 0 => "takes it out",
        }
    }
    S206 {
        Near {
            holes: [name, near],
            text: "There's no attribute called `@«name»`",
            help: ["Did you mean `@«near»`?"],
            quick_fix: 0 => "writes `«near»`",
        }
        Unknown {
            holes: [name],
            text: "There's no attribute called `@«name»`",
            help: [
                "Take it out. Laros only has its own ones, like `@public` or `@email`.",
                "To check a field's value, write a function with `@validate` in front, in an `impl` of its record. For the length of a text, use `@length`, for example: `@length(min: 5) string zip`.",
            ],
        }
        Misplaced {
            holes: [name, places, here],
            text: "`@«name»` goes on «places», not on «here»",
            help: ["Take it out, or write it in front of «places»."],
        }
        NearLint {
            holes: [name, near],
            text: "There's no warning called `«name»`",
            help: ["Did you mean `«near»`?"],
            quick_fix: 0 => "writes `«near»`",
        }
        UnknownLint {
            holes: [name],
            text: "There's no warning called `«name»`",
            help: [
                "A warning that you can turn off says how in its last line, for example: `@allow(unusedSelector, \"the editor adds it\")`. Copy the name from there.",
                "An error can't be turned off, so mend what it's about.",
            ],
        }
        Later {
            holes: [name],
            text: "`@«name»` isn't in this version of Laros yet",
            help: ["Take it out for now. It's planned for a later one."],
        }
        Queue {
            holes: [],
            text: "`@queue` isn't in this version of Laros yet",
            help: ["It's planned for a later one. For work that follows a save, use `after response`, for example: `after response { sendMail() }`."],
        }
    }
    S208 {
        NotInAFunction {
            holes: [word],
            text: "`«word»` doesn't go in a function",
            help: ["It goes in a component, a page or a layout."],
        }
        // `branch` has its article: an `if`, a `for`.
        NotInABranch {
            holes: [word, branch],
            text: "`«word»` can't be inside «branch»",
            help: ["Write it at the top of the component."],
        }
        EffectInABranch {
            holes: [branch],
            text: "`effect` can't be inside «branch»",
            help: ["Write it at the top of the component, and put «branch» in it."],
        }
        StateInARow {
            holes: [name],
            text: "`«name»` is declared inside a `for`, so there would be one for each row",
            help: ["Make the row a component, and declare `«name»` in it."],
        }
        EffectGivesNothing {
            holes: [],
            text: "An `effect` doesn't give a value",
            help: ["For what has to end with it, write `cleanup { … }` behind the `effect`."],
        }
        RefMayBeMissing {
            holes: [name, ty],
            text: "The tag of `«name»` is inside an `if` or a `match`, so it may not be there",
            help: ["Put a `?` behind its type: `ref «ty»? «name»`."],
        }
        RefInARow {
            holes: [name],
            text: "The tag of `«name»` is inside a `for`, so there would be one for each row",
            help: ["Make the row a component, and declare `«name»` in it."],
        }
        ChildrenInABranch {
            holes: [branch],
            text: "`children` is inside «branch», so the page could disappear while its layout stays",
            help: ["Write `children` once in the layout, outside of every `if`, `match` and `for`."],
        }
        NoChildren {
            holes: [],
            text: "`@{children}` isn't in this layout, so none of its pages would show",
            help: ["Write it where the page belongs, for example: `<main>@{children}</main>`. The page comes in through the parameter `Markup children`."],
        }
        ChildrenTwice {
            holes: [],
            text: "This layout has its `children` in another place already, and a page can only show in one",
            help: ["Keep the place where the page belongs, and take the other one out."],
        }
        // What a component does with the page that a layout hands it. `prop` is what it calls it.
        ComponentHidesChildren {
            holes: [component, prop, branch, place],
            text: "`<«component»>` shows `«prop»` inside «branch», so the page could disappear while its layout stays",
            help: [
                "Show it outside of every `if`, `match` and `for` there: «place».",
                "Or take the page out of `<«component»>`, for example: `<main>@{children}</main>`.",
            ],
        }
        ComponentRepeatsChildren {
            holes: [component, prop, place],
            text: "`<«component»>` shows `«prop»` more than once, and a page can only show in one place",
            help: [
                "Take the second one out: «place».",
                "Or take the page out of `<«component»>`, for example: `<main>@{children}</main>`.",
            ],
        }
        ComponentLosesChildren {
            holes: [component, prop],
            text: "`<«component»>` never shows its `«prop»`, so none of this layout's pages would show",
            help: [
                "Write `@{«prop»}` where it belongs in `«component»`.",
                "Or take the page out of `<«component»>`, for example: `<main>@{children}</main>`.",
            ],
        }
        DerivedNotNeeded {
            holes: [word],
            text: "`derived` isn't needed inside «word»",
            help: ["Take it out. What stands here is worked out again when something changes."],
        }
        // As in Vue, Svelte and Astro, where a component writes `<slot />` to show its content.
        SlotInNoComponent {
            holes: [prop],
            text: "A `<slot>` only works directly between the tags of a component, where it fills one of its props",
            help: [
                "To show what's between the tags of your own component, write `Markup «prop»` in its parentheses, and `@{«prop»}` here.",
                "For a part that only shows sometimes, pass it as an attribute, for example: `footer=@{if (editing) <SaveBar /> else null}`.",
            ],
        }
    }
}
