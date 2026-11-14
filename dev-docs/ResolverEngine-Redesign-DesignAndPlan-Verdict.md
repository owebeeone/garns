# Resolver engine redesign: review verdict

**Status:** accepted as a design and plan at `ResolverEngine-Redesign-DesignAndPlan-DRAFT.md`, sha256 `cc294515924ade6a5220fda958e02c8ac949e48c90f2d0c336e8f4bb82dc3e84` (revision 4), after both axes reported GO.
- Consistency: `-ReviewConsistency-4.md`, sha256 `76b8d723…`.
- Safety: `-ReviewSafety-4.md`, sha256 `3cedd225…`.

**What this accepts:**
- the failures, the design, the test strategy and the phased plan, as written in that revision;
- nothing else.

**What it does not accept:**
- It authorises no phase, step, code change, commit or push.
- It does not accept DR-10 to DR-13, which remain proposals for the owner.
- It does not re-confirm DR-2 or DR-8.

The document was not edited after acceptance. Its header still reads "DRAFT", because the reviewed bytes are the accepted object.

## Review ledger

| Round | Revision (sha256) | Consistency | Safety | Result |
|---|---|---|---|---|
| 1 | 1 (`585e8c97…`) | NO-GO: 5 P2, 10 P3 | NO-GO: 10 P2, 7 P3 | Remediation 1 (`RemPlan.md`). Fresh reviewers replaced both, because the architecture changed. |
| 2 | 2 (`97da2678…`) | NO-GO: 2 P2, 8 P3 | NO-GO: 4 P2, 9 P3 | Remediation 2 (`RemPlan-2.md`). No new architectural root cause. |
| 3 | 3 (`de7d459e…`) | NO-GO: 1 P2, 1 P3 | GO: 4 P3 | Remediation 3, the round allowed for non-architectural corrections only (`RemPlan-3.md`) |
| 4 | 4 (`cc294515…`) | GO: no findings | GO: 1 P3 | **Accepted** |

**Reviewers**
- Round 1: two peer-blind reviewers.
- Rounds 2–4: two fresh reviewers, who continued with their context intact.
- No round had more than two reviewers.

**Architectural root causes**
- All were found in round 1: the dependence model, the crate layering, cutover against reference-only components, and the test net.
- None was new in rounds 2–4, so the two-round cap did not stop the lane.

**Defects found by blind convergence (both axes independently)**
- Round 1:
  - atom granularity;
  - the crate cycle;
  - cutover breaking `native/parser`;
  - the lint against carried files;
  - the case model without depth or order.
- Round 2:
  - lint residue in carried files;
  - the step 5.2 pre-commit compile.

**Regression introduced by a remediation**
- Round 3's narrowing of ownership left instance boundaries without an owned set (Consistency P2-8).
- It was found by the reviewer that requested the narrowing, and fixed in revision 4.

## Open items carried into the work (non-blocking)

| Item | Source | Where it is resolved |
|---|---|---|
| Freeze `garns_cases` with the oracle at the Phase 0 exit. Alternatively, any later change re-runs the replay, repeats the sample check and records one ledger line. | Safety-4 P3-21 | Step 0.2 or the Phase 0 exit |
| SCC ids are unique for the session. The SCC id travels in the cycle fault's `Detail`. | Safety-4 note; Consistency-4 note | Step 4.17 |
| Step 5.2's list names the `route_audit` node-name reads at `scheduler_variadics.rs:50-62`. The "build and pass" rule already covers them. | Safety-4 note | Step 5.2 |

## Decisions needed from the owner before work starts

| Id | Needed before | Proposed default |
|---|---|---|
| DR-12 | Phase 0 exit | An inherited binding is not owned at a candidate boundary, for either condition kind (contract line 7, D-22, D-25). Instance boundaries keep their ownership. |
| DR-13 | Phase 0 exit | The W1 and W2 expectations, as in §1.1 |
| DR-2, DR-8 | Step 1.1 | Re-confirm. The wording changed from what was accepted; the substance is the same. |
| DR-10 | Step 4.3 | Keep the `c9255ad` behaviour on token-text comparison |
| DR-11 | Step 4.10 | Keep the `c9255ad` behaviour on the 20 concept differences |
| Phase 0 | — | Authorisation to start, and the git operations of step 0.1a |

## Owner rulings

**2026-11-15: DR-10, DR-11, DR-12 and DR-13 are accepted as their proposed defaults** (owner: "Accept all four").
- DR-12: an inherited binding is not owned at a candidate boundary, for either condition kind. Instance boundaries keep their ownership.
- DR-13: the W1 and W2 expectations are as stated in §1.1.
- DR-10: keep the `c9255ad` behaviour on token-text comparison.
- DR-11: keep the `c9255ad` behaviour on the 20 concept differences.

**2026-11-15: Phase 0 is authorised** (owner: "Start Phase 0"), including the git operations of step 0.1a.
- Lane: `garns-wz-resolver-redesign` (gwz local lane, family of `garns-wz`), cloned from the clean `garns-wz-resolver-unification` lane because `garns-wz` itself holds a partial-clone scratch checkout that `gwz local clone` refuses.
- Branch `resolver-redesign` in both repositories: `garns` from `c9255ad`, root from `a5dd5e2` (root `codex/resolver-unification`).

**Still open**
- DR-2 and DR-8 re-confirmation, due at step 1.1.
