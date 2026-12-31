//! Label diagnostics (area `L`): personal data and where it may go.

messages! {
    L001 {
        holes: [inner],
        text: "`Pii<«inner»?>` puts the `?` inside `Pii`",
        help: ["Put the `?` outside: `Pii<«inner»>?`. That way a missing value is `null`, not a hidden `null`."],
    }
    L002 {
        InAField {
            holes: [function, path, ty, field],
            text: "`«function»` is `@public`, so everyone can read `«path»`, which is personal data (a `«ty»`)",
            help: [
                "Leave `«field»` out of what `«function»` gives back.",
                "If only people who are signed in may see it, write `requires Viewer` in place of `@public`.",
                "If everyone may see it, say why: put `«field».reveal(\"members show it on their page\")` in a field that's a `string`.",
            ],
        }
        Itself {
            holes: [function, ty],
            text: "`«function»` is `@public`, so everyone can read this, and it's personal data (a `«ty»`)",
            help: [
                "If only people who are signed in may see it, write `requires Viewer` in place of `@public`.",
                "If everyone may see it, say why, for example: `.reveal(\"the list is public\")`.",
            ],
        }
    }
}
