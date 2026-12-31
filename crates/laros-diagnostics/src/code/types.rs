//! The code table's T rows — Types, signatures, and declarations.
//!
//! One link of the chain `code/mod.rs` calls `define_codes!` through: this file's rows are
//! appended to the rows before them, in table order, and handed to the next macro named.

macro_rules! type_codes {
    ($next:ident $(, $rest:ident)* ; $($rows:tt)*) => {
        $next! {
            $($rest),* ;
            $($rows)*
            T001 {
                meaning: "type given the wrong number of type arguments",
                severity: Error,
                explain: "A generic type takes the number of type arguments listed in its declaration, like `List<string>` or `Map<string, number>`. A plain type or a type parameter takes none.",
            }
            T002 {
                meaning: "declaration that isn't a type used where a type goes",
                severity: Error,
                explain: "Only a `record`, `union`, `newtype`, `collection`, type parameter, or built-in type can be written where a type is expected. Functions, components, constants, and other values cannot.",
            }
            T003 {
                meaning: "constraint or `impl` names something that isn't a usable interface",
                severity: Error,
                explain: "A `where` constraint and the interface of `impl Interface for Type` must name an interface. `Live<T>` is built in and cannot be written as a constraint or implemented by hand.",
            }
            T004 {
                meaning: "type implements the same interface more than once",
                severity: Error,
                explain: "A type can have only one `impl` block for a given interface, in the file that declares the type. Put all of that interface's functions in that one block.",
            }
            T005 {
                meaning: "`impl` block written for a declaration that cannot have methods",
                severity: Error,
                explain: "Only a `record`, a `union`, or a `newtype` can have an `impl` block. Functions, components, interfaces, and other declarations cannot.",
            }
            T006 {
                meaning: "method shares its name with a field, another method, or a built-in member",
                severity: Error,
                explain: "Each member name on a type can be used only once. A method cannot share its name with a field of its record, another method in any `impl` of the type, or a built-in member such as `with` or `value`.",
            }
            T007 {
                meaning: "parameter with a default written before a parameter without one",
                severity: Error,
                explain: "Required parameters come before optional parameters with defaults so callers can pass required values first by position and optional ones by name.",
            }
            T008 {
                meaning: "recursive type has no finite value",
                severity: Error,
                explain: "A `record`, `union`, or `newtype` must be able to hold a finite value. Make a recursive field nullable (`Category? parent`), hold it in a collection (`List<Category> children`), or give the union a base case that does not hold itself.",
            }
            T009 {
                meaning: "`impl` block is missing a function listed by its interface",
                severity: Error,
                explain: "An `impl Interface for Type` block must define every function the interface lists, with the same parameter and return types once `Self` is replaced by the type, and nothing else.",
            }
            T010 {
                meaning: "value of one type used where another is expected",
                severity: Error,
                explain: "Every expression must fit the type expected at its place. Laros never converts between unrelated types, never widens a union inside a function type or package type argument, and never invents a union for mixed list or branch items.",
            }
            T011 {
                meaning: "operator given operands of the wrong type",
                severity: Error,
                explain: "Each operator accepts specific types: arithmetic takes numbers, conditions and logical operators take `boolean`, and text interpolation `@{ }` takes a `string`, a `number`, or a newtype of one.",
            }
            T012 {
                meaning: "invalid `is` test or pattern",
                severity: Error,
                explain: "`is` tests a nullable value against its inner type, a union against one of its member types or new cases, or a package class handle against a class it can be. It never tests a value against another value. A pattern of a `match` names a case of the matched union itself, or a type that is a member of it.",
            }
            T013 {
                meaning: "generic call type argument or constraint failed",
                severity: Error,
                explain: "Generic calls work out their type arguments from the arguments and the expected type. When a type parameter cannot be worked out, write it in `< >`. Each inferred type must also satisfy the function's `where` constraints.",
            }
            T014 {
                meaning: "member not found, nullable receiver, or foreign member name",
                severity: Error,
                explain: "Check the spelling of the field or method. On a nullable value use `?.` or check for `null` first. Some names from other languages have a different Laros name, such as `append` instead of `push`.",
            }
            T015 {
                meaning: "invalid call or argument list",
                severity: Error,
                explain: "Pass arguments matching the callee's parameter count, names, and types. Build records and maps with `{ }` rather than `( )`, and pass only a local or exposed server function to `action()` or `formFor()`.",
            }
            T016 {
                meaning: "invalid assignment or narrowing ended before use",
                severity: Error,
                explain: "Only `mut` variables can be reassigned. Records are values, so update fields with `.with(...)`. A narrowing on a `mut` variable ends at a loop that assigns it, and a narrowing on reactive state ends inside handlers or timers.",
            }
            T017 {
                meaning: "unused value, dropped `Result`, or missing return value",
                severity: Error,
                explain: "A `Result` must be handled with `?` or `match`. A function that declares a return type must return a value on every path, and a `void` function cannot return a value.",
            }
            T018 {
                meaning: "control-flow keyword or `await` used in the wrong place",
                severity: Error,
                explain: "`break` and `continue` belong inside loops. `await` takes an `Async`, whose value isn't there yet. `raise`, `notFound` and `redirect` belong only in components, pages, and layouts, and a handler goes somewhere with `navigate`. A `raise` on its own passes on the failure of the `Failed` arm around it. `Async.settled`, and `Async.all` over a list, belong only where calls are waited for, and no `send` belongs in them. `http` belongs in server code, and the browser has `http.browser`.",
            }
            T019 {
                meaning: "invalid use of postfix `?`",
                severity: Error,
                explain: "Postfix `?` passes on failures from a `Result` or a call that can fail. It does not unwrap nullable values (use `.orError(...)` or `.orBug(...)`), and cannot be applied to a field read. It ends its chain, so write `(getUser(id)?).name` to go on. `?.` never passes an error on: like `??`, it's only for a value that may be `null`.",
            }
            T020 {
                meaning: "invalid `for` loop collection or element type",
                severity: Error,
                explain: "`for` loops over `List`, `Set`, `Stream`, or a `Map` view (`.entries`, `.keys`, `.values`), with an element type matching what the collection holds.",
            }
            T021 {
                meaning: "invalid `setup` statement value",
                severity: Error,
                explain: "A top-level `setup` statement configures a library before the app starts and must be an assignment or a void/ignored call.",
            }
            T022 {
                meaning: "`None` or `True` written where Laros uses `null` or `true`",
                severity: Error,
                explain: "Laros uses `null` for a missing value and lowercase `true` and `false` for booleans.",
            }
            T023 {
                meaning: "invalid component prop",
                severity: Error,
                explain: "Every attribute on a component tag must match one of its declared props, and every required prop without a default must be provided. A `<slot footer>` between the tags fills the prop `footer`, and a prop is filled only once.",
            }
            T024 {
                meaning: "invalid indexing with `[ ]`",
                severity: Error,
                explain: "A list is read by a position, like `names[0]`, and a map by a key, like `ages[\"Meera\"]`. Both give `null` where there's nothing. Setting an entry of a map adds it if it isn't there yet. So `ages[name] += 1` has nothing to start with, and you say what that is: `ages[name] = (ages[name] ?? 0) + 1`.",
            }
            T025 {
                meaning: "arms of a `match` that don't fit its value or each other",
                severity: Error,
                explain: "The arms of a `match` have to take every value: each case of a union, `null`, `true` and `false`, and any other number or text. An arm that only gets what an arm above it takes already can never match. Where one arm names a case of a union, the others need a name too, so that `_` doesn't catch a case that's added later. The names that two cases joined with `|` make have to have the same types, since the arm runs for either case.",
            }
            T026 {
                meaning: "value that an attribute can't take",
                severity: Error,
                explain: "An HTML attribute's kind says what it takes: one like `disabled` a `boolean`, an address like `href` a `Link`, `src` also an imported file or an `Upload`, and any other a text or a number. `null` leaves each of them out. An event like `on:click` takes a function, which runs when it happens.",
            }
            T027 {
                meaning: "`field` that doesn't fit its control or its variable",
                severity: Error,
                explain: "`field` keeps an `<input>`, a `<select>` or a `<textarea>` and a variable in step, so it needs a variable that it can change, of the type that the control gives: a `string` for a box of text, a `boolean` for a checkbox, a `PlainDate?` for a date, a `Set` for several choices. A `Password` goes only with an input that hides it, or with one for a one-time code.",
            }
            T028 {
                meaning: "value or tag that markup doesn't show",
                severity: Error,
                explain: "`@{ }` shows a text, a number, a list of either, and markup. Anything else has to become one of them first: a date with a function of `format`, a `boolean` or a union with an `if` or a `match`. What may be `null` needs a test or a `??` first, so nobody forgets the case where it's missing. On a line of its own in markup, only a text and markup are shown. A function gives only its last value, so nothing shows a tag above it.",
            }
            T029 {
                meaning: "element or event that a browser doesn't have, or that markup can't hold",
                severity: Error,
                explain: "A lowercase tag is an element of HTML, SVG or MathML, or one that a script defines, whose name has a `-` in it. A tag with a capital letter is a component written in Laros. One out of a package, like a component of React or Vue, doesn't run there. A `<script>`, a `<style>` and a stylesheet `<link>` don't go in markup: code goes in a `mount`, an `effect` or a handler, and styles in a `style` block or an import.",
            }
            T031 {
                meaning: "exposed function or raw route that doesn't say who may call it, says two things about it, or takes a `Request`",
                severity: Error,
                explain: "Anyone on the internet can send a request to an exposed function or a raw route, not only your own pages. So its first line says who may call it: `@public` means everyone, and `requires Viewer` means only people who are signed in. Without either it's an error, so nothing is ever open to everyone because somebody forgot a word. Both together don't work, because `requires` can turn somebody away. And an exposed function takes only what a page can pass to it, so the `Request` itself goes to a provider or a raw route.",
            }
            T032 {
                meaning: "constant that reads what can change, like `number doubled = count * 2`",
                severity: Error,
                explain: "The body of a component, a page, a layout or a store runs once, when it appears. A plain declaration in it is worked out then, and never again. So it can't read state, a `derived`, a `source`, a prop, or a value of a store or a form: they change, and it would still have the old value. With `derived` in front, it's worked out again each time. A lambda may read them, since it runs later and sees what's there then. The first value of a `url mut` stands for an address without the parameter, so it never changes either.",
            }
            T033 {
                meaning: "`uses` that doesn't fit what it names, a value read without its clause, or an `@identity` function that can't do its job",
                severity: Error,
                explain: "A store and a provided value, like `Viewer`, are read by the name of their type, and only where a clause names them: `uses Theme`. So the first line of a function or a component shows what it depends on. A `?` says that there may be no value: `uses Viewer?` where nobody may be signed in. A page, a layout and a component never read who is signed in. They call a server function for it, so nothing about a person gets into a page that others see too. The function with `@identity` says who is signed in: it gets the session's data, and gives `null` or a `Denial` where nobody is.",
            }
            T034 {
                meaning: "two members of a type that can't be told apart",
                severity: Error,
                explain: "Every value goes into exactly one case of a union, and every field and member has one name outside the code: in JSON, in stored data and in what other programs send you. So no value may fit two members, and no two of them may have the same name there. A name that's taken gets another one with `@named`, for example: `@named(\"Staff\") type Employee`.",
            }
            T035 {
                meaning: "function that touches data without saying whether it reads or writes",
                severity: Error,
                explain: "`@reads(…)` or `@writes(…)` in front of a function says whether it only fetches data or may change something, and Laros goes by it: a read may be tried again, and a save refreshes what's on the page. Every function in `db/` has one of them, and so does a function that calls another service, as with `http.get` or `push.send`. Never both: one that does both is a write. A function that only calls such functions has neither: it reads and writes what they do.",
            }
            T036 {
                meaning: "name of a function where only a call of it works",
                severity: Error,
                explain: "The function that you give to `action` or `formFor` belongs to that action or form, which keeps track of each run. So nothing else calls it. An exposed function is no value either: who may call it, what it reads and how it can fail are read at each call, and a variable would hide them.",
            }
            T037 {
                meaning: "`session` without an end, or a `source` that's more than one call",
                severity: Error,
                explain: "A session says how long it lives: `@maxAge(30d, renew: 1d) session SessionData`. A `source` starts with one call of the `sources` module, and may pick one field of it: `source number width = sources.windowSize().width`. What you make of that value goes into a `derived`.",
            }
            T038 {
                meaning: "value whose type isn't known yet where Laros needs it",
                severity: Error,
                explain: "Inside a function with a type parameter, a `T` can be anything, even a `Pii<string>`. A few steps depend on what it really is: `log` hides personal data, and what a browser sends or what's read back is checked against its type. Do those where the function is called, since `T` is a real type there.",
            }
            T039 {
                meaning: "address in quotes that leads nowhere, or that has personal data in it",
                severity: Error,
                explain: "An address in quotes begins with a `/` for a page of your app, with a `#` or a `?` for a place on the same page, or with a scheme like `https:` or `mailto:` for anything else. One like `about` would lead somewhere else from each page, and one with `javascript:` would run code. Personal data doesn't belong in an address either, since links are shared, and end up in the logs of other sites.",
            }
            T040 {
                meaning: "text that isn't the value it should be",
                severity: Error,
                explain: "Some types have values that you write as a text, like a date, a `Duration` or a `TimeZone`. Laros reads such a text when it builds your app, so a mistake in it is an error here and not while your app runs. `PlainDate due = \"2026-13-03\"` has a month that doesn't exist, and `Duration wait = \"30 seconds\"` isn't written as a `Duration` is. A date is written `2026-10-03`, a time `09:30`, and a length of time `30s`. The pattern of a `regex` is read in the same way, as JavaScript reads one: `regex(\"^[a-z\")` has a `[` that's never closed.",
            }
            T041 {
                meaning: "new amount in a currency that isn't used any more",
                severity: Warning,
                lint: "withdrawnCurrency",
                explain: "Some currencies were replaced, like Bulgaria's lev by the euro in 2026. Laros still knows them, so that old amounts can be read, added up and shown. `Money(500, Bgn)` makes a new one, which is hardly ever what you want. If it is, say why with `@allow(withdrawnCurrency, \"your reason\")`.",
            }
            T042 {
                meaning: "value that can't be written as JSON or as text, where it has to be",
                severity: Error,
                explain: "`json.stringify`, a cookie, the session, a `local` field, the body of a request and a line of the log write a value as JSON. What an exposed function takes and gives travels as JSON too, and `json.parse`, `req.json` and `http.get` read it. JSON holds data, so a function, markup, a `Regex`, a `Password`, an `Upload` or a value that changes by itself, like an `Async`, can't be written, and neither can a record with one of them in it. What a page, a `url` field or a `@get` takes from its address goes further, and so do a tag's parameter and a field of a form: the value is one text there, like `?sort=Newest`. A `string`, a `number`, a `boolean`, a date, a `Link`, a newtype of those and a union whose cases hold nothing can be one, and a record can't. A form also takes a `Password` and an `Upload`, and so does an exposed function. The log takes a `Password`, and prints `[password]`.",
            }
            T043 {
                meaning: "`Password` that a component or a store would keep",
                severity: Error,
                explain: "What a visitor types as a secret lives only where it's dropped soon: in a form until it's sent, in a function while it runs, or in a `derived`, which is worked out from the form each time. State, a constant directly in the body of a component, and every field of a store stay for as long as the component or the store is there, so none of them can hold a `Password`, and neither can a record or a list with one in it. A generic component keeps whatever its type parameter stands for, so there the mistake is at the tag. Bind the input to a field of a form, as in `<input type=\"password\" field=@{form.password} />`, and send the form.",
            }
            T044 {
                meaning: "parameter that a page can't take: no folder on its path fills it, or its type doesn't fit what the folder gives",
                severity: Error,
                explain: "A page gets its parameters from its address. The page in `routes/blog/[slug]/page.lr` can take a `slug`, because that's the name of a folder in brackets, and it can leave it out. A folder like `[...path]` takes all the rest of the address, so its parameter is a `List<string>`. A `not-found.lr` also shows for a text that the page beside it can't read, like the `abc` of `/invoices/abc`, so its parameters are all `string`s, and a `forbidden.lr` takes none. Nothing else can fill a parameter. What stands behind the `?` of an address, like the `q` in `/search?q=shoes`, is a `url` variable in the page's body.",
            }
            T045 {
                meaning: "type that's made of too many others",
                severity: Error,
                explain: "A type can pass its type parameter on twice, like the `T` in `record Node<T> { List<Node<Two<T, T>>> children }`. Then a child's type has twice as many parts, a grandchild's has four times as many, and after 13 steps it's over 10,000. Laros stops there. Pass the type parameter on once, or use a type without one.",
            }
            T046 {
                meaning: "second one of what an app may have only once: a `session`, an `@identity`, a provider of one type, or a tag of one name",
                severity: Error,
                explain: "An app has one `session`, one function with `@identity` that says who is signed in, one provider for each type, and one tag of each name. Every file that names a `Viewer` means the same one, and a save that writes the tag `Todos` refreshes everything that reads `Todos`, wherever it is. With two of them, nothing would say which one counts. It often happens when a file is copied: take one of the two out.",
            }
            T047 {
                meaning: "`$1` or `$<name>` in a text that a replacement puts in as it's written",
                severity: Warning,
                lint: "groupReferenceInText",
                explain: "In JavaScript, `$1` in the text of a replacement puts in what the first group of the pattern found. In Laros the text is put in as it's written. To use what was found, pass a function that gets the match: `text.replaceAll(pattern, with: (RegexMatch m) => m.groups[0] ?? \"\")`. If you mean the `$1` itself, say so with `@allow(groupReferenceInText, \"your reason\")`.",
            }
        }
    };
}
