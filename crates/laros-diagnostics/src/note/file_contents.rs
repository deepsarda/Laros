//! The notes on what a file holds, by its name (`F057`, `F058` and `F060`): what's wrong, and what
//! to do about it, with a line for each thing that the reader could have meant.
//!
//! One link of the chain `note/mod.rs` calls `define_notes!` through: this file's notes are
//! appended to the ones before them and handed to the next macro named.

macro_rules! file_content_notes {
    ($next:ident $(, $rest:ident)* ; $($notes:tt)*) => {
        $next! {
            $($rest),* ;
            $($notes)*
            // What needs a file of another name (`F057`).

            /// A `{0}`, like a component, whose file ends in `{1}`.
            NeedsAnEnding => "A {0} needs a file that ends in `{1}`",
            /// The same, in a file that could be called `{1}`, for the declaration `{0}`.
            RenameTheFileOrMove => "If this file is only for `{0}`, call it `{1}`.\nIf there's more in it, move `{0}` to a file of its own.",
            /// The same, in a file that has to keep its name.
            MoveToAFileOfItsOwn => "Move `{0}` to a file of its own, for example `{1}`.",
            /// A tag, which two kinds of file take.
            ATagNeedsAServerFile => "A `tag` only works in a server file or a file of the database",
            /// What to do with the tag `{0}`.
            MoveTheTag => "Move `{0}` to a file that ends in `.server.lr`, or to one in `db/`.",
            /// A page in a file of another kind.
            APageNeedsItsFile => "A page needs a file called `page.lr`, in the folder `routes/`",
            /// What to do with the page `{0}`.
            MoveThePageOrMakeAComponent => "To make it a page of your site, move it to one. The folder it's in becomes its address: `routes/cart/page.lr` is `/cart`.\nIf it's only a part of a page, make it a component, in a file that ends in `.component.lr`, for example: `component {0}() {{ … }}`.",
            /// A layout in a file of another kind.
            ALayoutNeedsItsFile => "A layout needs a file called `layout.lr`, in the folder `routes/`",
            /// What to do with that layout.
            MoveTheLayout => "Move it to one. It wraps every page in its folder, and in the folders inside that one.",
            /// The block that starts with the word `{0}`, of which the project has one file, `{1}`.
            GoesInTheProjectsFile => "`{0}` goes in the file `{1}`, in the top folder of your project",
            /// What to do with that block.
            MoveToTheProjectsFile => "Move it there. If you don't have that file yet, make it.",
            /// A function, a value or a type in `tokens.lr`.
            OnlyTokensInTokensLr => "`tokens.lr` only holds your tokens and themes",
            /// What to do with that declaration, `{0}`.
            MoveOutOfTokensLr => "Move `{0}` to another file, for example `lib/words.lr`, and import it where you need it.",

            // What to do with a second one in a file that has one (`F058`).

            /// A page in a `page.lr`.
            MoveToAnotherPageLr => "To make another page, put it in a `page.lr` in a folder of its own: `routes/cart/page.lr` is `/cart`.\nIf it's only a part of a page, make it a component: write `component` in place of `page`.",
            /// A page in a `not-found.lr` or a `forbidden.lr`, which has no other place to go.
            KeepOnePage => "Keep one of them. If the other one is only a part of it, make that a component: write `component` in place of `page`.",
            /// A layout.
            MoveToAnotherLayoutLr => "To use this one for some of your pages, put it in a `layout.lr` in their folder, for example `routes/shop/layout.lr`.\nIf it's only a part of the first one, make it a component: write `component` in place of `layout`.",

            // An `export` or an `expose` where its file takes none (`F060`).

            /// In a file that shares everything.
            ExportInASharedFile => "You don't need `export` here, because other files can import everything in this one",
            /// Before `{0}`, which its file shares as it is.
            ExportOfWhatIsShared => "You don't need `export` here, because other files can import `{0}` without it",
            /// Before the function `{1}` of the database file `{0}`.
            ExportOfADatabaseFunction => "You don't need `export` here, because server code can call this as `db.{0}.{1}()?`",
            /// Before a `{0}`, a page or a layout, in its own file.
            ExportOfAPage => "You don't need `export` here, because Laros finds a {0} by the name of its file",
            /// Before the block that starts with the word `{0}`, or a test, which no file shares.
            ExportOfWhatNoFileShares => "`export` doesn't work in front of `{0}`, because other files can't import it",
            /// In a file that shares nothing.
            ExportFromAPrivateFile => "`export` doesn't work here, because other files can't import anything from this one",
            /// Before `{0}`, in a file that shares only other kinds of declaration.
            ExportOfWhatStaysPrivate => "`export` doesn't work here, because other files can't import `{0}` from this one",
            /// In a file that's no server file.
            ExposeNeedsAServerFile => "`expose` only works in a file that ends in `.server.lr`",
            /// Before anything but a function.
            ExposeNeedsAFunction => "`expose` only works in front of a function",

            /// What to do with a word that isn't needed.
            TakeItOut => "Take it out.",
            /// What to do with an `export` that can't work, and the file `{0}` where it's shared.
            TakeExportOutOrMove => "If only this file uses it, take the `export` out.\nIf other files need it, move it to a file of its own, for example `{0}`, and import it from there.",
            /// What to do with an exposed function in an ordinary file, which could be called `{0}`.
            MakeItAServerFileOrMove => "If everything in this file is for the server, call it `{0}`.\nIf not, move the function to a file like that, and import it here.",
            /// What to do with one in any other file: `{0}` is the file it could go to.
            MoveTheExposedFunction => "Move the function to a file of its own, for example `{0}`, and import it here.",
        }
    };
}
