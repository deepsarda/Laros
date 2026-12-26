//! Files and imports. Where a file stands, and what it shares.

messages! {
    F002 {
        Near {
            holes: [found, file, near],
            text: "«found» names no file: there's no «file»",
            help: ["Check the path. The folder holds «near»."],
        }
        Unknown {
            holes: [found, file],
            text: "There's no file at `«found»`",
            help: [
                "If the file is somewhere else, change the path. A path that starts with `~/` begins at the top folder of your project, and one with `./` in the folder of this file.",
                "If you haven't made the file yet, make it: `«file»`.",
                "To import a package from npm, write only its name, for example: `\"nanoid\"`.",
            ],
        }
    }
    F003 {
        holes: [found, file, right],
        unsaid: "«found» «file»",
        text: "The capital letters in this path don't match the name of the file",
        help: ["Write `«right»` instead. Some computers don't care about them, but most servers do, so Laros always goes by the exact name."],
    }
    F014 {
        holes: [file, kind, kinds, name],
        text: "«file» is the file of «kind», and «kinds» live under routes/",
        help: ["Move «name» under routes/, or rename it."],
    }
    F015 {
        holes: [file, kind, name],
        text: "«file» is the file of «kind», and it lives at the project root",
        help: ["Move «name» to the project root, or rename it."],
    }
    F016 {
        holes: [file],
        unsaid: "«file»",
        text: "The folder `db/` can't have folders inside it",
        help: [
            "If it's a file for the database, move it directly into `db/`.",
            "If it isn't, move it to another place, for example to `lib/`.",
        ],
    }
    F017 {
        holes: [file, kind],
        text: "db/ holds only database files and their tests, and «file» is the file of «kind»",
        help: ["Rename it, or move it out of db/."],
    }
    F018 {
        holes: [file, kind, right],
        text: "db/ holds only database files and their tests, and «file» ends like «kind»",
        help: ["Rename it to «right», or move it out of db/."],
    }
    F019 {
        holes: [file],
        unsaid: "«file»",
        text: "Everyone could read the code in this file, because all of `static/` is public",
        help: [
            "If it's part of your app, move it to another folder, for example to `lib/`.",
            "If visitors should be able to read it, give it another ending, for example `.txt`.",
        ],
    }
    F020 {
        holes: [found, right, kind],
        text: "«found» is named like «right» in another letter case, so it isn't «kind»",
        help: ["Rename it to «right». laros fix renames it."],
    }
    F021 {
        holes: [file],
        unsaid: "«file»",
        text: "TypeScript files only work from the folder `bindings/`",
        help: [
            "To keep it, move it there, and import it from its new place, for example: `import { slug } from \"~/bindings/slug.ts\"`. Each function that you import needs its types there.",
            "To have it all in Laros, write the code in a file that ends in `.lr`.",
        ],
    }
    F022 {
        holes: [path],
        unsaid: "«path»",
        text: "This path leads out of your project, and Laros only uses files inside it",
        help: [
            "If the file is in your project, start the path at the top folder with `~/`, for example: `\"~/lib/words\"`.",
            "If it's somewhere else, copy it into your project, or make a package of it.",
        ],
    }
    F024 {
        Json {
            holes: [],
            text: "You can't import a JSON file",
            help: [
                "If the data never changes, write it in a Laros file, for example: `Map<string, number> prices = { \"tea\": 3 }`.",
                "For things like articles or recipes, make a collection, where each one is a Markdown file of its own, and read them with `content`.",
                "To read JSON that comes from somewhere else, use `json.parse`, for example: `json.parse<Todo>(text)`.",
            ],
        }
        Css {
            holes: [],
            text: "You can't import a CSS file",
            help: [
                "For the style of one component, write a `style` block at its end, for example: `style { p { color: red } }`.",
                "For the style of the whole app, write it in `app.css`. Laros uses that by itself.",
            ],
        }
        NoNames {
            holes: [],
            text: "This import doesn't take anything from the file",
            help: [
                "To use something from it, write its name in braces, for example: `import { greet } from \"~/lib/greetings\"`.",
                "If you don't need it, take it out.",
            ],
        }
        Font {
            holes: [],
            text: "You can't import a font",
            help: ["Put the file in `static/`, and write an `@font-face` for it in `app.css`."],
        }
        Script {
            holes: [],
            text: "You can't import JavaScript of your own from here",
            help: [
                "To keep the code as it is, put it in a `.ts` file in the folder `bindings/`, and import it with its ending, for example: `import { slug } from \"~/bindings/slug.ts\"`. Each function that you import needs its types there.",
                "To have it all in Laros, write the code in a file that ends in `.lr`.",
            ],
        }
    }
    F027 {
        holes: [path, right],
        unsaid: "«path»",
        text: "You don't need the ending of a file when you import it",
        help: ["Write `«right»` instead."],
    }
    F028 {
        Near {
            holes: [name, file, names, near],
            unsaid: "«names»",
            text: "There's nothing called `«name»` in `«file»`",
            help: ["Did you mean `«near»`?"],
        }
        OtherNames {
            holes: [name, file, names],
            text: "«file» declares no «name»",
            help: ["It shares «names»."],
        }
    }
    F029 {
        holes: [name, file, fix],
        text: "«name» is private to «file», so other files can't import it",
        help: ["«fix»."],
    }
    F031 {
        holes: [name, file],
        text: "«name» is declared in «file», a route's file, which only test files can import from",
        help: ["Move «name» to a file that shares it."],
    }
    F033 {
        holes: [path],
        text: "«path» is an asset, which is imported with one name",
        help: ["Import it with one name of your choosing, like import hero from \"«path»\"."],
    }
    F042 {
        holes: [found, file, right],
        text: "db.«found» names the database file «file» in another letter case",
        help: ["Write db.«right». laros fix writes it."],
    }
    F043 {
        Near {
            holes: [name, near],
            text: "There's no file called `«name».lr` in `db/`",
            help: ["Did you mean `«near»`?"],
        }
        Unknown {
            holes: [name],
            text: "db/ has no file «name».lr, so there's no db.«name»",
            help: ["Check the spelling, or add db/«name».lr."],
        }
    }
    F044 {
        Near {
            holes: [file, name, near],
            text: "«file» declares no «name»",
            help: ["Did you mean «near»?"],
        }
        OtherNames {
            holes: [file, name, names],
            text: "«file» declares no «name»",
            help: ["It shares «names»."],
        }
        OtherFunctions {
            holes: [file, name, names],
            text: "«file» declares no «name»",
            help: ["Its functions are «names»."],
        }
        OnlyFunction {
            holes: [file, name, only],
            text: "«file» declares no «name»",
            help: ["Its only function is «only»."],
        }
        NoFunctions {
            holes: [file, name],
            text: "«file» declares no «name»",
            help: ["It has no functions."],
        }
    }
    F046 {
        Near {
            holes: [name, near],
            text: "There's no environment variable called `«name»`",
            help: ["Did you mean `«near»`?"],
        }
        Unknown {
            holes: [name],
            text: "env has no «name»",
            help: ["Check the spelling, or declare it in the env block of app.config.lr."],
        }
    }
    F047 {
        Near {
            holes: [name, near],
            text: "There's no collection called `«name»`",
            help: ["Did you mean `«near»`?"],
        }
        Unknown {
            holes: [name],
            text: "There's no collection called `«name»`",
            help: ["Make one in a file that ends in `.content.lr`, for example `recipes.content.lr`."],
        }
    }
    F048 {
        holes: [name, line],
        text: "`«name»` is already set, at «line»",
        help: ["Keep one of them."],
    }
    F052 {
        holes: [file, name, fix],
        text: "server code reaches «file» as db.<name>, and `«name»` isn't a name",
        help: ["«fix»."],
    }
    F053 {
        holes: [path, ending, file, right],
        text: "«path» ends with «ending», and the file of that name is «file»",
        help: ["Write \"«right»\". laros fix writes it."],
    }
    S035 {
        holes: [word],
        text: "`«word»` isn't in this version of Laros yet",
        help: ["It's planned for a later one. For now, an app has one language, so write its text right into your tags."],
    }
    S117 {
        holes: [],
        text: "Every `import` goes at the top of the file",
        help: ["Move this one up, above everything else."],
    }
    S181 {
        holes: [first, second],
        text: "an import has one form, and this has two at once",
        help: ["Write two imports: `«first»` and `«second»`."],
    }
}
