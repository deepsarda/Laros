//! Words and signs of other languages. What Laros writes instead.

messages! {
    S068 {
        holes: [],
        text: "`...` isn't valid Laros code",
        help: ["Replace `...` with real code or `todo()`."],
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
}
