# Errors

What an error in Laros says, how it's printed, and which mistakes get a message of their own. How the compiler finds, stores and merges errors is in `docs/design.md`, under **Diagnostics**. Where the two differ on what a message says or how it looks, this document is right.

## What an error looks like

```text
error[S159]: Laros doesn't have `elif` (routes/cart/page.lr:12).
          12 |   } elif (total > 100) {
             |     ^^^^
             Write `else if` instead.
```

1. **The first line** says what's wrong, with the code and the place.
2. **The source line** follows as the file has it, with marks under the part that's wrong.
3. **The help** comes last and says what to do. It's one line, or one for each thing the reader could have meant. Where there's nothing to say but the first line again, there's none.
4. **After the last error** comes the count, like `3 errors, 1 warning`.
5. **If `laros fix` can correct at least one of them**, the next line says how many: "`laros fix` can correct 2 of these." With only one error it's "`laros fix` can correct it." It counts what's shown, not what "One error for a line" hides, and no message says it by itself. The line comes with `laros fix`, which isn't built yet.
6. **How to read more** comes last, once and not for each error, with the code of the first one printed: `Read more: laros explain S159`.

The links of a chain (`→ …`) stand between the source line and the help, each with its own place.

Where the reader could have meant several things, each has a line of its own, with `- ` in front:

```text
error[F008]: Laros doesn't have `Date` (lib/orders.lr:3).
           3 |   Instant now = new Date()
             |                     ^^^^
             - To get the current time, use `time.now()`.
             - To read a moment from a text, use `Instant.parse`, for example:
               `Instant.parse(text)`.
             - To write down a certain day, use `PlainDate`, for example: `PlainDate("2026-10-03")`.
             - To read a day that someone typed in, use `PlainDate.parse`, for example:
               `PlainDate.parse(text)`.
             - To write down a certain moment, use `Instant`, for example:
               `Instant("2026-10-03T04:00:00Z")`.
             - To show a date, use `format`, for example: `format.date(day)`.
```

Rules for the help:

- **A line has at most 100 characters,** with the 13 spaces in front. A longer one is broken between two words.
- **What goes on below stands under the first word**, so behind the `- ` where there is one. A help of one line has no `- `.
- **Code in backticks is never broken.** If it doesn't fit any more, it moves to the next line. Only code that's longer than a whole line sticks out.
- **The first line of an error is never broken**, however long it is. Then the place at its end stays one piece, and a terminal can open it.
- **The editor and `--json`** get each line whole. In `--json`, `fix` is one text, with a line break between two lines.

Rules for the source line:

- **What's marked is what the first line talks about**: the word it names, or the code it quotes, from start to end.
- **Something missing is marked right behind the last token before it**, on that token's line, with one `^`. Never at the next token, which may stand on another line and be right. That's also the line the error counts for.
- **A wrong word or sign where something else belongs** is marked itself, like the `:` in `number n : 1`, where a `=` belongs.
- **A header without its parentheses** is marked whole, like `count > 1` in `if count > 1 {`, since they go around all of it.
- **A mistake over several lines** shows its first line, marked up to that line's end.
- **A long line** is cut to 100 characters, with `…` where something is left out. The marked part is shown whole if it fits, and what's left is shared between both sides. Of a longer one, the first 100 characters are shown.
- **The marks stand under the right characters.** A tab is printed as two spaces. A wide character, like `字` or an emoji, counts for two. Behind an emoji that's joined from several, like a family, the marks may be off: terminals draw it in different widths.
- **An invisible or control character** is printed as `�`, so it can be seen, and none reaches the terminal. The two joiners that Hindi, Persian and other scripts need for their spelling (U+200C and U+200D) are printed as they are.
- **In a message or a path** an invisible or control character is named by its code point, like `U+001B`, the two joiners too: in a name or a path they're what makes two look alike.
- **An error about a whole file or the project** has no source line.
- **The editor and `--json`** get the range, as before. They show the source themselves.

## What a message says

Write it the way a friendly colleague would say it, who sees the line and knows what the reader was trying to do.

1. **The first sentence says what's wrong**, in everyday words: "This `(` is never closed", not "unexpected token". If it helps, it says where a word comes from: "`useMemo` comes from React, and Laros doesn't need it."
2. **The help says what to do**, in one to three whole sentences. It says "you", and why, where that isn't clear. Longer is fine when it's easier to read. Longer with nothing new isn't.
3. **It shows everything the reader could have meant**, however many that is, the likeliest first. Only a list of names stops at ten, and says how many more there are. Each starts with what they want: "To get the current time, …", "If it's one too many, …". What the compiler can rule out isn't shown.
4. **It shows the Laros form.** An example comes after "for example:" and is correct Laros. What replaces the marked part exactly is said as "Write `else if` instead."
5. **It's fixed text.** A message may fill in a name, a word or a number that's wrong. An `a` in front of a filled-in word becomes `an` where that's how it's said: an `Upload`, but a `Url`. It never rewrites the reader's line in Laros: they see their own line right above it.
6. **It's true, everywhere it's shown.** What it tells the reader to write is valid at that place. When the compiler can't know, it says less.
7. **It has no compiler words**, like "declaration", "expression", "operand", "token" or "literal". It says "function", "value", "case", "line", "text".
8. **It's calm.** No jokes, no exclamation marks, no "please", no praise and no blame. People read it for the tenth time, too.

Some messages, with their help:

| What's wrong | What to do |
| --- | --- |
| Laros doesn't have `elif`. | Write `else if` instead. |
| Laros doesn't have `not`. | Put a `!` in front and the whole test in parentheses, for example: `if (!(a == b)) { … }`. |
| `useMemo` comes from React, and Laros doesn't need it. | Put `derived` in front of the value, for example: `derived number total = price * count`. It's always up to date. |
| You don't need `let` in Laros. | Start with the type instead, and put `mut` in front if it changes later, for example: `mut number total = 0`. |
| In Laros, the type comes in front of the name. | Swap the two, like this: `string title`. |
| This `}` doesn't close anything. | If it's one too many, take it out.<br>If the start is missing, add the `{` that it should close. |
| Without an `@` in front, these braces would just be text. | To insert a value, write `@{name}` instead.<br>To keep the braces as text, put a `\` in front of each: `\{` and `\}`. |

## A lint

A lint is a warning that `@allow` silences. It looks like every other warning, with its code, and the last line of its help is the `@allow` that silences it, with the lint's name:

```text
warning[L003]: This text looks like a live Stripe key, and a key in the source is in every copy of
the repository (lib/stripe.server.lr:4).
             - Read it from an `@masked` environment variable, for example: `env.apiKey`.
             - If it isn't a key, say why: `@allow(keyInSource, "reason")`.
```

## One error for a line

A line shows one error. After a mistake, the parser goes on behind the statement, with its block. A second mistake on the same line shows on the next run. That's better than three errors of which two aren't true.

**Every mistake is recorded, and one place chooses which are shown.** No part of the parser holds an error back because it expects another one. So a mistake can't be found and then lost: where there's at least one, at least one is shown. The gate that holds back a declaration reads the full list.

**Which one is shown,** in this order. A warning comes behind every error of its line.

1. A syntax error, before an unknown name. **A word that has a row in the tables counts like a syntax error**, also where only the name lookup finds it, like `lambda` in `lambda v: v + 1`. Otherwise the error about what follows it would hide the real one.
2. Then an error about a name or a setting, before one about types, which may only follow from it. One about what code does when it runs, like an `effect` that changes state or a call without its `?`, comes behind both. **An error about what a call gives, like an `Async` whose value isn't here yet, gives way to it** where it's about the same call: if the call can't stand there, what it gives doesn't matter. Where the types and a name have one that starts at the same place, the next rule decides: the types say nothing about what's unknown, so there they know more. For `Slow x => …` that's "`Slow` is a case, not a type", and not "There's no type called `Slow`".
3. The earliest on the line. Of two that start at the same place, one about something missing comes first, since that belongs in front of the rest. So a `record {` that's never closed shows that its name is missing, and the open `{` shows on the next run, once the name is there. Of any other two, the longer one comes first. So an unclosed bracket, tag or string comes before the errors in what it holds, which mostly follow from it. Of two about exactly the same text, the one whose word has a row comes first.

**A word that only stands before a value gives way to a name with a row on its line.** So `new Date()` is about the `Date`, and `const [count, setCount] = useState(0)` is about the `useState`. These words are `let`, `var`, `const`, `val`, `auto` and `new`, and the `!` behind a value. In the tables, their rows say that they give way. So does the error about taking a value apart, like the `[count, setCount]`.

An error over several lines also stands for the errors inside it, but only when it's about how the code is written. One about what the code means stands for none of them. So an unknown `<Nope>` over several lines doesn't hide the unknown names in it.

**A forgotten import** is one mistake, however often the name is used. So is an `export` that's missing in the other file, or an `impl` away from its type. Where one change at the top or in another file mends every use, the first line that has no other error shows it, and the other uses are left out. A name that no other file has keeps every error, since each use may be a slip of its own.

**The types of a body wait until its declaration has no syntax error.** After `let amount = 0`, a use of `amount` would get an error about a mistake that nobody made. So the reader mends the syntax first, and then sees the types. An unknown name doesn't hold them back: what it stands for is unknown, and the types say nothing about that.

**A declaration with a syntax error where others read it has lost a part**, like the name of a field or a parameter. "Where others read it" is everything but the braces of a function or a component. Its uses elsewhere get no error about something that isn't there, since it may be the lost part. **A union with a type in it that nobody knows** has lost a case in the same way, for example where that type isn't imported yet.

**An error with no line**, like one about a file's name, is always shown, before the others.

**An error that only says again what another one says** is marked as a repeat where it's recorded, for example a second one about something missing at the same place. Repeats are shown only in a file where nothing else was found.

## Which mistakes get a message of their own

Every mistake gets an error. The few that are agreed and still have none are listed in `crates/laros-test-support/programs/waiting/` and, where they need types, in the [plan](./implementation-plan.md). The question is which ones get more than a general one. A message earns its place by what it does for the reader:

| Question | It counts for the message when |
| --- | --- |
| **How often?** | Most people write it in their first week with Laros |
| **For how long?** | They still make the mistake after a year: a forgotten brace, a typo, a setting's name |
| **Does it teach?** | It explains something about Laros that the reader needs again |
| **What without it?** | The general error would send them the wrong way |
| **What does it cost?** | One row in a table. Code of its own needs a strong yes to the questions above |

**Three kinds, and where each may come from:**

| Kind | Examples | From |
| --- | --- | --- |
| **A word** | `elif`, `switch`, `lambda`, `def` | Any language. One row |
| **A sign** | `===`, `++`, `:=` | Any language. One row |
| **A form that takes code to recognize** | `? :`, since Laros uses `?` itself, a typed parameter list, a React component's header, `useState`, a `for (;;)` | JavaScript and TypeScript, React, Next.js, Svelte and Rust, and only what's written every day. From C#, only the lambda `Todo t => …` |

**A form is looked for only where Laros's own grammar has already failed.** So no message about another language can ever touch correct code.

Everything else belongs in the documentation, on a page like "Coming from Python". Those pages are made from the same tables.

## What a row holds

| Part | Is |
| --- | --- |
| **The word or sign** | What the reader wrote. A family that nobody can list is told by its spelling, like every `on` with an uppercase letter behind it |
| **A place** | Where it stands: a value, a call, a type, a statement, before a value, behind one, an attribute and so on. `new` before a value and `new()` say different things, so they're two rows |
| **What's wrong** | A sentence of its own. "Laros doesn't have `elif`" is right for most words, but false for `type`, `function` or `self`, which mean something else in Laros |
| **What to do** | A list of lines, one for each thing the reader could have meant. Each is written out in full, with its example. The printer adds nothing but the `- ` |
| **A quick fix** | One at most: the first line that has an exact change gets it. Swapping the text has to be right in ordinary code, like `else if` for `elif`. `not` has none: `not a == b` would become `!a == b`, which means something else. What needs a type or a decision has none either. **Where a message shows several meanings, the quick fix is `safe: false`**, since the reader may have meant another one: `laros fix` then says what it changes before it asks. Where more than the word changes, as from `string[]` to `List<string>`, the code that finds the mistake makes the edit, and only when it can make all of it. A guess, like the nearest name, is `safe: false` too |
| **Wrong examples** | Every way people really write it: `elif (a) {`, `} elif a:`, `elif` on a line of its own. At least one, and as many as differ |
| **Right examples** | Every correct use that looks like it: a variable, a field or a parameter with that name, and the Laros form itself |
| **A topic** | Like loops, functions or `null`. A topic has one explanation and one page of the documentation, which all its words share |

**The more precise row wins.** `Date` in `new Date()` and `$state` in `let count = $state(0)` have rows of their own, and those say more than the ones for `new` and `let`. So the reader gets the answer in one run, not after three.

**A quick fix never changes what a program means.** A variable called `json` hides the module, so `json.stringify` in place of `JSON.stringify` would call the variable. There the error stays, without a quick fix.

**A quick fix is right for ordinary code, not for every text.** Nobody can list all the ways to get something wrong, so on code that hardly anyone would write, a quick fix may miss. That's fine, and there's no extra code in the compiler to prevent it.

**A quick fix writes what's missing only where the line goes on.** A missing word, sign, bracket or comma has one if a word or a value stands behind it on the line, and a comma also if it stands on the next one. In `import { a } "./a"` the word `from` is missing, so the quick fix writes it. Where only a closing bracket is missing, as in `log.info("a"`, it has one at the line's end too. Any other line that ends there, or goes on with another sign, lacks more than that, and nobody but you knows what.

**`laros fix` checks its own work.** After each quick fix it reads the file again. If that line has an error now that wasn't there before, it takes the quick fix back and leaves the line to you. So it never turns one mistake into another.

**A row is right in every place where it's shown**, or it isn't one row. "Write `!` instead" for `not` would turn `not a == b` into `!a == b`, so its row puts the whole test in parentheses. "Write `export` instead" for `pub` is wrong in a file that shares everything it has.

`laros explain elif` prints the row, with its topic's explanation and link. The editor puts the link on the error's code.

## The config file

`app.config.lr` gets better errors than other files, not shorter ones. People write it once and forget how. So an error there does the remembering.

**One table holds every setting:** its name, its block, the kind of value, the allowed values, the default, an example, whether it's in v1, and what other tools call it. The errors, the editor's suggestions and the documentation all read that table.

| Mistake | The error says |
| --- | --- |
| A misspelled setting | The nearest name |
| Another tool's name for a setting | What Laros calls it, with an example |
| A name that's no setting | Which settings its block has. At the top, also how to add an environment variable |
| A setting outside its block | Which block it belongs in, with an example. If several blocks have it, a line for each |
| A wrong value | What it needs, with an example |
| A setting or an attribute that ships later | That it isn't in this version yet, and what to use until then |
| Anything but `config { … }` at the top | That the file holds one `config` block, with an example |

All of this is checked without type checking, because a setting is a value and not code. So a call, or a name from another file, is a wrong value like any other. Two things wait for type checking: what the plugins in `vite { }` are, and whether a type of your own fits the setting that its variable goes to.

## How a message is tested

- **The exact errors:** their number, codes, places and text. One test for a message, and one for its correct lookalike, which has no error.
- **Each sentence is written out once,** in a snapshot of all sentences. A test names the sentence it expects, and the words filled in. So a better sentence changes one line, and the check is as exact as with the text in each test.
- **The syntax tree** is compared whole for correct code, and once for each way the parser recovers. A test of a message doesn't need it.
- **What a message tells the reader to write** is tried by a test, for each of its lines: the wrong program, changed as the line says, has no error, and does what the line promises. For the rows of the table, see below.
- **A row is tested in six places, not only with its examples.** That's enough, and no other place gets a test. The test puts each word and sign at the start of a statement, inside an expression, in a condition, in a lambda, in an `@{ }`, at the top of a file. Each gives an error. In ordinary code it's exactly one, and none after the quick fix. It also puts each word wherever a name can stand: a variable, a parameter, a field, a member, a map's key, an import, and text in a page or a string. Those give no error.
- **The random tests use the same words** as names in correct programs, and damage correct programs with them.
- **A form that takes code to recognize has tests of its own,** with its variants and its correct lookalikes. The table's test doesn't replace those.
- **A list of common mistakes**, with the errors we want for each, says when this part of the compiler is done.
