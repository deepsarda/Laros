//! Files and imports. Where a file stands, and what it shares.

messages! {
    F002 {
        Near {
            holes: [found, near],
            text: "There's no file at `«found»`",
            help: ["Did you mean `«near»`?"],
            quick_fix: 0 => "writes `«near»`",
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
        OtherStart {
            holes: [right],
            text: "In Laros, a path from the top folder of your project starts with `~/`",
            help: ["Write `«right»` instead."],
            quick_fix: 0 => "writes `«right»`",
        }
        FromTheSite {
            holes: [found, right],
            text: "The path of an import can't start with `/`",
            help: [
                "If the file is in `static/`, you don't need to import it. Its address is `«found»`, so write that where you use it.",
                "If it's next to your code, write `«right»` instead. `~/` is the top folder of your project.",
            ],
        }
    }
    F003 {
        Path {
            holes: [right],
            text: "The capital letters in this path don't match the name of the file",
            help: ["Write `«right»` instead. Some computers don't care about them, but most servers do, so Laros always goes by the exact name."],
            quick_fix: 0 => "writes `«right»`",
        }
        Database {
            holes: [right],
            text: "The capital letters don't match the name of the file",
            help: ["Write `«right»` instead."],
            quick_fix: 0 => "writes `«right»`",
        }
    }
    F014 {
        Page {
            holes: [file],
            text: "A file called `«file»` only works inside the folder `routes/`",
            help: [
                "To make it a page of your site, move it there. The folder it's in becomes its address: `routes/cart/page.lr` is `/cart`.",
                "If it's something else, give the file another name.",
            ],
        }
        Layout {
            holes: [file],
            text: "A file called `«file»` only works inside the folder `routes/`",
            help: [
                "To put it around your pages, move it there. It wraps every page in its folder, and in the folders inside that one.",
                "If it's something else, give the file another name.",
            ],
        }
        Route {
            holes: [file],
            text: "A file called `«file»` only works inside the folder `routes/`",
            help: [
                "To answer at an address of its own, move it there. The folder it's in becomes that address: `routes/api/orders/route.server.lr` answers at `/api/orders`.",
                "If it's something else, give the file another name.",
            ],
        }
        NotFound {
            holes: [file],
            text: "A file called `«file»` only works inside the folder `routes/`",
            help: [
                "To show it for an address that doesn't exist, move it there. It's for its folder, and for the folders inside that one.",
                "If it's something else, give the file another name.",
            ],
        }
        Forbidden {
            holes: [file],
            text: "A file called `«file»` only works inside the folder `routes/`",
            help: [
                "To show it to people who may not see a page, move it there. It's for its folder, and for the folders inside that one.",
                "If it's something else, give the file another name.",
            ],
        }
    }
    F015 {
        Tokens {
            holes: [file],
            text: "Laros only reads `«file»` in the top folder of your project",
            help: [
                "If it's the one with your colors, sizes and other tokens, move it there.",
                "If it's something else, give the file another name.",
            ],
        }
        Config {
            holes: [file],
            text: "Laros only reads `«file»` in the top folder of your project",
            help: [
                "If it's the one with your settings, move it there.",
                "If it's something else, give the file another name.",
            ],
        }
    }
    F016 {
        holes: [],
        text: "The folder `db/` can't have folders inside it",
        help: [
            "If it's a file for the database, move it directly into `db/`.",
            "If it isn't, move it to another place, for example to `lib/`.",
        ],
    }
    F019 {
        holes: [],
        text: "Everyone could read the code in this file, because all of `static/` is public",
        help: [
            "If it's part of your app, move it to another folder, for example to `lib/`.",
            "If visitors should be able to read it, give it another ending, for example `.txt`.",
        ],
    }
    F020 {
        holes: [found, right, kind],
        text: "Laros doesn't see that this is «kind», because its name is `«found»` and not `«right»`",
        help: ["Call it `«right»`. Capital letters matter in the names of files."],
        quick_fix: 0 => "renames the file",
    }
    F021 {
        holes: [],
        text: "TypeScript files only work from the folder `bindings/`",
        help: [
            "To keep it, move it there, and import it from its new place, for example: `import { slug } from \"~/bindings/slug.ts\"`. Each function that you import needs its types there.",
            "To have it all in Laros, write the code in a file that ends in `.lr`.",
        ],
    }
    F022 {
        holes: [],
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
        LarosFile {
            holes: [right],
            text: "You don't need the ending of a file when you import it",
            help: ["Write `«right»` instead."],
            quick_fix: 0 => "takes the ending off",
        }
        MissingEnding {
            holes: [right],
            text: "A file in `bindings/` needs its ending when you import it",
            help: ["Write `«right»` instead."],
            quick_fix: 0 => "writes the ending",
        }
        WrongEnding {
            holes: [right],
            text: "The file in `bindings/` with this name ends in `.ts`",
            help: ["Write `«right»` instead."],
            quick_fix: 0 => "writes the right ending",
        }
    }
    F062 {
        holes: [package],
        text: "The saved types of `«package»` can't be read",
        help: ["Run `laros add «package»` again, which writes `.laros/npm/«package».json` anew."],
    }
    F028 {
        Near {
            holes: [file, name, near],
            text: "There's nothing called `«name»` in `«file»`",
            help: ["Did you mean `«near»`?"],
            quick_fix: 0 => "writes `«near»`",
        }
        OtherNames {
            holes: [file, name, names],
            text: "There's nothing called `«name»` in `«file»`",
            help: ["These are the names you can use from there: «names»."],
        }
        EmptyFile {
            holes: [file, name],
            text: "There's nothing called `«name»` in `«file»`",
            help: ["Write it there first. The file has nothing yet that you could import."],
        }
        NotExported {
            holes: [file, name],
            text: "`«file»` doesn't export `«name»`",
            help: ["If it's in the file already, put `export` in front of it there. If it isn't, write it there first."],
        }
        NoDefault {
            holes: [file],
            text: "`«file»` has no default export",
            help: ["Write what you need from it in braces, for example: `import { load } from \"~/bindings/store.ts\"`."],
        }
        NoDefaultInPackage {
            holes: [path, name],
            text: "`«path»` has no default export",
            help: ["Write what you need from it in braces, for example: `import { «name» } from \"«path»\"`."],
        }
        OnlyDefault {
            holes: [path, name, local],
            text: "`«path»` has no export called `«name»`, but it has a default one",
            help: ["If that's the one you mean, write it without braces: `import «local» from \"«path»\"`."],
        }
        DefaultAndOthers {
            holes: [path, name, local, names],
            text: "`«path»` has no export called `«name»`, but it has a default one",
            help: [
                "If that's the one you mean, write it without braces: `import «local» from \"«path»\"`.",
                "If it isn't, these are the names you can use from there: «names».",
            ],
        }
    }
    F063 {
        WorkedOut {
            holes: [file, name, found],
            text: "`«name»` uses the type `«found»`, which only TypeScript can work out",
            help: ["Laros only reads types that are written out. Write this one out in `«file»`, each field with its type, for example: `type Draft = { id: string, title: string | null }`."],
        }
        NoType {
            holes: [file, name],
            text: "The types of `«name»` aren't all written out in `«file»`",
            help: [
                "If it's a function, write a type behind each parameter and one behind the parentheses, for example: `function slug(title: string): string { … }`.",
                "If it's a value, write the type behind its name, for example: `const sizes: number[] = [1, 2]`.",
                "If it's a class, write a type behind each field and each method, for example: `tags: string[] = []`. What's `private` needs none.",
            ],
        }
        Broken {
            holes: [file, line],
            text: "Laros can't read `«file»`, because something is wrong in its line «line»",
            help: ["Mend that line first. Your editor shows what it is when you open the file."],
        }
    }
    // `address` is the one of both, like `/blog/[slug]`, and `place` what has it already.
    F064 {
        Page {
            holes: [address, place],
            text: "`«address»` already has a page, in `«place»`",
            help: [
                "If both are the same page, take one of them out.",
                "If they aren't, put one of them in another folder. A folder in parentheses, like `(app)`, isn't part of the address.",
            ],
        }
        // `other` and `own` are two folders in brackets, like `[id]` and `[slug]`.
        PageOfOtherNames {
            holes: [address, place, other, own],
            text: "`«address»` already has a page, in `«place»`",
            help: [
                "If both are the same page, take one of them out.",
                "If they aren't, put one of them in another folder. `«other»` and `«own»` stand for the same part of an address, whatever they're called.",
            ],
        }
        // `file` is `not-found.lr` or `forbidden.lr`.
        InPlaceOfAPage {
            holes: [address, file, place],
            text: "`«address»` already has a `«file»`, in `«place»`",
            help: ["Take one of them out. A folder in parentheses, like `(app)`, isn't part of the address, so both are for the same pages."],
        }
        // `what` is what has the address already: "a file".
        AnythingElse {
            holes: [address, what, place],
            text: "`«address»` already has «what», in `«place»`",
            help: ["Move one of them to another address, or take it out."],
        }
        Function {
            holes: [method, address, other, place],
            text: "`«method» «address»` already goes to `«other»`, in `«place»`",
            help: ["An address has one function for each method. Put this one in another folder, or take one of them out."],
        }
        // `address` is `/_laros` or `/sw.js`.
        Laros {
            holes: [address],
            text: "Laros needs `«address»` for itself, for the pages' own code and data",
            help: ["Give what's here another address."],
        }
    }
    // `folder` is in `[...name]`, and `file` is the path that this file would have beside it.
    F065 {
        holes: [name, folder, file],
        text: "`[...«name»]` takes all the rest of an address, so the folder `«folder»` inside it can't be reached",
        help: [
            "For an address of its own, put `«folder»` beside `[...«name»]`: `«file»`.",
            "If only one part of the address is open, call the folder `[«name»]`, without the dots.",
        ],
    }
    F066 {
        Near {
            holes: [address, near],
            text: "Your app has nothing at `«address»`",
            help: ["Did you mean `«near»`?"],
        }
        // `file` is the path that the page would have.
        Page {
            holes: [address, file],
            text: "Your app has nothing at `«address»`",
            help: ["If the page isn't there yet, make it, for example: `«file»`."],
        }
        File {
            holes: [address, file],
            text: "Your app has nothing at `«address»`",
            help: ["Put the file there: `«file»`."],
        }
        OtherMethod {
            holes: [address, method],
            text: "`«address»` only answers a `«method»`, and a link sends a `GET`",
            help: [
                "If the function changes nothing, write `@get` in front of it instead.",
                "If it does, call it from a button, not from a link.",
            ],
        }
        // `place` is the redirect's.
        Old {
            holes: [address, place, target],
            text: "`«address»` is an old address, which `«place»` redirects",
            help: ["Link to where it leads: `«target»`."],
        }
        // `param` is the page's parameter, which is what the folder is called.
        WrongValue {
            holes: [address, ty, found, param],
            text: "The page at `«address»` takes a `«ty»` there, and this is a `«found»`",
            help: ["Put in what the page calls `«param»`."],
        }
        WrongText {
            holes: [address, ty, text],
            text: "The page at `«address»` takes a `«ty»` there, and `«text»` isn't one",
            help: [],
        }
    }
    F029 {
        Database {
            holes: [name, right],
            text: "You don't import `«name»`, because it's a function of the database",
            help: [
                "To use it in server code, take the import out, and call it as `«right»()?`. The `?` hands on an error of the database.",
                "To use it on a page, call `«right»()?` in a function of your own, in a file that ends in `.server.lr`, and import that function here. If everyone may call it, write `@public expose` in front of it. If only people who are signed in may, write `expose` there, and `requires Viewer` behind its parentheses.",
            ],
        }
        Server {
            holes: [name],
            text: "`«name»` can only be used in its own file so far",
            help: [
                "To call it from a page or a component, write `@public expose` in front of it, for example: `@public expose function void save() { … }`. Then everyone on the internet can call it.",
                "If only some people may call it, write `requires` instead of `@public`, for example: `expose function void save() requires Viewer { … }`. That lets in everyone who's signed in.",
                "To use it only in other server code, write `export` in front of it, for example: `export function void save() { … }`.",
            ],
        }
        Export {
            holes: [name],
            text: "`«name»` can only be used in its own file so far",
            help: ["Write `export` in front of it, for example: `export function void save() { … }`."],
        }
        Value {
            holes: [name],
            text: "`«name»` can't be used in another file, because a file like that one only shares functions and types",
            help: ["Move it to a file of its own, for example `lib/limits.lr`, and import it in both places."],
        }
        ValueOfTheDatabase {
            holes: [name],
            text: "`«name»` can only be used in its own file, because it's a value of a file in `db/`",
            help: [
                "To use your database somewhere else, leave it there, and write a function beside it that does the work, for example: `@reads() function List<Todo> all() { … }`.",
                "If it has nothing to do with your database, move it to a file of its own, for example `lib/limits.lr`, and import it in both places.",
            ],
        }
        // Beside a page, for its test, or in a file of content.
        NoPlaceToShare {
            holes: [name],
            text: "`«name»` can only be used in its own file",
            help: ["Move it to a file of its own, for example `lib/words.lr`, and import it in both places."],
        }
    }
    F031 {
        holes: [file, kind],
        text: "Nothing can be imported from `«file»`, because it's the file of a «kind»",
        help: ["Put what both places need into a file of its own, for example a component in `ui/price.component.lr`, and import it from there."],
    }
    F033 {
        OneName {
            holes: [what],
            text: "A «what» is imported with a single name, without braces",
            help: ["Write it this way, for example: `import hero from \"./hero.png\"`. You choose the name yourself."],
            quick_fix: 0 => "takes the braces out, where there's one name in them",
        }
        Drawing {
            holes: [],
            text: "An SVG is imported with a single name, without braces",
            help: ["Write it this way, for example: `import Logo from \"./logo.svg\"`. The name starts with a capital letter, because it's a component: `<Logo alt=\"Asha's Shop\" />`."],
            quick_fix: 0 => "takes the braces out, where there's one name in them that starts with a capital letter",
        }
    }
    F043 {
        Near {
            holes: [name, near],
            text: "There's no file called `«name».lr` in `db/`",
            help: ["Did you mean `«near»`?"],
            quick_fix: 0 => "writes `«near»`",
        }
        OtherNames {
            holes: [name, names],
            text: "There's no file called `«name».lr` in `db/`",
            help: ["These are the files there: «names»."],
        }
        NoFiles {
            holes: [name],
            text: "There's no file called `«name».lr` in `db/`",
            help: ["Make it, and write your function in there, for example: `@reads() function List<Todo> all() { … }`. A function that changes something has `@writes()` in front instead."],
        }
    }
    F046 {
        Near {
            holes: [name, near],
            text: "There's no environment variable called `«name»`",
            help: ["Did you mean `«near»`?"],
            quick_fix: 0 => "writes `«near»`",
        }
        Unknown {
            holes: [name, line],
            text: "There's no environment variable called `«name»`",
            help: ["List it in the `env` block of `app.config.lr`, with its type, for example: `env { «line» }`."],
        }
    }
    F047 {
        Near {
            holes: [name, near],
            text: "There's no collection called `«name»`",
            help: ["Did you mean `«near»`?"],
            quick_fix: 0 => "writes `«near»`",
        }
        Unknown {
            holes: [name],
            text: "There's no collection called `«name»`",
            help: ["Make one in a file that ends in `.content.lr`, for example `recipes.content.lr`."],
        }
    }
    F048 {
        holes: [name, line],
        text: "`«name»` is set twice",
        help: ["Keep one of them. The first one is on line «line»."],
    }
    F052 {
        Name {
            holes: [right],
            text: "Server code can't write this file's name after `db.`",
            help: ["Call the file `«right»`. A name in code only has letters, digits and `_`."],
            quick_fix: 0 => "renames the file",
        }
        // With a letter that no name has, like the `ö` of `größe.lr`, so there's no nearest one.
        OtherLetters {
            holes: [],
            text: "Server code can't write this file's name after `db.`",
            help: ["Give it a name that only has the letters `a` to `z` and `A` to `Z`, digits and `_`, for example `todos.lr`."],
        }
        Ending {
            holes: [file, right],
            text: "A file in `db/` can't be called `«file»`, because that's the name of another kind of file",
            help: [
                "If it's for the database, call it `«right»`. Everything in `db/` runs on the server anyway.",
                "If it isn't, move it out of `db/`.",
            ],
            quick_fix: 0 => "renames the file",
        }
        WholeName {
            holes: [file],
            text: "A file in `db/` can't be called `«file»`, because that's the name of another kind of file",
            help: [
                "If it's for the database, give it another name, for example the name of the table it reads.",
                "If it isn't, move it out of `db/`.",
            ],
        }
    }
    S035 {
        Messages {
            holes: [word],
            text: "`«word»` isn't in this version of Laros yet",
            help: ["It's planned for a later one. For now, an app has one language, so write its text right into your tags."],
        }
        Component {
            holes: [],
            text: "The type `Component` isn't in this version of Laros yet",
            help: [
                "To take something that's already a tag, like `<Card />`, use the type `Markup`.",
                "To choose between components, write a `match` with a tag for each one, for example: `match (isOpen) { true => <Open />; false => <Closed /> }`.",
            ],
        }
        Type {
            holes: [name],
            text: "`«name»` isn't in this version of Laros yet",
            help: ["Take it out for now. It's planned for a later one."],
        }
    }
    S117 {
        holes: [],
        text: "Every `import` goes at the top of the file",
        help: ["Move this one up, above everything else."],
    }
    S181 {
        holes: [],
        text: "An import can only have one of these: a name, a list in braces, or a `* as`",
        help: ["Write two imports, one for each."],
        quick_fix: 0 => "writes both imports",
    }
    T044 {
        // The parameter `path` of `[...path]`, with another type.
        TakesTheRest {
            holes: [name],
            text: "The folder `[...«name»]` takes all the rest of an address, so `«name»` has to be a `List<string>`",
            help: ["Write `List<string> «name»`. For `/setup/install`, it holds `setup` and `install`."],
        }
        // In a `not-found.lr`. `ty` is the type that's written.
        NotFound {
            holes: [name, ty],
            text: "`«name»` has to be a `string` here, because this page also shows when it's anything but a `«ty»`",
            help: ["Write `string «name»`."],
        }
        Forbidden {
            holes: [name],
            text: "The page in a `forbidden.lr` takes no parameters",
            help: ["Take `«name»` out."],
        }
        // `folder` is one in brackets on the page's path that no parameter takes, without its brackets.
        OtherFolder {
            holes: [name, folder],
            text: "Nothing fills `«name»`, because no folder on the path of this page is called `[«name»]`",
            help: ["Call it `«folder»`, like the folder in brackets.", "Or rename that folder after it."],
        }
        NoFolder {
            holes: [name],
            text: "Nothing fills `«name»`, because no folder on the path of this page is called `[«name»]`",
            help: [
                "To take it from behind the `?` of the address, as in `/search?q=shoes`, write it in the page's body, for example: `url mut string «name» = \"\"`.",
                "To take it from the path, as in `/posts/42`, move this file into a folder called `[«name»]`.",
            ],
        }
    }
}
