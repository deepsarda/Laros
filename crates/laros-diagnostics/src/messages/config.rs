//! The settings of `app.config.lr`. Which there are, and what each takes.

messages! {
    G001 {
        Near {
            holes: [block, name, near],
            text: "`«block»` doesn't have a setting called `«name»`",
            help: ["Did you mean `«near»`?"],
        }
        OtherToolsName {
            holes: [block, name, ours, example],
            text: "`«block»` has no setting `«name»`",
            help: ["In Laros it's `«ours»`, like `«example»`."],
        }
        NoneLikeIt {
            holes: [block, name, names],
            text: "`«block»` doesn't have a setting called `«name»`",
            help: ["You can use these here: «names»."],
        }
        OnlyOne {
            holes: [block, name, only],
            text: "`«block»` doesn't have a setting called `«name»`",
            help: ["The only one you can use here is `«only»`."],
        }
    }
    G002 {
        holes: [name, home, example],
        text: "`«name»` goes inside «home»",
        help: ["Move it there, for example: `«example»`."],
    }
    G003 {
        holes: [name, takes, example],
        text: "`«name»` needs «takes»",
        help: ["For example: `«example»`."],
    }
    G004 {
        Setting {
            holes: [name],
            text: "`«name»` isn't in this version of Laros yet",
            help: ["Take it out for now. It's planned for a later one."],
        }
        TargetOnNode {
            holes: [name],
            text: "Laros can't build for `«name»` yet",
            help: ["It's planned for a later version. Until then, use `Custom(…)`. That works where your host runs Node 26 or newer."],
        }
        TargetOfItsOwn {
            holes: [name],
            text: "Laros can't build for `«name»` yet",
            help: ["It's planned for a later version. Until then, choose a host that runs Node 26, for example: `target: Node(port: 3000)` for your own server, or `target: Vercel(plan: Hobby)`."],
        }
    }
    G005 {
        holes: [name, example],
        text: "`«name»` can't come from an environment variable",
        help: ["Laros needs it when it builds your app, so write the value itself here, for example: `«example»`."],
    }
    G006 {
        holes: [name, r#type, variable],
        text: "`«name»` needs a `«type»`, and `«variable»` isn't one",
        help: ["In the `env` block, write `«type» «variable»`."],
    }
    G007 {
        holes: [name, missing, example],
        text: "`«name»` doesn't work without «missing»",
        help: ["Add what's missing, for example: `«example»`."],
    }
    G008 {
        holes: [r#type],
        text: "Laros can't read a `«type»` from an environment variable",
        help: [
            "For a value of its own, use a type like `string`, `number` or `boolean`, for example: `string host`. You can turn it into something else where you need it.",
            "For one of a few fixed words, make a `union` in another file, and import it here, for example: `union Mode = Dev | Prod`.",
        ],
    }
    S190 {
        holes: [what, word, fix],
        text: "«what» stand in one `«word» { … }` block",
        help: ["«fix»"],
    }
}
