# ResolverEngine-Redesign-DesignAndPlan — SAFETY-AXIS RE-VERDICT, ROUND 4

**Review object:** `/Volumes/projects/limbo/garns-wz/garns/dev-docs/ResolverEngine-Redesign-DesignAndPlan-DRAFT.md`, revision 4 (1,053 lines), sha256 `cc294515924ade6a5220fda958e02c8ac949e48c90f2d0c336e8f4bb82dc3e84`, uncommitted.

**Inputs**
- Remediation plan: `RemPlan-3.md` (`3bf6242e…`).
- Revision 3 as reviewed: `evidence/DRAFT-revision-3.md` (`de7d459e…`).
- My round-3 report: `-ReviewSafety-3.md` (`2e0719b0…`).
- The other axis's round-3 report: `-ReviewConsistency-3.md` (`04c5c3d2…`), read as context.

All hashes matched at the start and at the end. The evidence files and the baseline (`c9255ad`, read through `git show`) are unchanged.

**Date:** 15 November 2026

**Axis:** SAFETY. This axis asks what the text permits to go wrong: degraded and mixed-version paths, irreversible steps, stuck states, gates that pass falsely, and widened blast radius. It is the same reviewer as rounds 2 and 3, read-only. Nothing was built, run, fetched or written.

**Verdict: GO.** There are no P0, P1 or P2 findings and no NEW-ARCHITECTURAL root cause. P3-17 to P3-20 are closed. One new P3 (P3-21) does not block.

---

## 1. Closure table

| ID | Disposition | Re-check on revision 4 | Status |
|---|---|---|---|
| P3-17 | Oracle edits made in steps 0.1b–0.3 and frozen at the Phase 0 exit; case format and comparison in a new `garns_cases` crate; sample-equivalence check | Step 0.2 now builds the format, the comparison and the rendering specification before step 0.2b writes the oracle's capture module and replay binary, so the ordering contradiction is gone. One comparison implementation serves both the replay binary and the runner (§3.1 edit 6). The Phase 0 exit checks that they classify a fixed sample identically. | **Closed** (residual P3-21) |
| P3-18 | `native/oracle/.gitignore` with `/target/` | It is in permitted edit 1, together with `[workspace.package]`, which the copied manifest's `version.workspace` and `edition.workspace` need. | **Closed** |
| P3-19 | Step 5.2 makes every test edit needed for `cargo test -p garns_resolver` to build and pass; the facade counts executed roots | The governing sentence now covers both build and pass. The required edits are listed:<br>• counter, `uses`, `route_selections` and `report_retained_proofs` reads in every file;<br>• the four `template_*parity.rs` files deleted (these, plus `g6au_retained_concept_resources.rs:505`, are the five `replay_plain` callers);<br>• `resolved_graph.rs:61`.<br>Counting only executed roots matches c9255ad, where memo hits skip the `scheduler` increment (`source_task.rs:110-112`, `:327-331`) and limit results are never memoised. So `route_audit.rs:37` holds. Step 5.3a is restated as restoring the work assertions. One residual: the enumerated list no longer names the `route_audit` node-name reads at `scheduler_variadics.rs:50-62`, which revision 3 covered. The facade writes only `"entry"`, so those reads still need an edit. The "build and pass" sentence covers them, so this is wording only. | **Closed** |
| P3-20 | Each generator keeps its source test's expected outcome; a bound counts only when both sizes produce it | Stated in §3.7, and a wrong outcome fails the gate row. | **Closed** |

**Is `garns_cases` isolated enough that the oracle stays frozen?**

- **What holds.**
  - Its dependencies are the standard library and `serde_json` only, with no engine crate (§2.2, §3.1). So the oracle workspace pulls in nothing that Phases 2–4 rewrite.
  - Nothing in the main workspace depends on the oracle, so there is no cycle.
  - Its version and edition fields are inherited from `native/Cargo.toml`, as for `native/syntax`.
  - Its lock entry enters through permitted edit 1 in step 0.2b, before the freeze.
- **What does not hold.** The text freezes the oracle's own edits but not `garns_cases`. That crate is a main-workspace member and is not frozen. It is also the oracle replay binary's build input and the source of the order classes computed in step 0.3. See P3-21.

## 2. Safety reading of the revision 3 → revision 4 changes

The diff matches RemPlan-3's list.

**Instance-boundary owned set (§2.6, new row and "what an instance boundary produces")**
- The owned set is every binding of the producing instance's environment. That environment is part of the producer's key, so the classification is caller-independent and memo-safe: principle 3 and the `Stable` lifetime are unaffected.
- A soft failure becomes `false` with its atoms as V. Those atoms are projected and classified again at the next candidate boundary, so the pinned hard outcomes survive (D-9 row 13, `probe_sources.rs:312-323`).
- `classify` itself is unchanged; only its owned-set argument differs by boundary kind. No algebra, query-contract or runtime element changes.
- **Not architectural.**

**DR-12 narrowed to candidate boundaries**
- Fewer outcomes now deviate from c9255ad: instance boundaries keep its ownership. This narrows the blast radius compared with revision 3.
- The `Holder[Missing].Result` authoritative expectation moves to `E_TEMPLATE_REQUIREMENT`. It is derived from the table and checked by a reviewer at the gate.
- DR-12 is still "Proposed" and needed before the Phase 0 exit, and §3.5 counts only accepted DR rows. The gate holds.

**SCC id and the cross-SCC rule (§2.8)**
- This replaces the `Arc` pointer token (`cycle_projection.rs:15-28`), which fits the no-pointer-keys rule.
- "Keep a failure from another SCC" plus "first hard candidate in registration order" (already in §2.6) is deterministic for a given stall.
- Residual note: SCC ids must be unique for the session, not reset per run. A `Stable` pure-module cycle outcome from an earlier run could otherwise share an id with a later stall and be replaced as "own". The runtime lives for the session, so monotonic ids are the natural reading.
- The shared-cycle anchor rank and the member-probe label precedence are wording corrections that restore c9255ad behaviour.
- **Not architectural.**

**Step 5.2 scope and facade `RouteAudit` counting.** Covered under P3-19. The 5.2 commit deliberately carries tests with their work assertions removed until step 5.3a. Rollback is a single revert, and the pre-commit run still exercises every behaviour assertion against the facade.

**Other changes**
- Step 5.4 now accepts closed oracle-wrong entries for golden differences, which removes a stuck path I noted in round 3.
- The lint excludes case data files and moves the `compare.rs` exemption to `garns_cases`.
- §2.5 states which fact-sheet rules (R2b, R14, R15's validation test) are superseded.
- `garns_conformance`'s target drops to 2,000, and `garns_cases` gets 800.
- None of these widens scope or adds a dependency.

**No NEW-ARCHITECTURAL root cause.**

## 3. New findings

### [P3-21] NEW-NON-ARCHITECTURAL — `garns_cases` is not frozen with the oracle, although it defines the order classes the oracle computed

- **Location:** §3.1 edit 6 and its "frozen at the Phase 0 exit" clause; §2.2 `garns_cases`; §3.2 order class; the Phase 0 exit.
- **Evidence:**
  - Step 0.3 computes the order classes once, with the replay binary, under `garns_cases`' comparison.
  - Step 0.2b's oracle edits are frozen at the Phase 0 exit, but `garns_cases` is an ordinary main-workspace member with no freeze or re-check rule.
  - Its comparison is used again by `garns_conformance` through Phase 5.
- **Consequence:** If the comparison or case format changes in Phases 1–5, the new engine is judged under a comparison different from the one that assigned `Independent` or `OracleOrderDependent`. That silently reintroduces the round-2 P2-11 mechanism: wrong order classes and a weakened three-order obligation. It also changes the frozen oracle's build input without any oracle edit.
- **Remedy:** State that any change to `garns_cases` after the Phase 0 exit:
  - re-runs the replay binary to recompute order classes;
  - repeats the sample-equivalence check;
  - is recorded as one ledger line.

  Alternatively, freeze `garns_cases`' comparison at the Phase 0 exit as well.
- **Closure test:** The text names the action that follows a post-Phase-0 change to `garns_cases`.

## 4. Verdict

**GO.**
- 0 P0, 0 P1 and 0 P2.
- P3-17 to P3-20 are closed.
- P3-21 is open but does not block. Fix it in step 0.2 or before the Phase 0 exit.
- Two notes need only a wording fix or an implementation choice:
  - SCC ids should be session-unique;
  - step 5.2's list should name `scheduler_variadics.rs:50-62`.
