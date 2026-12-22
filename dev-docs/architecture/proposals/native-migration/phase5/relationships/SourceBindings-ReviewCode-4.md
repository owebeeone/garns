# SourceBindings — CODE-AXIS REVIEW 4

**Review object:** DRAFT `phase5/relationships/sourcebindings.gyld.py`, GARNS `cabf050e9e4206775931bcaaa0c8525c6d0dd0af`, GWZ `2d795dc785bdfddeb93e78a99e4da22e9c353218`  
**Baseline:** GARNS `27caf14`, GWZ `e7387a7`, committed diffs with focused review since `2fe2535`.  
**Date:** 2026-12-22 AEDT  
**Axis:** Publication, engine call graph and import compatibility. Independent, adversarial, read-only. No reliance on the concurrent review. Filed verbatim by the lane owner.

**Verdict: GO** — no open findings on this focused Code axis.

## 0. Evidence base

Verified both HEADs before and after. Read governing DRAFT, combined runtime verdict, earlier reports and remediation plans, committed production changes, `source_bindings.rs` 1–379 and `runtime_parity.rs` 470–652.

Ran installed isolated Python snapshots, check, analyze, serialization, import and single-edge mutations. All 39 supplied examples round-tripped byte-identically. An additional 96 combinations of detached and world-owned receivers, creation, sharing, aliases and inventory placement recovered intact. Logs recorded 255 installed and 1,235 unit passes. The locked Rust run was unfinished at inspection. Application reader recorded 26 assertion failures.

## Problem, requirement provenance, and scope

Owner requested preserving checked existential providers and independently validating resource references on import. Earlier missing alias evidence and incorrect inventory traversal demonstrated the need for Rust retention and import changes. The final local corrections reuse existing member answers, expression links and declaration identities. No new architecture, dependency, parser, language, SQL or expectation changes. GWZ changes remain managed pins and metadata.

## 2. Invariant analysis

| Prior finding | Independent replay | Closure |
|---|---|---|
| Code P2-1 | World aliases to detached shares and member aliases | Closed |
| Code P2-2 | Detached inherited creations and aliases | Closed |
| Code P2-3 | Both intermediate visibility orders and sibling swaps | Closed |
| Code P2-4 | Inventoried creations and distinct-member marker redirect | Closed |
| Code P2-5 | Equivalent resource and component aliases, both visibility orders and unequal redirects | Closed |
| Code P2-6 | Direct and nested world shares of `m`, transitive detached sharing and sibling redirects | Closed |
| Combined Code P2-6 / State P2-2 | File aliases, nested creation and qualified sharing | Closed |
| Previous State P2-1 | Opposing aliases to two resources on one component and alias swaps | Closed |

The importer chooses the inventory at each provider hop, bounds traversal with visited scopes and preserves direct-member precedence. Independent resource and intermediate provider mutations failed import. Repeated alias reads and provider-label collisions recovered in both read orders.

## 3. Risks and next action

Record the focused verdict alongside the independent review and completed suite receipts. Older graphs lacking necessary evidence require regeneration. Overall Phase 5 remains open.
