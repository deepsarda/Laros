# Errors

What an error in Laros says, how it's printed, and which mistakes get a message of their own. How the compiler finds, stores and merges errors is in `docs/design.md`, under **Diagnostics**. Where the two differ on what a message says or how it looks, this document is right.

*In progress:* the source line, the settings table and the fixed messages are decided, and being built. Until they are, the compiler prints what `design.md` describes.

## What an error looks like

```text
error[S159]: Laros has no `elif` (routes/cart/page.lr:12).
          12 |   } elif (total > 100) {
             |     ^^^^
             Write `else if`.
```

1. **The first line** says what's wrong, with the code and the place.
2. **The source line** follows as the file has it, with marks under the part that's wrong.
3. **The last line** says what to do. A message has one.
4. **After the last error** comes the count, and once, not for each error, how to read more, with the code of the first one printed: `Read more: laros explain S159`.

The links of a chain (`→ …`) stand between the source line and the last line, each with its own place.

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

1. **It's fixed text.** A message may name the word, the name or the number that's wrong. It never rewrites the reader's line in Laros: they see their own line right above it.
2. **It shows the Laros form**, with a short example where a word alone doesn't explain it. **An example that isn't the reader's code says "like"**: "Write a lambda, like `(number v) => v + 1`." After "Write" alone stands exactly what replaces the marked part: "Write `else if`."
3. **It's true and it's Laros.** What it tells the reader to write is valid at that place. When the compiler can't know, it says less.
4. **It talks about the reader's mistake**, not about the parser: "`(` is never closed", not "unexpected token".
5. **Short words.** One sentence for what's wrong, one for what to do.

## One error for a line

A line shows one error. After a mistake, the parser goes on behind the statement, with its block. A second mistake on the same line shows on the next run. That's better than three errors of which two aren't true.

**Every mistake is recorded, and one place chooses which are shown.** No part of the parser holds an error back because it expects another one. So a mistake can't be found and then lost: where there's at least one, at least one is shown. The gate that holds back a declaration reads the full list.

**Which one is shown,** in this order:

1. A syntax error, before an unknown name. **A word that has a row in the tables counts like a syntax error**, also where only the name lookup finds it, like `lambda` in `lambda v: v + 1`. Otherwise the error about what follows it would hide the real one.
2. The earliest on the line. Of two that start at the same place, one about something missing comes first, since that belongs in front of the rest. So a `record {` that's never closed shows that its name is missing, and the open `{` shows on the next run, once the name is there. Of any other two, the longer one comes first. So an unclosed bracket, tag or string comes before the errors in what it holds, which mostly follow from it. Of two about exactly the same text, the one whose word has a row comes first.

**A word that only stands before a value gives way to a name with a row on its line.** So `new Date()` is about the `Date`, and `const [count, setCount] = useState(0)` is about the `useState`. These words are `let`, `var`, `const`, `val`, `auto` and `new`, and the `!` behind a value. In the tables, their rows say that they give way.

An error over several lines also stands for the errors inside it, but only when it's about how the code is written. One about what the code means stands for none of them. So an unknown `<Nope>` over several lines doesn't hide the unknown names in it.

**A forgotten import** is one mistake, however often the name is used. Where the error gives the import, the first line that has no other error shows it, and the other uses are left out. A name that no file shares keeps every error, since each use may be a slip of its own.

**An error that only says again what another one says** is marked as a repeat where it's recorded, for example a second one about something missing at the same place. Repeats are shown only in a file where nothing else was found.

## Which mistakes get a message of their own

Every mistake gets an error. The question is which ones get more than a general one. A message earns its place by what it does for the reader:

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
| **A form that takes code to recognize** | `? :`, since Laros uses `?` itself, a typed parameter list, a React component's header, `useState`, a `for (;;)` | JavaScript and TypeScript, React, Next.js, Svelte and Rust, and only what's written every day |

**A form is looked for only where Laros's own grammar has already failed.** So no message about another language can ever touch correct code.

Everything else belongs in the documentation, on a page like "Coming from Python". Those pages are made from the same tables.

## What a row holds

| Part | Is |
| --- | --- |
| **The word or sign** | What the reader wrote |
| **What's wrong** | A sentence of its own. "Laros has no `elif`" is right for most words, but false for `type`, `function` or `self`, which mean something else in Laros |
| **What to write** | Either what replaces the marked part, or an example. The printer writes "Write `else if`" for the first and "Write …, like `…`" for the second, so an example is never mistaken for the reader's own code |
| **A quick fix** | Only where swapping the text is right everywhere, like `else if` for `elif`. `not` has none: `not a == b` would become `!a == b`, which means something else. What needs a type or a decision has none either |
| **Wrong examples** | Every way people really write it: `elif (a) {`, `} elif a:`, `elif` on a line of its own. At least one, and as many as differ |
| **Right examples** | Every correct use that looks like it: a variable, a field or a parameter with that name, and the Laros form itself |
| **A topic** | Like loops, functions or `null`. A topic has one explanation and one page of the documentation, which all its words share |

**The more precise row wins.** `Date` in `new Date()` and `$state` in `let count = $state(0)` have rows of their own, and those say more than the ones for `new` and `let`. So the reader gets the answer in one run, not after three.

**A quick fix never changes what a program means.** A variable called `json` hides the module, so `json.stringify` in place of `JSON.stringify` would call the variable. There the error stays, without a quick fix.

**A row is right in every place where it's shown**, or it isn't one row. "Write `!`" for `not` would turn `not a == b` into `!a == b`, so its row says `!(…)`. "Write `export`" for `pub` is wrong in files that share every declaration.

`laros explain elif` prints the row, with its topic's explanation and link. The editor puts the link on the error's code.

## The config file

`app.config.lr` gets better errors than other files, not shorter ones. People write it once and forget how. So an error there does the remembering.

**One table holds every setting:** its name, its block, the kind of value, the allowed values, the default, an example, whether it's in v1, and what other tools call it. The errors, the editor's suggestions and the documentation all read that table.

| Mistake | The error says |
| --- | --- |
| A misspelled setting | The nearest name |
| A name that's no setting | Which settings its block has |
| A setting outside its block | Which block it belongs in, with an example |
| A wrong value | What it takes, with an example |
| A setting that ships later | That it ships later |
| Anything but `config { … }` at the top | That the file holds one `config` block, with an example |

Names and written values are checked without type checking. A value that comes from an expression waits for it.

## How a message is tested

- **The exact errors:** their number, codes, places and text. One test for a message, and one for its correct lookalike, which has no error.
- **Each sentence is written out once,** in a snapshot of all sentences. A test names the sentence it expects, and the words filled in. So a better sentence changes one line, and the check is as exact as with the text in each test.
- **The syntax tree** is compared whole for correct code, and once for each way the parser recovers. A test of a message doesn't need it.
- **What a message tells the reader to write** is tried by a test: the wrong program, changed as the message says, has no error, and still does what the reader meant. For the rows of the table, see below.
- **A row is tested in every place, not only with its examples.** The test puts each word and sign wherever code can stand: at the start of a statement, inside an expression, in a condition, in a lambda, in an `@{ }`, at the top of a file. Each gives exactly one error, and none after the quick fix. It also puts each word wherever a name can stand: a variable, a parameter, a field, a member, a map's key, an import, and text in a page or a string. Those give no error.
- **The random tests use the same words** as names in correct programs, and damage correct programs with them.
- **A form that takes code to recognize has tests of its own,** with its variants and its correct lookalikes. The table's test doesn't replace those.
- **A list of about 100 common mistakes**, with the errors we want for each, says when this part of the compiler is done.
