# GraphClose — STATE-AXIS REVIEW 2

**Review object:** Candidate GWZ `133311a5997a5934af31d05eb1835db1ba2225eb`, garns `75d26eb429e2caef5a7f07404eb47ea17269e2c4`  
**Baseline:** GWZ `d68697d9c1dddf6ce11fb48fb7ddfcd0b1e39553`, garns `dc75bdbe854a501931911f8d970fd6d6e84ba32c`, via git show/diff.  
**Date:** 2026-12-24  
**Axis:** State integrity. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — one P2 remains. I pre-commit to GO once P2-1 closes as specified.

---

## 0. Evidence base

Verified tuples and GWZ pin twice. Read GraphClose-RemPlan, graphrepair and resolver delta since `a5ae5fb6`. Used `graphs-c/clean/bin/python -IB`. Logs show 11 focused passes and 13 complete graphs.

## Problem, requirement provenance, and scope

Owner-directed graph repairs require preserving redirection rejection. Local importer validation remains sufficient. Engine, applications, grammar, APIs, SQL and dependencies unchanged since round one. No additional prerequisites.

## 1. Findings

| Prior finding | Replay | Closure |
|---|---|---|
| P2-1 | Original body/binding swap rejected | Open through omitted binding |

### [P2-1] Query-local metadata still controls ownership validation

`native/resolver/src/resolved_graph/import.rs:3018–3055,3076–3098` skips creation checks when a query binding disappears, permitting outer lookup.

In `context_graphs.rs`’s direct `Reads[first]` fixture rename sibling `second` to `D`. Set `app.read.find.bindings` to its empty `arguments` reference. Redirect expression `name_details.referenced_declaration` from `app.first.{Rows,Data}` to `app.D.{Rows,Data}` respectively. Import accepts and re-exports identical JSON despite unchanged creation.

Determine required component formals from the owning creation before fallback. Reject missing or inconsistent query bindings. Add this mutation as regression.

## 2. Invariant analysis

Omission alone failed. Unmodified shadowing, detached nested and multiple-formal examples round-tripped.

## 3. Risks and next action

Repair the remaining ownership bypass and rerun both counterexamples.
