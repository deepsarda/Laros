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
4. **After the last error** comes the count, and once, not for each error, how to read more: `laros explain S159`.

Rules for the source line:

- **A mistake over several lines** shows its first line, marked up to that line's end.
- **A long line** is cut to the part around the marks, with `…` where something is left out.
- **Tabs and wide characters:** the marks stand under the right characters. A tab is printed as spaces.
- **A control character** in the source is never sent to the terminal.
- **An error about a whole file or the project** has no source line.
- **The editor and `--json`** get the range, as before. They show the source themselves.

## What a message says

1. **It's fixed text.** A message may name the word, the name or the number that's wrong. It never rewrites the reader's line in Laros: they see their own line right above it.
2. **It shows the Laros form**, with a short example where a word alone doesn't explain it: "Write a lambda: `(number v) => v + 1`."
3. **It's true and it's Laros.** What it tells the reader to write is valid at that place. When the compiler can't know, it says less.
4. **It talks about the reader's mistake**, not about the parser: "`(` is never closed", not "unexpected token".
5. **Short words.** One sentence for what's wrong, one for what to do.

## One error for a line

After a mistake, nothing more is reported on that line, and unknown names on it aren't reported either. The parser goes on behind the statement, with its block. A second mistake on the same line shows on the next run. That's better than three errors of which two aren't true.

A mistake that the parser finds always has an error. Debug builds check that.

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
| **A sign** | `===`, `++`, `:=`, `? :` | Any language. One row |
| **A form that takes code to recognize** | A typed parameter list, a React component's header, `useState`, a `for (;;)` | JavaScript and TypeScript, React, Next.js, Svelte and Rust, and only what's written every day |

**A form is looked for only where Laros's own grammar has already failed.** So no message about another language can ever touch correct code.

Everything else belongs in the documentation, on a page like "Coming from Python". Those pages are made from the same tables.

## What a row holds

| Part | Is |
| --- | --- |
| **The word or sign** | What the reader wrote |
| **The message** | The two sentences above |
| **A quick fix** | Only where swapping the text is all it takes, like `elif` for `else if`. What needs a type or a decision has none |
| **An explanation** | For `laros explain`, with an example that's wrong and one that's right |
| **A link** | The page of the documentation. The editor puts it on the error's code, and `laros explain` prints it |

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
- **The syntax tree** is compared whole for correct code, and once for each way the parser recovers. A test of a message doesn't need it.
- **What a message tells the reader to write** is parsed by a test, so it's always valid Laros.
- **A list of about 100 common mistakes**, with the errors we want for each, says when this part of the compiler is done.
