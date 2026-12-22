# CombinedRuntime 2 — CODE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/combinedruntime.gyld.py`, GARNS e57f8ee0816d6723ca9d27c99baab9f8e8433c5f, GWZ 1e82546ef64ae624344f8f3e013dc61afb8f826b  
**Baseline:** GARNS dbb499d, GWZ 2de99e5, focused committed diff from ba2fdb3.  
**Date:** 2026-12-22 AEDT  
**Axis:** Runtime checking and graph compatibility. Independent, adversarial, read-only. No reliance on the concurrent review. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two local P2 defects remain.

## 0. Evidence base

Verified both HEADs before and after. Read prior reports, remediation plan, `runtime_parity.rs` 291–465 and corrective diff. Ran isolated installed `-I -B` snapshots, both reports, live graphs, JSON reimport and mutation probes using the test Demo wrapper. Logs show 255 installed and 1,235 unit passes.

## Problem, requirement provenance, and scope

Owner requested combined runtime parity following clock and expression failures. DRAFT requires retained checked identity and equivalent graph handling. Both remaining defects are importer-local. Existing Rust graph handling and synthetic tests suffice. Parser, SQL, applications, historical expectations and dependencies remain reference-only. No phase waiver.

## 1. Findings

### [P2-5] Object key aliases still break carrier equivalence

`import.rs:2016–2022` requires identical builtin Text key nodes. `type T=Text record Pair {a:object[T,Integer] b:object[Text,Integer] derived same=a==b}` passes both reports and publishes, then unchanged import fails “invalid derived expression”. Even identical `T` keys fail with `type U=Integer` and `b:object[T,U]`. Resolve transparent key chains to Text with bounded traversal before comparing payloads. Round-trip both cases and reject mismatches and cycles.

### [P2-6] Qualified existential sources bypass identity validation

`import.rs:1008–1019` checks single-part paths only. Use test ROWS followed by `module M { <ROWS> } create M as m query find(k:Text){select {Items as i where exists m.Links e where true}}`. Change only the `m.Links` path’s referenced declaration to `demo.Items`. Reimport and export preserve the redirected graph exactly. Validate qualified owner and resource identity, including unused aliases. Reject this mutation and retain the intact control.

## 2. Invariant analysis

| Prior ID | Independent replay | Closure |
|---|---|---|
| Code P2-1 | Both Boolean suffixes rejected, direct update accepted | Closed |
| Code P2-2 / State P2-1 | Links and convert collisions rejected, renamed controls round-trip | Closed |
| Code P2-3 | Both invalid headers rejected, simple host accepted | Closed |
| Code P2-4 | Both ordering directions rejected, equality and inequality retained | Closed |
| Code P2-5 | Direct, optional and nested list aliases pass, Text mismatch rejected | Partial |
| State P2-2 | Direct redirect rejected, qualified redirect accepted | Partial |
| State P2-3 | Reordered controls pass, duplicate labels rejected in both bodies | Closed |

## 3. Risks and next action

Correct both remaining importer cases in the next bounded remediation. Handler publication remains explicitly limited.
