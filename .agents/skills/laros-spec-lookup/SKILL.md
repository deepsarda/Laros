---
name: laros-spec-lookup
description: >-
  Fast, targeted lookup into Laros's 42,600-line design document (docs/design.md)
  without flooding context. Use before implementing or reviewing any compiler
  stage, language construct, diagnostic, runtime rule, or API.
---

# Laros Design Document Lookup

`docs/design.md` is ~42,625 lines (~4.2 MB). **Never read the whole file.** Use the indexed table of contents in [references/toc.md](./references/toc.md) to jump straight to the authoritative section.

## Procedure

1. **Identify the owning tab** (every rule in Laros has one home):
   - Syntax, grammar, precedence, markup, styles, modules → **Language specification**
   - Exact built-in types, attributes, CLI commands, diagnostics, config → **API reference**
   - Placement, copies, keys, privacy, trips, nodes/links/facts → **The graph**
   - Pipeline, lexers, parser, AST/HIR, type checker, fact engine, lowering, emitters, Salsa, LSP, tools, parse-back → **Compiler**
   - Execution, wire format, frames, attaching, retries, outbox, service worker → **Runtime**
   - Trust boundaries, providers, gates, owners, `Pii`/`Password`/`@masked`, CSP → **Security**
   - Hosts, manifest, compatibility window, build report → **Deployment**
   - Pinned crates/tools and wrapper rules → **Technology we reuse**
   - v1 vs *later* scope, *Known gaps*, *Open questions*, *Settle while building* → **Roadmap and open questions**

2. **Look up line numbers** in [references/toc.md](./references/toc.md) and read only the targeted line range with `read_file`.

3. **Always cross-check Roadmap & Open Questions** (`L42313–L42625`) before implementing a subsystem so you know:
   - What is `v1` vs *later* (reserved syntax that emits a "ships later" error).
   - Whether any *Open* question or *Settle while building* item affects your subsystem.

4. **Apply Logic Over Prose**:
   - Recall the document's own rule (`L129`): *"Where the text and its intent disagree, the intent wins, and the text is a bug."*
   - If you spot an ambiguity or contradiction while reading, note the exact line numbers and reason from first principles.
