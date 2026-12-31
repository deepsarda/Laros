# Laros

**Laros** is a programming language and whole-program compiler for resilient full-stack web applications. You write server and browser code in one language (`.lr` files), and the compiler computes where every part of a page runs, what ships to the browser (with zero hydration), how data is cached and refreshed, and enforces security, error-handling, and accessibility guarantees at compile time.

> Status: **Early implementation**. The compiler reads `.lr` files, checks names, types and markup, and lists the mistakes. It doesn't produce a running app yet. The phases, and how far each one is, are in [`docs/implementation-plan.md`](./docs/implementation-plan.md).
> Full specification and architecture: [`docs/design.md`](./docs/design.md). How errors work: [`docs/errors.md`](./docs/errors.md).
> New to the code? Start with [`docs/codebase-walkthrough.md`](./docs/codebase-walkthrough.md).

## Architecture Overview

Laros is split into a Rust compiler toolchain (`crates/`) and Node/Browser runtime packages (`packages/`, introduced in Phase 6):

```text
text ─parse─▶ lossless CST (rowan) ─names─▶ position-free HIR ─types/match/parse-back─▶
     ─▶ body graphs & summaries (Salsa) ─▶ route graphs & page plan ─▶
     ─▶ per-declaration gate ─▶ 6 lowering passes ─▶ 4 emitters (Server JS, Browser JS, HTML, CSS)
```

### Crates
- `crates/laros-base` — Core primitives (`TextSize`, `TextRange`, `FilePath`, `Name`, deterministic hashing)
- `crates/laros-diagnostics` — Structured diagnostic model, anchors, chains, edits, `line-index`
- `crates/laros-syntax` — Lexers for 8 modes (code and tags with `logos`), resilient event-driven parser, `rowan` lossless CST, `laros.ungram` AST views
- `crates/laros-hir` — Position-free `ItemTree`, case-exact module resolution, scopes, `Body` arenas, `BodySourceMap`, and the standard library's declarations in `.lr` files
- `crates/laros-types` — Bidirectional type checking, generics, narrowing, and the check that a `match` covers every case
- `crates/laros-parse-back` — Checks with `html5ever` that a browser builds the markup as it's written
- `crates/laros-graph` — Body graphs, facts, summaries, keys, route graphs and page plans. Only its folders are there so far
- `crates/laros-oxc` — Isolated single-crate wrapper for Oxc, which reads TypeScript's types
- `crates/laros-db` — Salsa incremental query database & driver
- `crates/laros-cli` — The `laros` command: `laros check` and `laros explain` so far
- `crates/laros-docs` — Reads `docs/design.md`: its Markdown blocks and its Laros examples, for `xtask` and the tests
- `crates/laros-test-support` — Random tests, and example programs with their mistakes
- `crates/laros-workspace-features` — No code: keeps the features of outside libraries the same in every build
- `crates/xtask` — Codegen (`laros.ungram`), design-doc checks, maintenance tasks

### Planned Crates
- `laros-css` — Isolated single-crate wrapper for Lightning CSS
- `laros-styles` — Scoped CSS, cascade layers, style warnings, content collections, Biome a11y rules
- `laros-lower` — 6 lowering passes and 4 emitters
- `laros-fmt` / `laros-fix` / `laros-lsp` / `laros-napi` — Developer tooling & Vite bridge

## Development

```bash
# Check a project, and read more about a code
cargo run -p laros-cli -- check path/to/project
cargo run -p laros-cli -- explain S021

# Run all tests (snapshots are strictly checked, never auto-updated)
INSTA_UPDATE=no cargo test --workspace

# Format & lint
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings

# Count the examples extracted from docs/design.md
cargo xtask doc-examples --stats

# Check that each one parses as the document marks it (part of the full test run)
cargo test -p laros-syntax --test doc_examples
```

## License

Licensed under the [MIT License](./LICENSE).
