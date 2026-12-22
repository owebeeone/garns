# InheritedSource — STATE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/inheritedsource.gyld.py`, GARNS `748c71cb71901280117cc7583a40419289445270`, GWZ `7a149c8890db8e94664752294669308ada5caecc`. Both verified at start and finish.

**Baseline:** GARNS `02f9094`, GWZ `5363a73`, correction since `c9ada37` and `464dba0`. Committed diffs and `git show HEAD:` for architecture index.

**Date:** 2026-12-22 AEDT

**Axis:** State retention, recovery and inconsistent-link rejection. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — zero focused findings. Both local defects closed.

---

## 0. Evidence base

Read workspace rules, architecture index, source binding verdict, inherited source scope and `InheritedSource-RemPlan.md`. Inspected `runtime/query.rs:144–225`, `runtime.rs:614–644`, `import.rs:1840–2195`, `source_bindings.rs:1–94,342–424`, and `runtime_parity.rs:514–655`.

Installed isolated Python `-I -B` probes returned 25 equal live and imported states across `examples`, `more`, `remainder`, `paired`. Replayed the eight inherited cases separately with repeated serialization and mutations. Installed log recorded 255 passes. Broader suites were still running. `git diff --check` flagged only Markdown hard breaks in verbatim prior reviews.

## Problem, requirement provenance, and scope

The owner commissioned inherited existential source retention. Lexical absence originally discarded the terminal selection. The first correction still left two different inherited creations named `x` indistinguishable on recovery. Existing component links suffice to constrain selection. The Rust producer records the checked head and the importer checks its target against reachable declarations. This localized adjustment preserves selection semantics and graph vocabulary. Scope covers retention, validation, synthetic regressions, records and managed pins. No dependency, parser, expectation or backend changes required.

## 1. Closure table

| Prior finding | Replay | Result |
|---|---|---|
| SourceBindings State 4 P2-1 | `x.L`, `a.x.L`, both visibility orders | Closed |
| InheritedSource Code P2-1 | Competing `x` creations, `x.L`, `t.x.L`, both visibility orders | Closed |

## 2. Invariant analysis

All eight selected the expected `m.Links` or `m.Others` and repeated serialization was stable. All 24 independent component, alias and resource redirects failed with `E_GRAPH_FORMAT: redirected existential source`. Forwarded heads, chained aliases, nested queries, extra inheritance and sibling creations of the same module round-tripped. No durable writes, locks or restart protocol changed.

## 3. Risks and next action

The earlier inventory failure for a world sharing its own local creation remains a separate follow-up. It occurs without existential expressions. No evidence here resolves overall Phase 5 parity. File this focused verdict alongside completed suite results.
