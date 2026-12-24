## Summary
<!-- Describe what changed and why from first principles. -->

## Architectural & Invariant Checklist
- [ ] Lossless CST invariant preserved (`tree.text() == input` for valid and malformed inputs)
- [ ] Position-free IR preserved (no byte spans/offsets inside `ItemTree`, `Body`, types, facts, or lowering passes)
- [ ] Deterministic output (no `HashMap` iteration order or non-deterministic IDs)
- [ ] External tool isolation preserved (Rule 2: single wrapper crate/module per external dependency)

## Test Rigor Checklist
- [ ] Full-structure assertions (entire CST / HIR / type / graph / emitted output asserted — never single-node checks)
- [ ] Exact diagnostics asserted (count, code, span/anchor, message, fix)
- [ ] Error recovery, negative, and boundary cases covered
- [ ] `INSTA_UPDATE=no cargo test --workspace` passes with every snapshot diff manually audited

## Senior Review Sign-Off
- [ ] `laros-logic-reviewer` (full surrounding files inspected, first-principles logic check)
- [ ] `laros-quality-reviewer` (code quality, extensibility, maintainability)
- [ ] `laros-test-reviewer` (test rigor & shallow-assertion audit)
- [ ] `laros-design-reviewer` (at the end of a phase: is this the right design?)
