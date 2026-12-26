//! The notes of the F area: files, routes, imports, and name resolution.
//!
//! One link of the chain `note/mod.rs` calls `define_notes!` through: this file's notes are
//! appended to the ones before them and handed to the next macro named.

macro_rules! file_and_name_notes {
    ($next:ident $(, $rest:ident)* ; $($notes:tt)*) => {
        $next! {
            $($rest),* ;
            $($notes)*
            // What has a name already, and where (Language specification → Declarations → Scope,
            // "There's already something called `total`: the variable on line 2.").

            /// Where a variable that can change is made: in a component, a store and the like, `«0»`.
            AtTheTopOfThe => "at the top of the «0»",
            /// The same in a function.
            OnALineAbove => "on a line above",

            /// What `«0»` names (a note below), on line `«1»` of the file.
            OnLine => "«0» on line «1»",
            /// The same in another file, `«1»`.
            InTheFile => "«0» in `«1»`",
            /// A parameter of the declaration or the named function `«0»`.
            TheParameterOf => "the parameter of `«0»`",
            /// A type parameter of the declaration or the nested function `«0»`.
            TheTypeParameterOf => "the type parameter of `«0»`",

            /// A variable of a body, a block, a file or `env`.
            TheVariable => "the variable",
            /// A `ref`.
            TheRef => "the `ref`",
            /// The item of a `for`.
            TheLoopVariable => "the variable of the loop",
            /// A name a pattern binds.
            ThePatternsName => "the name in the pattern",
            /// The name a `@catch` binds.
            TheCaughtName => "the name behind `@catch`",
            /// A parameter of a lambda, a timer or another function with no name.
            TheParameter => "the parameter",
            /// A field of a record, a collection or a case.
            TheField => "the field",
            /// A case of a union.
            TheCase => "the case",
            /// A type parameter of a declaration with no name.
            TheTypeParameter => "the type parameter",
            /// A group of a `tokens` or a `theme` block.
            TheTokenGroup => "the group",
            /// A token of such a group.
            TheToken => "the token",
            /// What an import brings in.
            TheImport => "the import",
            /// A function.
            TheNamedFunction => "the function",
            /// A component.
            TheComponent => "the component",
            /// A page.
            ThePage => "the page",
            /// A layout.
            TheLayout => "the layout",
            /// A store.
            TheStore => "the store",
            /// A record.
            TheRecord => "the record",
            /// A union.
            TheUnion => "the union",
            /// A newtype.
            TheNewtype => "the newtype",
            /// An interface.
            TheInterface => "the interface",
            /// A content collection.
            TheCollection => "the collection",
            /// A tag.
            TheTag => "the tag",
            /// A cookie.
            TheCookie => "the cookie",
            /// A metric.
            TheMetric => "the metric",
            /// A declaration of a kind that names nothing in the file's scope.
            TheDeclaration => "the declaration",

            // What a declaration is.

            /// A value of a body or a block.
            AValue => "a value",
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
            /// A type parameter of a declaration with no name.
            ATypeParameter => "a type parameter",
            /// A case of a union with no name.
            ACase => "a case",
            /// A declaration of a kind that names nothing in the file's scope.
            ADeclaration => "a declaration",

            /// A value that has a name, whether it can change or not, for the name's first letter.
            AVariable => "a variable",

            /// A declaration whose name is missing, by the word that starts it.
            TheKind => "the «0»",

            // Where a default's later name was written, and where its value can be worked out instead
            // (Language specification → Declarations → Scope, rules 6 and 7).

            /// A default reads a parameter.
            AParameter => "a parameter",

            // The file a route's or the project's file is (Language specification → Modules → File
            // kinds, "page.lr is the file of a page, and pages live under routes/.").

            /// `page.lr`.
            PageFile => "a page",
            /// `layout.lr`.
            LayoutFile => "a layout",
            /// `not-found.lr`.
            NotFoundFile => "a not-found page",
            /// `forbidden.lr`.
            ForbiddenFile => "a forbidden page",
            /// `route.server.lr`.
            RouteFile => "a server route",
            /// `tokens.lr`.
            TokensFile => "the file of your tokens",
            /// `app.config.lr`.
            ConfigFile => "the file of your settings",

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
            /// `.lr`.
            LarosFile => "a Laros file",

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
            /// Below those, a name `«0»` that the file does have, and that's near.
            DidYouMeanTheName => "Did you mean `«0»`?",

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
            /// For `require("x")`.
            UseAnImport => "an `import` at the top of the file",
        }
    };
}
