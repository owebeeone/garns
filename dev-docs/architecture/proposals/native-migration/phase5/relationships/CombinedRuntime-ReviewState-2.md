# CombinedRuntime — STATE-AXIS REVIEW 2

**Review object:** DRAFT `phase5/relationships/combinedruntime.gyld.py`, GARNS `e57f8ee0816d6723ca9d27c99baab9f8e8433c5f`, GWZ `1e82546ef64ae624344f8f3e013dc61afb8f826b`.
**Baseline:** GARNS `dbb499d`, GWZ `2de99e5`. Focused committed diff from GARNS `ba2fdb3`.
**Date:** 2026-12-22 AEDT
**Axis:** Checked state, identity and graph recovery. Independent, adversarial, read-only. No reliance on the parallel review. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one local P2 remains. I pre-commit to GO on a revision resolving P2-2 as specified.

---

## 0. Evidence base

Verified both heads before and after. Read the DRAFT, empty-list verdict, prior reviews, merged remediation plan, Rust changes and `runtime_parity.rs` additions. Replayed original counterexamples using installed isolated Python, `parse_document`, `snapshots`, both reports, live graph serialization and `from_graph_json`. Logs showed 255 installed and 1,235 unit passes, Rust in progress and 26 application assertion failures.

## Problem, requirement provenance, and scope

Owner requested coordinated runtime parity and equivalent checked live/imported graphs. The remediation addresses concrete lexical and binding failures within authorized Rust checker, importer, tests, records and managed pins. No dependency, parser, SQL or historical expectation change needed. A localized resource identity correction remains necessary.

## 1. Findings

### [P2-2] Existential source validation assumes local ownership and skips qualified paths

`native/resolver/src/resolved_graph/import.rs:988–1019`. The importer substitutes same-component ownership for lexical reachability on simple paths and skips identity verification on longer paths.

Using test `ROWS`, append `module A {public query find(k:Text){select { Items as i where exists Links e where true }}} create A as a`. Both reports pass and the live graph serializes. Unchanged JSON fails with “redirected existential source”.

Alternatively keep Item and Items at world level, move Link and Links into `module A` as public declarations, create A as a and use the same world-level query with `exists a.Links e where true`. Intact import succeeds. Redirect only the Links path’s referenced declaration to Items. Import succeeds again, exposing the wrong resource.

Validate supported lexical ancestor and qualified component paths against the selected resource, retaining alias handling. Add both examples as intact round-trip and redirected-edge rejection tests.

## 2. Invariant analysis

| Prior finding | Replay and disposition |
|---|---|
| P2-1 | Closed. Both collisions failed both reports. Renamed controls round-tripped. |
| P2-2 | Open. Original direct redirect rejected and correlated control passed. Component cases above defeat closure. |
| P2-3 | Closed. Both reordered controls round-tripped and duplicate labels failed import. |

Direct and chained resource aliases round-tripped. Transparent scalar, optional, nested list and object comparisons round-tripped.

## 3. Risks and next action

Correct existential identity within the remaining bounded remediation round. Broader application parity remains open.
