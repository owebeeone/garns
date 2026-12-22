# SourceBindings 2 — STATE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/sourcebindings.gyld.py`, GARNS `80473297441486fbdca912c48a4ba2e513b5316e`, GWZ `c668f1f0bdc954a40519f93c6553fdc85097d25f`  
**Baseline:** GARNS `27caf14`, GWZ `e7387a7`, committed diffs including remediation since `7b5d04c`.  
**Date:** 2026-12-22 AEDT  
**Axis:** Checked provider state and JSON recovery. Independent, adversarial, read-only. No reliance on concurrent review. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two local P2 findings. I pre-commit to GO on a revision resolving both as specified.

## 0. Evidence base

Verified both HEADs before and after. Read workspace rules, architecture index, DRAFT, combined runtime verdict, both prior review pairs, remediation plan, production diff, `import.rs` 1844–2130, `source_bindings.rs` 1–243 and `runtime_parity.rs` 470–652. Ran installed isolated snapshots, both reports, serialization, import and mutations. Logs showed 255 installed and 1,235 unit passes, Rust running, 26 application assertion failures.

## Problem, requirement provenance, and scope

Owner requested preservation and validation of selected existential sources. Both counterexamples pass both reports and serialize, then unchanged import fails `E_GRAPH_FORMAT: redirected existential source`. These are uncovered combinations without evidence of regression. Local Rust graph corrections and tests suffice. No parser, SQL, dependency or expectation changes required.

## 1. Findings

### [P2-1] Detached sharing markers mask direct members

`publication.rs:399–411`, `import.rs:1883–1896`. In `source_bindings.rs`’s graph scaffold use prefix `create M as other alias m as base module N {public shared inherit base public alias other.Links as m} create N as n`, source `n.Links` and second query reading `n.m`. Both synthetic share and alias occupy `n.m`. Renaming the alias or removing the first query restores import. Separate synthetic sharing edges from direct names. Test both queries together, sibling swaps and `public create M as m` with `n.m.Links`.

### [P2-2] Distinct inherited aliases with identical targets appear ambiguous

`import.rs:1931–1944`. Prefix `module B {public alias m.Links as L} create B as b create B as c`, members `module N {public shared inherit b shared inherit c} create N as x`, source `x.L`. Both aliases point to the same resource. Removing the private share restores import. Compare effective targets when validating equivalent inherited candidates. Test reversed visibility, `public alias m as w` with `x.w.Links`, and reject unequal redirects.

## 2. Invariant analysis

| Prior finding | Fresh replacement replay |
|---|---|
| State P2-1 | Closed. `foo.Links` alone and with `n.Links` recovered. |
| State P2-2 | Closed. `a.inner.Links` and `a.L` recovered separately and with world shares. |
| CombinedRuntime Code P2-6 / State P2-2 | Closed. Detached aliases and qualified shares recovered. |

All 35 supplied cases round-tripped byte-identically. Resource redirects failed. Visited scopes bound traversal.

## 3. Risks and next action

Remediate both importer cases together and re-review. Phase 5 remains open.
