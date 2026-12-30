# Laros — Engineering & Agent Rules

Laros is a full-stack web language and whole-program compiler written in Rust (with Node/browser runtime packages added in later phases). The full architecture and language design live in `docs/design.md`. What an error says, how it's printed and which mistakes get a message of their own is in `docs/errors.md`.

Use the `.agents/skills/` skills (`laros-spec-lookup`, `laros-compiler-testing`, `laros-ungrammar-codegen`) when working on specification details, compiler tests, or grammar updates.

---

## 1. Non-Negotiable Architecture & Compiler Invariants

1. **Lossless Syntax Tree (CST)**: `tree.text() == source_text` byte for byte on every input (valid or malformed). Every byte belongs to exactly one token or one piece of trivia.
2. **Position-Free IR for Salsa Backdating**: `ItemTree`, `Body` (HIR), interned types, facts, and lowering trees MUST NOT store byte offsets, spans, or positions. Positions live strictly in `BodySourceMap` and emitters so editing comments or whitespace stops rebuilds early.
3. **Analysis Never Fails; Lowering Never Errors**:
   - The parser always terminates (every loop consumes or exits) and produces a tree with transparent error nodes.
   - Unresolved names and invalid types become `Unknown` and suppress cascading follow-on errors.
   - The per-declaration gate guarantees lowering never receives error nodes and never emits user diagnostics.
4. **Byte-for-Byte Determinism**: Never depend on `HashMap` iteration order, pointer addresses, wall-clock time, or thread scheduling in AST/HIR ordering, IDs, diagnostics, or emitted output.
5. **Single-Crate Isolation for External Tools (Rule 2)**: Every reused external tool (`oxc`, `lightningcss`, `html5ever`, `salsa`, etc.) sits behind one dedicated wrapper crate/module with pinned versions and Laros-owned fixed defaults. Nothing outside that wrapper imports the underlying tool directly.
6. **Logic & Intent Over Prose**: Follow `docs/design.md`'s own rule: *"Where the text and its intent disagree, the intent wins, and the text is a bug."* Never blindly implement a logical contradiction or hack around a flawed spec sentence — stop and surface it.
7. **Fix Causes, Not Patches**: Avoid cross-feature special cases. Enforce invariants in Rust's type system where possible rather than relying on caller discipline.
8. **Small, Focused Modules in Subfolders**: Avoid massive monolithic files. Keep hand-written source and test files concise (target ~200–500 lines; split files approaching ~600+ lines) by organizing cohesive subsystems into subfolders (e.g., `body/`, `resolve/`, `scope/`, `tests/lexer/`, `tests/parser/`). Generated files (`ast/generated.rs`) are exempt.

---

## 2. Extremely High-Quality Testing Standards

Tests are a primary deliverable, not an afterthought. Shallow tests create false confidence and are rejected during review.

### Mandatory Rules
1. **Assert the Entire Output, Never Just One Node**:
   - **Parser / CST tests of correct code**: ALWAYS assert the **complete lossless syntax tree** — every node kind, every token, every piece of trivia, every error node, and exact byte ranges (via full-tree `insta` snapshots or exact structural comparison). NEVER write parser tests that only check a single child node, node count, or `errors.is_empty()`.
   - **Parser tests of wrong code**: Assert the exact diagnostic list and the round trip (rule 2). Assert the complete tree in one case for each way the parser recovers: each place in the parser that skips something, closes something early or goes on without a missing part. The other cases don't need it.
   - **Lexer tests**: Assert the complete token + trivia sequence (kinds, lengths, `break_before` flags, and exact lexer errors) across the entire input, including mode transitions. The lengths have to add up to the input's.
   - **HIR / Name Resolution / Type Checking / Graph / Lowering tests**: Assert the complete lowered arenas, resolutions, inferred types, fact tables, plans, or emitted bytes — never spot-check one field. What holds no positions also gets a test that a comment or an empty line leaves it equal: `item_tree_before == item_tree_after`, and the same for `Body`.
2. **Enforce Structural Invariants on Every Input**:
   - Every parser test (valid AND broken/malformed) MUST assert `root.text() == input` (lossless round-trip) and verify all spans lie within bounds.
   - Every error-recovery test MUST assert the **exact** diagnostic list (exact count, code, anchor/span, message, and fix) — zero unexpected cascading errors, and zero loose `contains("error")` checks.
   - **Both count for the agreed examples and for ordinary code, not for every wrong text.** On code that nobody would write, a second error or a wrong quick fix is fine, and no code or test gets written for it. For any text at all, only this has to hold: nothing crashes, hangs or gets lost, wrong code has at least one error, and correct Laros has none.
   - **A test may name a sentence instead of repeating its text**: the code and the sentence's name, or the word whose row it is, plus every word that's filled in. Each sentence itself is written out in full once, in a snapshot of all sentences, and a sentence that's missing there fails the tests. Snapshots of whole programs print the full text.
3. **Test Realistic Edge Cases & Failure Modes**:
   - Mode-switch boundaries (`Code` ↔ `Tag` ↔ `AttrText` ↔ `Content` ↔ `String` ↔ `Css` ↔ `DesignToken`), unclosed delimiters/tags/strings, BOM, CRLF vs LF, invalid UTF-8 handling, refused JS operators, line-break statement termination, and deep recursion (`stacker`).
   - Empty input, code that's half typed, the end of the file inside each construct, and characters of several bytes next to a position that's reported.
   - What the grammar tells apart by looking ahead: `<`, `(`, `{`, `if` and patterns, and the order of operators, like `??` beside `&&`.
   - Negative cases: verify invalid programs fail with the exact intended error and do not silently compile.
   - Each rule about a mistake also gets a test with the correct Laros that looks most like it, and that has no error.
4. **Salsa Firewall Tests**:
   - Every incremental stage must include firewall tests recording Salsa query execution events to prove that edits (e.g., comments, whitespace, body-only edits) backdate at the intended query boundary. They assert the exact queries that ran again and those that didn't, and compare them with the tables of what an edit rebuilds in `docs/design.md`.
5. **Snapshot Discipline**:
   - Never accept `insta` snapshots blindly. Inspect every line of every snapshot diff as carefully as production code. Ask whether the output is right, not only whether it changed: a snapshot can hold a bug.
   - Never commit a `*.snap.new` file.
   - A run that checks something MUST use `INSTA_UPDATE=no`, on GitHub and here. Which tests run where is in Section 5.
6. **Reuse Upstream Conformance Suites**:
   - When integrating or porting reused specifications/components, wire their upstream conformance tests (`html5lib-tests`, CommonMark, Biome a11y, WPT URLs, idiomorph).
7. **Self-Describing Test Names**:
   - Name test modules and test functions after the concrete behavior or invariant they verify—never after opaque spec rule or section numbers (e.g. `initializer_call_order.rs` and `initializer_cannot_read_later_local_via_body_function`, not `scope_rule_5`). A reader should understand what broke from the test name alone without opening `docs/design.md`.
8. **The Design's Examples Are Tests**:
   - Every example in `docs/design.md` runs through the compiler, with `cargo test -p laros-syntax --test doc_examples` and `cargo test -p laros-db --test correct_programs`. One without a mark has no error. One marked `<!-- error`, `<!-- syntax error` or `<!-- warning` has the one it's marked with, as soon as the stage that finds it is built.
9. **No Tests That Prove Nothing**:
   - A test that only repeats the implementation, tests a mock instead of the behavior, or still passes when the logic is taken out, isn't a test. Ask of each one which mistake in the code would turn it red.

This section is the full list. The skill `laros-compiler-testing` and the reviewer `laros-test-reviewer` say how to work with it. Where one of them asks for something else, this section counts, and the other file gets corrected.

---

## 3. Senior-Engineer Code Review Protocol

Before marking any non-trivial implementation task complete, run independent reviews using the project's review subagents (`.agents/plugins/laros-review/`):

1. **`laros-logic-reviewer`** — Senior/Principal Compiler & Systems Engineer focused on first-principles logic, correctness, invariants, edge cases, and architecture.
2. **`laros-quality-reviewer`** — Focused on code quality, extensibility, maintainability, API ergonomics, crate/module boundaries, and avoiding future technical debt.
3. **`laros-test-reviewer`** — Focused on test rigor, full-structure assertions, coverage of failure/recovery paths, and catching shallow or tautological tests.
4. **`laros-design-reviewer`** — Principal engineer who questions the design itself: would changing the spec, or replacing parts of the implementation completely, lead to a better result, codebase or developer experience? Runs at the end of each phase, and whenever the same kind of fix keeps coming back. Its findings are proposals that the user decides on, so they don't hold up a review round.

### Core Review Principles
- **Never Review Diffs in Isolation**: Reviewers MUST inspect the full modified files AND surrounding modules, callers, callees, shared types, and tests to understand the real system context.
- **Think Like a Senior Engineer**: Ask *"If I were building this from scratch, would I design and implement it this way?"*
- **Reason From Logic, Not Blind Spec Checklists**: Verify whether the algorithm, data flow, and invariants actually make sense mathematically and operationally. If the implementation obeys a sentence in `docs/design.md` in a way that violates soundness, determinism, or maintainability, flag both the code and the spec gap.
- **Open-Ended Review Prompts**: Always keep review prompts open-ended rather than narrow checklists. Reviewers should evaluate the codebase with full senior-engineer ownership and flag *anything* that feels wrong (oversized files, awkward boundaries, subtle invariants, poor ergonomics, missing tests, etc.), even if no explicit rule names it.
- **Address All Material Findings & Repeat Until Clean**: Resolve all blocking and material findings through separate implementation and test-writer agents—never sweep structural issues under the rug with TODOs. After fixes land, run a fresh independent review round across the logic, quality and test reviewers, and **keep repeating review rounds until a full round returns zero remaining Blocking or Important issues**.
- **What can be Blocking or Important**: something about correct Laros, an agreed example, ordinary code or the codebase itself, or any text that crashes, hangs or gets lost. A wrong message or quick fix on code that nobody would write isn't a finding: close it with "that's fine", and don't pass it on as a task.

---

## 4. Agent Roles & Separation of Duties

The coordinating (main) agent plans, delegates, integrates, and verifies; it does **not** write production code or tests itself.

**Delegate by default**: investigations, word lists, designs and reviews also go to subagents, not only code and tests. The coordinating agent keeps the briefs, the order in which work lands, the commits, the pushes, GitHub's runs and the answers to the user.

1. **Implementation agents** — Separate subagents write all production code (compiler crates, xtask, runtime). Each receives a precise brief: the files it owns, the invariants it must uphold, and what "done" means (builds, clippy-clean, the tests that the change touches pass). Across multiple review-and-fix rounds on the same crates, reuse the existing implementation subagent (via `send_message`) so it retains context.
2. **Test-writer agent** — A dedicated, separate subagent whose only job is writing tests. It works from the spec (`docs/design.md`) and public APIs, never from the implementer's assumptions, and must follow Section 2 in full (complete-structure assertions, exact diagnostics, regression tests for every fixed bug, Salsa firewall tests). It never edits production code; when a test exposes a bug, it reports the failing input and expected behavior back to the coordinator, who routes the fix to an implementation agent. Reuse the existing test-writer subagent across rounds on the same crates.
3. **Review agents** — The logic, quality and test reviewers from Section 3 run after implementation and tests land, independently of both the implementer and the test writer (always fresh per review round). The design reviewer runs when Section 3 says so.
4. **No self-grading**: The agent that wrote a piece of code never writes or approves its own tests, and never weakens a test to make it pass. A test is changed only when it contradicts the spec's intent, and the change must be justified to the coordinator.

### What the Coordinating Agent Must Do Itself

In December 2026, phase 1 went on for days without results, although this file already had rules against that. These were the coordinating agent's four mistakes, and what to do instead:

1. **Say when the whole is done, not only the pieces.** Each agent knew when its patch was finished: it builds and the tests pass. Nobody had said when the front end as a whole is good enough, so there was always a next piece. Write that down before the work starts, and don't move it.
2. **Keep "Important" narrow.** Misleading advice on an everyday mistake like `if (a = b)` is important. The coordinating agent applied that to nearly every message, even for code nobody writes, and after that no round could ever end.
3. **Make the decision.** Saying "good enough, next" is the coordinating agent's call, even though it can be wrong. Another round always felt safer, so the decision was left to the reviewers, whose job is to find problems. The owner paid for that caution with time and tokens.
4. **Check your own work against these rules, not only the agents'.** When the same kind of fix keeps coming back, that's the signal to stop and question the design (Section 3, `laros-design-reviewer`), and not to go on.

---

## 5. Development Hygiene & Commands

- Format check: `cargo fmt --all -- --check`
- Lint check: `cargo clippy --workspace --all-targets -- -D warnings`
- Tests of a change: `INSTA_UPDATE=no cargo test -p <crate> --test <target> <name>`
- Full test suite, on GitHub only: `INSTA_UPDATE=no cargo test --workspace`
- Line endings: Keep LF (`\n`) on all source, test, and snapshot files (enforced by `.gitattributes`).
- On Windows, Rust binaries live in `%USERPROFILE%\.cargo\bin` if not already on `PATH`.

### Tests and Pushes

These hold for the coordinating agent and for every subagent, so each brief says them too.

1. **Full test runs belong on GitHub.** `ci.yml` and `random-programs.yml` run on every push, to any branch. Don't run the whole workspace's tests, the random programs or the test programs of other areas on this machine, not before a push either.
2. **Here, run only** the format check, Clippy, and the tests that the change touches, by name or module. After a move onto a newer commit, it only has to build. Don't run anything twice to be safe.
3. **A red run on GitHub is fine.** Mend it before new work starts. It's no reason to run everything here the next time.
4. **Commit and push each finished piece without asking**, on the branch you work on. Finished work doesn't pile up or wait for other pieces.
5. **A commit message says what changed** in the language or the compiler. It never names the process, like "review round 1" or "phase 2".
6. **A hand-in says what wasn't run**, so nobody takes it for tested.
7. **One build folder per agent**, deleted as soon as its job ends, together with its copies of the repository.

---

## 6. Good Habits (Low Priority)

Guidance, not a rule: everything above wins over it, and it's no reason to hold up a review.

- **Avoid special cases.** In December 2026 the parser grew from 23,000 to 60,000 lines in two days, mostly from code for one more form of another language, and later cases broke correct Laros. Each one looked small and useful on its own. Before you add one, ask in this order: does a general rule cover it, is a row in a table enough, does it belong in the documentation instead? Code of its own comes last.
- **Look at the total, not only at the change.** When the same kind of fix keeps coming back, stop and question the design (Section 3, `laros-design-reviewer`).
