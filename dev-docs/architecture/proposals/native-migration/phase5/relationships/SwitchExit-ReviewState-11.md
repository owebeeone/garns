# Phase 5 SwitchExit — STATE-AXIS REVIEW

**Review object:** DRAFT `dev-docs/architecture/proposals/native-migration/phase5/relationships/switchexitabsence.gyld.py`  
**Baseline:** GWZ f75e1f3..7c3f6ae15f92e5779bad41ece46fa96796aac7f9, GARNS c1e0141..39e0e8c3e35d7e2e9c3e86958163809c9b03e2c9. Both HEADs verified unchanged at start and end. Committed sources via `git show` and `git diff`.  
**Date:** 2026-12-23 AEDT  
**Axis:** Publication, import, identity and lazy reads. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one additional local P2 finding blocks.

---

## 0. Evidence base

Carried forward workspace rules, architecture index, review-loop, Switch/Review, result Authority, checkpoint, report/read/performance rulings and routes G/B/J. Read SwitchExit records, tenth reports and both acceptance maps. Inspected b76749a delta, `test_switch_fields.py` 531–602, `defaults.rs` 317–328,476–525,879–969, `runtime/policy.rs` 128–175,212–335,402–483 and `import.rs` 1938–2023. Compared installed `-IB` and Phase 4 `-B` probes.

## Problem, requirement provenance, and scope

Owner authorized four coordinated repairs. Criteria A/B require consistent nested destination handling. Switch fidelity requires preserving supported field access. Phase 4 demonstrates the loss below. Local native policy dispatch and regression tests suffice. Evidence and lock authorized. Parser, applications, Python product, SQL, dependencies and Phase 6 remain outside scope.

## 1. Findings

### [P2-1] Constant list dispatch misses contextual absence and empty descendants beneath sets

Additional parity gap. The prior constant-list route remains reachable after the repair. `native/resolver/src/resolved_graph/build/library/analysis/runtime/policy.rs:154–175,420–432` detects empty lists and objects but neither null elements nor descendants of sets. `defaults.rs:936–943` consequently evaluates the list as a constant without contextual element admission.

Use `/virtual/a.garns`, `parse_document` and `from_documents`:

```text
world App {record R[type T] {id:T x:list[optional[T]] default [null]}
resource Rows of R[Integer] {identity(id) supplied unique(id)}
query q(){select {Rows}}}
create App as app build mainBuild {world app}
```

Also use `x:list[set[list[T]]] default [{[]}]`. Repeat both with `assigned` and `on insert`. Phase 4 exposes x throughout. Native check, analysis and acquisition fail `E_CONSTANT_UNSUPPORTED` and `E_CONSTANT_INVALID_VALUE` respectively. `[null,id]` and `[{true?[]:[]}]` round-trip. Apply destination-aware traversal to these constant shapes. Require both acquisition routes, imported T/Integer identities and rejection of nonnullable null, wrong carriers and missing names.

## 2. Invariant analysis

| Prior State P2 IDs | Installed replay |
|---|---|
| R1 1–4 | Modifiers, generic, provider and typed identity pass |
| R2 1–3 | Applications, Float64 arms and source owners pass |
| R3 1–6 | Identity variants, fallback, suffixes, relationship, use and trait pass |
| R4 1–6 | Defaults, grouping/sign, conformance and traits pass. Bad separator rejected |
| R5 1–5 | Arithmetic, calls, traits and conditional/set pass. Invalid NAME rejected |
| R6 1–3 | Boolean/list, prefix optional and object pass. Corruptions rejected |
| R7 1–3 | Comparisons, supports equality and precedence pass including malformed controls |
| R8 1 | Applied operands pass. Damaged brackets rejected |
| R9 1–2 | A–C original matrix and keyword corruptions pass |
| R10 1 | Empty defaults and both arm orders pass |
| R10 2 | Direct/grouped/applied supports pass. Corrupted keywords rejected |
| Code R10 1–3 | Successive promotion, conditional absence and empty assignments pass including negative controls |

D recorded 485 blocked-route passes and thirteen application confirmations. Earlier goldens, traps, growth and order evidence carried forward.

## 3. Risks and next action

E remains unsatisfied. Return P2-1 for owner disposition. Remaining D gates require owner verification.

## Round 11 State addendum

Verified unchanged GWZ `0355beca1ef9d925e26596547ee866833683587a` and GARNS `998406891583387e607096ad66d78b76a4067a45`. The member delta from `39e0e8c` changes only `native/resolver/tests/trait_use_and_open_fields.rs`.

The expectation change is justified under the owner-authorized absence repair. A record-owned `optional[T]` admits null without converting a payload. Installed replay confirmed live and imported fields retain `optional` and argument `T`, with exact serialization. Both `default 1` and unresolved `M.Extra` still raise `E_INCOMPLETE`. The unbound module control remains incomplete under strict checking, exit 3.

**Original verdict stands — NO-GO.** The test correction introduces no additional finding. Round 11 State P2-1 remains unresolved, and criterion E remains unsatisfied.
