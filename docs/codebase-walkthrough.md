# A walk through the Laros codebase

This is meant to be read once, from top to bottom, in about half an hour. It describes the code at commit `8720f4f5` (27 December 2026). All output shown is real. `…` marks what was cut.

**Errors are short, fixed messages**, as described in [errors.md](./errors.md). Section 5 is about code from other languages.

Where the code and the spec ([design.md](./design.md)) differ, this describes the code and mentions the difference.

## 1. The big picture

**What exists is the front end of a compiler.** It reads `.lr` files, builds a syntax tree for each, works out what every name refers to, and lists the mistakes it finds. It does this incrementally: after an edit, it redoes only the work that the edit affects.

**What doesn't exist yet:**

- **Type checking.** `todos.fliter(…)` gets no error today, because only the type of `todos` says which members it has.
- **Everything after it:** code generation, the server and browser runtimes, the formatter and the language server.
- **The `laros` command.** The front end is a library. Its last function, `placed_diagnostics`, is called only by tests, so nothing in the repo runs it on a file for you. Section 7 has a short program that does.

The [implementation plan](./implementation-plan.md) has eight phases. Phase 0 is done, phase 1 (this front end) is built and being finished, and phases 2 to 7 haven't started. The README's list of crates is a plan too: 12 of the crates it names don't exist.

An arrow below means "uses":

```mermaid
flowchart TD
  db["laros-db<br/>runs the stages, and only when needed"] --> hir["laros-hir<br/>declarations, bodies and names"]
  db --> syntax["laros-syntax<br/>text to tree"]
  hir --> syntax
  hir --> diag["laros-diagnostics<br/>errors as data, and their wording"]
  db --> diag
  syntax --> diag
  diag --> base["laros-base<br/>small shared types"]
  support["laros-test-support<br/>random tests"] --> docs["laros-docs<br/>reads design.md"]
  xtask["xtask<br/>maintenance commands"] --> docs
```

`laros-syntax`, `laros-hir` and `laros-db` also use `laros-base` directly. The tests of `laros-syntax` and `laros-db` use `laros-test-support` and `laros-docs`, and those of `laros-diagnostics` use `laros-test-support`.

By size, `laros-syntax` is about half of all source code, and `laros-hir` comes second. `laros-db` is tiny, though it ties everything together. There's more test code than source code.

## 2. One program, through every stage

This is `components/todo-list.component.lr`. It's correct:

```text
record Todo {
  string title
  boolean done
}

component TodoList(List<Todo> todos) {
  number left = todos.filter((Todo t) => !t.done).length
  <p>@{left} left</p>
  for (Todo t of todos) {
    <li>@{t.title}</li>
  }
}
```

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
EXPR_STMT@145..164
  ELEMENT@145..164
    START_TAG@145..148
      LT@145..146 "<"
      TAG_NAME@146..147 "p"
      GT@147..148 ">"
    CONTENT@148..160
      INSERTION_EXPR@148..155
        AT_BRACE@148..150 "@{"
        EXPR_STMT@150..154
          PATH_EXPR@150..154
            NAME@150..154 "left"
        R_BRACE@154..155 "}"
      MARKUP_TEXT@155..160 " left"
    END_TAG@160..164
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
  l1: Local { name: Name("left"), origin: Value(Const) }
  l3: Local { name: Name("t"), origin: ForItem }
stmts:
  s1: Value { kind: Const, ty: Idx(0), local: Idx(1), init: Some(Idx(7)), … }
  s4: For { local: Idx(3), ty: Idx(2), items: Idx(9), key: None, body: Idx(1) }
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

**Name resolution** decides what each name means. For the component's body (the notes on the right were added here):

```text
expr_resolutions:
  e0: Local(Idx(0))          todos  →  the parameter
  e2: Local(Idx(2))          t      →  the lambda's parameter
  e8: Local(Idx(1))          left   →  the value above
type_resolutions:
  t0: Std(StdId { name: "number", kind: Type })
  t1: Item(ItemKey { …, kind: Record, name: Ident(Name("Todo")), … })
```

`filter`, `length` and `title` are missing because they're members, which wait for types.

### Stage 6: errors, and what an edit costs

The program has no mistakes, so its list of errors is empty. What's worth seeing is what runs again after an edit. Every stage is a **query**: a function whose result is remembered. This was measured for the file above:

| Edit | Parse and lower again | Names resolved again | Errors collected again |
|---|---|---|---|
| A comment and a blank line above everything | yes | none | no |
| `left` → `to do` in the `<p>` | yes | the component's block | yes |
| A field added to `Todo` | yes | the record's signature | yes |
| The component renamed | yes | all four bodies | yes |

> **Idea: stop as soon as a result comes out the same.** A library called Salsa remembers each query's result, and which other queries it read. After an edit it runs the affected queries again, but if one gives the same result as before, whatever depends on it isn't run. The comment changes the tree, so the file is parsed and lowered again. The item tree, the bodies and the parser's errors come out equal, and everything stops there. The code calls such a stopping point a *firewall*, and the early stop *backdating*.

An edit always costs one full parse of its file, and lowering of all its bodies. What it costs *other* files is in section 4, under laros-db.

## 3. The same program, with a mistake

Now the `)` after `!t.done` is missing on line 7:

```text
  number left = todos.filter((Todo t) => !t.done.length
  <p>@{left} left</p>
  for (Todo t of todos) {
```

**Found.** Inside `( )` a line break ends nothing, so the parser reads past the end of the line. After the lambda it expects `,` or `)`, and finds the `<` of `<p>`. This first attempt goes badly. It does say that the `(` is never closed, but it skips everything up to the loop's `{`:

```text
ERROR@144..187
  LT@144..145 "<"
  ATTR_NAME@145..146 "p"
  …
  KW_FOR@166..169 "for"
  …
```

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
    message: S021.bracket { open: Quote(… 114..115), close: Text(")") },
    anchor: Syntax { file: "components/todo-list.component.lr", range: 114..115 },
    edit: Some(…),   // write a `)` at 141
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
           7 |   number left = todos.filter((Todo t) => !t.done.length
             |                             ^
             Add the missing `)`.
1 error
Read more: laros explain S021
```

`!t.done.length` is still wrong, since a boolean has no length. Nothing says so, because that needs types.

**A mistake from another stage.** With `@{lefts}` in the `<p>`, the syntax is right, so the parser has nothing to say. Name resolution finds nothing, and reports `F007`:

```text
error[F007]: There's nothing called `lefts` here (components/todo-list.component.lr:8).
           8 |   <p>@{lefts} left</p>
             |        ^^^^^
             Did you mean `left`?
```

Its place isn't a byte range but "expression 8 in the block of `TodoList`". So the error, too, survives a comment added above it: only its line number is worked out again.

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
- [code/](../crates/laros-diagnostics/src/code/mod.rs) is the table of codes. `S` is syntax, `F` is files and names, `G` is the config file, and `H` is markup and accessibility.
- [messages/](../crates/laros-diagnostics/src/messages/mod.rs) has the sentences, one file for each area. [words/rows/](../crates/laros-diagnostics/src/words/mod.rs) has the table of words from other languages. [note/](../crates/laros-diagnostics/src/note/mod.rs) has the phrases that fill a hole of a message, like "after this text".
- [codes.list](../crates/laros-diagnostics/codes.list) lists every code ever used, retired ones included. A test keeps it in step with the table, so that a code is never reused.
- [one_per_line.rs](../crates/laros-diagnostics/src/one_per_line.rs) chooses the errors that are shown, one for a line. Every stage hands over all it finds.
- [nearest.rs](../crates/laros-diagnostics/src/nearest.rs) finds the "Did you mean …?" name. [render.rs](../crates/laros-diagnostics/src/render.rs) prints to the terminal and as JSON.

`place_all` in [locate.rs](../crates/laros-diagnostics/src/locate.rs) turns a list of diagnostics into lines and columns. It asks for positions through a trait, `Locate`, which `laros-db` implements. That's how this crate can sit below the crates that know the positions.

### laros-hir

Tree in, meaning out. HIR stands for "high-level intermediate representation": the item tree and the bodies.

- **[file_kind.rs](../crates/laros-hir/src/file_kind.rs)** decides from the path alone whether a file is a page, a component, server code, a test and so on. It never reads the text.
- **[item_tree/](../crates/laros-hir/src/item_tree/mod.rs)** is stage 3.
- **[body/](../crates/laros-hir/src/body/mod.rs)** is stage 4. [body/model/mod.rs](../crates/laros-hir/src/body/model/mod.rs) defines `Expr`, `Stmt` and the rest. It's worth reading in full, since type checking will be written against it. The `lower_*.rs` files next to it produce them.
- **[scope/](../crates/laros-hir/src/scope/mod.rs)** works out which names a file has at its top level: its own declarations, then its imports. It also builds `db`, `content` and `env`, whose members come from the project's files: `db.orders` is the file `db/orders.lr`.
- **[resolve/](../crates/laros-hir/src/resolve/mod.rs)** is stage 5, names inside bodies.
- **[settings/](../crates/laros-hir/src/settings/mod.rs)** has the table of `app.config.lr`'s settings, and checks the file against it.
- **[std_lib/](../crates/laros-hir/src/std_lib/mod.rs)** has the table of the standard library's names. When a name is found nowhere, resolve also asks the table of words from other languages. It's never asked before that, so it can't affect correct code.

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

**How broken code passes through.** Lowering never fails. Where the tree has an error, the body gets `Expr::Refused`, `Stmt::Refused` or a missing name, and later stages skip it silently. If a declaration lost its name, an unknown name nearby may be that one, so it gets no error ([resolve/lost.rs](../crates/laros-hir/src/resolve/lost.rs)). A name that can't be judged before types exist is marked as waiting, like `Sent`, which may be a case of some union.

### laros-db

Decides what runs, and remembers the results. It's small because the work is done elsewhere: a query mostly calls one function of another crate. It's the only crate that uses Salsa.

- [inputs.rs](../crates/laros-db/src/inputs.rs): what comes from outside, which is each file's path and text, and the list of files.
- [queries/hir.rs](../crates/laros-db/src/queries/hir.rs), with [syntax.rs](../crates/laros-db/src/queries/syntax.rs), [files.rs](../crates/laros-db/src/queries/files.rs) and [project.rs](../crates/laros-db/src/queries/project.rs) beside it: the stages. Reading `hir.rs` from top to bottom is the best way to see how they connect.
- [queries/diagnostics.rs](../crates/laros-db/src/queries/diagnostics.rs): `front_end_diagnostics` collects a file's errors, stage by stage. `placed_diagnostics` does it for the whole project, keeps one error for a line, and adds the line numbers. On the way, [names_elsewhere.rs](../crates/laros-db/src/queries/names_elsewhere.rs) adds to an unknown name the files that have it.

**How a firewall looks in code.** Lowering gives a body *and* its positions. Two tiny queries each hand out one half:

```rust
#[salsa::tracked(returns(clone))]
pub fn body<'db>(db: &'db dyn Db, item: ItemId<'db>) -> Arc<Body> {
    lowered_body_pair(db, item).0
}
```

After a comment is added, the pair is different, but `body` alone is equal. So whatever read only `body` stops there.

**What an edit costs other files.** Take two files: `lib/todos.lr` exports a record `Todo` and a function `open`, and `components/todo-list.component.lr` imports both. Measured:

| Edit in `lib/todos.lr` | What runs again for `components/todo-list.component.lr` |
|---|---|
| A comment, or a change inside the function | nothing |
| A field added to `Todo` | nothing (once there are types, this will matter) |
| Another function exported | its imports, which come out equal, so nothing after them |
| `open` renamed | its imports, its names and its errors. It now has one: "There's nothing called `open` in `lib/todos.lr`" |

**When you add a query, ask what it reads.** A query that reads a file's whole item tree runs again when any declaration in that file changes. That's why there's a small one, `item`, which hands out one declaration: a query about that one asks `item`, and runs again only when that one changes.

`LarosFile` in [laros_file.rs](../crates/laros-db/src/laros_file.rs) is worth copying as a technique. Only a file whose path makes it Laros source can become one, and the database parses nothing else. So code that uses the database can't send a stylesheet to the parser by mistake: it wouldn't compile.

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
| Name errors | [name_errors/](../crates/laros-db/tests/name_errors/main.rs) | The exact message and fix, in whole projects |
| Firewall | [firewall_tests/](../crates/laros-db/tests/firewall_tests/main.rs) | Exactly which queries run after an edit, like the tables above |
| Sentences | [all_messages.rs](../crates/laros-diagnostics/tests/all_messages.rs), [word_table/](../crates/laros-diagnostics/tests/word_table/main.rs) | Every sentence, written out once |
| Mistakes and words | [wrong_programs/](../crates/laros-db/tests/wrong_programs/main.rs), [word_errors/](../crates/laros-db/tests/word_errors/main.rs) | The programs in [laros-test-support/programs/](../crates/laros-test-support/programs) get the errors they name, and each word of the table works in every place |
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
- **[xtask](../crates/xtask/src/main.rs)** has four commands. `cargo xtask codegen` makes the typed tree access from `laros.ungram`. `doc-examples` counts the spec's examples. `toc` refreshes a table of contents that agents use. `citations` checks that every section of the spec that a comment names exists.

## 7. How would I…?

### Start on type checking

The plan is in Compiler → 11. Type checking of the spec. This is what the front end hands you:

- **Per declaration**, from `laros-db`: `body` and `signature_body`, their `body_resolution` and `signature_resolution`, and `body_kinds`. `ItemId::new(db, key)` gives the id of any `ItemKey`, so these work for a declaration of another file, too.
- **Written types** are `TypeRef`s in a body, and `type_resolutions` says what their names mean. The signature body's [SignatureTypes](../crates/laros-hir/src/body/model/signature.rs) lists parameter types in the order of `Body::params`, and field types in that of `Body::fields`.
- **What's left to you:** every member (`todos.filter`, a record's field), and the names marked `CaseWaiting` or `FieldWaiting`. `member_resolutions` has only the members that names alone settle, like `db.todos`. The list is in Compiler → 10. The front end → Name resolution → What waits for type checking.
- **What to stay silent about:** `Missing` and `Refused` nodes, and names that resolve to `Unknown`. Each has its error already.
- **Walking a body:** `laros_hir::visit` has a visitor that misses nothing.
- **Reporting:** make a `Diagnostic` with an anchor that names a node of the body, never a position. Add your query's list to `front_end_diagnostics`.
- **The firewall:** of another declaration, read its signature and not its block. Then an edit inside a function stays in that function.

The standard library's table has only names so far. Their members and types aren't written down anywhere in the code.

### See the tree, or the errors, of a file

Save this as `crates/laros-db/examples/show.rs`:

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

Then run `cargo run -p laros-db --example show -- components/todo-list.component.lr`. The path matters: it decides what kind of file it is. For bodies and names, call `body(…).dump()` and `body_resolution(…).dump()` for each item of `file_items(…)`.

### Find out why a program gets an error

1. Take the code from the message, like `S021`, and find its row in [code/](../crates/laros-diagnostics/src/code/mod.rs). `meaning` and `explain` say what it's for.
2. Search `crates/*/src` for `S021::`. A code with only one sentence is written `F006 {` instead. Nearly all `S` codes are in `laros-syntax`, and `F` codes in `laros-hir`.
3. If the message is about a word of another language, like `S159`, search `words/rows/` in `laros-diagnostics` for the word. The row's place gives the code.
4. If there are many places, search the tests for the code and find an input like yours. The test's name says what was intended.
5. Look at the tree, as above. An `ERROR` node, or a node you didn't expect, shows where the parser went another way.

### Change an error's text

1. Edit the sentence in `messages/*.rs` or `words/rows/` of `laros-diagnostics`. A phrase that fills a hole is in `note/`.
2. Holes have names, like `«close»`. If you add or rename one, the compiler points to every place that reports the message.
3. If `design.md` prints the message, change it there too, or a `doc_examples` test fails.
4. Run `cargo test --workspace --test all_messages --test word_table`, and read each change to the snapshots. The programs in `laros-test-support` name a message and don't repeat its text, so they stay as they are.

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

### Add a name to the standard library

1. A row in the spec's names table (API reference → The names table).
2. An `entry(…)` in [std_lib/table.rs](../crates/laros-hir/src/std_lib/table.rs), in alphabetical order with capitals first.
3. If it replaces something people know from elsewhere, a row in [words/rows](../crates/laros-diagnostics/src/words/mod.rs), as above.
4. `cargo test -p laros-hir --test hir_tests std_names_table`. It compares the table with the spec, in both directions.

This only makes the name *known*.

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

These three are already collected. A check that's a stage of its own also goes into `front_end_diagnostics` in [queries/diagnostics.rs](../crates/laros-db/src/queries/diagnostics.rs). Its message is added as above.

## 8. An honest assessment

**Solid:**

- **The layering.** Dependencies go one way, and each stage has one job. Type checking has a clear place to go: after `body_resolution`.
- **The incremental part.** The no-positions rule is followed, and the firewall tests check it by listing exactly what ran.
- **The random tests.** They check strong properties, and each failure can be repeated.

**Hard to follow:**

- **The parser's state.** The `Parser` struct has about 45 fields. Many are caches, or notes that one check leaves for another. So what a function does can depend on something that was read much earlier.
- **Order matters, and the order is only code.** `parse_stmt` and `parse_file_item` try about a dozen things in turn. Moving one can change what some other mistake says.
- **The comments point into a very long document.** The references are checked, but you often need the spec open to understand a rule.

**Surprising:**

- **A lot of care for messages, and no way to see them.** A small `laros check` would let you judge the errors yourself.
- **The front end is far ahead of everything else.** Types, code generation and the runtimes are where the design is still untested.

Small things that were left alone on purpose, with where they are, are listed in [later.md](./later.md).

## 9. Glossary

| Word | Meaning here |
|---|---|
| **Anchor** | Where an error points: a range of bytes, or "expression 8 of this body" |
| **Arena, `Idx`** | A list that owns nodes, and an index into it |
| **Backdating** | A query ran again, gave the same result, and so nothing that depends on it runs |
| **Contextual keyword** | A word that's a keyword in some places and an ordinary name elsewhere |
| **CST** | Concrete syntax tree: the tree of stage 2, with every byte |
| **Firewall** | A query that exists so that changes stop at it |
| **Foreign** | Written as in another language |
| **HIR** | The item tree and the bodies, as opposed to the syntax tree |
| **Hole** | An `@{…}` in a string or in quoted text. Also a named gap in an error's text, like `«close»` |
| **Lost** | A declaration or an import whose name an error swallowed |
| **Lowering** | Turning one form into a simpler one; here, tree to body |
| **Refused** | Understood, but not Laros. It has its error, and later stages skip it |
| **Suspect** | An opening bracket or tag that the first parse found unclosed |
| **Trivia** | Spaces, line breaks and comments: kept in the tree, ignored by the grammar |
| **Waiting** | A name that can't be judged before types exist, like a union's case |
