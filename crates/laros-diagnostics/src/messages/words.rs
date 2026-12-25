//! Words and signs of other languages. What Laros writes instead.

messages! {
    F032 {
        holes: [name, file, path],
        text: "«file» is a Laros file, which has no default export, so «name» can't be imported from it",
        help: ["Import its declarations by name: import { … } from \"«path»\"."],
    }
    F037 {
        holes: [],
        text: "`Self` is written only inside an interface, where it means the type that implements it",
        help: ["Write the type's own name instead."],
    }
    S003 {
        holes: [sign, fix],
        text: "`«sign»` doesn't start a comment. A comment is written <!-- -->, in code, markup and styles alike",
        help: ["«fix»"],
    }
    S014 {
        holes: [sign, ours, fix],
        text: "`«sign»` is JavaScript's. Laros's `«ours»` always compares values",
        help: ["Write «fix»."],
    }
    S041 {
        holes: [sign],
        text: "`«sign»` doesn't start a comment. A comment is written <!-- -->, in code, markup and styles alike",
        help: ["Put the text between <!-- and -->, and close it with --> where the comment ends."],
    }
    S042 {
        holes: [sign],
        text: "`«sign»` doesn't start a comment. A comment is written <!-- -->, in code, markup and styles alike",
        help: ["Put the text between <!-- and -->, without the <!-- or --> it holds: inside a comment, those open or end one."],
    }
    S055 {
        holes: [sign, what, fix],
        text: "`«sign»` is JavaScript's, and Laros has no «what»",
        help: ["«fix»"],
    }
    S056 {
        holes: [instead],
        text: "`**` is JavaScript's, and Laros has no exponent operator",
        help: ["Write «instead»."],
    }
    S057 {
        holes: [sign, what, instead],
        text: "`«sign»` is JavaScript's «what» operator, which Laros doesn't have",
        help: ["Write «instead»."],
    }
    S058 {
        holes: [sign, what, fix],
        text: "`«sign»` is JavaScript's bitwise «what» operator, which Laros doesn't have",
        help: ["«fix»"],
    }
    S059 {
        holes: [instead],
        text: "`? :` is JavaScript's, and Laros has no such operator",
        help: ["Write «instead»."],
    }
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
    S124 {
        holes: [],
        text: "a tag needs a name, and `<>` has none",
        help: ["Remove it and its `</>`: markup holds any number of children side by side."],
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
    S158 {
        holes: [word],
        text: "`«word»` works only in a `test`",
        help: ["Move it into a `test`, or remove it."],
    }
    S159 {
        holes: [word, fix],
        text: "Laros has no `«word»`",
        help: ["«fix»"],
    }
    S188 {
        holes: [found],
        text: "`«found»` isn't written as a parameter",
        help: ["Leave it out: a method in an `impl` has `self` already. Anywhere else, write a type and a name, like `Todo todo`."],
    }
}
