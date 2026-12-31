//! The code table's F rows on what a file holds, by its name, and on a saved file that nothing can read.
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
                explain: "A file's name says what it holds. A `page.lr` holds a page, a `layout.lr` a layout, a `.component.lr` file components, a `.store.lr` file stores, a `.content.lr` file a collection, and a `.server.lr` file what runs on a server. Your tokens and themes go in `tokens.lr`, and your settings in `app.config.lr`. Types, functions and constants can stand in almost any file, and a `test` block in every one.",
            }
            F058 {
                meaning: "a second page or layout in the file of one",
                severity: Error,
                explain: "A `page.lr` is the page of one address, and a `layout.lr` the layout of one folder, so there's one in each. Another page goes in a `page.lr` in a folder of its own, and a part of a page is a component, which can stand in the same file.",
            }
            F059 {
                meaning: "a file without the page, the layout or the config it's there for",
                severity: Error,
                explain: "Laros finds your pages, your layouts and your settings by the names of their files. So a `page.lr` always has a page in it, a `layout.lr` a layout, and `app.config.lr` a `config` block.",
            }
            F060 {
                meaning: "`export` or `expose` where it isn't needed or doesn't work",
                severity: Error,
                explain: "In a `.server.lr`, a `.client.lr` or a `.worker.lr` file, a function is private until you write `export` in front of it. In a server file `expose` lets the browser call it too. No other file has either word: what's in an ordinary file, or in the file of a component or a store, can be imported as it is, server code calls the functions of `db/` as `db.todos.all()`, and nothing imports from a page.",
            }
            F061 {
                meaning: "an `impl` for a type of another file, of a package or of Laros",
                severity: Error,
                explain: "An `impl` stands in the file that declares its type, so a method means the same in every file, and one file tells you everything that a type can do. The types of Laros and of packages aren't declared in a file of yours, so they take none. For those, write a function that takes the value, or wrap the type in a `newtype` and write the `impl` for that.",
            }
            F062 {
                meaning: "an import of a package whose saved types can't be read",
                severity: Error,
                explain: "`laros add` saves the types of a package in a file of its own in `.laros/npm/`, and everything that's checked about the package comes from there. A merge conflict in that file, or an edit by hand, can leave a text that nothing can read. Until it's written anew, no call into the package is checked.",
            }
            F063 {
                meaning: "an import from a binding file whose types Laros can't read",
                severity: Error,
                explain: "Laros reads the types of a binding file as they're written there, without TypeScript's own checker. So everything that you import from one needs its type written out: each parameter of a function, what it returns, and each field of an object. A type that only TypeScript can work out, like `typeof users` or `Partial<Row>`, says nothing to Laros. What no Laros file imports needs no type.",
            }
            F064 {
                meaning: "an address that something else answers already",
                severity: Error,
                explain: "Each address of your app has one answer, and Laros knows it when it builds. The folders under `routes/` make the address, but two kinds of folder don't tell addresses apart. One in parentheses, like `(app)`, only groups pages, so `(app)/pricing` and `(marketing)/pricing` are both `/pricing`. And what's in brackets is a name for you: `blog/[id]` and `blog/[slug]` both answer `/blog/hello`. A plain name does count, so `blog/new` beside `blog/[slug]` is fine, and `/blog/new` goes to the first. A file in `static/`, a redirect of `app.config.lr` and a function like one with `@get` answer addresses too. A page is a `GET`, so a function with `@post` can share its address.",
            }
            F065 {
                meaning: "a route's file in a folder inside one like `[...path]`",
                severity: Error,
                explain: "A folder like `[...path]` takes everything that's left of an address: `docs/[...path]/page.lr` answers `/docs/setup`, `/docs/setup/install` and any longer one. So nothing is left for a folder inside it. A folder with a plain name goes beside it, and Laros tries that one first: `docs/edit/page.lr` answers `/docs/edit`, and `[...path]` all the others.",
            }
            F066 {
                meaning: "a link that leads nowhere in the app",
                severity: Error,
                explain: "A link that starts with `/` stays in your app, and Laros knows every address of it. So it checks that something is there: a page, a function with `@get`, a file in `static/`, or a file that Laros makes, like `/sitemap.xml`. That's true for each address in quotes, like an `href`, an `src`, `redirect(\"/blog\")` and `navigate(\"/todos\")`. A value in the address, as in `/blog/@{post.slug}`, stands for a folder in brackets, like `blog/[slug]`. It has to be of the type that the page takes there. An address that `redirects` in `app.config.lr` sends elsewhere is an old one, so a link names the new one. What's behind a `?` or a `#` isn't checked, nor is the address of another site.",
            }
            F067 {
                meaning: "a constant at the top of a file whose value needs itself",
                severity: Error,
                explain: "A constant at the top of a file gets its value once, when something first reads it. If working out that value reads the constant again, there's nothing to read yet. That can go through several functions and files, so the error lists the way from the constant back to itself. The check reads all the code of those functions, also a branch that wouldn't run. A function that's only put into the value isn't run for it, so it may read the constant. One that's handed to a call may be run at once, so it can't.",
            }
            F068 {
                meaning: "an attribute like `@get` outside of a `route.server.lr`",
                severity: Error,
                explain: "`@get`, `@post`, `@put`, `@patch` and `@delete` give a function an address of its own, for a program that isn't one of your pages, like a phone app. The address comes from the folder that the function's file is in, as it does for a page. So such a function goes in a file called `route.server.lr`, in a folder under `routes/`: with `@get`, the one in `routes/api/todos/route.server.lr` answers a `GET` of `/api/todos`. Your own pages don't need any of that. They call an exposed function by its name, whichever `.server.lr` file it's in.",
            }
        }
    };
}
