//! The settings of `app.config.lr`. Which there are, and what each takes.

messages! {
    G001 {
        Near {
            holes: [block, name, near],
            text: "`«block»` has no setting `«name»`",
            help: ["Did you mean `«near»`?"],
        }
        OtherToolsName {
            holes: [block, name, ours, example],
            text: "`«block»` has no setting `«name»`",
            help: ["In Laros it's `«ours»`, like `«example»`."],
        }
        NoneLikeIt {
            holes: [block, name, names],
            text: "`«block»` has no setting `«name»`",
            help: ["Its settings are «names»."],
        }
        OnlyOne {
            holes: [block, name, only],
            text: "`«block»` has no setting `«name»`",
            help: ["Its one setting is `«only»`."],
        }
    }
    G002 {
        holes: [name, home, example],
        text: "`«name»` belongs in «home»",
        help: ["Write it like `«example»`."],
    }
    G003 {
        holes: [name, takes, example],
        text: "`«name»` takes «takes»",
        help: ["Write it like `«example»`."],
    }
    G004 {
        Setting {
            holes: [name],
            text: "`«name»` ships later",
            help: ["Leave it out for now."],
        }
        TargetOnNode {
            holes: [name],
            text: "`«name»` ships later",
            help: ["Use `Custom(…)` for now, on a host that runs Node 26 or later."],
        }
        TargetOfItsOwn {
            holes: [name],
            text: "`«name»` ships later",
            help: ["Choose another target for now. `Custom(…)` needs Node 26, and `«name»` has a runtime of its own."],
        }
    }
    G005 {
        holes: [name, example],
        text: "`«name»` can't come from `env`",
        help: ["Write the value here, like `«example»`."],
    }
    G006 {
        holes: [name, r#type, variable],
        text: "`«name»` takes a `«type»` variable, and `«variable»` isn't one",
        help: ["Declare it `«type» «variable»`."],
    }
    G007 {
        holes: [name, missing, example],
        text: "`«name»` needs «missing»",
        help: ["Write it like `«example»`."],
    }
    G008 {
        holes: [r#type],
        text: "an environment variable holds text, so it can't be a `«type»`",
        help: ["Write a type like `string`, `number` or `boolean`."],
    }
    S190 {
        holes: [what, word, fix],
        text: "«what» stand in one `«word» { … }` block",
        help: ["«fix»"],
    }
}
