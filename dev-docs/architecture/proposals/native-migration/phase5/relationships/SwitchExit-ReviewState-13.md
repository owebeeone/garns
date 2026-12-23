# Phase 5 SwitchExit — STATE-AXIS REVIEW

**Review object:** DRAFT `dev-docs/architecture/proposals/native-migration/phase5/relationships/switchexitaliasidentity.gyld.py`  
**Baseline:** GWZ f75e1f3..66b672a320865dd065777009b1115c463438b1e7, GARNS c1e0141..c38af122726a3834119d9529b24b09b77415d33d. Both HEADs verified unchanged at start and end.  
**Date:** 2026-12-23 AEDT  
**Axis:** Publication, import, identity and lazy reads. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — three additional local P2 findings block.

---

## 0. Evidence base

Read workspace rules, index, review-loop, Switch/Review, Authority, checkpoint, report/read/performance rulings, SwitchExit and verdict, RemPlans 9–10, R12 reports, alias design and addenda, committed README and G/B/J. Inspected `git show`/`diff` including 0d016f5 delta, graph API, `field_types.rs` 1–224, `application.rs` 776–981, `import.rs` 1498–1564 and 3632–3717. Installed `-IB` replay passed 48 field tests substituting in-memory snapshots for filesystem acquisition. Both-route evidence comes from the 496-pass blocked suite. Compared Phase 4 `-B`.

## Problem, requirement provenance, and scope

Owner authorized native resolver graph repair, synthetic tests, evidence and lock. Switch requires declared identities, complete checked publication and structural validation before access. Existing supported routes expose all failures. No dependency, parser, engine, Python product, application, SQL or Phase 6 prerequisite.

## 1. Findings

Use `parse_document` and `from_documents` at `/virtual/a.garns`:

```text
world App {P record R[type T]{id:T x:X}
resource Rows of R[Integer]{identity(id) supplied unique(id)}
query q(){select {Rows}}} create App as app build mainBuild {world app}
```

### [P2-1] Unused record actual lacks retained field type

P `record Box[type V]{v:V} alias Const[type U]=Text`, X `Const[Box[T]]`. Strict check and analysis pass without obligations. `build/publication/field_types.rs:128–131` reaches `build/application.rs:936–947` without retained Box field data. Acquisition fails `E_GRAPH_UNSUPPORTED`. Adding `y:Box[T]` restores publication. Retain checked record dependencies independently of target use. Require Phase 4’s Box[T]/Box[Integer] observations through reimport, including nested lists.

### [P2-2] Plain alias declaration erased

P `alias L=list[Integer]`, X `L y:L|Text`. `field_types.rs:89–106` returns the transparent target for nonapplications. Live and imported field and first arm expose list. Phase 4 exposes L throughout. Preserve the existing declaration handle at both sites and test sharing and list target. This predates the redesign.

### [P2-3] Union import admits fields as alternatives

Remove `[type T]` and `[Integer]` from R, use `id:Integer`, P `alias Same[type U]=U`, X `Same[Integer]|Text`. Redirect the union pack’s first item to field x. `import.rs:3686–3692` accepts any declaration. Imported `x.declared_type.arguments[0][0].name` returns x. Enforce structural type categories including completed alias targets. Require `E_GRAPH_FORMAT` before access, retaining valid parameter arms.

## 2. Invariant analysis

| Prior State P2 IDs | Installed replay |
|---|---|
| R1 1–4, R2 1–3 | Modifiers, providers, applications, numeric arms, ownership pass |
| R3 1–6, R4 1–6 | Identities, suffixes, relationship, use, trait and corrupted separator pass |
| R5–8 all | Operators, calls, object/conditional policies, corrupted tokens pass |
| R9 A–C, R10 1–2, R11 1 | Nested defaults, supports, null and empty sets pass |
| R12 State 1–2, Code 1–4 | Original C1–C5 cases pass, including Flip, transparent sharing, providers and reversed order |

Direct and indirect argument cycles rejected. Guarded `list[R[T]]` round-trips.

## 3. Risks and next action

D logs show 1,426 unit, 394 installed and two reader passes. Owner retains broader gate verification. E remains unsatisfied. Return findings for disposition.
