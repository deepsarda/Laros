//! Names. Those that Laros can't find, or finds twice.

messages! {
    F005 {
        Variable {
            holes: [name, first],
            text: "There's already something called `«name»`: «first»",
            help: [
                "To change that one, take out the type in front, for example: `«name» = 5`. It also needs `mut` where you make it, for example: `mut number «name» = 0`.",
                "To have two of them, give this one another name.",
            ],
            quick_fix: 0 => "takes the type out, and writes `mut` above",
        }
        AnythingElse {
            holes: [name, first],
            text: "There's already something called `«name»`: «first»",
            help: ["Give this one another name."],
        }
        // A new case of a union with the name of a type of the project.
        CaseLikeAType {
            holes: [name],
            text: "`«name»` is a new case here, and there's a type called `«name»` too",
            help: [
                "To hold that type, write `type «name»`.",
                "For a case of its own, give it another name.",
            ],
        }
        // A case with fields that has the name of a standard error: `Conflict(Doc latest)`.
        StandardError {
            holes: [name],
            text: "`«name»` is one of the four standard errors, so it can't be a case of your own",
            help: [
                "Give this case another name, for example: `Outdated(…)`.",
                "For the standard error with its status, write `«name»` without fields.",
            ],
        }
        // A record, a union, a newtype or another type of your own with the name of a standard error.
        StandardErrorType {
            holes: [name],
            text: "`«name»` is one of the four standard errors, so a type of yours can't have that name",
            help: [
                "Give yours another name, for example: `Post«name»`.",
                "For the standard error, take yours out and use `«name»` as it is.",
            ],
        }
        Import {
            holes: [name, first],
            text: "There's already something called `«name»`: «first»",
            help: [
                "To keep the name of the import, give the other one another name.",
                "To keep the name of the other one, give the import another name, for example: `import { greet as hello } from \"~/lib/greetings\"`.",
            ],
        }
    }
    F006 {
        holes: [name, line],
        text: "`«name»` doesn't exist yet on this line, because you only make it on line «line»",
        help: ["Move line «line» up, so that it comes before this one."],
    }
    F007 {
        Near {
            holes: [name, near],
            text: "There's nothing called `«name»` here",
            help: ["Did you mean `«near»`?"],
            quick_fix: 0 => "writes `«near»`",
        }
        NewVariable {
            holes: [name, r#type, value],
            text: "There's no variable called `«name»` yet",
            help: [
                "To make one, put its type in front, for example: `«type» «name» = «value»`.",
                "To make one that you can change later, write `mut` as well, for example: `mut «type» «name» = «value»`.",
            ],
            quick_fix: 0 => "writes the type in front, where the value shows it: a number, a text, `true` or `false`. It writes `mut` too, where the variable gets a value again further down in the same function",
        }
        NewVariableInAComponent {
            holes: [name, r#type, value, kind],
            text: "There's no variable called `«name»` yet",
            help: [
                "To keep a value that changes, make it at the top of the «kind», for example: `mut «type» «name» = «value»`.",
                "To use it only here, put its type in front, for example: `«type» «name» = «value»`.",
            ],
            quick_fix: 1 => "writes the type in front, where the value shows it",
        }
        // An `effect`, a `mount` and a `cleanup` can't change state, so a `mut` in the body is no use there.
        NewVariableInAnEffect {
            holes: [name, r#type, value, kind],
            text: "There's no variable called `«name»` yet",
            help: [
                "To work it out from other values, make it right in the body of the «kind», with `derived`, for example: `derived «type» «name» = «value»`.",
                "To use it only here, put its type in front, for example: `«type» «name» = «value»`.",
            ],
            quick_fix: 1 => "writes the type in front, where the value shows it",
        }
        // The same for a value that doesn't show its type, like another variable. So the examples aren't about it.
        NewVariableOfSomeTypeInAnEffect {
            holes: [name, kind],
            text: "There's no variable called `«name»` yet",
            help: [
                "To work it out from other values, make it right in the body of the «kind», with `derived` and its type in front, for example: `derived number double = count * 2`.",
                "To use it only here, put its type in front, for example: `number double = count * 2`.",
            ],
        }
        VariableToChange {
            holes: [name, r#where, r#type, value],
            text: "There's no variable called `«name»` yet",
            help: ["Make it «where», with `mut` in front, so that it can change, for example: `mut «type» «name» = «value»`."],
        }
        Unknown {
            holes: [name],
            text: "There's nothing called `«name»` here",
            help: [
                "To use a variable, make it on a line above, for example: `number «name» = 0`.",
                "To get it from outside, write it in the parentheses of the function or the component, for example: `(number «name»)`.",
                "To use something from another file or a package, import it at the top, for example: `import { «name» } from \"~/lib/words\"`.",
            ],
        }
        UnknownOrAText {
            holes: [name],
            text: "There's nothing called `«name»` here",
            help: [
                "To use the text itself, put it in quotes: `\"«name»\"`.",
                "To use a variable, make it on a line above, for example: `string «name» = \"tea\"`.",
                "To get it from outside, write it in the parentheses of the function or the component, for example: `(string «name»)`.",
                "To use something from another file or a package, import it at the top, for example: `import { «name» } from \"~/lib/words\"`.",
            ],
            quick_fix: 0 => "writes the quotes",
        }
        // In a default of the config's `env`, which takes a value and no name.
        EnvDefault {
            holes: [name],
            text: "There's nothing called `«name»` here",
            help: [
                "To use the text itself, put it in quotes: `\"«name»\"`.",
                "For anything else, write the value itself, for example: `3`.",
            ],
            quick_fix: 0 => "writes the quotes, where the variable is a `string`",
        }
        // In an `impl`, whose type has it.
        OfSelf {
            holes: [name, kind, r#type],
            text: "There's nothing called `«name»` here",
            help: ["It's «kind» of `«type»`: write `self.«name»`."],
            quick_fix: 0 => "writes `self.` in front",
        }
        // In the `@{ }` of a text that Laros fills in, or as the count of its `plural`: those of `runtimeText` and
        // a check's `message:`.
        NotInText {
            holes: [text, name, has, example],
            text: "`«text»` has no `«name»`, only «has»",
            help: ["Write it like this: `«example»`."],
            quick_fix: 0 => "writes the value, where the text has only one",
        }
        TextHasNone {
            holes: [text],
            text: "`«text»` has no value to insert",
            help: ["Write the text without `@{ }`."],
        }
        // In the config file, which makes nothing: the whole value of a setting.
        Image {
            holes: [name],
            text: "There's nothing called `«name»` here",
            help: ["To use an image, import it at the top, for example: `import «name» from \"./app-icon.png\"`."],
        }
        // Inside a setting's value, like a plugin.
        FromAPackage {
            holes: [name],
            text: "There's nothing called `«name»` here",
            help: ["To use something from a package, import it at the top, for example: `import { «name» } from \"some-package\"`."],
        }
        // In a `@reads` or a `@writes`.
        Tag {
            holes: [name],
            text: "There's no tag called `«name»` here",
            help: [
                "To make it, write it in this file, for example: `tag Todos`.",
                "To use one from another file, import it at the top, for example: `import { Todos } from \"~/lib/tags\"`.",
            ],
        }
        // The same with a small first letter, as an outside service of the config file has.
        Destination {
            holes: [name],
            text: "There's no tag called `«name»` here",
            help: [
                "To name an outside service, list it in the `config` of `app.config.lr`, for example: `destinations { «name»: Destination { url: \"https://api.example.com\" } }`.",
                "To name your own data, make a tag in this file. Its name starts with a capital letter, for example: `tag Todos`.",
            ],
        }
        Function {
            holes: [name],
            text: "There's no function called `«name»` here",
            help: [
                "To make it, write it in this file, for example: `function void «name»() { … }`.",
                "To use one from another file or a package, import it at the top, for example: `import { «name» } from \"~/lib/words\"`.",
            ],
        }
        Component {
            holes: [name],
            text: "There's no component called `«name»` here",
            help: [
                "To use one from another file or a package, import it at the top, for example: `import { «name» } from \"~/ui/parts.component\"`.",
                "To make it, write it in this file, for example: `component «name»() { … }`.",
                "To use a tag of HTML, write it in lowercase, for example: `<button>`.",
            ],
            quick_fix: 2 => "writes it in lowercase, where HTML has that tag",
        }
        // Other files of the project have it: `NoteId::Lines`, with how it's reached there.
        InOtherFiles {
            holes: [name, ways],
            text: "There's nothing called `«name»` here",
            help: ["«ways»"],
        }
    }
    F034 {
        Near {
            holes: [name, near],
            text: "There's no type called `«name»` here",
            help: ["Did you mean `«near»`?"],
            quick_fix: 0 => "writes `«near»`",
        }
        Unknown {
            holes: [name],
            text: "There's no type called `«name»` here",
            help: [
                "To make it yourself, write down what it holds, for example: `record «name» { string title }`.",
                "To use one from another file, import it at the top, for example: `import { «name» } from \"~/lib/types\"`.",
            ],
        }
        UnknownInLowercase {
            holes: [name, right],
            text: "There's no type called `«name»` here",
            help: [
                "To make it yourself, start its name with a capital letter and write down what it holds, for example: `record «right» { string title }`.",
                "To use one from another file, import it at the top, for example: `import { «right» } from \"~/lib/types\"`. The names of types start with a capital letter there, too.",
            ],
        }
        SingleLetter {
            holes: [name],
            text: "There's no type called `«name»` here",
            help: [
                "To write a function for every type, put `<«name»>` behind its name, for example: `function «name»? first<«name»>(List<«name»> items)`.",
                "To make a type of your own, write down what it holds, for example: `record «name» { string title }`.",
            ],
        }
        BehindWhere {
            holes: [name],
            text: "There's no `«name»` in the `< >` of this function",
            help: [
                "If you mean one that's there, write that instead, for example: `where T is Comparable`.",
                "If it's missing there, add it behind the function's name, for example: `<T, «name»>`.",
            ],
        }
        BehindAnImport {
            holes: [name, path],
            text: "A type is always written without the name of its file",
            help: ["Import it by its own name: `import { «name» } from \"«path»\"`. Then write just `«name»`."],
            quick_fix: 0 => "writes both",
        }
        NothingImported {
            holes: [name],
            text: "Nothing called `«name»` is imported here",
            help: [
                "To use a type from a package, import the package under that name, for example: `import * as «name» from \"chart.js\"`.",
                "To use a type of your own, write only its name, without the dot.",
            ],
            quick_fix: 1 => "takes out what's in front of the name, where this file has a type with that name",
        }
        // Like `F007.in-other-files`.
        InOtherFiles {
            holes: [name, ways],
            text: "There's no type called `«name»` here",
            help: ["«ways»"],
        }
    }
}
