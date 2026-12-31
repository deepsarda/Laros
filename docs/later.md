# Left for later

Small things in the compiler that were left alone on purpose. None of them refuses correct Laros, crashes or loses text. A line is taken up when a person really runs into it, or when its file is touched anyway, as a row in a table where one is enough; it's no reason for a review.

Agreed mistakes that don't have their message yet are listed in the [implementation plan](./implementation-plan.md#status), and only there.

## Messages and quick fixes

- `test.only(…)`, `test.skip(…)` and `it.each(…)` ask "Did you mean `text`?" or `t`. Better: say what a test looks like.
- `it("adds") {` and `describe("sum") {` at the top of a file are told to start with `function`. Better: `test "adds" { … }`.
- `TimeSpan.FromSeconds(seconds)` with a variable gets the advice for a number, like `5s`. Better: `seconds * 1s`.
- `return Self {` in an `impl`, with its value on the lines below, also says that a value is missing after `return`. `{ ..self }` there only says that `.` doesn't fit.
- `>= 90 => "A"` with the next arm below and no comma gets a second error, at the next `=>`.
- `Square when s.big => …` says that there should be an arrow after `when`. Better: put an `if` behind the arrow.
- `get label() { … }` in a record is taken for a field that holds a function. Better: write it in an `impl`.
- `@validate function …` inside a record says that `function` doesn't fit. Better: write it in an `impl` below.
- Blazor: `@bind="name"` is told about `on:` (better: `field=@{name}`), `[Authorize]` that it stands outside any function, and `@code { … }` that there's no such attribute.
- `<DataTable<Fruit> rows=@{…} />`, types on a tag as in TSX, says that the tag is never closed. Better: a message of its own where `<Type>` follows a tag's name.
- `record Column<T> { function string text(T row) }` is told to write the function below the record. A field was meant: `(T) => string text`. Say that when no `{ … }` follows.
- "Did you mean" can name a type of another kind: `Size2D` gets `Size`.
- With a `record Slow` of your own in the file, an arm `Slow x => …` on a union that has a case `Slow` says that `Slow` isn't a case of it.
- `http.post(url, order, form: { … })` has no error, though `form:` can't go with a body.
- A package's `"Free" | "Paid"` held as a union of yours with a `@named` case in it isn't compared when you compile. A text that's no case is found when it arrives.
- A `component Card` beside a package's `"card"`: the bare case `Card` is taken for the component, and the error only says that a `Card` doesn't fit. A union of your own is the same.
- A `for` over a TypeScript object that only has `[index: number]`, and `[0]` on one that only has `[Symbol.iterator]`, have no error.
- A TypeScript setter that takes another type than its getter is checked against the getter's: `el.style = "color: red"` is an error, and `el.style.cssText = …` works.
- `@for … { } else { }`, `mock f = () => …`, `mock db.x.sent => ()` and `assert a == b, "text"` get errors that only help halfway.
- `@writes(psh)` and `@writes(Push)` don't offer `push`.
- `@writes(resend())` says that there's no tag called `resend`, although the config lists that service.
- With an empty `destinations { }` in the config, `@writes(stripe)` gets no error.
- `quick: 120ms line<!-- c -->: 1.5` with the comma forgotten covers both words and doesn't ask for the comma.
- `if (a) = b {` asks for parentheses around the test first, and only then says what's wrong with `=`.
- `redirect(/users/new)`, a path without quotes, reads as a pattern between slashes.
- `Instant start = time.now()` with `Instant time = start` below it says to move that line up, which only leads to the next error. The same happens with two parameters.

## Type checking (phase 2)

- After `const re = /a/`, `re.test(…)` must not be reported as well: a pattern between slashes is a string in the tree, so give it an unknown type (about 6 lines).
- A record with a refused `mut` or `readonly` in front of a field has `has_lost_part` set, so a misspelled field of it is reported only once the word is gone. That's fine.
- `[]string hosts` in `env` still gets a second error at `env.hosts`, because the lookup only has the names.
- A parameter list that an open string cuts short has no mark that something is lost.
- `{/* a note */}` in a component's body: the error is about the comment. Once it's mended, an empty `{ }` is left, a map shown as markup.
- `if (user == null) { user = load(); return }` inside a loop ends what the test says about `user` behind the loop too, though that path never gets there. Put the value into a constant.
- `pair(firstOr([], null), scores)`, a generic call as an argument whose own type is open, asks for a type argument, though the other argument would say it.
- Two values without a type of their own in one place, like `if (a) [] else []`, have one error for each.
- In a table, a lone `<` in the text has two errors.
- `<hr>` in an `<option>` whose `<select>` is in another component isn't found by the check of the HTML, and neither is a plain text for a prop of the type `Markup`.
- A record's own type parameter as a map's key, `record Index<K, V> { Map<K, V> entries }`, isn't checked where the record is used, so a function could be the key. The design doesn't say it either.
- An attribute that HTML doesn't have, like `scr` or `aria-lable`, has no error, because the design has no rule about it. Only an element has one.
- No error yet, and rare: a parameter of a `forbidden.lr` or of a function with `@schedule`, a `number` as the parameter of a `not-found.lr`, `after(1s)` in server code, a `mock` of a plain function.
- No error yet in the config and `env`, and rare: `@masked public`, two names for one variable, two destinations with one address, `Static()`.
- `{ self: 1 }` and `{ notFound: 1 }` get the error of `self` and of `notFound`, and not the one about a name in braces. `Card("x")` for `<Card title="x" />` only says that a `Card` can't be called.
- `@{log.info("x")}` says that `@{ }` can't show a `void`, and then asks for a part of it that's a text. Better: put the call on a line of its own.
- `Form<…> form = formFor(send, start: { post: post })` in a component, where `post` is a prop, has no error, though the form goes on with the first `post`. The design's table for `start:` names constants, route parameters and `url` fields, and says nothing about a prop. With `start: () => { post: post }` each start reads it again.
- `boolean loading = posts is Pending` has no error where `posts` is a constant, as in `Async<List<Post>> posts = listPosts()`, though `loading` never changes. Where `posts` is a `derived`, it has one.
- `Async<List<Note>> notes = Async.all(ids, (string id) => getNote(id, query))` in a component, where `query` is a prop, has no error, though it's asked for once. What a lambda reads counts only where the library's function gives plain data, and `Async.all` gives an `Async`.
- A value of a package that nobody knows the shape of (a `JsValue`): `value == null` on it, `.map((Doctor d) => …)` on a list of them, and `users.items?.name` say too little about how to give it a type.
- A `number` read into a `Money<Inr>` from a database, or anything into an `Owned<UserId>`, only says that the two don't fit. The two errors that the design prints for them (chapter 7.3, "A database call's value, when you compile") come with the types of the binding files, and so do the words "in bindings/db.ts" and the lint `unreadField`.
- A `Result` written into markup only says that `@{ }` can't show it, and not that it needs a `?` or a `match` first.
- `Pii<string> | Markup`, a union of a private text and markup: a plain text fits both, and gets the first.
- Two answers about private data that don't match: `names.has(email)` is a `Pii<boolean>`, and `names.any((string n) => n == email)` a plain `boolean`. And `users.appended(people[0] ?? User { … })` is refused, though both parts would fit.
- `string one = users[0]?.email` says only that it's a `Pii<string>?`. The two steps, `?.reveal("…")` and `?? ""`, come one after the other.
- `names.append(email)` advises to keep the `Pii`, and doesn't say that it's the list's type that changes. The same for a lambda of `replaceAll` and for `compare` in an `impl Comparable`.
- "It goes at the top of the component" (`S208`) says "component" on a page and in a layout, too.
- "Format the value into a `string` first" (`T011`) says little for a `boolean` or a record in a text.
- `<Day date="2026-@{month}-01" />` says that a value in quotes is always text, which isn't so for a date.
- `@{""}` in markup has an error with nothing between its backticks.
- `rowKey` of a `<VirtualList>` may give a record, though only a type with a text form can be a key.
- `on:click=@{if (open) save else add}` only says "Expected `() => void`" at `add`.
- `people.map(json.stringify)`, without calling it, loses the label of personal data. `people.map((Person p) => json.stringify(p))` keeps it.
- `f.input` isn't known where the status was put into a variable first.
- `json.stringify([])`, `(null)` and `({})` ask for a type in `< >`, though the text would be the same for each.
- No error yet where a value that has to be written out comes from a variable: the reason of `reveal`, the time of `.poll` and `.debounce`, the number of `.keepLast`.
- `[password]` given to a package, and `redirect(email)`, have the plain "Expected … and this is a …", and not the help of a `Password` or a label alone.
- `Account.User(user)`, where `User` is a member that's a type, says that `User` takes 0 arguments, and `Account a = Account.User` has no error. Better: write `Account(user)`.
- `boolean done = False` only says that this is a `False`, though `True` says to write `true`.
- `Tree(5)`, the name of a union with type parameters that nothing around it says, isn't checked: the value would have to say them.
- `session.start(…)` in a project without a `session` has no error, and a misspelled `session.clr()` doesn't suggest `clear`.
- A table for `text.csv` that's written right in the call and has personal data in one of its rows gets the error about a list with two types. Once the list has a name and a type, it's right.
- A `RequestError` in what an exposed function takes, gives or reports has no error, though the design says that a failure never travels inside a value.
- `return Ok(1)` in a function that gives a `Result<void, E>` says to pass a value of type `void`. Better: write `Ok()`.
- An import of a `.txt` file has no error of its own, and its name stays without a type.
- `ref=@{box}` where the prop or the variable has a `?` that it doesn't need says nothing about the `?`.
- `admin()?`, a call of a provider with a `?`, advises `.mapError`. Better: "To turn callers away, write `requires Admin`. To branch, use a `match`."
- `prices.sum()` on a `List<Money<Currency>>` advises `.sumIn(Currency)`, which is no currency. Better: `.sumIn(…)` with one that's in the code, like `order.currency`.
- `FieldError(field: email, …)` outside a function for `@validate` says that there's nothing called `email`, and not that a field's bare name only stands there.
- Two tags in one `@{ }` that isn't a block have the error of the parser, and `T028.tag-not-used` would say it better.
- Calling a `@validate` method, like `s.passwordsMatch()`, has no error, though the design has one. The call gives what the check finds, and nothing goes wrong.
- `req.cookies` in a raw route doesn't say that cookies are declared, as the design does. Its place is a row in the table of members.
- `f.input` has no error where the input holds a `Password`, though it's dropped when the run ends.
- `ref="box"`, in quotes, has no error.
- The name of a component of your own, a page or a theme as a value has no error, as in `Markup m = Card`. One of the library's has one. `Image.x` and `Image == Image` have none.
- `==`, `json.stringify` and `log.info` don't look into a type with more than 10,000 parts, so a function that far inside has no error.
- A generic type that holds itself with a longer type argument each time, alone or through others, is read only a few levels deep. A mistake further inside has no error.
- About 100 records in a ring, each with a longer type argument for the next, that go to a package with an equal ring: a compiler built without optimization runs out of stack.
- Two types of a package are compared up to 5,000 of their methods. A difference that's only found after that has no error.
- A method that gives a number passes where one that gives a promise of a number is expected.
- `Price<string>` has no error for your own `record Price<C> { Money<C> amount }`: only an argument written in `Money<…>` is checked.
- An error prints a currency in `< >` as `Price<Usd>`, though code writes `Price<Currency.Usd>`. And `Price<USD>` offers nothing, though `Price<Usd>` offers `Currency.Usd`.
- `metric string visits` has no error at the type, only where `visits.add()` is called.
- In `shop?.next(match (user) { null => { return 0 }; User u => u.age }).add(user.age)`, `user` has an error, though the second argument only runs where the first one did.
- `Markup header = <h1>@if (post == null) { notFound }</h1>` says that `post` has a value behind it, though the tag runs only where it's inserted.
- A `return` inside the default of a parameter has no error.
- Two unions of records with about 100 cases each, one of them a package's, have an error though they fit: each case is compared with each.
- `dom.URL` is refused, since Laros has a `Url` of its own. So there's no way to `URL.createObjectURL(…)`, and the design says nothing about it.
- In a binding file, a tuple with any number of items (`[string, ...number[]]`), an enum, a namespace, an `A & B` of anything but object types, `export * from "…"` and an alias like `Maybe<T> = T | null` that another file exports aren't read. What uses them isn't checked and has no error.
- A class of a binding file that extends one of another file, without a constructor of its own, takes any arguments: `SlugTaken(5)` has no error. Nor has a name that isn't on the class itself, like `SlugTaken.nope`, where the class extends any other.
- Setting a field of a package's object that's `readonly` there, or that only has a getter, has no error.
- A class of a binding file whose members are all `private` takes any object.
- A field or a function of a class that gives `this | string` or `[this, number]` has a type `Self` in it that nothing fits. `this` alone and `this | null` are right.
- `[if (a) account else if (b) user else Banned]` has an error at `Banned`, a case of `Account`, where `User` is a member of it. With `user` in front of `account`, it's right.
- `dom.window.innerWidth = 3` has no error, though TypeScript calls it read-only: `types.txt` doesn't keep that.
- `e.currentTarget` still has the element's type inside `after(1s) { … }`, where the browser has set it to `null`.
- Two messages about `dom` name what nobody writes: "`typeof dom.Notification` has no `requestPermission`" and "`dom.Window` has no `location =`".
- In a test file, the advice for a `db/` function that isn't written right is `db.todos.all()?`, and a test takes no `?`.
- `problem is string`, on an object of a package that's never a `string`, has no error. In a `match`, it is one.
- An `@identity` function that reads `Group.name` is told to write `uses Group`, which it can't have. The next error says so.
- A package's interface, which `instanceof` can't test, may be written behind `is` and in a `match` on `e.thrown`.
- An arm `Chart.Nope(b) => …`, a name that the package doesn't have, is silent, and that `match` isn't checked.
- An entry point that a package's saved file doesn't have, like `chart-kit/not-there`, has no error. It belongs to `laros add`.
- `<Window on:beforeinstallprompt=…>` has no error, and `dom.FileReader` can still be written as a type. The design leaves both out (API reference → 12.6).
- An `OrText<string>` that only comes about inside a function called with a `string`, or in a field of a record like `Holds<string>`, has no error (Types → Generic unions, rules 3 and 4). One that the signature itself names has it.
- With a `mut number total` outside and a `number total = 5` in an inner block, each later `total = …` there has a `T016` beside the first error.
- `User { content: [q].map((string it) => Text { text: it }) }`, for a package's `Message`, doesn't know `Text`. With its union's name in front, `Part.Text { … }`, it's right.
- `if (i.done) null else Ok(check(i)?)` in a lambda has an error at the `?`, since the lambda gives a `Result?` then.
- `<Layout><slot /></Layout>`, as in Vue to pass the content on, says that the `<slot>` names no prop. `@{children}` is what's meant.
- `<h1 slot="header">` between a component's tags, as in Astro, has no error, and it goes into `children`. The same for more attributes on a `<slot header>`.
- A generic function that's handed on, like `names.map(wrap)`, isn't checked for a union that a value fits in two ways. Called directly, it is.
- `label is string`, where `label` is declared as an `OrText<string>`, has a second error beside the one at the declaration.
- `import { Chart }` from a binding file that only has a default export doesn't say so, as it does for a package.
- `event.type` of Stripe's events is an error without a test, because it's another text in each of them. A field whose types differ only in their texts could be a `string`, so that `log.info("not handled", type: event.type)` works.

## Later phases

- Tests (phase 7): the spec doesn't say how to mock a `db/` function that returns `void`.
- The lints (phase 4): `groupReferenceInText`, for a `"$1"` in `replaceAll`, and `keyInSource`, for a key written into the code. Neither has any code yet.
- The graph (phase 3): `names.sorted()` alone on a line does nothing, and has no error until the graph knows which functions only give a value.
- The graph (phase 3): the parts of `Markup m = <b>@{name}</b>` sit under the body's root, and not where `@{m}` shows it. So more of it is sent to the browser than has to be, and nothing is wrong with it.
- The graph (phase 3): in a `@catch`, what `App(Expired(at))` holds has no type in the graph. So what a method of `at` reads or needs isn't known there, and a wrong one has no error of the graph. Lowering (phase 5) asks `catch_infer`, which knows it.
- The graph (phase 3): `@clock` in the doc comment of a binding file isn't read yet. Only the graph uses it.
- The graph (phase 3): a component or layout that shows itself outside of every `if`, `match` and `for`, like `component Tree() { <div><Tree /></div> }`, never ends when it's shown, and has no error. The compiler itself does end.
- The graph (phase 3): `push.subscribe()` after a wait, or for an event like `on:change`, has its error where the handler runs an action of its own component. It has none if the action comes in as a prop, or if the handler calls a named function that runs it.
- What a function of the library takes out of a list of the caller's own, like `users.first` or `users.filter(…)` under `@actsFor(UserId)`, doesn't count as the caller's own, so it has an `A004`. `users[0]`, a `for` and `users.map((UserId u) => …)` are fine.
- Packages: what a function gives back to a package isn't checked for a `Pii` or a `Password` where the package's type for it has rest parameters, as in `memoize` and `debounce`, or takes a function or something else. And `() => update(user)` for a `() => void | Promise<void>` has an error if `update` gives personal data, though the package throws it away.
- Packages (phase 2, or when an app needs it): a package's tagged strings other than `sql`, and types like `K extends keyof M`, are read as a `JsValue`.
- A page at `/sitemap.xml` or `/robots.txt` has no error yet, though Laros makes both.
- A constant that needs itself through the defaults of a record that's decoded from JSON, or that a form starts with, has no error.
- The addresses in a `srcset` aren't checked, though a link in an `src` is.
- A quick fix for a link to an address that `redirects` sends elsewhere, or that's misspelled. The text of an attribute in quotes needs a place of its own first.

## Code

- `ProjectModules::build` (`laros-hir/src/scope/project.rs`) is used only by `hir_tests`, and repeats which files `laros-db` picks. Move it into `hir_tests/alone.rs`.
- Words listed in code beside their rows: `"test"` in `parser/decls/setup.rs`, `"format"` and `"vec"` in `parser/expr/null_signs.rs`.
- A few doc lines in `laros-db/src/queries/hir.rs` and `parser/expr/lambda.rs` are far longer than the rest.
- Could go without many people missing it: `parser/markup/svelte_tags.rs`, and the fix for a `LogLevel` in small letters as a variable's default (`settings/check/value.rs`).
- A file that misses a name which many other files declare takes the square of their number (`resolve/elsewhere/mod.rs`).
- Lists of records nested in each other, each with a forgotten comma, take the square of their depth (480 levels: about 215 ms). `end_or_stop` (`parser/parts/ahead.rs`) could jump behind the inner lists, whose ends are kept.

## Tests

These work today; no test would notice if they broke. No fault is known.

- Rows of the CSS units and written-out units (`lexer/units.rs`), of `TYPE_PREFIXES` (`parser/parts/type_end.rs`), of the tags in a line of text (`parser/stmt/junk.rs`), and kinds of files in `scope/path.rs`.
- S094 in a signature, as in `function number f(number a = match (1) { 1 => if (true) { 2 } })`.
- `StmtHead` with an attribute in front of a second variable of the same name, and `pat_for_ptr` for a case that broke off.
- A signature's type parameter as a taken name when an import is offered, and another file that declares the missing name twice.
- About 710 log lines in the tests of names, words, the syntax tree and rebuilds have a value where the design wants a plain text. Those tests don't look at types, so nothing fails. Before `infer`'s errors count for every program, each needs one: `log.info("seen", item: item)`.
