# Laros

**Laros** is a programming language and whole-program compiler for resilient full-stack web applications. You write server and browser code in one language (`.lr` files), and the compiler computes where every part of a page runs, what ships to the browser (with zero hydration), how data is cached and refreshed, and enforces security, error-handling, and accessibility guarantees at compile time.

> Status: **Early implementation (Phase 1: front end and incremental core)**. The phases are in [`docs/implementation-plan.md`](./docs/implementation-plan.md).
> Full specification and architecture: [`docs/design.md`](./docs/design.md). How errors work: [`docs/errors.md`](./docs/errors.md).
> New to the code? Start with [`docs/codebase-walkthrough.md`](./docs/codebase-walkthrough.md).

## Architecture Overview

Laros is split into a Rust compiler toolchain (`crates/`) and Node/Browser runtime packages (`packages/`, introduced in Phase 6):

```text
text ─parse─▶ lossless CST (rowan) ─names─▶ position-free HIR ─types/match/parse-back─▶
     ─▶ body graphs & summaries (Salsa) ─▶ route graphs & page plan ─▶
     ─▶ per-declaration gate ─▶ 6 lowering passes ─▶ 4 emitters (Server JS, Browser JS, HTML, CSS)
```

### Planned Crate Layout
- `crates/laros-base` — Core primitives (`TextSize`, `TextRange`, `FilePath`, `Name`, deterministic hashing)
- `crates/laros-diagnostics` — Structured diagnostic model, anchors, chains, edits, `line-index`
- `crates/laros-syntax` — Lexers for 8 modes (code and tags with `logos`), resilient event-driven parser, `rowan` lossless CST, `laros.ungram` AST views
- `crates/laros-hir` — Position-free `ItemTree`, case-exact module resolution, scopes, `Body` arenas, `BodySourceMap`
- `crates/laros-types` — Bidirectional type checking, generics, narrowing, and the check that a `match` covers every case
- `crates/laros-parse-back` — `html5ever` template parse-back & layout-fit verification
- `crates/laros-css` / `crates/laros-oxc` — Isolated single-crate wrappers for Lightning CSS and Oxc
- `crates/laros-styles` — Scoped CSS, cascade layers, style warnings, content collections, Biome a11y rules
- `crates/laros-graph` — Fact engine, Salsa fixed-point summaries, keys, route graphs, page plan, server schedules
- `crates/laros-lower` — 6 lowering passes and 4 emitters
- `crates/laros-db` — Salsa incremental query database & driver
- `crates/laros-fmt` / `crates/laros-fix` / `crates/laros-lsp` / `crates/laros-cli` / `crates/laros-napi` — Developer tooling & Vite bridge
- `crates/laros-docs` — Reads `docs/design.md`: its Markdown blocks and its Laros examples, for `xtask` and the tests
- `crates/xtask` — Codegen (`laros.ungram`), design-doc checks, maintenance tasks

## Development

```bash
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
