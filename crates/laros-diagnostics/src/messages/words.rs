//! Words and signs of other languages. What Laros writes instead.

messages! {
    S068 {
        holes: [fix],
        text: "`...` isn't valid Laros code",
        help: ["«fix»"],
    }
    S096 {
        holes: [],
        text: "a `function` expression is JavaScript's. In Laros, a function used as a value is a lambda",
        help: ["Write a lambda, like () => { … }, with a type before each parameter."],
    }
    S149 {
        holes: [word, fix],
        text: "Laros has no `«word»`",
        help: ["«fix»"],
    }
    S153 {
        holes: [found, why, fix],
        text: "`«found»` isn't a type: «why»",
        help: ["«fix»"],
    }
    S156 {
        holes: [word, fix],
        text: "Laros has no `«word»`",
        help: ["«fix»"],
    }
    S159 {
        holes: [word, fix],
        text: "Laros has no `«word»`",
        help: ["«fix»"],
    }
    S189 {
        holes: [found, near],
        text: "Laros doesn't know the word `«found»`",
        help: ["Did you mean `«near»`?"],
        quick_fix: 0 => "writes `«near»`",
    }
    S188 {
        holes: [found],
        text: "`«found»` isn't written as a parameter",
        help: ["Leave it out: a method in an `impl` has `self` already. Anywhere else, write a type and a name, like `Todo todo`."],
    }
}
