---
name: laros-ungrammar-codegen
description: >-
  Procedure for maintaining laros.ungram and regenerating the typed AST layer
  over rowan CST nodes via cargo xtask codegen. Use whenever adding, renaming,
  or modifying syntax nodes or tokens in laros-syntax.
---

# Laros Ungrammar AST Codegen

Laros generates its typed AST views (`ast::ComponentDecl`, `ast::Element`, `ast::MatchArm`, etc.) from `crates/laros-syntax/laros.ungram` using `cargo xtask codegen`. The parser itself is hand-written; `laros.ungram` formally specifies the valid tree shapes over `rowan`.

## Procedure

1. **Edit `crates/laros-syntax/laros.ungram`**:
   - Follow rust-analyzer's `ungrammar` syntax (`Name = rule`, `'token'`, `?`, `*`, `|`, `label:Rule`).
   - Remember: every accessor generated returns `Option<T>` or an iterator because any child may be absent in broken code.
   - Error nodes (`ERROR`) have no typed AST wrapper; their children remain accessible.

2. **Regenerate typed AST & `SyntaxKind` glue**:
   ```bash
   cargo xtask codegen
   ```

3. **Verify Parity & Determinism**:
   - Run `cargo xtask codegen --check` (ensures checked-in generated code matches `laros.ungram` cleanly; enforced in CI).
   - Run `INSTA_UPDATE=no cargo test -p laros-syntax` to verify the 1:1 parity test (no `SyntaxKind` node without an ungrammar production, and no ungrammar production without a `SyntaxKind`).

4. **Format & Lint**:
   ```bash
   cargo fmt --all -- --check
   cargo clippy --workspace --all-targets -- -D warnings
   ```
