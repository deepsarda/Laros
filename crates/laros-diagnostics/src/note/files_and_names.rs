//! The notes of the F area: files, routes, imports, and name resolution.
//!
//! One link of the chain `note/mod.rs` calls `define_notes!` through: this file's notes are
//! appended to the ones before them and handed to the next macro named.

macro_rules! file_and_name_notes {
    ($next:ident $(, $rest:ident)* ; $($notes:tt)*) => {
        $next! {
            $($rest),* ;
            $($notes)*
            // What a name already declared is, after "it's" (Language specification → Declarations →
            // Scope, "`title` is already declared: it's a parameter of `add`.").

            /// A parameter of the declaration or the named function `«0»`.
            ParameterOf => "a parameter of `«0»`",
            /// A parameter of a lambda, a timer or another function with no name.
            ParameterAt => "a parameter declared at «0»",
            /// A field of the record, the collection or the case `«0»`.
            FieldOf => "a field of «0»",
            /// A type parameter of the declaration or the nested function `«0»`.
            TypeParameterOf => "a type parameter of `«0»`",
            /// A case of the union `«0»`.
            CaseOf => "a case of «0»",
            /// What `«0»` names (a note below), declared at the place `«1»`.
            DeclaredAt => "«0» declared at «1»",
            /// A name a pattern binds.
            BoundByPatternAt => "bound by a pattern at «0»",
            /// The name a `@catch` binds.
            BoundByCatchAt => "bound by a @catch at «0»",
            /// A name an import of the path `«0»` brings in, at the place `«1»` of its name.
            ImportedFrom => "imported from \"«0»\" at «1»",

            // What a declaration is, for DeclaredAt.

            /// A value of a body or a block.
            AValue => "a value",
            /// A `ref`.
            ARef => "a ref",
            /// The item of a `for`.
            ALoopVariable => "a loop variable",
            /// A function.
            AFunction => "a function",
            /// A component.
            AComponent => "a component",
            /// A page.
            APage => "a page",
            /// A layout.
            ALayout => "a layout",
            /// A store.
            AStore => "a store",
            /// A record.
            ARecord => "a record",
            /// A union.
            AUnion => "a union",
            /// A newtype.
            ANewtype => "a newtype",
            /// An interface.
            AnInterface => "an interface",
            /// A content collection.
            ACollection => "a collection",
            /// A tag.
            ATag => "a tag",
            /// A cookie.
            ACookie => "a cookie",
            /// A metric.
            AMetric => "a metric",
            /// A constant.
            AConstant => "a constant",
            /// A type parameter of a declaration with no name.
            ATypeParameter => "a type parameter",
            /// A case of a union with no name.
            ACase => "a case",
            /// An entry of the config's `env` block.
            AnEnvEntry => "an env entry",
            /// A declaration of a kind that names nothing in the file's scope.
            ADeclaration => "a declaration",

            /// A declaration whose name is missing, by the word that starts it.
            TheKind => "the «0»",

            // Where a default's later name was written, and where its value can be worked out instead
            // (Language specification → Declarations → Scope, rules 6 and 7).

            /// A default reads a parameter.
            AParameter => "a parameter",
            /// A parameter's value can be worked out in the function's body.
            TheBody => "the body",

            // The file a route's or the project's file is (Language specification → Modules → File
            // kinds, "page.lr is the file of a page, and pages live under routes/.").

            /// `page.lr`.
            PageFile => "a page",
            /// `page.lr`, many.
            PageFiles => "pages",
            /// `layout.lr`.
            LayoutFile => "a layout",
            /// `layout.lr`, many.
            LayoutFiles => "layouts",
            /// `not-found.lr`.
            NotFoundFile => "a not-found page",
            /// `not-found.lr`, many.
            NotFoundFiles => "not-found pages",
            /// `forbidden.lr`.
            ForbiddenFile => "a forbidden page",
            /// `forbidden.lr`, many.
            ForbiddenFiles => "forbidden pages",
            /// `route.server.lr`.
            RouteFile => "a server route",
            /// `route.server.lr`, many.
            RouteFiles => "server routes",
            /// `tokens.lr`.
            TokensFile => "the design tokens",
            /// `app.config.lr`.
            ConfigFile => "the project's config",

            // A kind by its ending, or the extension (Language specification → Modules → File kinds,
            // "db/todos.server.lr ends like a server file.").

            /// `.server.lr`.
            ServerFile => "a server file",
            /// `.client.lr`.
            ClientFile => "a client file",
            /// `.worker.lr`.
            WorkerFile => "a worker file",
            /// `.component.lr`.
            ComponentFile => "a component file",
            /// `.store.lr`.
            StoreFile => "a store file",
            /// `.content.lr`.
            ContentFile => "a content file",
            /// `.test.lr`.
            TestFile => "a test file",
            /// A file directly in `db/`.
            DatabaseFile => "a database file",
            /// A file of no other kind.
            OrdinaryFile => "an ordinary file",
            /// `.lr`.
            LarosFile => "a Laros file",

            // What a file named in another letter case isn't (Language specification → Modules →
            // Imports, "routes/about/Page.lr is named like page.lr in another letter case, so it isn't
            // the page of /about.").

            /// The page at the URL `«0»`.
            PageOf => "the page of «0»",
            /// The layout at the URL `«0»`.
            LayoutOf => "the layout of «0»",
            /// The not-found page at the URL `«0»`.
            NotFoundOf => "the not-found page of «0»",
            /// The forbidden page at the URL `«0»`.
            ForbiddenOf => "the forbidden page of «0»",
            /// The server route at the URL `«0»`.
            RouteOf => "the server route of «0»",
            /// The file of a kind named by its whole name, a note above.
            FileOf => "the file of «0»",

            // What to call a database file whose name isn't one plain name (Language
            // specification → Modules → File kinds).

            /// The plain name nearest to the file's makes it `«0»`.
            RenameItTo => "Rename it to «0»",
            /// A name with a letter no name has, like `größe`.
            RenameWithNameLetters => "Rename it with the letters a to z and A to Z, digits and _, and no digit first",

            // How a file's private declaration could be shared (Language specification → Modules →
            // What a module shares, "Mark it export to share it with other server files, …").

            /// In a server file.
            MarkExportForServerFiles => "Mark it export to share it with other server files",
            /// In a client or a worker file.
            MarkExport => "Mark it export to share it",
            /// A database function, reached as `db.«0».«1»`.
            CallThroughDb => "Call it from server code as db.«0».«1»",
            /// A file that shares nothing of its kind.
            MoveToSharedFile => "Move it to a file that shares it",
            /// One of the ways above, then what the file does share with the importing file, when it
            /// shares something.
            OrImportShared => "«0», or import what the file shares: «1»",

            // Whose name a statement at a file's top level starts with, when it's no package's
            // (Language specification → Declarations → The order of parts, "refresh is your own
            // function, not a package's.").

            /// A function of the file, or an imported one.
            YourOwnFunction => "your own function",
            /// A constant.
            YourOwnConstant => "your own constant",
            /// A store.
            YourOwnStore => "your own store",
            /// A record, a union, a newtype, an interface or a collection.
            YourOwnType => "your own type",
            /// A case of a union the file declares or imports.
            YourOwnCase => "a case of your own union",
            /// A declaration of any other kind.
            YourOwnDeclaration => "your own declaration",
            /// A Laros file imported whole.
            YourOwnModule => "your own file",
            /// An image or another asset.
            YourOwnAsset => "your own asset",
            /// A name from a TypeScript binding file.
            BindingFiles => "a binding file's",
            /// A name in scope with no import.
            StandardLibrarys => "the standard library's",

            // What to do with such a statement.

            /// A call.
            CallItInside => "Call it inside the function or the component that needs it",
            /// An assignment.
            SetItInside => "Set it inside the function or the component that needs it",
            /// An assignment to a name nothing sets.
            RemoveLine => "Remove this line",

            // How a name that a module made from the project doesn't have is mended (Language
            // specification → Modules → Imports, under Where a file is found): the nearest name
            // when one is close enough, "Did you mean all?", and otherwise what else to try.

            /// A type or a tag `«0»` that the file at the import path `«1»` shares.
            ImportItFrom => "Import it: import { «0» } from \"«1»\"",
            /// A type `«0»` that the file at the import path `«1»` shares, where the importing
            /// file has the name already.
            ImportItAs => "Import it under another name: import { «0» as … } from \"«1»\"",
            /// A type the file already imports by name, as `«0»`.
            WriteOwnName => "Write «0»: the file imports it by that name",

            // How a name that's found nowhere is reached in another file of the project, the file `«0»`, which has
            // one. Most have a line of help for each file (Language specification → Declarations → Scope).

            /// It's imported already, as `«1»`.
            CalledHere => "This file imports the one in `«0»` as `«1»`, so write `«1»` here.",
            /// It shares the name `«1»`, and `«2»` is its import path.
            ImportFromFile => "To use the one in `«0»`, import it at the top: `import { «1» } from \"«2»\"`.",
            /// The same, where the importing file has a `«1»` in a body: `«3»` is a free name.
            ImportUnderAnotherName => "To use the one in `«0»`, import it under another name, since this file has a `«1»` of its own: `import { «1» as «3» } from \"«2»\"`. Then write `«3»` here.",
            /// Below that, for the name `«0»` and the import path `«1»`.
            OrRenameYours => "Or rename the other `«0»` in this file, and import it as it is: `import { «0» } from \"«1»\"`.",
            /// A function of the database, which `«1»` reaches from here.
            WriteThroughDb => "To use the one in `«0»`, write `«1»`.",
            /// A function that's private to its file, and that this one can call once it isn't.
            ExportItThere => "To use the one in `«0»`, write `export` in front of it there, and import it here.",
            /// A server file's private function, in code of the browser.
            ExposeToEveryone => "To use the one in `«0»`, write `@public expose` in front of it there, and import it here. Then everyone on the internet can call it.",
            /// Below that, for the function `«0»`.
            ExposeToSome => "If only some people may call it, write `requires` instead of `@public`, for example: `expose function void «0»() requires Viewer { … }`. That lets in everyone who's signed in.",
            /// Below that, with a file it could go to.
            OrMoveOffTheServer => "If it doesn't need the server, move it to a file of its own, for example `«0»`, and import it in both places.",
            /// A function that only server code can call, as `«1»`, in code of the browser.
            CallItOnTheServer => "To use the one in `«0»`, call `«1»` in a function of your own, in a file that ends in `.server.lr`, and import that function here. If everyone may call it, write `@public expose` in front of it. If only people who are signed in may, write `expose` there, and `requires Viewer` behind its parentheses.",
            /// What no other file, or none like this one, can use where it is, with a file it could go to.
            MoveToOwnFile => "To use the one in `«0»`, move it to a file of its own, for example `«1»`, and import it in both places. This file can't use it where it is now.",
            /// The same, in a test's file.
            TestItThere => "To test the one in `«0»`, put the `test` in that file. This file can't use it.",
            /// Its name `«1»` differs in its letters' case alone, and `«2»` is the import path.
            SpelledOtherwise => "The one in `«0»` is called `«1»`. Write it the same way, and import it at the top: `import { «1» } from \"«2»\"`.",
            /// The type that an `impl` is for.
            MoveTheImplTo => "Move the `impl` to `«0»`.",
            /// Below those.
            OneMoreFileHasOne => "1 more file has one.",
            /// Below those, how many.
            MoreFilesHaveOne => "«0» more files have one.",

            // How a type that's found nowhere is mended (Language specification → Declarations →
            // Scope).

            /// Another language's name for a type, which Laros writes `«0»`.
            WriteType => "Write `«0»`.",
            /// The same, where a type in `«0»` is an example: only the reader knows the one
            /// that's meant.
            WriteTypeAsIn => "Write the type it holds, as in `«0»`.",
            /// A type that another language makes out of a record's fields, like `Partial<T>`.
            DeclareRecordWithItsFields => "Declare a record with the fields it has.",
            /// `DeclareRecordWithItsFields`, in a file that may have no types of its own, like
            /// `app.config.lr`.
            DeclareRecordInAnotherFile => "In another file, declare a record with the fields it has, and import it.",
            /// Another language's type of any value, like `any`, in a declaration that has another
            /// mistake too: `«0»` is one with neither.
            NoTypeForAnyValueBefore => "Laros has no type for any value, so write the type it holds before the name, like `«0»`.",
            /// The type `«0»`, or what's declared with it, where a `…` in it stands for the
            /// JavaScript global `«1»`: what a use of that one is told is `«2»`.
            WriteAndUse => "Write `«0»`, and for `«1»` use «2».",
            /// The same, for one that nothing replaces.
            WriteWithNothingFor => "Write `«0»`, without `«1»`: Laros has none, and needs nothing in its place.",
            /// The type `«0»`, or what's declared with it, where a `…` in it stands for a type of
            /// React's whose name doesn't tell which one of Laros's is meant, like
            /// `React.CSSProperties`.
            WriteWithNoneOfReact => "Write `«0»`, with the type it holds: Laros has none of React's types.",

            // What to write as an import's path, when it's empty.

            /// An import of names.
            WriteImportPath => "Write the path of a file, as in \"./card\", or a package's name, as in \"chart.js\"",
            /// An import with no names, `import ""`.
            WriteStylesheetPath => "Write the path of a package's stylesheet, as in \"leaflet/dist/leaflet.css\"",

            // What replaces a JavaScript global (API reference → 3.10 JavaScript globals and what
            // replaces them). Each is code to write, printed in backquotes.

            /// For `Array`.
            UseListOrSet => "`List.range` or `Set.from`, and `is` to test a type",
            /// For `Date`.
            UseTime => "`time.now()` and the date types",
            /// For `Error`.
            UseResult => "`Result`, `?` and `panic`",
            /// For `Intl`.
            UseFormat => "`format.…`, `text.compare` or `text.graphemes`",
            /// For `JSON`.
            UseJson => "`json.parse<T>` and `json.stringify`",
            /// For `Math`.
            UseMath => "`math.…`, and `random.number()` for a random number",
            /// For `Number`.
            UseNumberAndMath => "`number.parse(text)` and `math.…`",
            /// For `Object`.
            UseMapOrWith => "a map's `keys`, `entries` and `values`, `Map.from`, or a record's `.with(…)`",
            /// For `Promise`.
            UseAsync => "line order in server code, browser functions and worker functions, and an `Async` in components",
            /// For `TextDecoder`.
            UseStringFrom => "`string.from(bytes)`",
            /// For `TextEncoder`.
            UseBytesFrom => "`Bytes.from(text)`",
            /// For `URL`.
            UseUrl => "`Url`",
            /// For `URLSearchParams`.
            UseUrlQuery => "`url.query` and `url.withQuery(…)`",
            /// For `RegExp`, a value or a type.
            UseRegex => "`regex(\"…\")`, with its pattern written out as a string, and its type `Regex`",
            /// For `atob`.
            UseBytesFromBase64 => "`Bytes.fromBase64`",
            /// For `btoa`.
            UseToBase64 => "`bytes.toBase64()`",
            /// For `console`.
            UseLog => "`log.…`",
            /// For `decodeURIComponent`.
            UseUrlDecode => "`Url.decode`",
            /// For `encodeURIComponent`.
            UseUrlEncode => "`Url.encode`",
            /// For `document`.
            UseDomDocument => "`dom.document`",
            /// For `window`.
            UseDomWindow => "`dom.window`",
            /// For `navigator`.
            UseDomNavigator => "`dom.navigator`",
            /// For `fetch`.
            UseHttp => "`http` on a server, or `http.browser` in the browser",
            /// For `isFinite`.
            UseIsFinite => "`math.isFinite`",
            /// For `isNaN`.
            UseIsNaN => "`math.isNaN`",
            /// For `localStorage` and `sessionStorage`.
            UseLocalMut => "a `local mut` field",
            /// For `parseInt` and `parseFloat`.
            UseNumberParse => "`number.parse(text)`, or `Money.of(text, currency)` for an amount of money",
            /// For `performance`.
            UseElapsed => "`time.elapsed()`",
            /// For `requestAnimationFrame`.
            UseEveryFrame => "`everyFrame (Duration step) { ... }` to run code on every frame",
            /// For `setInterval`.
            UseEvery => "`every(...) { ... }` to run code again and again",
            /// For `setTimeout`.
            UseAfter => "`after(500ms) { ... }` to run code once, or `every(...)` to repeat",

            // What replaces one member of a JavaScript global, where the table names it apart.

            /// For `Math.floor` and the rest of `Math`, but `round` and `random`: `math.«0»`.
            UseMathMember => "`math.«0»`",
            /// For `Math.round`.
            UseMathRound => "`math.round(x)`, with `rounding: Nearest` for a tie away from zero",
            /// For `Math.random`.
            UseRandom => "`random.number()`, `random.whole` or `random.pick`",
            /// For `Number.isInteger`.
            UseIsWhole => "`math.isWhole`",
            /// For `Number.MAX_SAFE_INTEGER`.
            UseMaxSafeWhole => "`math.maxSafeWhole`",
            /// For `Date.now`.
            UseTimeNow => "`time.now()`",
            /// For `JSON.parse`.
            UseJsonParse => "`json.parse<T>`",
            /// For `JSON.stringify`.
            UseJsonStringify => "`json.stringify`",
            /// For `Intl.Collator`.
            UseTextCompare => "`text.compare(a, b)`",
            /// For `Intl.Segmenter`.
            UseTextGraphemes => "`text.graphemes(s)`",
            /// For `Intl.DateTimeFormat`, `Intl.NumberFormat` and the rest of `Intl`'s formats.
            UseFormatMember => "`format.…`",

            // What Laros has for a name of React's or of another language's (the second table of
            // the same chapter).

            /// For `useState`.
            UseMut => "`mut number count = 0` for a value that changes",
            /// For `useEffect` and `useLayoutEffect`.
            UseEffectOrMount => "`effect { … }`, or `mount` for what's made once",
            /// For `useMemo`.
            UseDerived => "a `derived` value",
            /// For `useRef`.
            UseRefOrMut => "`ref` for an element, or `mut` for a value",
            /// For `useCallback`.
            UseTheFunction => "the function by itself",
            /// For `useContext` and `createContext`.
            UseAStore => "a `store`",
            /// For `print`, `println` and `printf`.
            UseLogInfo => "`log.info(\"…\")`",
            /// For `<Fragment>`.
            UseWhatIsInside => "what's inside it by itself: markup holds any number of children side by side",
            /// For `require("x")`.
            UseAnImport => "an `import` at the top of the file",
        }
    };
}
