# Laros — Technical Implementation Plan

This plan turns [the design document](./design.md) into a repository layout, rules for the agents who work on it, and an order to build Laros in. It was written on 2026-12-12, before the repository existed, and is kept as it was, apart from the status below, the links and the settled decisions at the end.

## Status

| Phase | State |
| :--- | :--- |
| **0: Foundation and harness** | Done |
| **1: Front end and incremental core** | Done on 29 December 2026, after seven full reviews by four reviewers each. In the last one, all four called it finished |
| **2: Types, match and parse-back** | Begun on 29 December 2026. When it's done is written [below](#when-phase-2-is-done) |
| **3 to 7** | Not started |

**What has changed since the plan was written:**
- **Reading saved package files (`PackageFile`, `package_exports`)** moved from phase 1 to phase 2, because it needs the types.
- **`miette` isn't used.** Diagnostics are printed by `laros-diagnostics` itself.
- **From phase 2 on, a review covers what changed and the code around it,** not the whole project. Each phase then ends with one full review of everything, repeated until it finds nothing blocking or important.
- **Two crates were added:** `laros-docs` reads the design document for `xtask` and the tests, and `laros-test-support` has the random tests and the example programs with their mistakes. The tests are in each crate, not in a folder `tests/` of their own.
- **`xtask` makes no table of names.** The standard library's table is written by hand, and a test compares it with the spec.
- **A few agreed mistakes don't have their message yet**, and some of them no error at all: `v-for`, `v-if`, `v-model`, `v-show`, `before move`, `None` as a name or behind `is`, `? :` between values, `end`, `let … else`, `provide` and the unit `%`. Nor does an event as a text, `onClick="save()"`, which needs type checking.

---

## 1. Environment & Prerequisites Check

Observed on this Windows workstation during inspection:

| Tool | Current State | Action Needed on Approval |
| :--- | :--- | :--- |
| **Rust / Cargo** | `rustc 1.100.1` & `cargo 1.100.1` installed at `%USERPROFILE%\.cargo\bin` (not on default shell `PATH`) | Ensure `%USERPROFILE%\.cargo\bin` is referenced/on `PATH`; add `rust-toolchain.toml` |
| **Git** | `git 2.54.0` installed; global git config not found/set | Configure repo-local or global `user.name` / `user.email`, init `main` branch |
| **GitHub CLI (`gh`)** | Not installed | Install via `winget install GitHub.cli` + `gh auth login`, OR configure remote URL directly |
| **Node.js** | `v24.15.0` installed (design doc targets **Node 26+** for built-in `Temporal` on server) | Fine for Phase 0–5 (Rust compiler); upgrade to Node 26+ before Phase 6 server runtime |
| **pnpm** | Not installed; PowerShell policy blocks `.ps1` shims | Enable `corepack` / install `pnpm` (v11 per doc) when starting JS runtime workspace |
| **cargo-insta** | Not yet checked/installed | Install `cargo-insta` for snapshot review workflow |

---

## 2. Repository, GitHub & CI Setup (Phase 0A)

### Git & GitHub
1. Initialize git repository on branch `main`.
2. Add `.gitignore` (Rust `target/`, Node `node_modules/`, `dist/`, `.snap.new`, IDE/OS artifacts) and `.gitattributes` (enforce LF line endings so lossless CST/byte-offset tests and snapshots are identical across Windows/macOS/Linux).
3. Organize documentation: keep the design document at `docs/design.md` so the doc-example extractor has a stable path.
4. Create the GitHub repository, push initial commit, and configure:
   - `.github/workflows/ci.yml`:
     - `cargo fmt --all -- --check`
     - `cargo clippy --workspace --all-targets -- -D warnings`
     - `INSTA_UPDATE=no cargo test --workspace` (per design doc: CI never mutates snapshots)
     - License/notice check stub (per *Technology we reuse → Rules for reused tools*)
   - `.github/pull_request_template.md` aligned with our senior-engineer review checklist.

---

## 3. `AGENTS.md`, Skills & Review Agents (Phase 0B)

### Root `AGENTS.md` (Always-On Project Rules)
Kept concise (well under the 24 KB limit) and authoritative:

1. **Compiler & Architecture Invariants (from Design Doc)**
   - **Lossless CST**: `tree.text() == source_text` byte-for-byte; every byte belongs to exactly one token or trivia.
   - **Position-Free IR**: `ItemTree`, `Body` (HIR), types, facts, and lowering passes NEVER store byte offsets/spans; only `BodySourceMap` and emitters map origins to positions (ensures Salsa backdating works on comments/whitespace edits).
   - **Analysis Never Fails; Lowering Never Errors**: Broken code always produces a tree, error nodes, and `Unknown` types without cascading follow-on errors. The per-declaration gate guarantees lowering never sees error nodes.
   - **Determinism**: Zero reliance on `HashMap` iteration order or thread scheduling in emitted code, diagnostics, or IDs.
   - **Tool Isolation (Rule 2)**: Each reused external crate (`oxc`, `lightningcss`, `html5ever`, `salsa`, etc.) sits behind a single dedicated wrapper crate/module with pinned versions and Laros-owned fixed defaults.
   - **Design Doc Authority**: *"Where the text and its intent disagree, the intent wins, and the text is a bug."* Never blindly implement a logical contradiction — surface it.

2. **Extremely High-Quality Testing Rules**
   - **No Shallow Assertions**: Never write tests that only check `is_ok()`, `is_err()`, substring matches, or a single child node.
   - **Parser / CST Tests**:
     - MUST assert the **entire** syntax tree structure (every node kind, every token, every piece of trivia, every error node, and exact byte ranges) via full-tree snapshot assertions (`insta`) or exact structural equality.
     - MUST assert the lossless round-trip invariant (`syntax.text() == input`) on every valid AND malformed input.
     - MUST assert exact syntax diagnostics (count, code, span, message) — zero unexpected extra errors, especially for error recovery cases.
   - **HIR / Type / Graph / Lowering Tests**:
     - Assert the complete lowered representation, resolved targets, inferred types, fact tables, or emitted code — not spot-checked fields.
     - Include **Salsa firewall tests** (recording Salsa events to prove edits backdate where expected).
     - Test edge cases, malformed inputs, nested mode switches, unicode/BOM/CRLF handling, and deeply nested recursion (`stacker`).
   - **Reusable Conformance Suites**: Wire upstream test suites alongside ported/reused logic (`html5lib-tests`, CommonMark spec, Biome a11y tests, WPT URL tests, idiomorph tests).

3. **Mandatory Senior-Engineer Review Workflow**
   - Every non-trivial change must pass independent review by our specialized review subagents before being considered done.
   - Reviewers do **not** read diffs in isolation — they inspect full modified files, callers, callees, surrounding modules, and tests.

### Workspace Skills & Custom Review Subagents (`.agents/`)
Installed directly in the repository (`.agents/skills/` and workspace plugin `.agents/plugins/laros-review/`) so they are version-controlled and automatically discovered:

| Component | Path | Purpose |
| :--- | :--- | :--- |
| **Spec Lookup Skill** | `.agents/skills/laros-spec-lookup/SKILL.md` | Fast indexed lookup into the 42k-line design doc (table of contents + section ranges + checking Roadmap *Known gaps* / *Open questions* / *Settle while building* before coding). |
| **Compiler Testing Skill** | `.agents/skills/laros-compiler-testing/SKILL.md` | Exact workflow for `datatest-stable` + `insta`, full-tree CST formatting/assertions, Salsa firewall tests, doc-example extraction, and `INSTA_UPDATE=no` verification. |
| **Ungrammar Codegen Skill** | `.agents/skills/laros-ungrammar-codegen/SKILL.md` | Updating `laros.ungram`, running `cargo xtask codegen`, and asserting 1:1 parity between `SyntaxKind` and AST node types. |
| **Logic & Architecture Reviewer** *(subagent)* | `.agents/plugins/laros-review/agents/laros-logic-reviewer.md` | **Senior/Principal Engineer review.** Reads full surrounding files, callers, and data flow (never diff-only). Evaluates from **first-principles logic rather than rubber-stamping the spec**: asks *"Would I implement this this way?"*, hunts invariant violations, subtle recovery/Salsa/cycle bugs, complexity traps, and flags spec contradictions. |
| **Code Quality & Extensibility Reviewer** *(subagent)* | `.agents/plugins/laros-review/agents/laros-quality-reviewer.md` | Audits **code quality, extensibility, and maintainability**: module/crate boundaries, Rule 2 wrapper isolation, type-driven invariants, idiomatic Rust/TS, API clarity, avoiding patches/special-casing across features, and future-phase readiness. |
| **Test Rigor Reviewer** *(subagent)* | `.agents/plugins/laros-review/agents/laros-test-reviewer.md` | Specifically audits test suites for weak assertions, single-node parser checks, missing error-recovery / boundary / round-trip / firewall cases, and false-confidence tests. |
| **Design Reviewer** *(subagent)* | `.agents/plugins/laros-review/agents/laros-design-reviewer.md` | Questions **the design itself** at the end of each phase: whether changing the spec, or replacing parts of the implementation completely, would lead to a better result, codebase or developer experience. Its findings are proposals for the owner. |

### Optional Marketplace Plugin Recommendation
- **Context7** (`antigravity-plugins-partners/plugin/context7`) — strongly recommended for pulling up-to-date docs for fast-moving crates (`salsa` 0.28, `rowan` 0.17, `oxc`, `lightningcss`, `html5ever`, `napi-rs`, `vite` 8, `nitro` v3). (You can add it via the Marketplace card in chat.)

---

## 4. Monorepo & Crate Architecture

Structured to mirror the design doc's exact pipeline stages and Rule 2 (single wrapper crate per external tool):

```text
Laros/
├── AGENTS.md                        # Always-on rules: invariants, test rigor, review gates
├── Cargo.toml                       # Rust workspace (resolver = "2")
├── rust-toolchain.toml              # Pinned Rust toolchain
├── package.json / pnpm-workspace.yaml
├── docs/
│   └── design.md                    # Laros design doc (source for doc-example tests)
├── .agents/
│   ├── skills/
│   │   ├── laros-spec-lookup/
│   │   ├── laros-compiler-testing/
│   │   └── laros-ungrammar-codegen/
│   └── plugins/
│       └── laros-review/
│           ├── plugin.json
│           └── agents/
│               ├── laros-design-reviewer.md
│               ├── laros-logic-reviewer.md
│               ├── laros-quality-reviewer.md
│               └── laros-test-reviewer.md
├── crates/
│   ├── laros-base/                  # FilePath, Name, TextSize/TextRange, stable hashes, arena types
│   ├── laros-diagnostics/           # Diagnostic model, codes, anchors, chains, edits, miette + line-index
│   ├── laros-syntax/                # Lexers for 8 modes, resilient event parser, rowan CST, laros.ungram + generated ast
│   ├── laros-hir/                   # ItemTree, file_kind, file_scope, name resolution, position-free Body arenas, source maps
│   ├── laros-types/                 # Type inference, generics, narrowing, Result/?, match check, npm/binding translator
│   ├── laros-parse-back/            # html5ever wrapper & template parse-back + layout-fit checks
│   ├── laros-css/                   # Isolated Lightning CSS wrapper crate (Rule 2)
│   ├── laros-oxc/                   # Isolated Oxc parser/codegen/sourcemap wrapper crate (Rule 2)
│   ├── laros-styles/                # Scoped CSS, cascade layers, Svelte css-prune warnings, content collections (saphyr/markdown-rs/temporal_rs), Biome 37 a11y rules
│   ├── laros-graph/                 # Body graphs, Salsa fixed-point summaries, fact engine, keys, part skeletons, route graphs, page plan, server schedule, HTML markers/ids
│   ├── laros-lower/                 # Gate + 6 lowering passes (core, parts, sequence, server, browser, modules) + 4 emitters (Server JS, Browser JS, HTML, CSS) + codecs
│   ├── laros-db/                    # Salsa 0.28.7 database, inputs, durability, driver, incremental event tracking
│   ├── laros-fmt/                   # Formatter (tiny_pretty + Malva + markup_fmt)
│   ├── laros-fix/                   # Ruff-style multi-round non-overlapping edit applier
│   ├── laros-lsp/                   # Language server (lsp-server + gen-lsp-types + notify)
│   ├── laros-cli/                   # Rust CLI entry (`check`, `fmt`, `fix`, `inspect`, `explain`, `lsp`, manifest)
│   ├── laros-napi/                  # napi-rs bridge loaded by Node/Vite/Vitest
│   └── xtask/                       # Dev tasks: ungrammar AST codegen, design-doc example extractor, names-table generator
├── packages/                        # Node/TS workspace (Phase 6–7)
│   ├── laros/                       # Main npm package: bin, native loader, Vite 8 plugin, Nitro v3 presets
│   ├── runtime-server/              # Server runtime ($read, $db, $action, H3/srvx, copies, splicing, sessions, outbox/leases)
│   ├── runtime-browser/             # Browser runtime (attach, alien-signals, ported dom-expressions, event-dispatch, idiomorph, router, live, writes, device, sw)
│   └── runtime-test/                # Test world (Vitest 5, MSW 3, jsdom, axe-core, fake-indexeddb, Playwright, privacy.compare)
└── tests/                           # Integration, firewall, doc-example, and test-app suites (datatest-stable + insta)
```

---

## 5. Phased Implementation Roadmap

Each phase ends with a runnable, strictly tested vertical slice reviewed by all four review subagents before advancing.

```mermaid
flowchart LR
    P0["Phase 0: Repo, AGENTS.md, Skills & Harness"] --> P1["Phase 1: Front End (Lex/Parse/CST/HIR)"]
    P1 --> P2["Phase 2: Types, Match & Parse-Back"]
    P2 --> P3["Phase 3: Graph, Facts & Page Plan"]
    P2 --> P4["Phase 4: Styles, Content & A11y"]
    P3 --> P5["Phase 5: Lowering & 4 Emitters"]
    P4 --> P5
    P5 --> P6["Phase 6: Runtimes, Vite/Nitro & HMR"]
    P6 --> P7["Phase 7: Tooling (fmt/fix/LSP/test/add/new)"]
```

### Phase 0 — Foundation & Harness
- Git/GitHub repo, CI workflow, Cargo workspace skeleton, `AGENTS.md`, `.agents/` skills & review plugin.
- `xtask`: `ungrammar` AST codegen + design-doc example extractor (parsing untagged Laros fences + `<!-- error -->` / `<!-- syntax error -->` / expected message fences).
- Shared test harness helpers (`datatest-stable` + `insta` full-tree printer + lossless invariant checker).

### Phase 1 — Front End & Incremental Core (`laros-base`, `laros-diagnostics`, `laros-syntax`, `laros-hir`, `laros-db`)
- **Lexing**: All 8 modes (`Code`, `Tag`, `AttrText`, `Content`, `String` for one line and for several, `Css`, `DesignToken`), trivia attachment, `break_before`, nested `<!-- -->`, BOM, UTF-8 recovery, number-like/unit validation, CSS `url(...)`, refused JS operators (`===`, `++`, etc.).
- **Parsing**: Resilient event-driven recursive descent + precedence climbing (`??` vs `&&`/`||` guard), statement line-break rules, bounded lookaheads (no lookahead across mode switches), recovery sets + second-pass indentation recovery, `stacker::maybe_grow`, 4 test-only entry points.
- **Typed AST & Validation**: `laros.ungram`, generated `ast` views, `validate(file)` (`head` first, `style` last, etc.), 1:1 `SyntaxKind` parity test.
- **Name Resolution & HIR**: `file_kind` (case-exact against `FileList`), `ItemTree` (position-free), `file_exports`, `file_scope`, `project_modules` (`db`/`content`/`env`), scope trees, position-free `Body` arenas + `BodySourceMap`, `body_kinds`, `style_css`.
- **Salsa DB**: `laros-db` inputs (`SourceFile`, `FileList`, `PackageFile`), durability tiers, firewall tests proving comment/whitespace edits backdate before HIR/type-check.

### Phase 2 — Type Checking, Match Exhaustiveness & Parse-Back (`laros-types`, `laros-parse-back`, `laros-oxc`)
- Interned type representation (`Unknown` error suppression, built-in types, `Result`, `Async`, `Stream`, `Pii`, `Password`, records, unions, newtypes, generics, interfaces).
- Bidirectional checking, generic inference, narrowing (`is`, `null`, `Result`), `fits` conversions.
- The match check: every case covered and named, and no arm that can never match.
- `laros-oxc` wrapper for reading `bindings/*.ts` exports + `.laros/npm/*.json` package translator.
- `laros-parse-back` (`html5ever`) for markup rules 9 & 10, cross-component `misfits`/`fit_checks`, and `layout_fit`, verified with `html5lib-tests`.
- **Milestone**: `laros check` runs end-to-end on analysis stages 1–4 against extracted doc examples!

#### When phase 2 is done

This was written before the work began, and it doesn't move.

1. **Correct Laros has no error.** The example apps, the correct programs of the tests and the design's examples go through all four stages. The list of known failures is empty, apart from lines that name a fact only phase 3 knows.
2. **Each mistake on the list below has its error and a test**, or a decision against it.
3. **The design's lines marked as errors have that error and no other.** The ones that wait for phase 3 are listed by name.
4. **`laros check` runs over a whole project** with stages 1 to 4, and its answer is the same every time.
5. **Editing a line builds only what the design's tables say**: each row for types and parse-back has a firewall test.
6. **The suites of others pass**: `html5lib-tests`, whole documents and fragments, with a list of exceptions that may only get shorter.
7. **Full reviews at the end, as long as what they find is worth mending.** An error on correct Laros, a crash, wrong code that passes in silence, and whatever the next phase would be built on wrongly always get mended. Anything else only if many people meet it in their first weeks and the mend is small. The owner sees after each review what was mended and what was left.

**The measure on the way** is a test that asks the type checker about every correct program, and lists the errors it still gives. The list may only get shorter. A false error is mended in the checker, never by changing a program that's right, and never by an exception for one name.

**Mistakes that wait for type checking.** They were noticed while building the front end, and give no error today, or a poor one. Each stays on this list until it has its error and a test, or a decision against it. What a message says follows [`errors.md`](./errors.md).

*Everyday mistakes, first:*
- **Joining text with `+`**, like `"Hello, " + name`: write `"Hello, @{name}"`. One of the most common habits from JavaScript.
- **Changing what isn't `mut`**: `count = 2` after `number count = 1`, a parameter, or a field, as in `user.name = "x"`. For a record: write `user = user.with(name: "x")`.
- **A condition that's no boolean**: `if (name)`, `if (xs.length)`, `name || "x"`. Write `name != null`, `xs.length > 0`, `name ?? "x"`.
- **Text where a number goes**, and the other way round: `number a = "5"`, `5 == "5"`. Name `number.parse(…)` and `"@{a}"`.
- **A member of what may be `null`**: `user.name` where `user` is a `User?`. Say how to test it first.
- **Members with another name in JavaScript, Java or Rust**: `push`, `concat`, `slice`, `forEach`, `toUpperCase()`, `substring`, `size()`, `length()`, `toString()`, `unwrap()`, `clone()`, `iter()`, `collect()`, `len()`. One table: the word, the type it belongs to, the message. The "Replaces" column in the spec's API tables has most of them.
- **A record called like a function**: `Point(1, 2)` or `Point(x: 1)`. Write `Point { x: 1, y: 2 }`. A union's case without fields that's called, `Free()`: write `Free`.
- **Attributes and events from elsewhere, with a value that's right for Laros**: `onClick=@{…}` above all (write `on:click=@{…}`), then `onChange`, `onclick="…"`, `className`, `htmlFor`, `dangerouslySetInnerHTML`, `bind:value` (write `field=@{name}`). Written with a value of another language, as in `onClick={…}`, they have their error today. `defaultValue`, `key=` on an element, `use:…`, `transition:…`. An event that doesn't exist, like `on:clik`, gets the nearest name.
- **A list or a map as a `class`**, as in Svelte and React: `class=@{["card", size]}` and `class=@{{ open: open }}`. Write `class="card @{size}"` and `class:open=@{open}`.
- **Markup behind `&&`**: `@{open && <p>…</p>}`. Write `@if (open) { … }`.
- **`<script>`, `<style>`** or a stylesheet's `<link>` in markup.
- **An element spelled wrong**, like `<buton>` or `<dvi>`. A lowercase tag has to be one of HTML's or SVG's, or have a hyphen, and nothing checks it today. Suggest the nearest name.
- **A path that's meant for a file and taken for a package**: `"/vite.svg"`, `"@/lib/b"` or `"~lib/b"`, as with Vite and Next. When packages are checked, "isn't installed" would point away from the mistake: say to write `"~/lib/b"`.
- **`Some(x)`, `None` and `True`** where the type has no such case. `x is not None` may only suggest `!= null` when the union has no `None` of its own.
- **`Map()`** called to make an empty map: write `{}`.
- **A value that nothing uses**: `a == b`, `number` or a call without effect, alone on a line. The last line of a function is its value, so `a + 1` is right there.
- **Settings that depend on each other**: `databases` that aren't in `packages`; `cookies` missing in an app with sessions; `publicUrl` missing in a build; `public` together with `@masked`; two destinations with one `url`; two names in `env` that read one variable. The settings themselves are checked today (G001 to G008), and those that don't work beside each other in one block (G009).
- **An attribute where it doesn't belong**: `@get` on a component, `@sameSite` on a session. The spec's attribute tables say where each one goes. Nothing checks it today.
- **Values given to `log.info` without a name**: `log.info("total", total)`. Write `log.info("total", total: total)`.
- **`derived … = await …` in a store**: a store can't wait (Stores, rule 5). Everywhere else, an `await` in the wrong place is an error already.
- **Two values compared with `is`**, as in Python: `a is b`. It's an error already, but about a type that isn't there. Write `a == b`.
- **Text keys without quotes** in a map, like `{ self: 1 }` or `{ notFound: 1 }`.
- **A method named like a field** of its type.
- **A variable named like a module**, such as `format`.
- **`break` outside a loop.**
- **A parameter with a default before one without.**
- **A lambda that assigns a `mut` of the function around it**: `xs.forEach((number x) => sum += x)`, a habit from JavaScript. The spec refuses it (Statements, under who owns what). Write a `for`.
- **`effect { … }` in an ordinary function**, and `return () => …` as its cleanup, as in React. An `effect` belongs to a component, page or layout, and its cleanup is `cleanup { … }`. `derived`, `ref`, `mount`, `url mut` and `local mut` in an ordinary function too.

*Checks of whole declarations and files:*
- What a setup call at the top of a file may return.
- A function used as a type, like `lib.twice`.
- An interface that a type implements twice (Types, under Where an impl block goes, rule 3).
- Two functions of one name in an `impl`, in two `impl`s of one type, or in an `interface`.
- A `url` field whose default isn't fixed, like `url mut string q = initial` with a prop `initial`.
- A case without fields that's called, like `Static()` in `app.config.lr`.
- A task function called or named where it may not be (Calls, rule 7).
- A union's new case with the name of a type of your own, like `union Account = Customer | Staff` beside `record Customer` (Types, under Members: type cases and new cases, rule 6).
- **A plain value in a body that reads what can change**: `number doubled = count * 2`, where `count` is a `mut`, a prop or a `derived` (Constants, rule 2). It's right in React, so nearly everybody writes it on the first day. Say to write `derived` in front. Where the value reads it through a function, only the graph can tell.
- `mut`, `derived`, `effect`, `mount` or `ref` inside an `if`, a `match` arm or a `for` row (The body, rule 7). The tree alone shows it.
- A function in `db/` with neither `@reads` nor `@writes`, or with both (the Guide, under **Writing data**). The same for a function that calls `http` or a destination's package, wherever it stands (the Guide, under **Call outside services**).
- A `source` that starts with more than one call of the `sources` module, like `source boolean narrow = sources.windowSize().width < 600`. The message stands in API reference → 12.2.
- A parameter where none may be: of a `forbidden.lr` (Parameters, rule 6), and of a function with `@schedule`.
- A page's parameter that no folder on its path names (Parameters, rule 5).
- An `expose` function or a raw route with neither `@public` nor a `requires` that can turn somebody away, or with both (Effects and contexts, under requires, rule 1).
- An `expose` function that takes an `Owned` (API reference → 5.3).
- A store read without `uses`, `Theme.mode` in a component that doesn't say `uses Theme`, and a store's field assigned from outside of it, `Theme.mode = "dark"` (Declarations, under Stores, rules 3 and 4).
- A loop's key that reads Laros's `todo` where the row's name is meant, `@for (Todo t of todos; key todo.id)`: only types can tell. Say to write `t.id`.
- In `app.config.lr`: what the plugins of `vite { }` are, and a variable that's both `public` and `@masked`.
- The example type in a loop's message, `for (string x of xs)`, becomes the list's own type.

**To settle before type checking starts:**
- **The standard library's functions had no types.** Done: they're declared in small Laros files inside the compiler, one for each type or module, in `crates/laros-hir/src/std_lib/files/`. Their names in other languages, like `push`, stay in the word tables of `laros-diagnostics`.
- **Every signature was stored twice**, as text and as types. Done: the list of a file's declarations has names only.
- **A file's errors come from two places then**, the front end and type checking. Both go through the same choice of one error for a line.
- **Whether a lambda is an event handler depends on how it's written** (`body/lower_expr.rs` in `laros-hir`). In a function that returns markup, the one in `on:click=@{() => save()}` counts as code that runs later, as Calls, rule 6 says. In parentheses, or picked by an `if` or a `match`, it counts as code whose calls are waited for. Nothing shows today, but type checking and the graph read this, so decide it from the lowered expression.
- The spec names no kind for constants, config, setup and `impl` methods in the table of Calls, rule 6, and no stage for rule 7.

### Phase 3 — The Graph, Fact Engine & Page Plan (`laros-graph`)
- Body graphs (nodes + links) and fact engine (Contexts, `Runs on`, `Knows`, `Reads`/`Writes`/Tags, `Raises`/`Fails`, `Needs`, sensitive data labels `Pii`/`Password`/`@masked`, authority/owners).
- Salsa fixed-point iteration for mutually recursive summaries.
- Keys, signed-out views, part skeletons, route table, route graphs, node IDs, awaited regions.
- Page plan: copies (shared / signed-out / signed-in), two answers per part (ships? who fills first?), cuts, pre-flush sets, transport/headers/CSP, tag refresh graph, trip counts, pins, server body schedule, HTML markers/ids.
- **First of all, where each library function runs, as data.** Only the names table of the design says so, in its column "Runs", and the graph asks it of every function. `http` and `redirect` have a check of their own today.
- A library function that sends data away needs the mark `@leaves`, and nothing notices when it's missing. A column in the names table would let a test compare the two.
- **What the design's list of recorded facts has and type checking doesn't keep yet**, each to be added by the first step that reads it: a body's own `obligations`, a `Crossing` as `Decode` or `Encode` with its reading row, and a tag's props and events in `members`.
- **Milestone**: `laros inspect` renders full placement plans and chains; graph diagnostics pass doc examples.

[The plan of the graph](./graph-plan.md) has the order in which it's built, the shape of the data, every error and warning with its step, and the risks.

#### When phase 3 is done

This was written before the work began, and it doesn't move. How each point is checked is [in the plan](./graph-plan.md#1-when-its-done).

1. **The 38 answers that the design prints for its examples come out of the compiler**, exactly as printed.
2. **The 17 lines that the design marks as errors and that wait for the graph have their error**, and no line around them has one.
3. **Each of the 76 errors, warnings and lints of the graph has two programs**: a wrong one with just that error, and the correct Laros that looks most like it, with none.
4. **Correct Laros has no error from the graph**: the design's examples and the 16 sample apps.
5. **An edit rebuilds only what the design's three tables say**, and afterwards the errors and plans equal those of a fresh database. Each of the 32 rows has a firewall test.
6. **The answer doesn't depend on who asks first**, nor on the number of threads. Rings of calls end, and a chain of 100,000 calls doesn't crash.
7. **`laros inspect` prints the plan of every route of the 16 apps.** The plans of two routes are written by hand before the step that makes plans begins, and it has to print the same.
8. **The time is known**: 4 ms or less for the plans of 3 open routes after a save, or else the design's fallback is built and the number goes on its Roadmap.
9. **Nothing of one visitor sits in an answer for others.** A small check, written apart from the code that makes the plans, finds no part and no value in an answer that doesn't cover its whole key.

**The measure on the way** is a list of the printed answers and the errors that aren't right yet. It starts at 114 lines, and may only get shorter.

### Phase 4 — Styles, Content Collections & Accessibility (`laros-css`, `laros-styles`)
- Isolated `laros-css` wrapper over `lightningcss`: scoped CSS, cascade layers, checked CSS variables, Svelte `css-prune` unused/overlapping selector warnings.
- Content collections (`saphyr-parser` frontmatter + `temporal_rs` dates + `markdown-rs` body/link/image checks).
- Ported Biome 37 HTML accessibility rules + Biome rule test suite.
- The warning for an `@allow` that silences nothing (Silencing a lint, rule 4). It comes when every lint is built, because an `@allow` for one that isn't would always get it.

### Phase 5 — Lowering & Four Emitters (`laros-lower`)
- Per-declaration gate (`lowerable`).
- 6 pure per-declaration passes: `core` → `parts` (static HTML + holes + DOM walk) → `sequence` (server schedule) → `server_form` → `browser_form` → `modules`.
- 4 emitters: Server JS (`laros-oxc`), Browser JS (`laros-oxc`), unified HTML emitter (shared by server string-builder & browser templates), CSS emitter.
- Type codecs (JSON encode/decode + validation), front doors, browser stubs, bundle input/entry calculation.
- **A constant of render code whose value may leave** runs where it stands, and not on first use: `string name = match (user) { null => { notFound }; User u => u.name }`. The type checker counts on that for the code behind it.
- **Inline forms of the standard library**: where JavaScript has a built-in function with exactly the same meaning, write that and no call of ours, like `Math.sqrt(x)` for `math.sqrt(x)`. The design gives an inline form only to a value's own property or an operator, like a list's `length`, so its rule gets wider first. Each such row needs a test that both give the same answers. `random` has none: its values come from the cryptographic generator, and in a test from a seed.
- **Milestone**: Deterministic byte-for-byte codegen snapshots for the Guide's Todo app & Product page.

### Phase 6 — Runtimes, Bundling, Dev Server & Deploy Targets (`packages/`, `laros-napi`)
- *Pre-requisite*: Resolve Roadmap Open Questions #3 & #4 before browser runtime, and #1 & #2 before Vercel/Custom targets.
- *Before the Vercel target*: check how `@upstash/redis` signs in. If it needs a token beside its address, `Redis(url)` has no place for one yet.
- `laros-napi` native bridge + Vite 8/Rolldown virtual-module plugin + Nitro v3/H3 v2/srvx server integration.
- Server runtime: page path, streaming/placeholders (Marko technique), kept copies & hole splicing, `$db`, `$read`, `$action`, idempotency leases, sessions/cookies, security checks (`Sec-Fetch-*`, CSP hashes, allowlist, rate limits), `Node`/`Vercel`/`Static` targets.
- Browser runtime: inline early-click bootstrap (ported Angular event dispatch), `attach` without hydration, `core` (`alien-signals` + ported `dom-expressions`), `idiomorph` morphing, `live`/`async`/`frames`, Navigation API `router`, `writes` outbox, `device` (`idb` + Web Crypto), single Serwist service worker.
- **An `effect` that never comes to rest**, because a package calls its callback at once each time, is stopped with an error that names it (Runtime → **The browser runtime: attaching and updating**, under **Signals and updates**). Settle the number of rounds here.
- **The three trip savers** (The graph → **Trips**), with their marks in the page plan: a save's answer carries the page it leads to, an action's reads may start on intent, and a new value brings the server parts it opens. The runtime carries them out, and nothing reads the marks before.
- Bundle self-tests (no server module in browser, no HTML-only render code shipped, CSP hash integrity, API-list check), `laros.manifest.json` comparison, build report, and `laros dev` state-preserving HMR.

### Phase 7 — Developer Tooling (`laros-fmt`, `laros-fix`, `laros-lsp`, `laros test`, `laros add`, `laros new`)
- `laros fmt` (`tiny_pretty` + `Malva` + `markup_fmt`) with idempotency & meaning-preservation tests.
- `laros fix` (Ruff-style multi-round non-overlapping fix loop). The rename that mends a first letter says it's safe, but leaves named uses behind: `Title=` on a tag, `Name:` in a call. So it has to rename those too, or not be safe where there is one (`queries/renames.rs`).
- **The move rule** (The graph → **Trips**), which says what lines may run on the server in one trip: only `laros fix`, for its one-trip server function, and hover read it.
- `laros lsp` (`lsp-server` + `gen-lsp-types` + `notify`) with live diagnostics, hover plan rows, go-to-def, rename, quick fixes.
- `laros test` (Vitest 5 + MSW 3 + jsdom + Testing Library + axe-core + fake-indexeddb + Playwright `--e2e` + `privacy.compare`).
- `laros add` (nypm + patched TypeScript 6 type extractor + place scanner) & `laros new` starter templates.
- 8-platform `@napi-rs/cli` release packaging & 50 ms rebuild benchmark.

---

## 6. Decisions, all settled

1. **GitHub repository**: `deepsarda/Laros`.
2. **Design document**: `docs/design.md`.
3. **License**: MIT.
4. **Order**: phase 0 first, then phase 1.
