//! The code table's F rows — Files, routes, imports, and name resolution.
//!
//! One link of the chain `code/mod.rs` calls `define_codes!` through: this file's rows are
//! appended to the rows before them, in table order, and handed to the next macro named.

macro_rules! file_and_name_codes {
    ($next:ident $(, $rest:ident)* ; $($rows:tt)*) => {
        $next! {
            $($rest),* ;
            $($rows)*
            F002 {
                meaning: "imported file not found",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0} names no file: there's no {1}",
                fix: "Check the path.",
                near: "The folder holds {2}.",
                explain: "Every local import path must name a file of the project, in exact letter case.",
            }
            F003 {
                meaning: "imported file path differs in letter case from file on disk",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0} names the file {1} in another letter case",
                fix: "Write \"{2}\". laros fix writes it.",
                explain: "Import paths are compared in exact letter case on every OS.",
            }
            F005 {
                meaning: "name declared more than once in the same or enclosing scope",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` is already declared: it's {1}",
                fix: "Give this one another name.",
                explain: "Laros forbids shadowing or redeclaring an existing name in the same or enclosing scope.",
            }
            F006 {
                meaning: "name used before its declaration",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` isn't declared yet: it's declared below, at {1}",
                fix: "Move its declaration above this line.",
                explain: "Values and locals must be declared before they are referenced.",
            }
            F007 {
                meaning: "unknown name not declared in scope",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` isn't declared",
                fix: "Check the spelling, or declare or import it.",
                near: "Did you mean `{1}`?",
                explain: "Every identifier must refer to a parameter, local, declaration, import, or standard library item in scope.",
            }
            F008 {
                meaning: "a name of JavaScript's, React's or another language's that Laros has something else for",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "Laros has no `{0}`",
                fix: "Use {1}.",
                explain: "Laros replaces the JavaScript globals that are easy to misuse (such as `Math`, `Date`, `JSON`, `console`) with its own modules and types, and has its own way to write what names like `useState`, `undefined` and `print` do elsewhere. One that the file declares or imports is the file's own.",
            }
            F009 {
                meaning: "parameter or record field default references a later parameter or field",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "the default of `{0}` reads `{1}`, {2} written after it",
                fix: "Move `{1}` before `{0}`, or work the value out in {3}.",
                explain: "A parameter or record field default can only reference parameters or fields written before it.",
            }
            F010 {
                meaning: "initializer calls a body function that, directly or through other calls, reads a value declared below it",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` is set by calling {1}, which reads `{2}`, declared below",
                fix: "Move `{2}` above `{0}`.",
                explain: "A body's functions see each other in any order, but an initializer that calls one runs it then: every value the function reads, itself or through the functions it calls, must be declared above that initializer.",
            }
            F011 {
                meaning: "or-pattern alternative binds different names than the first alternative",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "this alternative binds {0}, but the first one binds {1}: the alternatives of an or-pattern must bind the same names, so its arm can use them whichever one matched",
                fix: "Bind the same names in every alternative, or give this alternative an arm of its own.",
                explain: "Every alternative of an or-pattern must bind the same names, with the same types.",
            }
            F012 {
                meaning: "parameter or record field default reads the parameter or field it is the default of",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "the default of `{0}` reads `{0}` itself, which has no value until its default is worked out",
                fix: "Give `{0}` a default that doesn't read it, like a constant or a parameter or field written before it.",
                explain: "A parameter's or record field's default sees only the parameters or fields written before it, and the file's names; it can't read the parameter or field it's the default of.",
            }
            F013 {
                meaning: "initializer calls a body function that, directly or through other calls, reads the value being initialized",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` is set by calling {1}, which reads `{0}` itself, before it has a value",
                fix: "Set `{0}` without calling a function that reads `{0}`.",
                explain: "An initializer that calls a function of its body runs it then, before the value it sets exists: the function can't read that value, itself or through the functions it calls.",
            }
            F014 {
                meaning: "a file named like a route's file (page.lr, layout.lr, not-found.lr, forbidden.lr, route.server.lr) outside routes/",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0} is the file of {1}, and {2} live under routes/",
                fix: "Move {3} under routes/, or rename it.",
                explain: "page.lr, layout.lr, not-found.lr, forbidden.lr and route.server.lr are the files of routes, and live under routes/.",
            }
            F015 {
                meaning: "tokens.lr or app.config.lr anywhere but the project root",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0} is the file of {1}, and it lives at the project root",
                fix: "Move {2} to the project root, or rename it.",
                explain: "tokens.lr and app.config.lr configure the whole project, and live at its root.",
            }
            F016 {
                meaning: "a file in a folder inside db/",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "db/ holds only database files and their tests, and {0} is in a folder inside it",
                fix: "Move it directly into db/, or out of db/.",
                explain: "Server code names a database function as db.<file>.<function>, so a database file sits directly in db/.",
            }
            F017 {
                meaning: "a file in db/ with the name of another kind of file",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "db/ holds only database files and their tests, and {0} is the file of {1}",
                fix: "Rename it, or move it out of db/.",
                explain: "db/ holds only database files and their tests; a name like page.lr or tokens.lr belongs to another kind of file.",
            }
            F018 {
                meaning: "a file in db/ with the ending of another kind of file",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "db/ holds only database files and their tests, and {0} ends like {1}",
                fix: "Rename it to {2}, or move it out of db/.",
                explain: "db/ holds only database files and their tests; an ending like .server.lr belongs to another kind of file.",
            }
            F019 {
                meaning: "a .lr file under static/",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "static/ serves its files as they are, so {0} would publish its code",
                fix: "Move it out of static/, or give it an ending like .txt if it's meant to be served as text.",
                explain: "Every file under static/ is served as it is, so a .lr file there would hand its code to anyone who asks for its URL.",
            }
            F020 {
                meaning: "a file named like a kind's name, a kind's ending or the .lr extension in another letter case",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0} is named like {1} in another letter case, so it isn't {2}",
                fix: "Rename it to {1}. laros fix renames it.",
                explain: "A file's name is compared in exact letter case on every OS, so on another machine this file would have no kind. Until it's renamed, the compiler checks it as the kind its name was meant to have.",
            }
            F021 {
                meaning: "a TypeScript binding file imported from outside bindings/",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0} is a binding file outside bindings/, where binding files live",
                fix: "Move it into bindings/, and import it from there.",
                explain: "A binding file is a TypeScript file in the project's bindings/ folder.",
            }
            F022 {
                meaning: "an import path that leads out of the project",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0} leads out of the project",
                fix: "Write a path that stays inside the project, starting with ./, ../ or ~/.",
                explain: "A local import names a file of the project, relative to the importing file or to the project root.",
            }
            F023 {
                meaning: "an import with no names of anything but a package's stylesheet",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0} is imported with no names, and only a package's stylesheet can be",
                fix: "Import names from it, or bring in local styles with a style block or app.css.",
                explain: "An import with no names brings in an npm package's stylesheet, and nothing else.",
            }
            F024 {
                meaning: "an imported JSON file",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0} is a JSON file, which can't be imported",
                fix: "Read data through a content collection, or decode text with json.parse<T>.",
                explain: "A JSON file isn't imported: data comes through a content collection, or is decoded with json.parse<T>.",
            }
            F025 {
                meaning: "an imported font file",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0} is a font, and fonts aren't imported",
                fix: "Write @font-face in app.css, with the files in static/.",
                explain: "Fonts aren't imported: @font-face in app.css names them, with the files in static/.",
            }
            F026 {
                meaning: "an imported CSS file of the project",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0} is a CSS file of your own, which can't be imported",
                fix: "Use a style block or app.css.",
                explain: "Only a package's stylesheet is imported; the project's own styles go in style blocks and app.css.",
            }
            F027 {
                meaning: "an import path written with the .lr extension",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0} ends with .lr, which an import leaves off",
                fix: "Write \"{1}\". laros fix writes it.",
                explain: "An import of a Laros file leaves off its .lr extension.",
            }
            F028 {
                meaning: "an imported name that its file doesn't declare",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{1} declares no {0}",
                fix: "It shares {2}.",
                near: "Did you mean {3}?",
                explain: "An import names a declaration its file shares.",
            }
            F029 {
                meaning: "an imported name that its file declares and doesn't share",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0} is private to {1}, so other files can't import it",
                fix: "{2}.",
                explain: "A declaration is private to its file until export or expose shares it.",
            }
            F031 {
                meaning: "an imported name from a route's file, which only test files can import from",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0} is declared in {1}, a route's file, which only test files can import from",
                fix: "Move {0} to a file that shares it.",
                explain: "A route's files (page.lr, layout.lr, not-found.lr, forbidden.lr) share their declarations with test files only.",
            }
            F032 {
                meaning: "a default import of a Laros file",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{1} is a Laros file, which has no default export, so {0} can't be imported from it",
                fix: "Import its declarations by name: import {{ … }} from \"{2}\".",
                explain: "A Laros file shares its declarations by name; only a package has a default export.",
            }
            F033 {
                meaning: "an asset imported with names, or with no name",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0} is an asset, which is imported with one name",
                fix: "Import it with one name of your choosing, like import hero from \"{0}\".",
                explain: "An image, an SVG, a video, an audio file, a PDF or a WebAssembly file is imported with one name.",
            }
            F034 {
                meaning: "unknown type name not declared or imported",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "no type named {0} is declared or imported",
                fix: "{1}",
                near: "Did you mean {2}?",
                explain: "Every type a declaration names must be declared in its file, imported, a type parameter in scope, or one of the standard library's. A name another language has for a type isn't one of those: int is number, and Array<T> is List<T>.",
            }
            F035 {
                meaning: "a JavaScript built-in name that Laros has nothing in place of",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "Laros has no `{0}`, and needs nothing in its place",
                fix: "Write this code without it.",
                explain: "Some JavaScript globals, like eval, Symbol and WeakMap, have no counterpart in Laros, which needs none.",
            }
            F036 {
                meaning: "a dotted type whose first part no import brings in",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "no module named {0} is imported",
                fix: "Check the spelling, or import it: import * as {0} from \"…\".",
                near: "Did you mean {1}?",
                explain: "A dotted type is a type of a package or of dom, read through the name its import brought in, like Stripe.Checkout.Session or dom.HTMLCanvasElement. Its first part names that module; a type of your own never has a dot.",
            }
            F037 {
                meaning: "`Self` written outside an interface",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`Self` is written only inside an interface, where it means the type that implements it",
                fix: "Write the type's own name instead.",
                explain: "An interface doesn't know which type will implement it, so its functions write `Self` for that type. An impl is of one type, and writes that type's own name, as all other code does.",
            }
            F038 {
                meaning: "a `where` name that is no type parameter of its function",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` isn't a type parameter of this function",
                fix: "Write one of the function's own type parameters before `is`.",
                near: "Did you mean {1}?",
                explain: "A `where` clause says what a call may put in place of one of the function's own type parameters, as in function T largest<T>(List<T> items) where T is Comparable. A type, or a type parameter of a function around this one, isn't this function's to constrain.",
            }
            F039 {
                meaning: "`self` written outside an `impl`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`self` is written only inside an impl, where it's the value the method was called on",
                fix: "Take the value as a parameter instead.",
                explain: "An impl's functions are methods, and `self` is the value one was called on. A function anywhere else is called on no value, so what it works on is a parameter.",
            }
            F040 {
                meaning: "a statement at a file's top level that calls or sets a name no package's import brings in",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "a file's top level runs only setup statements, and {0} is {1}, not a package's",
                fix: "{2}.",
                explain: "A setup statement sets up a library, once wherever its file's code loads: a call into a package, or the setting of a field of a package's object, like Chart.register(BarController). Your own functions and values are called and set inside the code that needs them.",
            }
            F041 {
                meaning: "a setup statement in a file of a kind that takes none",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0} takes no setup statements",
                fix: "Write it in the function that needs it.",
                explain: "A setup statement stands in a component's, a page's, a layout's or a store's file, a client file or a worker file: code that loads once and stays. In any other file it's written in the function that needs it.",
            }
            F042 {
                meaning: "a name after `db.` that names a database file in another letter case",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "db.{0} names the database file {1} in another letter case",
                fix: "Write db.{2}. laros fix writes it.",
                explain: "A file's name is compared in exact letter case on every OS, so db.todos names db/todos.lr and db.Todos names no file.",
            }
            F043 {
                meaning: "a name after `db.` that names no database file",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "db/ has no file {0}.lr, so there's no db.{0}",
                fix: "{1}",
                explain: "The db module is made from the files directly in db/: db.todos is the file db/todos.lr, and its functions are db.todos.all and so on.",
            }
            F044 {
                meaning: "a name read through `db.<file>` or an `import * as` that the file doesn't declare",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0} declares no {1}",
                fix: "{2}",
                explain: "The name after a file's name is one the file declares: a function of a database file, as in db.todos.all, or what a file brought in with import * as shares.",
            }
            F045 {
                meaning: "a name read through `db.<file>` that the file declares and that isn't a function",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "db.{0} reaches only the functions of {1}, and {2} is {3}",
                fix: "{4}.",
                explain: "Server code calls a database file's functions as db.<file>.<function>. Its types and tags are imported by name, like any file's, and its constants are its own.",
            }
            F046 {
                meaning: "a name after `env.` that the config declares no entry for",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "env has no {0}",
                fix: "{1}",
                explain: "The env module is made from the env block of app.config.lr: env.databaseUrl is the entry named databaseUrl there.",
            }
            F047 {
                meaning: "a name after `content.` that no collection has",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "content has no {0}: no .content.lr file declares a collection of that name",
                fix: "{1}",
                explain: "The content module is made from the project's collections: content.Recipe is the collection Recipe that a .content.lr file declares.",
            }
            F048 {
                meaning: "a record literal's field or a config's setting set more than once",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` is already set, at {1}",
                fix: "Keep one of them.",
                explain: "A record literal sets each field once, and a config block each setting once, so there's never a question which value counts.",
            }
            F049 {
                meaning: "a type of a Laros file written through the name of an `import * as`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0} is a type of your own, which is written without a dot",
                fix: "{1}.",
                explain: "A dotted type is a type of a package or of dom. A type one of your own files declares is imported by its name, also where the rest of the file is reached through import * as.",
            }
            F050 {
                meaning: "an import with an empty path",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "this import's path is empty",
                fix: "{0}.",
                explain: "An import's path says what to import from: a file of the project, with a path that starts with ./, ../ or ~/, or a package, by its name.",
            }
            F051 {
                meaning: "an import of an empty name",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "this imported name is empty",
                fix: "Write the export's name between the quotes.",
                explain: "A name written as a string in an import is the name of an export Laros can't spell, like $t, so it's never empty.",
            }
            F052 {
                meaning: "a database file whose name isn't one plain name",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "server code reaches {0} as db.<name>, and `{1}` isn't a name",
                fix: "{2}.",
                explain: "Server code names a database function as db.<file>.<function>, so a database file's name, without .lr, is one plain name: letters a to z and A to Z, digits and _, with no digit first.",
            }
            F053 {
                meaning: "an import path with a script's extension, where only a Laros file or a binding file has the name",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0} ends with {1}, and the file of that name is {2}",
                fix: "Write \"{3}\". laros fix writes it.",
                explain: "An import names a Laros file without its .lr extension, and a binding file with its .ts.",
            }
            F054 {
                meaning: "an import of a JavaScript file, or of a TypeScript one that isn't a .ts file",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "{0} ends with {1}, and TypeScript or JavaScript of your own is imported only from a .ts file in bindings/",
                fix: "Put its code in a .ts file in bindings/, and import it from there.",
                explain: "The code an app runs is Laros, an npm package's, or a binding file's: a TypeScript file in the project's bindings/ folder, imported by its .ts path.",
            }
            F055 {
                meaning: "a variable's first value that reads the variable itself",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "the value of `{0}` reads `{0}` itself, which has no value yet",
                fix: "Give `{0}` a first value that doesn't need it.",
                explain: "A variable is declared once its first value is worked out, so that value can't read it.",
            }
            F056 {
                meaning: "a word of Laros's own, called as a function, like `effect(() => { … })`",
                severity: Error,
                lint: None,
                count_in_text: false,
                text: "`{0}` isn't a function",
                fix: "{1}",
                explain: "`effect`, `mount`, `after`, `every`, `everyFrame`, `derived` and `ref` are words of the language, and none is a function. An `effect` and a timer have their code in a block: `effect { … }`, `after(500ms) { … }`, `every(5s) { … }`, `everyFrame (Duration step) { … }`. A `mount` declares a value that's made once in the browser, like `mount Chart chart = newChart(canvas)`, and code that runs once and keeps nothing is an `effect` that reads no state. A `derived` value is declared with what it's worked out from, like `derived number total = a + b`, and a `ref` with the type of its element, like `ref dom.HTMLDivElement box`. A function of one of these names that the file declares or imports is the file's own.",
            }
        }
    };
}
