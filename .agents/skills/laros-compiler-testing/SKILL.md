---
name: laros-compiler-testing
description: >-
  Workflow and strict quality rules for writing, running, and auditing Laros
  compiler tests (full-tree CST assertions, insta snapshots, datatest-stable
  suites, Salsa firewall tests, and design-doc example checks). Use whenever
  adding or modifying compiler code or tests.
---

# Laros Compiler Testing Workflow

Laros follows an extremely high bar for test rigor. Every compiler stage is tested for **complete structural fidelity**, **lossless/determinism invariants**, **exact diagnostics**, and **incremental Salsa boundaries**.

## Rules by Layer

### 1. Lexer Tests (`laros-syntax`)
- Assert the **complete token + trivia stream** for the entire input: every `SyntaxKind`, exact byte length, `break_before` flag, and mode transitions.
- Assert the sum of all token + trivia lengths equals `input.len()` byte-for-byte.
- Cover all 7 modes (`Code`, `Tag`, `AttrText`, `Content`, `String`, `Css`, `DesignToken`), nested `<!-- -->`, BOM, CRLF, refused JS tokens (`===`, `!==`, `++`, `--`, `**`), number-like edge cases (`5.max(x)`, `007`, `1__000`, `.5`), CSS `url(...)`, and malformed/unterminated inputs.

### 2. Parser / CST Tests (`laros-syntax`)
- **NEVER assert only one node or a subset of children.**
- Render and snapshot the **entire lossless CST** (every node, token, trivia token, error node, and byte range) alongside the **complete diagnostic list** (exact span, code, message).
- On EVERY test case (valid AND broken), assert:
  1. `root.text() == input` (lossless round-trip).
  2. No panics or infinite loops.
  3. Exact error count and spans (no cascading garbage errors on recovery).
- Test precedence, `??` vs `&&`/`||`, statement line-break termination, ambiguous `<` / `(` / `{` / `if` / pattern lookaheads, error recovery sets, indentation second-pass recovery, and deeply nested inputs (`stacker`).

### 3. HIR, Resolution, Types, Graph & Lowering Tests
- Snapshot or structurally assert the **complete** `ItemTree`, `Body` arenas, `BodySourceMap`, resolved targets, inferred types, body/route graphs, page plans, or emitted JS/HTML/CSS.
- Explicitly verify **position-independence**: changing comments or blank lines must produce `item_tree_before == item_tree_after` and `body_before == body_after`.

### 4. Salsa Firewall Tests (`laros-db`)
- Record Salsa query execution events across an initial query, a targeted edit, and a re-query.
- Assert the exact set of queries that re-executed vs. backdated (matching the "what an edit rebuilds" tables in `docs/design.md`).

### 5. Design-Doc Example Suite (`xtask` + `datatest-stable`)
- Extract and validate examples from `docs/design.md` using `cargo xtask doc-examples`.
- Verify untagged Laros fences respect `<!-- error`, `<!-- syntax error`, `<!-- warning`, and immediately-following message fences.

## Running & Reviewing Snapshots

```bash
# Standard test run (strict — fails on any snapshot mismatch, writes .snap.new)
INSTA_UPDATE=no cargo test --workspace

# Inspect and review snapshot changes interactively
cargo insta review

# Never commit *.snap.new files (.gitignore blocks them)
```

Before accepting any snapshot, read **every line** of the tree/IR/diagnostic output to confirm it matches Laros's intended semantics — never rubber-stamp a generated snapshot.
