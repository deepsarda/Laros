//! What a file holds, by its name: what its kind doesn't take, a second one where it takes one, the one it's
//! there for and lacks, and an `export` or an `expose` where none stands. Each line of help is for one thing
//! that the reader could have meant.

messages! {
    F057 {
        Ending {
            holes: [kind, ending, what, file],
            text: "A «kind» needs a file that ends in `«ending»`",
            help: [
                "If this file is only for «what», call it `«file»`.",
                "If there's more in it, move «what» to a file of its own.",
            ],
        }
        // In a file that has to keep its name.
        EndingInAFileWithAFixedName {
            holes: [kind, ending, what, file],
            text: "A «kind» needs a file that ends in `«ending»`",
            help: ["Move «what» to a file of its own, for example `«file»`."],
        }
        // The type behind the word is no name of the session's: it's what the session holds, and often a
        // record of the same file.
        Session {
            holes: [],
            text: "A session needs a file that ends in `.server.lr`",
            help: [
                "If this file is only for the session, call it `session.server.lr`.",
                "If there's more in it, move the session to a file of its own.",
            ],
        }
        SessionInAFileWithAFixedName {
            holes: [],
            text: "A session needs a file that ends in `.server.lr`",
            help: ["Move the session to a file of its own, for example `session.server.lr`."],
        }
        // Two kinds of file take one.
        Tag {
            holes: [what],
            text: "A `tag` only works in a server file or a file of the database",
            help: ["Move «what» to a file that ends in `.server.lr`, or to one in `db/`."],
        }
        Page {
            holes: [name],
            text: "A page needs a file called `page.lr`, in the folder `routes/`",
            help: [
                "To make it a page of your site, move it to one. The folder it's in becomes its address: `routes/cart/page.lr` is `/cart`.",
                "If it's only a part of a page, make it a component, in a file that ends in `.component.lr`, for example: `component «name»() { … }`.",
            ],
        }
        Layout {
            holes: [],
            text: "A layout needs a file called `layout.lr`, in the folder `routes/`",
            help: ["Move it to one. It wraps every page in its folder, and in the folders inside that one."],
        }
        // A block, by its word, that the project has one file for.
        WholeApp {
            holes: [word, file],
            text: "`«word»` goes in the file `«file»`, in the top folder of your project",
            help: ["Move it there. If you don't have that file yet, make it."],
        }
        InTheTokensFile {
            holes: [what],
            text: "`tokens.lr` only holds your tokens and themes",
            help: ["Move «what» to another file, for example `lib/words.lr`, and import it where you need it."],
        }
        // For the type `name`. Nothing imports an `impl`.
        Impl {
            holes: [name],
            text: "`tokens.lr` only holds your tokens and themes",
            help: ["Move the `impl` of `«name»` to the file that has `«name»` in it. An `impl` only works there."],
        }
    }
    F058 {
        Page {
            holes: [line],
            text: "This file already has a page, on line «line»",
            help: [
                "To make another page, put it in a `page.lr` in a folder of its own: `routes/cart/page.lr` is `/cart`.",
                "If it's only a part of a page, make it a component: write `component` in place of `page`.",
            ],
        }
        // In a `not-found.lr` or a `forbidden.lr`, whose page has no other place to go.
        OnlyPage {
            holes: [line],
            text: "This file already has a page, on line «line»",
            help: ["Keep one of them. If the other one is only a part of it, make that a component: write `component` in place of `page`."],
        }
        Layout {
            holes: [line],
            text: "This file already has a layout, on line «line»",
            help: [
                "To use this one for some of your pages, put it in a `layout.lr` in their folder, for example `routes/shop/layout.lr`.",
                "If it's only a part of the first one, make it a component: write `component` in place of `layout`.",
            ],
        }
    }
    F059 {
        holes: [what, example],
        text: "There's no «what» in this file, and that's what it's for",
        help: [
            "To write it, for example: `«example»`.",
            "If the file is for something else, give it another name.",
        ],
    }
    F060 {
        // In a file that shares everything.
        Shared {
            holes: [],
            text: "You don't need `export` here, because other files can import everything in this one",
            help: ["Take it out."],
        }
        // Before what its file shares as it is, though not everything else.
        SharedAnyway {
            holes: [what],
            text: "You don't need `export` here, because other files can import «what» without it",
            help: ["Take it out."],
        }
        Database {
            holes: [right],
            text: "You don't need `export` here, because server code can call this as `«right»()?`",
            help: ["Take it out."],
        }
        // Before a page or a layout, in its own file.
        Page {
            holes: [kind],
            text: "You don't need `export` here, because Laros finds a «kind» by the name of its file",
            help: ["Take it out."],
        }
        // In a file that shares nothing.
        NotImportable {
            holes: [file],
            text: "`export` doesn't work here, because other files can't import anything from this one",
            help: [
                "If only this file uses it, take the `export` out.",
                "If other files need it, move it to a file of its own, for example `«file»`, and import it from there.",
            ],
        }
        // Before a block, by its word, or a test, which no file shares.
        NotImportableBlock {
            holes: [word],
            text: "`export` doesn't work in front of `«word»`, because other files can't import it",
            help: ["Take it out."],
        }
        // In a file that shares only other kinds of declaration.
        NotShared {
            holes: [what, file],
            text: "`export` doesn't work here, because other files can't import «what» from this one",
            help: [
                "If only this file uses it, take the `export` out.",
                "If other files need it, move it to a file of its own, for example `«file»`, and import it from there.",
            ],
        }
        // In an ordinary file, which could be called `file`.
        Expose {
            holes: [file],
            text: "`expose` only works in a file that ends in `.server.lr`",
            help: [
                "If everything in this file is for the server, call it `«file»`.",
                "If not, move the function to a file like that, and import it here.",
            ],
        }
        // In any other file: `file` is one that the function could go to.
        ExposeBesideOtherCode {
            holes: [file],
            text: "`expose` only works in a file that ends in `.server.lr`",
            help: ["Move the function to a file of its own, for example `«file»`, and import it here."],
        }
        ExposeSomethingElse {
            holes: [],
            text: "`expose` only works in front of a function",
            help: ["Take it out."],
        }
    }
    F061 {
        // Other files of the project have the type `name`: `NoteId::Lines`, with a line for each.
        InAnotherFile {
            holes: [name, ways],
            text: "An `impl` only works in the file of its type, and `«name»` is in another one",
            help: ["«ways»"],
        }
        BuiltIn {
            holes: [name],
            text: "`«name»` is built into Laros, so it can't have an `impl`",
            help: [
                "To write a function for it, write a normal one that takes the value, for example: `function string shout(string text) { … }`.",
                "To make a type of your own from it, wrap it in a `newtype`, for example: `newtype Email(string)`. That one can have an `impl`.",
            ],
        }
        // A package's type, one of a file in `bindings/`, or one of the browser's.
        NotInLaros {
            holes: [name],
            text: "`«name»` isn't written in Laros, so it can't have an `impl`",
            help: [
                "To write a function for it, write a normal one that takes the value, for example: `function string shout(string text) { … }`.",
                "To make a type of your own from it, wrap it in a `newtype`, for example: `newtype Email(string)`. That one can have an `impl`.",
            ],
        }
    }
    // One like `@get`. What answers at the address is the file's folder.
    F068 {
        holes: [attribute, function],
        text: "`«attribute»` only works in a file called `route.server.lr`",
        help: [
            "To answer at an address of its own, move `«function»` to such a file. Its folder becomes the address: `routes/api/todos/route.server.lr` answers at `/api/todos`.",
            "If only your own pages call it, take out `«attribute»`.",
        ],
    }
}
