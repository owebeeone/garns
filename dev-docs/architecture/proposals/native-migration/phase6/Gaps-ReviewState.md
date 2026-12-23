# Selected gaps — STATE-AXIS REVIEW

**Review object:** GWZ `834a7da96b762cd95f43312942975796288b4c3e`, garns `5aa99d72c2eb331b1f8c9947fd009a3ca62ca953`, candidate o  
**Baseline:** GWZ `d4e1f99c2927e924cef73ea6a9c595111f128992`, garns `51eba30e2dc100744ac4eaf0992ad33462031161`  
**Date:** 2026-12-24 AEDT  
**Axis:** Graph state and recovery. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — Three P2 findings block.

---

## 0. Evidence base

Verified both tuples and pin before and after. Read complete `git diff`, architecture index, `phase6/{policyverdict,gaps}.gyld.py`, `import.rs` 851–868, 1255–1440, 2800–3046 and `selected_gaps.rs` 1–87. Candidate `clean/bin/python -IB` in-memory probes below. `routeslog` reports 11 errors across 539 tests.

## Problem, requirement provenance, and scope

Owner requested selected keyed identity wrappers and sibling-safe view rows and qualified queries. `gaps.gyld.py` requires valid round trips. Changes stay within native resolver, tests, Gyld and GWZ pin. Local import corrections suffice. Parser, Python, grammar, SQL, applications and dependencies remain reference-only.

## 1. Findings

### [P2-1] Projection mistaken for qualified declaration

`import.rs:1310–1315` resolves every multipart selection as a declaration. `test_inverse_lookup.py:47–60` selects `Rows.kids`, targeting `Children` through an inverse field. Reimport raises `redirected qualified query selection`. Preserve projection-specific validation and rerun all inverse lookup controls.

### [P2-2] Detached provider missing from lookup

`import.rs:1312,2868–2913` passes no bindings and loses detached creation evidence. This passes both checks but fails reimport with the same error.

```text
module M {public record R {id:Text} public source S of R {key(id)}} create M as d world W {query q(){select {d.S}}} create W as w build mainBuild {world w}
```

Resolve detached paths against exact creation inventory. Require this and `test_graph_publication.py:239–252` to round-trip while rejecting sibling redirects.

### [P2-3] Missing identity base bypasses validation

`import.rs:1420–1428` requires an existing identity base before checking consistency. In `selected_intent`, replace `w.m.R.id`’s applied wrapper `details.base_type` with null or the Text reference. Both reimport unchanged, losing the required identity despite retained resource arguments and binding. Recognize applied wrappers independently of the supplied base and reject both mutations. Preserve open definitions.

## 2. Invariant analysis

Original sibling row, view, source, resource, context field and identity-base substitutions failed closed. Explicit row aliases and named and unnamed inheritance round-tripped. No filesystem transition changed.

## 3. Risks and next action

Repair importer and rerun the installed suite and mutation controls before acceptance.
