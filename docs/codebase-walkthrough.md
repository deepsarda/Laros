# A walk through the Laros codebase

This is meant to be read once, from top to bottom, in about three quarters of an hour. It describes the code at commit `e9e9c84c` (30 December 2026). All output shown is real. `…` marks what was cut.

**Errors are short, fixed messages**, as described in [errors.md](./errors.md). Section 5 is about code from other languages.

Where the code and the spec ([design.md](./design.md)) differ, this describes the code and mentions the difference.

## 1. The big picture

**What exists is the half of a compiler that finds mistakes.** It reads `.lr` files, builds a syntax tree for each, works out what every name refers to, gives every value a type, and lists the mistakes it finds. `laros check` prints that list. All of it is incremental: after an edit, it redoes only the work that the edit affects.

**What doesn't exist yet:**

- **The graph.** Nothing knows yet where each part of a page runs, what it reads, and who may see it. This is the next stage.
- **Everything after it:** code generation, the server and browser runtimes, the formatter and the language server.

The [implementation plan](./implementation-plan.md) has the phases, and how far each one is. The [README](../README.md) lists the crates that exist and those that are only planned.

An arrow below means "uses":

```mermaid
flowchart TD
  cli["laros-cli<br/>the laros command"] --> db["laros-db<br/>runs the stages, and only when needed"]
  db --> graph["laros-graph<br/>the graph, empty so far"]
  db --> types["laros-types<br/>types, and the check of every match"]
  db --> back["laros-parse-back<br/>markup, as a browser reads it"]
  graph --> types
  types --> oxc["laros-oxc<br/>reads TypeScript"]
  types --> hir["laros-hir<br/>declarations, bodies and names"]
  back --> hir
  hir --> syntax["laros-syntax<br/>text to tree"]
  syntax --> diag["laros-diagnostics<br/>errors as data, and their wording"]
  diag --> base["laros-base<br/>small shared types"]
  xtask["xtask<br/>maintenance commands"] --> oxc
  xtask --> docs["laros-docs<br/>reads design.md"]
  support["laros-test-support<br/>random tests"] --> docs
```

Arrows that others already lead to are left out: `laros-db` also uses `laros-hir` and `laros-syntax` directly, for example. What's missing is on purpose: `laros-types`, `laros-parse-back` and `laros-graph` don't use `laros-syntax`, so they can't look at the tree. The tests of several crates also use `laros-test-support` and `laros-docs`. The last crate, `laros-workspace-features`, has no code, and its `Cargo.toml` says what it's for.

By size, `laros-syntax` comes first, then `laros-types`, then `laros-hir`. `laros-db` is small, though it ties everything together. There's more test code than source code.

## 2. One program, through every stage

This is `components/todo-list.component.lr`. It's correct:

```text
record Todo {
  string title
  boolean done
}

component TodoList(List<Todo> todos) {
  derived number left = todos.filter((Todo t) => !t.done).length
  <p>@{left} left</p>
  for (Todo t of todos; key t.title) {
    <li>@{t.title}</li>
  }
}
```

`derived` means that `left` is worked out again when `todos` changes. The `key` tells the rows of the loop apart.

### Stage 1: tokens

The **lexer** cuts the text into tokens. Here is part of lines 7 and 8:

```text
KW_NUMBER "number"   WHITESPACE " "   NAME "left"   WHITESPACE " "   EQ "="   …
LT "<"   TAG_NAME "p"   GT ">"   AT_BRACE "@{"   NAME "left"   R_BRACE "}"
MARKUP_TEXT " left"   LT_SLASH "</"   TAG_NAME "p"   GT ">"
```

`left` is a `NAME` inside `@{ }`, and part of a `MARKUP_TEXT` after it. The same letters mean different things in code and in markup, which leads to the first idea.

> **Idea: the lexer has modes, and the parser picks the mode.** A Laros file mixes code, tags, text, strings and CSS. In `a < 3` the `<` is less-than, and in `(string n) => <li>` it opens a tag. Only the parser knows which one can stand there. So the lexer keeps no state of its own. The parser asks for one token at a time, and says in which mode to read it.

**Only 30 words are reserved**, like `if`, `for`, `number` and `return`. Every other word is a plain `NAME` to the lexer, also `record`, `component`, `derived` and `page`. Those are *contextual keywords*: the parser looks at what follows to decide whether the word is a keyword there. That's why `string page = "x"` is legal.

### Stage 2: the syntax tree

The **parser** turns the tokens into a tree. This is line 8, `<p>@{left} left</p>`. The numbers are byte positions in the file:

```text
EXPR_STMT@153..172
  ELEMENT@153..172
    START_TAG@153..156
      LT@153..154 "<"
      TAG_NAME@154..155 "p"
      GT@155..156 ">"
    CONTENT@156..168
      INSERTION_EXPR@156..163
        AT_BRACE@156..158 "@{"
        EXPR_STMT@158..162
          PATH_EXPR@158..162
            NAME@158..162 "left"
        R_BRACE@162..163 "}"
      MARKUP_TEXT@163..168 " left"
    END_TAG@168..172
      …
```

> **Idea: the tree keeps every byte.** Spaces, line breaks and comments are in the tree too, so joining its leaves gives back the exact file, however broken the file is. That lets one tree serve the compiler, a formatter and an editor. It also gives every parser test something strong to check: the tree's text must equal the input.

### Stage 3: the item tree

The next stage lists what the file declares. The result is the **item tree**, shown here in short form:

```text
Item { key: { file: "components/todo-list.component.lr", kind: Record, name: "Todo", nth: 0 },
       signature: fields [ title, done ] }
Item { key: { file: "components/todo-list.component.lr", kind: Component, name: "TodoList", nth: 0 },
       signature: params [ todos ] }
```

It holds every name that other files could care about, and no code. The types stand in a body too, the declaration's **signature body**. An `ItemKey` names a declaration by its file, kind and name. `nth` tells two declarations of the same name apart.

### Stage 4: bodies

The code inside each declaration is turned ("lowered") into a **body**: flat lists of statements, expressions and elements that point at each other by index. This is what `Body::dump()` prints for the component, shortened:

```text
locals:
  l0: Local { name: Name("todos"), origin: Param }
  l1: Local { name: Name("left"), origin: Value(Derived) }
  l3: Local { name: Name("t"), origin: ForItem }
stmts:
  s1: Value { kind: Derived, ty: Idx(0), local: Idx(1), init: Some(Idx(7)), … }
  s4: For { local: Idx(3), ty: Idx(2), items: Idx(9), body: Idx(1), … }
exprs:
  e0: Path(Path { segments: [Name("todos")] })
  e1: Field { base: Idx(0), name: Name("filter"), optional: false }
  e6: Call { callee: Idx(1), type_args: [], args: [CallArg { name: None, value: Idx(5) }] }
  e7: Field { base: Idx(6), name: Name("length"), optional: false }
elements:
  el0: Element { tag: Name("p"), children: [Insertion(Idx(8)), Text(" left")], … }
```

Read it from `s1`: the local `l1` (`left`) gets expression `e7`, the `length` of `e6`, which calls `e1`, the `filter` of `e0`.

> **Idea: no positions in the item tree and the bodies.** Neither says where anything is in the file. Positions are kept beside them, in an `ItemSourceMap` and a `BodySourceMap`. So when you add a comment at the top of a file, every position moves, but the item tree and the bodies come out *equal to before*, and whatever was computed from them is still valid. `AGENTS.md` treats this as a rule that may never be broken. With one byte offset in a `Body`, any edit above it would rebuild everything that depends on it.

A declaration has two bodies: its block, and a **signature body** with its parameter types, defaults and attribute arguments. After an edit inside the block, the signature body comes out equal, and the other way round.

### Stage 5: names

**Name resolution** decides what each name means. Here's a part of it for the component's body (the notes on the right were added):

```text
expr_resolutions:
  e0: Local(Idx(0))          todos  →  the parameter
  e2: Local(Idx(2))          t      →  the lambda's parameter
  e8: Local(Idx(1))          left   →  the value above
type_resolutions:
  t0: Std(StdId { name: "number", kind: Type })
  t1: Item(ItemKey { …, kind: Record, name: Ident(Name("Todo")), … })
```

`filter`, `length`, `done` and `title` are missing. They're members, and only the type of what's before the dot says which members there are. So they wait for the next stage.

### Stage 6: types

**Type checking** gives every value a type, and settles the names that waited. It takes one declaration at a time. This is what it finds in line 7:

| Value | Its type | Why |
|---|---|---|
| `todos` | `List<Todo>` | The parameter says so |
| `t` | `Todo` | The lambda says so, and `filter` gives it one |
| `t.done` | `boolean` | It's a field of `Todo` |
| `(Todo t) => !t.done` | `(Todo) => boolean` | It's a function of that kind, and `filter` asks for one |
| `todos.filter(…)` | `List<Todo>` | [List.lr](../crates/laros-hir/src/std_lib/files/List.lr), a file of the standard library, says that `filter` gives a list of the same type |
| `todos.filter(…).length` | `number` | It's a field of every list. And `left` is declared as a `number`, so it fits |

> **Idea: types come from two sides.** Where code says which type it expects, that type goes down into the value. `[]` alone could be any list, but in `List<Todo> open = []` it's a list of todos. The type that's found comes up from the parts of the value, as in the table. Then the two are compared, always by the same function, `fits`.

Two more checks belong to this stage. This program has nothing for them, so here's a mistake for each. The first asks **whether every `match` names every case**:

```text
error[T025]: This `match` has no arm for `Yellow` (lib/account.lr:3).
           3 |   return match (light) {
             |          ^^^^^^^^^^^^^
             Add an arm for what's missing, for example: `Yellow => …`.
```

The second asks **whether a browser builds the markup as it's written**. It prints the tags as HTML, reads them with a real HTML parser and compares:

```text
error[H003]: This `<div>` can't go in the `<p>` around it, so a browser ends the `<p>` too early (components/a.component.lr:2).
           2 |   <p>First <div>second</div></p>
             |             ^^^
             - Use a `<div>` in place of the `<p>`.
             - To keep the `<p>`, move the `<div>` out of it.
```

### Stage 7: errors, and what an edit costs

The program has no mistakes, so its list of errors is empty. What's worth seeing is what runs again after an edit. Every stage is a **query**: a function whose result is remembered. For the file above:

| Edit | Parse and lower again | Names resolved again | Types checked again | Errors collected again |
|---|---|---|---|---|
| A comment and a blank line above everything | yes | none | none | no |
| `left` → `to do` in the `<p>` | yes | the component's block | the component | yes |
| A field added to `Todo` | yes | the record's signature | the record, and the component, which reads its fields | yes |
| The component renamed | yes | all four bodies | the component | yes |

> **Idea: stop as soon as a result comes out the same.** A library called Salsa remembers each query's result, and which other queries it read. After an edit it runs the affected queries again, but if one gives the same result as before, whatever depends on it isn't run. The comment changes the tree, so the file is parsed and lowered again. The item tree, the bodies and the parser's errors come out equal, and everything stops there. The code calls such a stopping point a *firewall*, and the early stop *backdating*.

An edit always costs one full parse of its file, and lowering of all its bodies. What it costs *other* files is in section 4, under laros-db.

## 3. The same program, with a mistake

Now the `)` after `!t.done` is missing on line 7:

```text
  derived number left = todos.filter((Todo t) => !t.done.length
  <p>@{left} left</p>
  for (Todo t of todos; key t.title) {
```

**Found.** Inside `( )` a line break ends nothing, so the parser reads past the end of the line. After the lambda it expects `,` or `)`, and finds the `<` of `<p>`. This first attempt goes badly. It does say that the `(` is never closed, but everything from the `<p>` to the loop's `{` ends up in one `ERROR` node, so the paragraph and the loop are lost.

**Recovered.** The parser noted that the `(` was never closed. When that happens, the whole file is parsed a second time, with the indentation as a hint. This is the core of `parse_with_entry` in [parser/mod.rs](../crates/laros-syntax/src/parser/mod.rs):

```rust
let finished = if let Some(suspects) = first.second_pass_suspects() {
    let plan = IndentRecovery { suspects };
    let mut second = Parser::new(file, text, allow_placeholders, Some(plan));
    entry(&mut second);
    second
} else {
    first
};
```

In the second parse, a suspicious opening ends at the first line below it that isn't indented further than the opening's own line. Line 8 isn't, so the call ends with line 7. The `<p>` and the loop are read normally, and the tree has no `ERROR` node at all.

**Kept to one error.** `left` is still declared, although its value is broken, so `@{left}` is fine.

> **Idea: one mistake, one error.** One slip can break many things, and only the first is worth reading. So a second error at the same token is only marked as a repeat (`error_at` in [cursor/errors.rs](../crates/laros-syntax/src/parser/cursor/errors.rs)), and a declaration that couldn't be read still declares its name. [errors.md](./errors.md) goes further: after a mistake, nothing more is reported on that line.

**Recorded.** The parser doesn't write a sentence. It records data:

```text
Diagnostic {
    message: S021.bracket { open: Quote(… 122..123), close: Text(")") },
    anchor: Syntax { file: "components/todo-list.component.lr", range: 122..123 },
    edit: Some(…),   // write a `)` at 149
    …
}
```

The words are in a table, in [messages/brackets.rs](../crates/laros-diagnostics/src/messages/brackets.rs):

```rust
Bracket {
    holes: [open, close],
    text: "This `«open»` is never closed",
    help: ["Add the missing `«close»`."],
    quick_fix: 0 => "writes it",
}
```

> **Idea: an error is a message, a place and arguments.** Each argument fills one named hole, like `«open»`. So all wording lives in tables, and errors can be compared, merged and cached without comparing sentences.

**Printed.** Line numbers are worked out only now, when the list is printed, with the source line and marks under the `(`:

```text
error[S021]: This `(` is never closed (components/todo-list.component.lr:7).
           7 |   derived number left = todos.filter((Todo t) => !t.done.length
             |                                     ^
             Add the missing `)`.
1 error
Read more: laros explain S021
```

`!t.done.length` is wrong too, since a boolean has no length. Nothing says so yet, because the types of a declaration with a syntax error keep their errors to themselves: they may only follow from the syntax error. Once the `(` is closed, they speak up.

**Mistakes from other stages.** With `@{lefts}` in the `<p>`, the syntax is right, so the parser has nothing to say. Name resolution finds nothing, and reports `F007`:

```text
error[F007]: There's nothing called `lefts` here (components/todo-list.component.lr:8).
           8 |   <p>@{lefts} left</p>
             |        ^^^^^
             Did you mean `left`?
```

Its place isn't a byte range but "expression 8 in the block of `TodoList`". So the error, too, survives a comment added above it: only its line number is worked out again.

With `todos.fliter(…)` in line 7, names have nothing to say either, since `fliter` waits for the types. They know what a list has:

```text
error[T014]: `List<Todo>` has no member called `fliter` (components/todo-list.component.lr:7).
           7 |   derived number left = todos.fliter((Todo t) => !t.done).length
             |                         ^^^^^^^^^^^^
             Did you mean `filter`?
```

What `todos.fliter(…)` gives is unknown now. An unknown type fits everywhere, so nothing complains about `.length` or about `left`.

## 4. The crates, one by one

### laros-base

Small types that everything shares. `Name` is an identifier, or "missing" where the code has none. `FilePath` is a path from the project's root. `ItemKey` was in stage 3. `Arena` and `Idx` are the flat lists and their indexes ([arena.rs](../crates/laros-base/src/arena.rs)). `maybe_grow` in [lib.rs](../crates/laros-base/src/lib.rs) moves deep recursion onto the heap, so that deeply nested code doesn't overflow the stack.

### laros-syntax: the lexer

Everything goes through one function, `lex(file, mode, text, offset)` in [lexer/mod.rs](../crates/laros-syntax/src/lexer/mod.rs). It returns the next token, the spaces and comments before it, and any errors in them. It remembers nothing between calls.

The eight modes are the variants of `Mode`: code, tag, attribute text, element content, one-line string, multi-line string, CSS, and a design token's value. Code and tags are read with the library logos, the rest by hand.

Two details matter later:

- **`break_before`**: each token knows whether a line break came before it. Laros statements need no `;`, so that's how the parser can tell where one ends.
- **Refused tokens**: signs of JavaScript such as `===` and `++` have token kinds of their own, like `REFUSED_EQ_EQ_EQ`. So the parser knows at once that this isn't Laros, and can go on reading. It treats `a === b` as `a == b`, with one error.

### laros-syntax: how the parser reads Laros

The parser is ordinary recursive descent: one function per construct. Its struct, `Parser` in [cursor/mod.rs](../crates/laros-syntax/src/parser/cursor/mod.rs), holds the position, the tokens looked at ahead, the open brackets, and the errors so far. All other files are written with a few verbs: `p.start()` opens a node, `p.bump()` takes a token, `m.complete(p, kind)` closes the node and says what it was, and `p.at(kind)` and `p.nth(n)` look ahead.

**The parser doesn't build the tree directly.** It writes a flat list of events ("open a node", "token", "close a node"), and `replay` in [event.rs](../crates/laros-syntax/src/parser/event.rs) builds the tree from them. This way a node can be wrapped after it was read: the parser has already read `todos` when the `.` tells it that `todos` is only the start of a longer expression.

**How it switches modes.** `parse_element` in [markup/mod.rs](../crates/laros-syntax/src/parser/markup/mod.rs) remembers the caller's mode, switches to tag mode for `<p>`, to content mode for what follows, and back to the caller's at the end. `@{` switches to code, and its `}` back. So the parser's call stack is also the stack of modes.

**Where the grammar alone can't decide**, the parser looks ahead. These five decisions explain most surprises:

| Question | Answer | Where |
|---|---|---|
| Is `<` a tag or less-than? | A tag, if a name follows directly *and* a value can start here. After a value it's less-than, unless it starts a new line. `f<T>(x)` has type arguments only because `>` and `(` follow | `at_tag_start`, `is_expr_type_args_call` |
| Where does a statement end? | At a line break, if the last token can end one, no `(` or `[` is open, no header waits for its body, and the next token isn't one that can only go on, like `+` or `.` | `statement_ends_at_line_break` |
| Is it a declaration or a value? | A declaration, if a type and then a lowercase name stand on the line: `List<Todo> open = …` | `is_type_then_value_ident` |
| Is `(` a lambda or a value in brackets? | A lambda, if a type and a name follow it | [expr/lambda.rs](../crates/laros-syntax/src/parser/expr/lambda.rs) |
| Is `{` a map, named fields or a block? | What's in it decides. Empty braces stay undecided in the tree, for the types to settle | [expr/record_map.rs](../crates/laros-syntax/src/parser/expr/record_map.rs) |

The functions for the first three are in [lookahead.rs](../crates/laros-syntax/src/parser/lookahead.rs) and [cursor/context.rs](../crates/laros-syntax/src/parser/cursor/context.rs).

The second one has a trap. A line that starts with `-` could go on with the value above, or start a new one, so Laros asks which is meant (`S017`).

**Looking ahead stays cheap.** In text like `((((((…`, each `(` could start a lambda, and asking each time could read the rest of the file each time. So long scans remember what they found, in [type_scan.rs](../crates/laros-syntax/src/parser/type_scan.rs) for types. That keeps the parser's time in proportion to the file's size, and tests measure it.

**The order in which a statement is tried** (`parse_stmt` in [stmt/mod.rs](../crates/laros-syntax/src/parser/stmt/mod.rs)):

1. A reserved keyword: `if`, `for`, `return`, …
2. A contextual keyword: `head { }`, `derived number x = …`, `effect`, …
3. A type and a name: a declaration.
4. Anything else: a value, or an assignment to one.

The checks for other languages stand between these.

Contextual keywords show the looking ahead well. This is from `contextual_stmt_from` in [stmt/contextual.rs](../crates/laros-syntax/src/parser/stmt/contextual.rs):

```rust
"head" if p.nth(after) == SyntaxKind::L_BRACE => ContextualStmt::Head,
"derived" | "source" if same_line && at_declared_type(p, after) => ContextualStmt::Value,
"url" | "local" if same_line && p.nth(after) == SyntaxKind::KW_MUT => ContextualStmt::Value,
```

At the top level of a file, `parse_file_item` in [decls/file.rs](../crates/laros-syntax/src/parser/decls/file.rs) does the same for declarations. `DeclWord` in [decls/dispatch.rs](../crates/laros-syntax/src/parser/decls/dispatch.rs) lists the contextual words that start one.

**Operators** are read by precedence climbing in [expr/pratt.rs](../crates/laros-syntax/src/parser/expr/pratt.rs). From tightest to loosest: `* / %`, then `+ -`, then `< > <= >=` and `is`, then `== !=`, `&&`, `||`, and `??`.

### laros-syntax: recovery

> **Idea: the parser never gives up on a file.** An editor asks for a tree while you type, so most trees it asks for are of unfinished code. The parser wraps what it can't read in an `ERROR` node and goes on.

The comments number its rules, for example "Recovery, rule 2":

1. **What doesn't fit becomes one error node, with one error.** `finish_list_item` in [recovery.rs](../crates/laros-syntax/src/parser/recovery.rs) does this for everything with commas.
2. **Skipping never takes a bracket that closes something further out.** [nesting.rs](../crates/laros-syntax/src/parser/nesting.rs) keeps the stack of open brackets that this needs.
3. **A new line that can start a statement starts afresh**, so damage stays on its line.
4. **If something stays unclosed, parse again and use the indentation**, as in section 3. This is [indent.rs](../crates/laros-syntax/src/parser/indent.rs).

Every loop of the parser has to take a token or stop. Two safety nets back that up. If the position doesn't move for a very large number of steps, the parser panics instead of hanging. And nesting stops at 1,000 levels, with an error.

### laros-syntax: the tree, and typed access to it

[tree/](../crates/laros-syntax/src/tree/mod.rs) wraps rowan, the library that stores the tree. Its nodes are untyped: a node has a kind and children, and nothing says what belongs in it. So [ast/](../crates/laros-syntax/src/ast/mod.rs) puts types on top, like `RecordDecl` with a method `field_decls()`. Most of it is generated from [laros.ungram](../crates/laros-syntax/laros.ungram), one file with the shape of every node. **It's the quickest overview of the language as the code sees it.** Any part of a node can be missing in broken code, so most accessors return an `Option` or a list.

`validate` in [validate.rs](../crates/laros-syntax/src/validate.rs) walks the finished tree and checks rules that are easier to see there, for example that `style { }` comes last in a component.

### laros-diagnostics

Everything about errors that doesn't depend on how they were found.

- [model.rs](../crates/laros-diagnostics/src/model.rs) has `Diagnostic`, `Arg` and `Edit`. An `Edit` is a suggested change to the text, marked as safe or not.
- [anchor.rs](../crates/laros-diagnostics/src/anchor.rs) has `Anchor`, the ways to say where an error is. Only errors about the text itself hold byte ranges. The others name a declaration, or a node in a body.
- [code/](../crates/laros-diagnostics/src/code/mod.rs) is the table of codes. `S` is syntax, `F` is files and names, `G` is the config file, `T` is types, `L` is labels of personal data, and `H` is markup and accessibility.
- [messages/](../crates/laros-diagnostics/src/messages/mod.rs) has the sentences, one file for each area. [words/rows/](../crates/laros-diagnostics/src/words/mod.rs) has the table of words from other languages. [note/](../crates/laros-diagnostics/src/note/mod.rs) has the phrases that fill a hole of a message, like "after this text".
- [codes.list](../crates/laros-diagnostics/codes.list) lists every code ever used, retired ones included. A test keeps it in step with the table, so that a code is never reused.
- [one_per_line.rs](../crates/laros-diagnostics/src/one_per_line.rs) chooses the errors that are shown, one for a line. Every stage hands over all it finds.
- [nearest.rs](../crates/laros-diagnostics/src/nearest.rs) finds the "Did you mean …?" name. [render.rs](../crates/laros-diagnostics/src/render.rs) prints to the terminal and as JSON.

`place_all` in [locate.rs](../crates/laros-diagnostics/src/locate.rs) turns a list of diagnostics into lines and columns. It asks for positions through a trait, `Locate`, which `laros-db` implements. That's how this crate can sit below the crates that know the positions.

### laros-hir

Tree in, meaning out. HIR stands for "high-level intermediate representation": the item tree and the bodies.

- **[file_kind.rs](../crates/laros-hir/src/file_kind.rs)** decides from the path alone whether a file is a page, a component, server code, a test and so on. It never reads the text.
- **[item_tree/](../crates/laros-hir/src/item_tree/mod.rs)** is stage 3.
- **[body/](../crates/laros-hir/src/body/mod.rs)** is stage 4. [body/model/mod.rs](../crates/laros-hir/src/body/model/mod.rs) defines `Expr`, `Stmt` and the rest. It's worth reading in full, since type checking works on it, and the graph will too. The `lower_*.rs` files next to it produce them.
- **[scope/](../crates/laros-hir/src/scope/mod.rs)** works out which names a file has at its top level: its own declarations, then its imports. It also builds `db`, `content` and `env`, whose members come from the project's files: `db.orders` is the file `db/orders.lr`.
- **[resolve/](../crates/laros-hir/src/resolve/mod.rs)** is stage 5, names inside bodies.
- **[settings/](../crates/laros-hir/src/settings/mod.rs)** has the table of `app.config.lr`'s settings, and checks the file against it.
- **[std_lib/](../crates/laros-hir/src/std_lib/mod.rs)** has the standard library: the table of its names, and its declarations, which the next part is about. When a name is found nowhere, resolve also asks the table of words from other languages. It's never asked before that, so it can't affect correct code.

**How a value's name is looked up** (`lookup_value` in [resolve/lookup.rs](../crates/laros-hir/src/resolve/lookup.rs)):

1. The scopes around it, from the inside out.
2. Inside a function of a component, all functions of that component, wherever they stand.
3. Something declared further down, unless the file has the name too. That's what is meant, but it's an error (`F006`).
4. The file's own declarations and imports.
5. The standard library.
6. Nothing found: an error, with the nearest name that would fit there.

**Order matters in a component**, because its values are set from top to bottom. A value may call a function that calls another, which reads something that has no value yet. [resolve/init_order.rs](../crates/laros-hir/src/resolve/init_order.rs) follows such chains:

```text
error[F010]: `sum` calls `total`, and that uses `shipping`, which only gets its value further below (components/order.component.lr:5).
           5 |   number sum = total()
             |                ^^^^^
             Move the line with `shipping` above this one.
```

**How broken code passes through.** Lowering never fails. Where the tree has an error, the body gets `Expr::Refused`, `Stmt::Refused` or a missing name, and later stages skip it silently. If a declaration lost its name, an unknown name nearby may be that one, so it gets no error ([resolve/lost.rs](../crates/laros-hir/src/resolve/lost.rs)). A name that only the types can judge is marked as waiting, like `Sent`, which may be a case of some union.

### laros-hir: the standard library's files

The standard library is declared in Laros itself, in the files of [std_lib/files/](../crates/laros-hir/src/std_lib/files). The compiler has them built in, and reads them with the same parser as yours. This is from `List.lr`:

```text
record List<T> {
  number length
  …
}
function List<T> filter<T>(List<T> list, boolean test(T item)) {}
```

- **The fields of the record are the facts** that you read without a call, like `length`.
- **A function whose first parameter has the file's type is called on a value**, as `todos.filter(…)` is. Any other is called on the type's name, like `List.range(0, 5)`.
- **Two functions of one name are two forms of it.** A call means the one that its arguments fit.
- **The braces are empty.** The files say what a function takes and gives, and not what it does.

Most files are about one type or one module, like `Upload.lr` and `http.lr`. Types without functions stand together by topic, like those in `failures.lr`. A few files have a job of their own: `attributes.lr` has every attribute, `head.lr` what goes into `head { }`, `components.lr` the built-in components, `nullable.lr` what every `T?` has, and `everywhere.lr` the functions without anything in front, like `redirect`.

**Marks** in front of a function or a parameter, like `@leaves`, say what the types can't. Section 7 says when you need which. The comment at the top of [library.rs](../crates/laros-hir/src/std_lib/library.rs) has all the rules, and `LibraryFile` there is how the rest of the compiler asks for a declaration.

Not everything about the library is in these files. [table.rs](../crates/laros-hir/src/std_lib/table.rs) says which names exist. [mod.rs](../crates/laros-hir/src/std_lib/mod.rs) has lists of types with something in common, like `is_live`, and [keeps.rs](../crates/laros-hir/src/std_lib/keeps.rs) the functions that `action` and `formFor` keep to run later.

### laros-types: the parts

Gives every value a type, and finds the mistakes that types show. It reads bodies and resolved names. It knows neither the syntax tree nor Salsa.

- **[ty/](../crates/laros-types/src/ty/mod.rs)** has `Ty`, what a type is. `print_ty` writes one as an error shows it.
- **[decl/](../crates/laros-types/src/decl/mod.rs)** says what a declaration means to others, without looking into its block. `compute_signature` gives the types of its parameters and its result, and `compute_type_decl` the fields of a record or the cases of a union. `compute_decl_checks` in [checks.rs](../crates/laros-types/src/decl/checks.rs) finds what's wrong with the declaration itself.
- **[infer/](../crates/laros-types/src/infer/mod.rs)** walks through the code in a body. It's the largest part, and the next heading is about it.
- **[fits/](../crates/laros-types/src/fits/mod.rs)** answers one question: can a value of this type go where that type is expected? The comments number its rules like the spec does.
- **[match_check/](../crates/laros-types/src/match_check/mod.rs)** finds the cases that a `match` leaves out, and the arms that can never match. `cover` in [walk.rs](../crates/laros-types/src/match_check/walk.rs) is its core.
- **[packages/](../crates/laros-types/src/packages/mod.rs)** turns JavaScript's types into Laros's: those of an npm package, which `laros add` will save under `.laros/npm/`, those of the files in `bindings/`, and those of the browser, from [dom/types.txt](../crates/laros-types/src/packages/dom/types.txt). From then on, they're declarations like any other. What a class or an interface has from the one that it extends is found in [translate.rs](../crates/laros-types/src/packages/translate.rs) where both are in one file. For a parent out of another file, a package or JavaScript itself, [parents.rs](../crates/laros-types/src/packages/parents.rs) finds it.

**How this crate asks for another declaration:** through a trait, `DeclDb` in [decl/db.rs](../crates/laros-types/src/decl/db.rs), which `laros-db` implements. The trait has no function that gives somebody else's block. So a check here can't depend on one by accident: it wouldn't compile.

### laros-types: how a body is walked

`infer_body` in [infer/body.rs](../crates/laros-types/src/infer/body.rs) is the start. It does this for each declaration:

1. **It asks for the declaration's own signature,** so it knows the types of the parameters and what has to come back. Then it makes an `InferCtx`, which holds everything that's known during the walk.
2. **`check_block` goes through the statements** from top to bottom, and `check_stmt` in [stmt/mod.rs](../crates/laros-types/src/infer/stmt/mod.rs) handles each one. Tags and their attributes are in [markup/](../crates/laros-types/src/infer/markup/mod.rs).
3. **Every value goes through `check_expr` or `type_expr`** in [expr/mod.rs](../crates/laros-types/src/infer/expr/mod.rs). The first is for a value that has to be of some type, and the second only asks which type it has. Behind both is `type_expr_inner`, a `match` with an arm for every kind of expression.
4. **`check_fit_and_record`** in [fit/mod.rs](../crates/laros-types/src/infer/fit/mod.rs) compares what was found with what was expected. It writes down what the generated code will need, or gives the error.
5. **`into_result`** in [finalize/mod.rs](../crates/laros-types/src/infer/finalize/mod.rs) ends the walk. While it goes on, a type can still be open, like that of an empty list. An open one is a `Ty::Var`, and [unify.rs](../crates/laros-types/src/infer/unify.rs) keeps what's known of it. In the result there are none left.

If the parameters have defaults, or attributes have arguments, the same walk goes over the signature body first.

**Line 7 of our program** takes this way:

```text
derived number left = todos.filter((Todo t) => !t.done).length
```

1. `check_stmt` sees that a `number` is declared, and calls `check_expr` for the value.
2. The value ends in `.length`. `type_field_access` in [member/mod.rs](../crates/laros-types/src/infer/member/mod.rs) has to know first what's before the dot.
3. That's a call, so `type_call` in [call/mod.rs](../crates/laros-types/src/infer/call/mod.rs) looks at `todos.filter`. `todos` is a `List<Todo>`, and `List.lr` has a `filter`, whose `T` is `Todo` here.
4. The parameter `test` is a `boolean test(T item)`. So the lambda is checked with a `(Todo) => boolean` as its expected type, and `!t.done` has to be a `boolean`. It is.
5. The call gives a `List<Todo>`, its `length` is a `number`, and `fits` agrees.

**Where to look for what:**

| Question | Where |
|---|---|
| What does the name behind a `.` mean? | [member/mod.rs](../crates/laros-types/src/infer/member/mod.rs) |
| May a field of a union be read without a test, like `who.name`? | [member/every_case.rs](../crates/laros-types/src/infer/member/every_case.rs) |
| Do the arguments of a call fit? | [call/args.rs](../crates/laros-types/src/infer/call/args.rs), and [call/function.rs](../crates/laros-types/src/infer/call/function.rs) for the type arguments |
| Does a call give a value, an `Async` or a `Result`? | `given` in [given.rs](../crates/laros-types/src/infer/given.rs), and nowhere else. The answer depends on where the function runs and where the call stands |
| What does code know behind a test like `if (user != null)`? | [narrow.rs](../crates/laros-types/src/infer/narrow.rs), and [cases_left.rs](../crates/laros-types/src/infer/cases_left.rs) for the cases that tests have ruled out |
| What does an arm of a `match` know of the matched value? | [expr/arms.rs](../crates/laros-types/src/infer/expr/arms.rs) |
| May a value stand in a text or on the page, like `@{stock ?? "none"}`? | [inserted.rs](../crates/laros-types/src/infer/inserted.rs), and `SeveralIn` in [scope.rs](../crates/laros-types/src/infer/scope.rs) for the places that ask each value of a choice by itself |
| What does an HTML attribute take? | The table in [markup/kinds.rs](../crates/laros-types/src/infer/markup/kinds.rs) |
| Which type does a written type mean? | [decl/lower_ty.rs](../crates/laros-types/src/decl/lower_ty.rs), and [decl/type_args.rs](../crates/laros-types/src/decl/type_args.rs) for what may stand in its `< >` |
| May this object go to a package? | [infer/packages.rs](../crates/laros-types/src/infer/packages.rs) for one that's written in braces, and [fits/across.rs](../crates/laros-types/src/fits/across.rs) for two types of packages |
| May personal data go there? | [fits/labels.rs](../crates/laros-types/src/fits/labels.rs), and [fit/crossing.rs](../crates/laros-types/src/infer/fit/crossing.rs) for what leaves the app |

**Narrowing** is what a test adds to a type. In `if (user != null) { … }`, `user` is a `User` inside the braces, though it was declared as a `User?`. `NarrowEnv` keeps this for each `Place`, which is a name or a path like `user.address`. An assignment to the place ends it. A `mut` can also change before a handler runs, so inside a handler nothing is left of what a test outside said about it.

What's kept is a `Narrowed`: a type, and in `CasesLeft` which of its cases are left. Behind `if (who is Guest) { return }`, a `Visitor` is still a `Visitor`, but without its `Guest`. The next test takes its case away from what's left then. Once only a `User` is left, the type is `User`, or `User?` with a `null` beside it. `null` is a case like any other here, that of a `T?`. A field of `who` has to be in each case that's left, and a `match` on `who` needs an arm for each of those.

An arm of a `match` says the same as the test that asks for its case: in `User => who.name`, `who` is a `User`. The arms below it get what it leaves. Behind an `if` or a `match`, code knows what holds at the end of every branch that doesn't leave, like with a `return` ([narrow/branches.rs](../crates/laros-types/src/infer/narrow/branches.rs)). Code that may not run, like the right side of a `??`, is a branch like that too, beside one in which nothing happens.

**Labels** mark personal data. `Pii<string>` is a string with such a label, and the label is part of the type. So it travels with the value, and a place that takes a plain `string` refuses it.

**What's broken stays silent.** A value with an error has the type `Ty::Unknown`. `fits` says yes to it everywhere, so one mistake gives one error here, too.

### laros-types: what comes out

`InferenceResult` in [infer/result.rs](../crates/laros-types/src/infer/result.rs) has everything the walk found. It has a `BodyTypes` for the block and one for the signature body, because each counts its expressions from zero. Much of it is there for later stages:

| Field | What it says | Who reads it |
|---|---|---|
| `expr_ty` | The type of each value, with its labels | The check of the `match`es and that of the markup. Later the graph and lowering |
| `pat_ty`, `pat_cases` | The type of each pattern, and the case it means | The check of the `match`es. Later lowering |
| `local_ty` | The type of each local | The quick fix that writes a type in front of a lambda's parameter |
| `members` | What each name behind a `.` is: a field, a method, a function of the library | Later the graph and lowering |
| `narrowings`, `arm_narrowings` | What each test says, and each arm of a `match` | Later the graph and lowering |
| `blocks_that_leave` | The blocks that no code gets to the end of. Behind an `if` or a `match` holds what holds at the end of all others | Later the graph |
| `cases_left` | Which cases the tests in front of a `match` have left of its value | The check of the `match`es. Later lowering |
| `conversions`, `inner_conversions`, `error_conversions`, `read_out_of` | Where a value goes into a union, and where it's taken out again | Later lowering |
| `crossings` | The values that go to JavaScript or come from there, and have another type on that side | Later lowering |
| `instantiations`, `tag_type_args` | What the type parameters are in each use of generic code | Later lowering |
| `plain_try_sites`, `catch_blocks` | What types alone can't decide | Later the graph |
| `settled` | Names that name resolution didn't find, but the types did. Their errors go away | `file_diagnostics` |
| `compiled_against` | Every declaration that was asked for | Later the gate that decides what's compiled |
| `diagnostics` | The errors | `file_diagnostics` |

### laros-parse-back

Finds markup that a browser would build in another way than it's written. It has no list of which tag may stand where. It asks html5ever, an HTML parser that works like a browser's:

1. `markup_shape` in [build/mod.rs](../crates/laros-parse-back/src/build/mod.rs) keeps only what can change how the tags are read. Texts and classes can't, so rewording a page checks nothing again.
2. [print.rs](../crates/laros-parse-back/src/print.rs) writes that as HTML, with a number on everything, and [html.rs](../crates/laros-parse-back/src/html.rs) has it parsed.
3. [misfits.rs](../crates/laros-parse-back/src/misfits.rs) finds what ended up somewhere else than it was written.
4. [fits.rs](../crates/laros-parse-back/src/fits.rs) does the same where a component's markup meets the page that uses it.
5. [errors.rs](../crates/laros-parse-back/src/errors.rs) says it in the words of the code.

What an `@{ }` inserts, a text or markup, depends on its type. So the types come first, and this check is handed the answer.

### laros-oxc

The only crate that names Oxc, a parser of JavaScript and TypeScript. `read_typescript` in [typescript/mod.rs](../crates/laros-oxc/src/typescript/mod.rs) reads what a TypeScript file exports, and gives it back as plain data, which [js.rs](../crates/laros-oxc/src/js.rs) defines. A class comes back as two things, as in the types of a package: what an object of it has, and the class itself, which makes one. [classes.rs](../crates/laros-oxc/src/typescript/classes.rs) reads both. `mistake_in_pattern` in [pattern.rs](../crates/laros-oxc/src/pattern.rs) finds what's wrong with the text of a `regex("…")`.

### laros-db

Decides what runs, and remembers the results. It's small because the work is done elsewhere: a query mostly calls one function of another crate. It's the only crate that uses Salsa.

- [inputs.rs](../crates/laros-db/src/inputs.rs): what comes from outside, which is each file's path and text, and the list of files.
- [queries/hir.rs](../crates/laros-db/src/queries/hir.rs), with [syntax.rs](../crates/laros-db/src/queries/syntax.rs), [files.rs](../crates/laros-db/src/queries/files.rs) and [project.rs](../crates/laros-db/src/queries/project.rs) beside it: the stages up to the names. Reading `hir.rs` from top to bottom is the best way to see how they connect.
- [queries/types.rs](../crates/laros-db/src/queries/types.rs): the types. `signature` and `type_decl` say what other declarations may know of one. `decl_checks` has the errors of the declaration itself, `infer` walks its body, and `match_report` checks its `match`es. `DbDecl` implements the trait `DeclDb`.
- [queries/markup.rs](../crates/laros-db/src/queries/markup.rs): `markup_shape`, then `parse_back` for the markup inside a declaration, and `fit_checks` for where two meet.
- [queries/diagnostics/mod.rs](../crates/laros-db/src/queries/diagnostics/mod.rs): the errors. `front_end_diagnostics` collects those of a file up to the names, and `file_diagnostics` adds those of the types and the markup. `project_and_route_diagnostics` has those that only the whole project shows, like a second `session`. `placed_diagnostics` puts all of them together, takes out what an `@allow` silences, keeps one error for a line, and adds the line numbers. On the way, [names_elsewhere.rs](../crates/laros-db/src/queries/names_elsewhere.rs) adds to an unknown name the files that have it.

**How a firewall looks in code.** Lowering gives a body *and* its positions. Two tiny queries each hand out one half:

```rust
#[salsa::tracked(returns(clone))]
pub fn body<'db>(db: &'db dyn Db, item: ItemId<'db>) -> Arc<Body> {
    lowered_body_pair(db, item).0
}
```

After a comment is added, the pair is different, but `body` alone is equal. So whatever read only `body` stops there.

**What an edit costs other files.** Take two files: `lib/todos.lr` exports a record `Todo` and a function `open`, and `components/todo-list.component.lr` imports both:

| Edit in `lib/todos.lr` | What runs again for `components/todo-list.component.lr` |
|---|---|
| A comment, or a change inside the function | nothing |
| A field added to `Todo` | the types of each body that reads a field of a `Todo` or makes one. A body that only passes one on isn't checked again |
| Another type for a parameter of `open` | the types of each body that calls it |
| Another function exported | its imports, which come out equal, so nothing after them |
| `open` renamed | its imports, its names, its types and its errors. It now has one: "There's nothing called `open` in `lib/todos.lr`" |

**When you add a query, ask what it reads.** A query that reads a file's whole item tree runs again when any declaration in that file changes. That's why there's a small one, `item`, which hands out one declaration: a query about that one asks `item`, and runs again only when that one changes.

`LarosFile` in [laros_file.rs](../crates/laros-db/src/laros_file.rs) is worth copying as a technique. Only a file whose path makes it Laros source can become one, and the database parses nothing else. So code that uses the database can't send a stylesheet to the parser by mistake: it wouldn't compile.

### laros-cli

The `laros` command. So far it can `check` a project, `explain` a code, and print its `help`. [walk.rs](../crates/laros-cli/src/walk.rs) reads the files of a folder into a `LarosDb`, and leaves out folders like `node_modules/`. [check.rs](../crates/laros-cli/src/check.rs) asks for `placed_diagnostics` and prints them, for people or as JSON. If there's an error, the exit code is 1.

## 5. Code from other languages

The compiler knows what people bring along from TypeScript, React, Python, C#, Go and more. Each word or sign has a row in a table, in [words/rows](../crates/laros-diagnostics/src/words/mod.rs), with a fixed message:

```text
error[S159]: Laros doesn't have `? :` (components/tern.component.lr:2).
           2 |   string s = left == 0 ? "All done" : "Some left"
             |                        ^
             Use `if` and `else`. They can give you a value, too, for example:
             `if (open) "yes" else "no"`.
```

Some forms need code to be recognized. Their modules in `crates/laros-syntax/src/parser` have names alike:

- `foreign`: a type and a name written as in another language, like `string[] names`, wherever the two can stand.
- `foreign_…` in the other folders: one more form of another language, like a declaration or an operator.
- `parts`: a value taken apart, like `{ id, title }`, and where a type of TypeScript's ends.
- `borrowed`: a statement that only other languages have, like `try`.
- `misread`: a variable declared as in another language, like `let x = 3`.
- `misplaced`: what Laros has, where it can't stand.
- `misspelled`: a keyword of Laros, spelled wrong.

See [errors.md](./errors.md) for which mistakes get a message of their own.

## 6. The tests and tools

A **snapshot** is a file with the expected output, which a test compares against. A parser test of correct code has one, with the source, the whole tree and every error. So does one test for each way the parser recovers.

| Kind | Where | What it protects |
|---|---|---|
| Parser | [parser_tests/](../crates/laros-syntax/tests/parser_tests/main.rs) | The whole tree and every error for one input. By far the largest suite |
| Lexer and typed access | [lexer_tests/](../crates/laros-syntax/tests/lexer_tests/main.rs), [ast_views/](../crates/laros-syntax/tests/ast_views/main.rs) | Token lists, and the typed access to the tree |
| Bodies and names | [hir_tests/](../crates/laros-hir/tests/hir_tests/main.rs) | Item trees, bodies, resolutions, and the standard library's table against the spec's |
| Types | [type_decls/](../crates/laros-db/tests/type_decls/main.rs), [type_infer/](../crates/laros-db/tests/type_infer/main.rs) | The types and the exact errors of small programs. The first is about declarations, the second about the code in bodies |
| Markup | [markup_as_written/](../crates/laros-db/tests/markup_as_written/main.rs), [html5lib_tests/](../crates/laros-parse-back/tests/html5lib_tests/main.rs) | What a browser would build in another way. And that html5ever reads HTML as the standard's own tests say |
| TypeScript | [typescript_exports/](../crates/laros-oxc/tests/typescript_exports/main.rs) | What's read of a file of types |
| Name errors | [name_errors/](../crates/laros-db/tests/name_errors/main.rs) | The exact message and fix, in whole projects |
| Firewall | [firewall_tests/](../crates/laros-db/tests/firewall_tests/main.rs) | Exactly which queries run after an edit, like the tables above |
| Sentences | [all_messages.rs](../crates/laros-diagnostics/tests/all_messages.rs), [word_table/](../crates/laros-diagnostics/tests/word_table/main.rs) | Every sentence, written out once |
| Mistakes and words | [wrong_programs/](../crates/laros-db/tests/wrong_programs/main.rs), [word_errors/](../crates/laros-db/tests/word_errors/main.rs) | The programs in [laros-test-support/programs/](../crates/laros-test-support/programs) get the errors they name, and each word of the table works in every place |
| What's printed | [printed_errors.rs](../crates/laros-db/tests/printed_errors.rs), [cli_tests.rs](../crates/laros-cli/tests/cli_tests.rs) | Whole outputs, as `laros check` prints them |
| Correct programs | [correct_programs/](../crates/laros-db/tests/correct_programs/main.rs) | Correct Laros that *looks* foreign gets no error |
| The spec's examples | [doc_examples/](../crates/laros-syntax/tests/doc_examples/main.rs), [and with names](../crates/laros-db/tests/doc_examples/main.rs) | The Laros examples in `design.md` behave as the document says |
| Random inputs | [random_inputs/](../crates/laros-syntax/tests/random_inputs/main.rs), [random_projects/](../crates/laros-db/tests/random_projects/main.rs) | What must hold for *any* input |

**How the random tests work.** They make up thousands of texts per run, in three ways: written from the spec's grammar by [fuzz/generate/](../crates/laros-test-support/src/fuzz/generate/mod.rs), made by damaging real examples, or mixed from the texts in the compiler's own tests. Nobody writes down the expected output. The tests check properties instead:

- Nothing crashes or hangs, and the tree gives back the input exactly.
- Correct text, written from the grammar, has no error.
- If anything in the tree is wrong, there's an error. No file is wrong in silence.
- After any edit, the database gives the same answers as a fresh one.
- Twice the text takes about twice the time.

The "random" inputs are the same in each run, since the seed comes from the test's name. A failure prints a shortened input and the command that repeats it.

```bash
INSTA_UPDATE=no cargo test --workspace                  # everything; snapshots are never changed
cargo test -p laros-db --test firewall_tests            # one suite
cargo test --config .cargo/full-check.toml --workspace  # lightly optimized: slower to build, faster to run
LAROS_FUZZ_CASES=20x cargo test -p laros-syntax --test random_inputs   # 20 times as many inputs
LAROS_FUZZ_SEED=0x2a cargo test -p laros-syntax --test random_inputs   # other inputs
cargo insta review                                      # look at changed snapshots, one by one
```

CI runs formatting, Clippy, all tests and the `xtask` checks on Linux and Windows.

**The three helper crates:**

- **[laros-docs](../crates/laros-docs/src/lib.rs)** finds every Laros example in `design.md`. It depends on no compiler crate, on purpose: `xtask` uses it and also generates part of `laros-syntax`, so it has to build when `laros-syntax` doesn't.
- **[laros-test-support](../crates/laros-test-support/src/lib.rs)** has the shared checks and the random tests.
- **[xtask](../crates/xtask/src/main.rs)** has the commands for maintenance. `cargo xtask codegen` makes the typed tree access from `laros.ungram`, and `dom-types` the browser's types from a file of TypeScript's. `doc-examples` counts the spec's examples. `toc` refreshes a table of contents that agents use. `citations` checks that every section of the spec that a comment names exists. `features` checks `laros-workspace-features`.

## 7. How would I…?

### Start on the graph

What to build, in which order and when it's done is in the [plan of the graph](./graph-plan.md). In the spec, start with The graph → 20. Nodes and bodies, which explains the words. How the compiler builds it is in Compiler, from 13. The fact engine on.

This is what the stages before it hand you:

- **Per declaration**, from `laros-db`: `body` and `body_resolution`, `body_kinds`, and `infer` with everything in the table of `InferenceResult`. `ItemId::new(db, key)` gives the id of any `ItemKey`, so these work for a declaration of another file, too.
- **What a call calls:** for a plain name, `expr_resolutions` in the resolved names. For one behind a `.`, `members` in the types. Where that says `ProjectMember`, as for `db.todos.list`, it's in `member_resolutions` of the resolved names.
- **Whose data it is:** the labels are in the types. What goes straight from a body to a package or another service is checked already. What a function that's called does with it isn't, since the types never look into the block of another function.

This is what waits for you:

- **`plain_try_sites`**: each `call()?` where the types can't tell whether the call can fail.
- **`catch_blocks`**: the `@catch` blocks. The type of their error depends on everything in the boundary that can fail, so the types leave them out for now.
- **The markup of a page in its layouts.** `laros-parse-back` checks where two components meet, but no query knows which layouts a page has.
- **Where a library function runs.** The names table of the spec says so, in its column "Runs". Neither `table.rs` nor the `.lr` files have it yet. Only `http` and `redirect` have a check of their own, in [call/places.rs](../crates/laros-types/src/infer/call/places.rs).

And this is how a new stage fits in:

- **A crate of its own, without Salsa,** which asks for the rest through a trait, as `laros-types` does with `DeclDb`. The queries go into `laros-db`.
- **No positions,** as everywhere. An error is a `Diagnostic` with an anchor that names a node of the body. The errors of one declaration go into `file_diagnostics`, and those of the whole project into `project_and_route_diagnostics`.
- **Silence about what's broken:** `Refused` and `Missing` nodes, names that resolve to `Unknown`, and the type `Ty::Unknown`. Each has its error already.
- **The firewall:** of another declaration, read its signature or its summary, and never its body. Then an edit inside a function stays in that function, unless its summary changes.
- **Walking a body:** `laros_hir::visit` has a visitor that misses nothing.

### Run it on a project

```bash
cargo run -p laros-cli -- check path/to/project
cargo run -p laros-cli -- check path/to/project --json
cargo run -p laros-cli -- explain S021
```

`check` reads every file below the folder. The folders in it matter, since a file's path decides what kind of file it is. So put the program from section 2 into `components/todo-list.component.lr` of an empty folder, and check that folder.

### See the tree, the names or the types of a file

No command prints these. Save this as `crates/laros-db/examples/show.rs`:

```rust
use laros_base::FilePath;
use laros_db::{LarosDb, placed_diagnostics};
use laros_diagnostics::{CommandKind, render_terminal};
use laros_syntax::parse_file;

fn main() {
    let arg = std::env::args().nth(1).expect("the file's path");
    let text = std::fs::read_to_string(&arg).expect("a file of text");
    let path = FilePath::new(&arg).expect("a path from the project's root");
    println!("{}", parse_file(&path, &text).dump_tree());

    let mut db = LarosDb::new();
    db.set_file(path, text);
    let errors = placed_diagnostics(&db, CommandKind::Check);
    print!("{}", render_terminal(&errors));
}
```

Then run `cargo run -p laros-db --example show -- components/todo-list.component.lr`. For bodies and names, call `body(…).dump()` and `body_resolution(…).dump()` for each item of `file_items(…)`. For types, call `infer(…)` and print each type in `block.expr_ty` with `print_ty`.

### Find out why a program gets an error

1. Take the code from the message, like `S021`, and find its row in [code/](../crates/laros-diagnostics/src/code/mod.rs). `meaning` and `explain` say what it's for.
2. Search `crates/*/src` for `S021::`. A code with only one sentence is written `F006 {` instead. Nearly all `S` codes are in `laros-syntax`, `F` codes in `laros-hir`, `T` codes in `laros-types`, and `H` codes in `laros-parse-back`.
3. If the message is about a word of another language, like `S159`, search `words/rows/` in `laros-diagnostics` for the word. The row's place gives the code.
4. If there are many places, search the tests for the code and find an input like yours. The test's name says what was intended.
5. Look at the tree, as above. An `ERROR` node, or a node you didn't expect, shows where the parser went another way.
6. For a `T` code, find out which type the value got. Put it where another type is expected, like `string x = …`, and the error names it.

### Change an error's text

1. Edit the sentence in `messages/*.rs` or `words/rows/` of `laros-diagnostics`. A phrase that fills a hole is in `note/`.
2. Holes have names, like `«close»`. If you add or rename one, the compiler points to every place that reports the message.
3. If `design.md` prints the message, change it there too, or a `doc_examples` test fails.
4. Run `cargo test --workspace --test all_messages --test word_table`, and read each change to the snapshots. The programs in `laros-test-support` name a message and don't repeat its text, so they stay as they are.

### What tells you if you forget something

Most of what you add has to stand in more than one place. Usually a test or the compiler names the place that you forgot, but not always. The parts below say how each is added.

| You add | Where | What tells you | What nothing tells you |
|---|---|---|---|
| A library function | A file in `std_lib/files/`, and the spec | Tests that compare the two | That it needs `@leaves`, because it sends data away |
| An option of one | The same line, and the spec | The same tests | That it takes a function which is kept for later |
| A library type | `table.rs`, a file in `std_lib/files/`, and the spec | The same tests, and a snapshot of what each type can do | |
| A message | `messages/` | The snapshot of all sentences | That no code reports it |
| An attribute | `attributes.lr`, and the spec | Tests that compare the two | That no check reads it |
| A kind of expression | `Expr` in `body/model/mod.rs` | The compiler | That it gives one of several values, like an `if` |

### Add a message

A message stands under a code. Here's `S178`, the code for a `newtype` written wrong. It has a sentence for each mistake.

1. **The sentence**, in [messages/declarations.rs](../crates/laros-diagnostics/src/messages/declarations.rs):

   ```rust
   S178 {
       Parentheses {
           holes: [],
           text: "The type that a `newtype` is made of goes in parentheses",
           help: ["Write it this way, for example: `newtype Email(string)`."],
           quick_fix: 0 => "writes the parentheses instead of the `=`, where nothing else stands there",
       }
       …
   ```

   A new one goes beside it, with a name of its own. A quick fix is optional.
2. **The place that reports it**, in [decls/newtype.rs](../crates/laros-syntax/src/parser/decls/newtype.rs): `p.error_with_changes(S178::Parentheses {}, whole, changes)`, or `p.error_at(…)` with no quick fix.
3. **A program**, in [programs/mistakes/type_declarations.txt](../crates/laros-test-support/programs/mistakes/type_declarations.txt):

   ```text
   === A newtype with a colon, or with nothing in front of its type
   From: slips.
   --- wrong
   «newtype Email: string»
   !! S178.parentheses
   «newtype Price number»
   !! S178.parentheses
   --- after the quick fix
   newtype Email(string)
   newtype Price(number)
   ```

   `«…»` is what the error marks, and `!!` names it. Add code that's correct and looks like the mistake, under `--- lookalike`. A new mistake must have one.
4. **Run** `cargo test --workspace --test all_messages --test wrong_programs --test parser_tests`. The snapshot of all sentences has the new one. Read the change, and then take it with `cargo insta review`. A parser test that expected the old message fails, so give it the new one.

**For a mistake that types show,** the sentence goes into a file of `messages/infer/`, or into [messages/types.rs](../crates/laros-diagnostics/src/messages/types.rs) if it's about a declaration. A walk through a body reports it with `self.emit_expr(expr_id, T014::Near { … })`, as in [member/unknown.rs](../crates/laros-types/src/infer/member/unknown.rs). Its tests are rows in `type_infer/` or `type_decls/`, wrong code and correct code beside each other.

Nothing notices a sentence that no code reports, so look for its name once you're done.

A new **code** needs two things more: its row in [code/](../crates/laros-diagnostics/src/code/mod.rs), and its line in [codes.list](../crates/laros-diagnostics/codes.list). Take the next free number. A code is never used twice.

### Add a word of another language

This is the easiest thing to add. There's no parser code. Here's `unless`:

1. **A row**, in [words/rows/statements.rs](../crates/laros-diagnostics/src/words/rows/statements.rs):

   ```rust
   word(&["unless"], LACKS, Conditions, &[
       "Use `if`, put a `!` in front and the whole test in parentheses, for example: `if (!(a == b)) { … }`.",
   ]).reads(ReadAs::If),
   ```

   It has the words, what's wrong, the topic for `laros explain`, and a line for each thing to do. `.reads(…)` says how the parser goes on behind the word: here, as behind an `if`. `.swap("else if")` would add a quick fix that writes that instead of the word.
2. **A program**, in [programs/words/statements.txt](../crates/laros-test-support/programs/words/statements.txt):

   ```text
   === statement: unless
   --- wrong, in a function
   «unless» (a == b) {
     log.info("a")
   }
   --- corrected
   if (!(a == b)) { log.info("a") }
   --- lookalike, lib/a.lr
   function number f(number unless) { return unless + 1 }
   ```

   The title is the place and the words. The lookalike shows that your own names may still be called so.
3. **Run** `cargo test --workspace --test word_table --test word_errors --test wrong_programs`. The snapshot of all rows has the new one, so take it as above. `word_errors` tries the word in every place where such a word can stand.

A row is only asked for where Laros's own grammar has failed, so it can't change what correct code means.

### Add a keyword

First decide which kind. A **reserved** word can never be a name again. A **contextual** one still can, but the parser needs a rule that tells the two apart, for as long as the language lives.

**Reserved:**
1. The spec's Keywords section.
2. [syntax_kind.rs](../crates/laros-syntax/src/syntax_kind.rs): a line in the list of keywords, and `can_end_statement` if a statement can end with it. A test there says "exactly 30".
3. `parse_keyword_stmt` and `at_stmt_start` in [stmt/mod.rs](../crates/laros-syntax/src/parser/stmt/mod.rs), or [decls/dispatch.rs](../crates/laros-syntax/src/parser/decls/dispatch.rs) for a declaration.
4. Any place that uses the word as a name today: the spec's examples, the standard library's table, and the word lists of the random tests ([words.rs](../crates/laros-test-support/src/fuzz/words.rs), [smooth_words.rs](../crates/laros-test-support/src/fuzz/smooth_words.rs)).

**Contextual, for a statement:** `contextual_stmt_from` in [stmt/contextual.rs](../crates/laros-syntax/src/parser/stmt/contextual.rs), and `KEYWORDS` in [stmt/misspelled.rs](../crates/laros-syntax/src/parser/stmt/misspelled.rs), so that a typo in the word is found.

**Contextual, for a declaration:** it goes into four lists. The compiler doesn't tell you when you forget one, but the tests in [decls/dispatch/tests.rs](../crates/laros-syntax/src/parser/decls/dispatch/tests.rs) name the list that lacks it.

1. `DeclWord` in [decls/dispatch.rs](../crates/laros-syntax/src/parser/decls/dispatch.rs), so that the parser reads it.
2. `KEYWORDS` in [stmt/misspelled.rs](../crates/laros-syntax/src/parser/stmt/misspelled.rs), so that a typo in the word is found.
3. `DECLARED` in [cursor/missing.rs](../crates/laros-syntax/src/parser/cursor/missing.rs), if a name follows the word, so that a missing name is said well.
4. `FILE_WORDS` in [laros-docs/src/entry.rs](../crates/laros-docs/src/entry.rs), so that the tests read the spec's examples of it.

A contextual word goes into the list in `smooth_words.rs` too, so that the random tests also use it as a plain name.

### Add a syntax form

Say, a new statement:

1. The grammar in `design.md`, with an example. The example is a test from then on.
2. A node kind in [syntax_kind.rs](../crates/laros-syntax/src/syntax_kind.rs) and its shape in [laros.ungram](../crates/laros-syntax/laros.ungram). Then run `cargo xtask codegen`. A test fails if you do only one of the two.
3. The parser: a function in [stmt/](../crates/laros-syntax/src/parser/stmt/mod.rs), called from `parse_stmt`. If it shows nothing in a body, like an assignment, add it to `shows_nothing` in [stmt/returns.rs](../crates/laros-syntax/src/parser/stmt/returns.rs): nothing reminds you.
4. The body: a new case in `Stmt` in [body/model/mod.rs](../crates/laros-hir/src/body/model/mod.rs), and its lowering in [lower_stmt.rs](../crates/laros-hir/src/body/lower_stmt.rs). The compiler and Clippy then point to most other places that need it, because Clippy objects to catch-all `_ =>` arms on enums.
5. Its names, in [resolve/stmt.rs](../crates/laros-hir/src/resolve/stmt.rs).
6. The random generator ([generate/statements.rs](../crates/laros-test-support/src/fuzz/generate/statements.rs)). The test `well_formed_text_holds_every_kind_of_node` fails until it writes the new form.
7. Snapshots of the correct form, and the exact errors for the ways to get it wrong.

**A declaration** shares steps 1, 2, 6 and 7, and its word is added as above. Start with its kind in `ItemKind` in [item.rs](../crates/laros-base/src/item.rs): the compiler then asks for its `Signature` in the item tree, its body and most of the rest, and the tests for the word lists. Nothing asks for these:

- `first_letter` in [validate/names.rs](../crates/laros-syntax/src/validate/names.rs), if it has a name. Its `match` ends in `_ => return None`, so either first letter passes.
- `visibility` in [exports.rs](../crates/laros-hir/src/exports.rs), if a server, `db/`, route or content file shares it without `export` or `expose`, and it isn't a type.
- `takes` in [used_as.rs](../crates/laros-hir/src/resolve/elsewhere/used_as.rs), if its name can be a value or follow `impl`, so that a missing import is offered.

### Add an expression

1. The syntax, as above.
2. A new case in `Expr` in [body/model/mod.rs](../crates/laros-hir/src/body/model/mod.rs), and its lowering in [lower_expr.rs](../crates/laros-hir/src/body/lower_expr.rs).
3. Now the compiler names each `match` that lacks it: two in `laros-hir`, for walking a body and for its names, three in `laros-types`, and one in `laros-parse-back`. The one that says what the expression means is `type_expr_inner` in [infer/expr/mod.rs](../crates/laros-types/src/infer/expr/mod.rs).
4. If it gives one of several values, as `if` and `??` do, add it to `given_by` in [body/values.rs](../crates/laros-hir/src/body/values.rs). Nothing asks for that. Without it, a check that wants to look at each of the values sees only the whole.

### Add a function to the standard library

1. The spec: a row in the names table (API reference → The names table), and one in the table of its chapter.
2. The declaration, in the file of its type or module in [std_lib/files/](../crates/laros-hir/src/std_lib/files). The braces stay empty.
3. Its marks, from the table below.
4. `cargo test -p laros-hir --test hir_tests std_library`. This compares the files with the spec, in both directions, and names the row or the line that's missing.

The types need nothing more: a call of it is checked like any other. Only a few functions can't be declared, because their types depend on the place of the call, like `Async.all`. They have code of their own in [infer/call/](../crates/laros-types/src/infer/call/mod.rs).

**If the function sends what it's given to another service, it needs `@leaves`, and nothing reminds you.** Without the mark, the checker takes it for a function that works something out. A record with a `Pii<string>` in it then goes in without an error, and leaves the app. `http.post` has the mark, so it refuses such a record.

**An option** is a parameter with a default: `string id(number length = 21)`. A call passes it by its name. Where no default makes sense, write `@option` in front, and a call has to pass it. If it takes a function that only runs later, like the `onDone` of `action`, it also needs a line in [keeps.rs](../crates/laros-hir/src/std_lib/keeps.rs), and nothing asks for that either.

**The marks,** which are declared at the end of [attributes.lr](../crates/laros-hir/src/std_lib/files/attributes.lr):

| Mark | Write it when | If you forget it |
|---|---|---|
| `@leaves` on a function | What it's given goes to another service | Nothing tells you |
| `@passed` on a function | Its result may only be passed straight on, like that of `password.reveal(…)` | Nothing tells you |
| `@plain` on a parameter | The value goes into a log or to the project's own code, and not into the result. In a module that does more than work something out, like `http`, every parameter counts as `@plain`. `works_out` in `library.rs` lists the other modules | A test tells you if the parameter is called `reason`. Otherwise nothing does |
| `@written` on a parameter | It takes only a text that's written right in the call, like a reason | Nothing tells you |
| `@option` on a parameter | It's an option without a default | Nothing tells you |
| `@body` on a function | Its parameter `body` is what a request or an answer sends | A test tells you |
| `@json`, `@form` on a function | It writes its arguments as JSON, or reads its result from a form | Nothing tells you |
| `@test` on a function | Only tests may call it | A test tells you, by the column "Runs" of the spec |
| `@mocks` on a function | Its first argument names a function of the project that it answers for, like `network.fail(…)` | Nothing tells you |
| `@updates("append")` on `appended` | There's a second name that changes the `mut` instead of giving a copy | The comparison with the spec tells you |
| `@many` on a function | Its last parameter, a list, takes its items one by one, like `math.max(a, b, c)` | The comparison with the spec tells you |
| `@events` on a component | Its tag takes `on:` with every event of the browser, like `<Window>` | Nothing tells you |
| `@provides` on a record | Code gets one with `uses`, like `uses Location` | Nothing tells you |

### Add a type or a module to the standard library

1. A row in the spec's names table (API reference → The names table).
2. An `entry(…)` in [std_lib/table.rs](../crates/laros-hir/src/std_lib/table.rs), in alphabetical order with capitals first.
3. Its declaration. A type with functions, and a module, get a file of their own in `std_lib/files/`, and a line in `SOURCES` in [library.rs](../crates/laros-hir/src/std_lib/library.rs). A type without functions goes into the file of its topic, like `failures.lr`.
4. If it isn't plain data, its line in the lists of [std_lib/mod.rs](../crates/laros-hir/src/std_lib/mod.rs): whether it's live, and whether it has an `==` and a JSON form.
5. If it replaces something people know from elsewhere, a row in [words/rows](../crates/laros-diagnostics/src/words/mod.rs), as above.
6. `cargo test -p laros-hir --test hir_tests std_`. It compares the table and the files with the spec. For a new type, the snapshot of [what_each_type_can_do.rs](../crates/laros-hir/tests/hir_tests/std_library/what_each_type_can_do.rs) has a new line. If that says "is plain data" and it isn't, you forgot step 4.

### Add an attribute

1. A row in the spec's table (Language specification → Attributes → The attributes).
2. A function in [attributes.lr](../crates/laros-hir/src/std_lib/files/attributes.lr). `@on(…)` in front says what the attribute goes on, and `@holds(…)` which types a field with it can have. Its parameters are the attribute's arguments. That's enough for the errors about a wrong place and wrong arguments.
3. The check that gives it a meaning. If it's about a declaration, it goes beside those in [decl/attributes.rs](../crates/laros-types/src/decl/attributes.rs). Nothing tells you if this is missing: people could write the attribute, and it would do nothing.
4. `cargo test -p laros-db --test doc_examples attribute_tables`. It compares the file with the spec's table.

### Add a setting

1. A row in [settings/table.rs](../crates/laros-hir/src/settings/table.rs), under its block: what it takes, its default, `V1` or `Later`, an example, what it's for, and other tools' names for it. The check of `app.config.lr` reads the table.
2. A row in the spec's tables (API reference → 17. Configuration). [doc_examples/settings.rs](../crates/laros-db/tests/doc_examples/settings.rs) compares the two.
3. The values it takes and doesn't, in [config_errors/each_setting.rs](../crates/laros-db/tests/name_errors/config_errors/each_setting.rs). A test names each setting that has no row.
4. If it has a message of its own, add it to the list in [code_in_the_messages/mod.rs](../crates/laros-db/tests/name_errors/code_in_the_messages/mod.rs), and a row beside it in `settings.rs`, which tries the code that the message says to write.

### Add a check

First decide where it goes:

- **What the tree shows,** like the order of a body's parts: [validate.rs](../crates/laros-syntax/src/validate.rs).
- **What a kind of file may hold:** [misplaced.rs](../crates/laros-hir/src/misplaced.rs).
- **What a name means:** [resolve/](../crates/laros-hir/src/resolve/mod.rs).
- **What a declaration's types say,** without its block: `compute_decl_checks` in [decl/checks.rs](../crates/laros-types/src/decl/checks.rs). There's a branch for each kind of declaration.
- **What the types in a body say:** at the place in [infer/](../crates/laros-types/src/infer/mod.rs) that handles this kind of statement or expression.

All of these are already collected. A check that's a stage of its own is a query in `laros-db`, and its errors also go into `file_diagnostics` in [queries/diagnostics/mod.rs](../crates/laros-db/src/queries/diagnostics/mod.rs). Its message is added as above.

## 8. An honest assessment

**Solid:**

- **The layering.** Dependencies go one way, and each stage has one job. The graph has a clear place to go: after `infer`.
- **The incremental part.** The no-positions rule is followed, and the firewall tests check it by listing exactly what ran.
- **The random tests.** They check strong properties, and each failure can be repeated.

**Hard to follow:**

- **The state of the parser and of the types.** `Parser` and `InferCtx` are two structs with dozens of fields. Many are caches, or notes that one check leaves for another. So what a function does can depend on something that was read much earlier.
- **Order matters, and the order is only code.** `parse_stmt` and `parse_file_item` try about a dozen things in turn. Moving one can change what some other mistake says.
- **What the library is stands in several places:** the table of names, the `.lr` files, the lists in `mod.rs`, and `keeps.rs`. Tests hold most of it against the spec, but not the marks that protect data.
- **The comments point into a very long document.** The references are checked, but you often need the spec open to understand a rule.

**Surprising:**

- **Finding mistakes is far ahead of everything else.** Nobody has run a Laros program yet. The graph, code generation and the runtimes are where the design is still untested.
- **Some of the result of `infer` has no reader yet.** It was written down for the graph and for lowering. Tests check it, but only its first real use will show whether it's what those stages need.

Small things that were left alone on purpose, with where they are, are listed in [later.md](./later.md).

## 9. Glossary

| Word | Meaning here |
|---|---|
| **Anchor** | Where an error points: a range of bytes, or "expression 8 of this body" |
| **Arena, `Idx`** | A list that owns nodes, and an index into it |
| **Backdating** | A query ran again, gave the same result, and so nothing that depends on it runs |
| **Contextual keyword** | A word that's a keyword in some places and an ordinary name elsewhere |
| **Conversion** | A place where a value goes into a union, so the generated code has to wrap it |
| **Crossing** | A value that goes to JavaScript or comes from there, and has another type on that side |
| **CST** | Concrete syntax tree: the tree of stage 2, with every byte |
| **Firewall** | A query that exists so that changes stop at it |
| **Fits** | A value of one type can go where another type is expected |
| **Foreign** | Written as in another language |
| **HIR** | The item tree and the bodies, as opposed to the syntax tree |
| **Hole** | An `@{…}` in a string or in quoted text. Also a named gap in an error's text, like `«close»` |
| **Label** | A type around another one that marks personal data, like `Pii<string>` |
| **Lost** | A declaration or an import whose name an error swallowed |
| **Lowering** | Turning one form into a simpler one; here, tree to body |
| **Mark** | An attribute in the library's own files, like `@leaves` |
| **Narrowing** | What a test says about the type of a name, for the code behind it |
| **Refused** | Understood, but not Laros. It has its error, and later stages skip it |
| **Suspect** | An opening bracket or tag that the first parse found unclosed |
| **`Ty::Unknown`** | The type of what has an error already. It fits everywhere |
| **`Ty::Var`** | A type that's still open during the walk through a body |
| **Trivia** | Spaces, line breaks and comments: kept in the tree, ignored by the grammar |
| **Waiting** | A name that only the types can judge, like a union's case |
