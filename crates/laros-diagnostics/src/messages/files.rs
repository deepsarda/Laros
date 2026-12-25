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
            text: "«found» names no file: there's no «file»",
            help: ["Check the path."],
        }
    }
    F003 {
        holes: [found, file, right],
        text: "«found» names the file «file» in another letter case",
        help: ["Write \"«right»\". laros fix writes it."],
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
        text: "db/ holds only database files and their tests, and «file» is in a folder inside it",
        help: ["Move it directly into db/, or out of db/."],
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
        text: "static/ serves its files as they are, so «file» would publish its code",
        help: ["Move it out of static/, or give it an ending like .txt if it's meant to be served as text."],
    }
    F020 {
        holes: [found, right, kind],
        text: "«found» is named like «right» in another letter case, so it isn't «kind»",
        help: ["Rename it to «right». laros fix renames it."],
    }
    F021 {
        holes: [file],
        text: "«file» is a binding file outside bindings/, where binding files live",
        help: ["Move it into bindings/, and import it from there."],
    }
    F022 {
        holes: [path],
        text: "«path» leads out of the project",
        help: ["Write a path that stays inside the project, starting with ./, ../ or ~/."],
    }
    F023 {
        holes: [path],
        text: "«path» is imported with no names, and only a package's stylesheet can be",
        help: ["Import names from it, or bring in local styles with a style block or app.css."],
    }
    F024 {
        holes: [path],
        text: "«path» is a JSON file, which can't be imported",
        help: ["Read data through a content collection, or decode text with json.parse<T>."],
    }
    F025 {
        holes: [path],
        text: "«path» is a font, and fonts aren't imported",
        help: ["Write @font-face in app.css, with the files in static/."],
    }
    F026 {
        holes: [path],
        text: "«path» is a CSS file of your own, which can't be imported",
        help: ["Use a style block or app.css."],
    }
    F027 {
        holes: [path, right],
        text: "«path» ends with .lr, which an import leaves off",
        help: ["Write \"«right»\". laros fix writes it."],
    }
    F028 {
        Near {
            holes: [name, file, names, near],
            text: "«file» declares no «name»",
            help: ["It shares «names». Did you mean «near»?"],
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
            text: "db/ has no file «name».lr, so there's no db.«name»",
            help: ["Did you mean «near»?"],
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
            text: "env has no «name»",
            help: ["Did you mean «near»?"],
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
            text: "content has no «name»: no .content.lr file declares a collection of that name",
            help: ["Did you mean «near»?"],
        }
        Unknown {
            holes: [name],
            text: "content has no «name»: no .content.lr file declares a collection of that name",
            help: ["Check the spelling, or declare it in a .content.lr file."],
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
    F054 {
        holes: [path, ending],
        text: "«path» ends with «ending», and TypeScript or JavaScript of your own is imported only from a .ts file in bindings/",
        help: ["Put its code in a .ts file in bindings/, and import it from there."],
    }
    S035 {
        holes: [word],
        text: "`«word»` ships later, so it isn't available in this version",
        help: ["In v1 an app has one language: write its text in markup."],
    }
    S117 {
        holes: [],
        text: "an import can't stand below a declaration: imports come first",
        help: ["Move it to the top of the file, above every declaration."],
    }
    S181 {
        holes: [first, second],
        text: "an import has one form, and this has two at once",
        help: ["Write two imports: `«first»` and `«second»`."],
    }
}
