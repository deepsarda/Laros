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
        Config {
            holes: [],
            text: "Your settings go inside a `config { … }` block",
            help: ["Write the word `config`, and put them between its braces, for example: `config { target: Node(port: 3000) }`."],
        }
        ConfigWithASign {
            holes: [sign],
            text: "`config` has its `{` right after it",
            help: ["Take out the `«sign»`, for example: `config { target: Node(port: 3000) }`."],
            quick_fix: 0 => "takes it out, a `(` together with its `)`",
        }
        ConfigAndSomethingElse {
            holes: [],
            text: "This file only holds your settings, so apart from imports and tests, nothing goes beside `config { … }`",
            help: [
                "To use a value in your settings, write it right where it's needed, for example: `publicUrl: \"https://todos.example\"`.",
                "To read a value from the environment, list it in the `env` block, for example: `env { string databaseUrl }`.",
                "To use a plugin, put it in `vite`, for example: `vite { plugins: [tailwindcss()] }`.",
                "To use this somewhere else in your app, move it to a file of its own.",
            ],
        }
        SecondConfig {
            holes: [],
            text: "There's already a `config` block above, and the file can only have one",
            help: ["Move these settings into the first one."],
        }
        Tokens {
            holes: [],
            text: "Your colors, sizes and other tokens go inside a `tokens { … }` block",
            help: ["Write the word `tokens`, and put them between its braces, for example: `tokens { color { brand: \"#0a7\" } }`."],
        }
        SecondTokens {
            holes: [],
            text: "There's already a `tokens` block above, and the file can only have one",
            help: [
                "If they belong together, move these into the first one.",
                "For other colors in the dark, write a theme, for example: `theme Dark { color { brand: \"#0fa\" } }`.",
            ],
        }
        Group {
            holes: [],
            text: "Each of your colors, sizes and other tokens goes into a group inside `tokens`",
            help: ["Put it in one, for example: `tokens { color { brand: \"#0a7\" } }`."],
        }
    }
}
