//! What a file holds, by its name: what its kind doesn't take, a second one where it takes one, the one it's
//! there for and lacks, and an `export` or an `expose` where none stands. Each line of help is for one thing
//! that the reader could have meant.

messages! {
    F057 {
        Ending {
            holes: [kind, ending, name, file],
            text: "A «kind» needs a file that ends in `«ending»`",
            help: [
                "If this file is only for `«name»`, call it `«file»`.",
                "If there's more in it, move `«name»` to a file of its own.",
            ],
        }
        // In a file that has to keep its name.
        EndingInAFileWithAFixedName {
            holes: [kind, ending, name, file],
            text: "A «kind» needs a file that ends in `«ending»`",
            help: ["Move `«name»` to a file of its own, for example `«file»`."],
        }
        // Two kinds of file take one.
        Tag {
            holes: [name],
            text: "A `tag` only works in a server file or a file of the database",
            help: ["Move `«name»` to a file that ends in `.server.lr`, or to one in `db/`."],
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
            holes: [name],
            text: "`tokens.lr` only holds your tokens and themes",
            help: ["Move `«name»` to another file, for example `lib/words.lr`, and import it where you need it."],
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
            holes: [name],
            text: "You don't need `export` here, because other files can import `«name»` without it",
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
            holes: [name, file],
            text: "`export` doesn't work here, because other files can't import `«name»` from this one",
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
}
