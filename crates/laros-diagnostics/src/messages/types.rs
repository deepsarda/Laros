//! Types. Where one stands, and what it's called.

messages! {
    S103 {
        holes: [name, what, fix],
        text: "`«name»` has no «what»",
        help: ["«fix»"],
    }
    S104 {
        holes: [found, fix],
        text: "`«found»` is in TypeScript's order: in Laros the type comes first",
        help: ["«fix»"],
    }
    S150 {
        holes: [found, example],
        text: "`«found»` isn't a type, and a declaration starts with its type",
        help: ["Write it like `«example»`."],
    }
    S174 {
        holes: [name, fix],
        text: "the type of `«name»` is written twice",
        help: ["«fix»"],
    }
}
