//! The code table's F rows on what a file holds, by its name.
//!
//! One link of the chain `code/mod.rs` calls `define_codes!` through: this file's rows are
//! appended to the rows before them, in table order, and handed to the next macro named.

macro_rules! file_content_codes {
    ($next:ident $(, $rest:ident)* ; $($rows:tt)*) => {
        $next! {
            $($rest),* ;
            $($rows)*
            F057 {
                meaning: "a declaration of a kind that its file doesn't take",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0}",
                fix: "{1}",
                explain: "A file's name says what it holds. A `page.lr` holds a page, a `layout.lr` a layout, a `.component.lr` file components, a `.store.lr` file stores, a `.content.lr` file a collection, and a `.server.lr` file what runs on a server. Your tokens and themes go in `tokens.lr`, and your settings in `app.config.lr`. Types, functions and constants can stand in almost any file, and a `test` block in every one.",
            }
            F058 {
                meaning: "a second page or layout in the file of one",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "This file already has a {0}, on line {1}",
                fix: "{2}",
                explain: "A `page.lr` is the page of one address, and a `layout.lr` the layout of one folder, so there's one in each. Another page goes in a `page.lr` in a folder of its own, and a part of a page is a component, which can stand in the same file.",
            }
            F059 {
                meaning: "a file without the page, the layout or the config it's there for",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "There's no {0} in this file, and that's what it's for",
                fix: "To write it, for example: `{1}`.\nIf the file is for something else, give it another name.",
                explain: "Laros finds your pages, your layouts and your settings by the names of their files. So a `page.lr` always has a page in it, a `layout.lr` a layout, and `app.config.lr` a `config` block.",
            }
            F060 {
                meaning: "`export` or `expose` where it isn't needed or doesn't work",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0}",
                fix: "{1}",
                explain: "In a `.server.lr`, a `.client.lr` or a `.worker.lr` file, a function is private until you write `export` in front of it. In a server file `expose` lets the browser call it too. No other file has either word: what's in an ordinary file, or in the file of a component or a store, can be imported as it is, server code calls the functions of `db/` as `db.todos.all()`, and nothing imports from a page.",
            }
        }
    };
}
