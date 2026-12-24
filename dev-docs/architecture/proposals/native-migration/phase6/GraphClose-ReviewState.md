# GraphClose — STATE-AXIS REVIEW

**Review object:** Candidate GWZ `3073a91054a4d50a19c467de058203040978d21e`, garns `a5ae5fb6d96bf264bbcff0d72a31e458c27f2e8b`  
**Baseline:** GWZ `d68697d9c1dddf6ce11fb48fb7ddfcd0b1e39553`, garns `dc75bdbe854a501931911f8d970fd6d6e84ba32c`, via git show/diff.  
**Date:** 2026-12-24  
**Axis:** State integrity and recovery. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — one P2. I pre-commit to GO on a revision resolving P2-1 as specified.

---

## 0. Evidence base

Both tuples and GWZ pin verified before and after. Read Phase 6 graphclose and retirementverdict, engine and resolver diffs. Candidate logs show 13 complete round trips, ten focused passes and passing structure lint. Probed installed wheel with `clean/bin/python -IB`.

## Problem, requirement provenance, and scope

Owner requested five graph repairs, lint cleanup and reruns. Local compiler changes, archived ledger include, tests and records address documented failures. Applications, grammar, Python API, SQL and dependencies remain untouched. No infrastructure prerequisite.

## 1. Findings

### [P2-1] Query bindings can override creation ownership

`native/resolver/src/resolved_graph/import.rs:3014–3033` trusts query-local bindings without reconciling the owning creation. This defeats graphclose’s redirection prohibition.

Reproduce using `context_graphs.rs`’s direct `Reads[first]` example. Add `public create Reads[second] as other` inside App. Export, then swap `bindings` and `details.body` between `app.read.find` and `app.other.find`, leaving both module creations unchanged. `from_graph_json` accepts and re-exports equal JSON. Each query now reads its sibling’s provider.

Validate formal identity and actual against owning creation bindings and arguments. Reject this swap and retain untouched round trips.

## 2. Invariant analysis

Links alone were rejected. Engine extraction preserves binder failure ordering (`binding.rs:256–313`), operand merging (`reference.rs:514–555`) and default dispatch (`driver.rs:90–113`). No new persistent writes.

## 3. Risks and next action

Repair ownership validation and replay both mutations before landing.
