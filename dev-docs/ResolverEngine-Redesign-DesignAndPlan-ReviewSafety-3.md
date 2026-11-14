# ResolverEngine-Redesign-DesignAndPlan — SAFETY-AXIS RE-VERDICT, ROUND 3

**Review object:** `/Volumes/projects/limbo/garns-wz/garns/dev-docs/ResolverEngine-Redesign-DesignAndPlan-DRAFT.md`, revision 3 (1,035 lines), sha256 `de7d459eeaa56942ff9f95f20aed1a901b49c892f286335b700014bb356786f6`, dated 15 November 2026, uncommitted.

**Inputs**
- Remediation plan: `ResolverEngine-Redesign-DesignAndPlan-RemPlan-2.md` (`32173003…`).
- Revision 2 as reviewed: `ResolverEngine-Redesign-evidence/DRAFT-revision-2.md` (`97da2678…`).
- My round-2 report: `-ReviewSafety-2.md` (`bce54de7…`).
- The other axis's round-2 report: `-ReviewConsistency-2.md` (`dda732de…`), read as context.
- The five evidence files, unchanged.

All hashes matched at the start and at the end.

**Baseline:** garns `c9255ad`, read only through `git show` / `git grep` in `/Volumes/projects/limbo/garns-wz-resolver-unification/garns`. Nothing was built, run, fetched or written.

**Date:** 15 November 2026

**Axis:** SAFETY. This axis asks what the text permits to go wrong: degraded and mixed-version paths, irreversible steps, stuck states, gates that pass falsely, and widened blast radius. It is the same reviewer as round 2, independent and read-only. Filed verbatim by the lane owner.

**Verdict: GO.** All four round-2 P2 findings are closed. I found no P0, P1 or P2 and no new architectural root cause. There are four new P3 findings, all NEW-NON-ARCHITECTURAL and fixable in the text; none blocks, and they can be folded into the first implementation step or a later edit of the text. This honours my round-2 pre-commitment.

---

## 1. Prior-finding closure table

| ID | Disposition claimed | Re-run against revision 3 | Status |
|---|---|---|---|
| **P2-3** | Edit 3 at `resolve_document_selection`; `Apply` step; `Apply` family; step 4.20 | See the P2-3 notes below the table. | **Closed** |
| **P2-7** | Five named slice generators; a failure on any one fails the gate | The gate row names its generators. The bound is numeric and a quadratic per-site projection breaks it. The residual is that a generator can pass vacuously (P3-20). | **Closed** |
| **P2-11** | §3.3 comparison | See the P2-11 notes below the table. | **Closed** |
| **P2-12** | Step 5.2 takes the compile-level test edits; pre-commit builds every target | See the P2-12 notes below the table. | **Closed**, with a residual P3-19 |
| P3-8 | Separate oracle workspace; library name `garns_resolver`; accessor edit | See the P3-8 notes below the table. | **Closed**, with a residual P3-18 |
| P3-9 | `GARNS_CAPTURE_DIR`; test name taken before `stack::run`; counters saved and restored; Phase 0 exit | The writer is gated, and naming is correct (`stack.rs:52`). Core counters and `binding_cache` are not named in the save list, but the Phase 0 exit ("same result as without it, zero incomplete sessions, goldens unchanged") catches any perturbation. | **Closed** |
| P3-10 | Raw-text rules run before blanking; `compare.rs` exempt | Stated in §3.10. | **Closed** |
| P3-11 | Lint-residue edits in §2.10 | A rescan of every carried file for the banned words, including inside strings, finds only the listed sites (`execution.rs:1`, `execution/tests.rs:736`, `model.rs:200,248,249,911,913`, `matching.rs:1090`). The `unreachable!` sites at `model.rs:295,300,374` and `binding.rs:482` are listed. | **Closed** |
| P3-12 | `instance_count()` added in step 2.4; `resolved_graph.rs:61` edited in step 5.2 | Both are present (§2.9, §2.10, step 5.2). | **Closed** (see P3-19 for `route_audit.rs:37`) |
| P3-13 | Fresh virtual environment, and the loaded extension's origin asserted | Present in step 5.4. | **Closed** |
| P3-14 | DR-13; contract sentences count as decided rules; owner rules on DR-12 and DR-13 before the Phase 0 exit | All 16 probe entries now have a rule they can close under. Note: DR-12 and DR-13 must be accepted by the owner first, because §3.5 counts only accepted DR rows. | **Closed** |
| P3-15 | §3.5 scope table; provenance; §3.11 restated | Each phase, Phase 4 step and gate has a defined case set. `rule: Option` is now consistent with §3.11. | **Closed** |
| P3-16 | Steps 2.5 and 2.6 after 2.4; Phase 2 owner; 1.2a–c; 0.1a–b | Present in §4. | **Closed** |

**P2-3 in detail.** Every graph and application session now enters through `resolve_document_selection` (`build.rs:85-89`):
- `resolve_program`, `resolve_library_program`, `resolve_application_program` and `resolve_documents` all reach it;
- edit 3 runs before its `stack::run`, so the test name is still readable on the test thread;
- `Source::Apply` maps to the `Apply` family in §2.9;
- the `Apply` step names an earlier script position;
- step 4.20 runs the captured graph and application sessions against the new engine before cutover.

Two capture details, not defects:
- That function receives parsed trees, not source text. The capture module has to reconstruct each document from token text and spans (`garns_syntax::Position` has `offset`, `line` and `column`).
- The `apply_scheduled` receiver is `store.unalias(result)` (`application.rs:113-126`), so the hook should match it against the unaliased earlier result. Alias targets fail the kind check before `apply_scheduled` (`application.rs:438`), so in practice the two are equal.

**P2-11 in detail.**
- `[A, B]` with distinct results: recorded order gives the partition `{{A},{B}}`, reverse order gives the same partition, and one-session-per-query mode compares `result` and `dependent` only. All three agree, so the case is **Independent**.
- East ≠ west (`scheduler_components.rs:13`): a reverse run that merged the two would change the partition, so the check fails as it should.
- `:220-240` still differs per position (`Deep` fails cold), so it remains `OracleOrderDependent`.

**P2-12 in detail.** These are the test binaries step 5.4 relies on:
- `scheduler_variadics.rs` (20 goldens): its `support/mod.rs` reads (`:67`, `:78-83`) and its own reads are both edited in step 5.2.
- `template_goldens.rs`: unaffected.
- `resolved_graph.rs`: `:61` is edited.
- The graph-entry probes: run through `garns_conformance`.
- The wheel and the Python suite.

All of these compile on the 5.2 candidate. The remaining defect is the scope of step 5.2's test edits against its new "every target builds" check (P3-19).

**P3-8 in detail.**
- The oracle keeps the library name `garns_resolver`, so the 55 test and example files compile unchanged.
- Its path dependencies `../syntax` and `../values` resolve from `native/oracle`. Their `version.workspace` and `edition.workspace` fields are inherited from their own root, `native/Cargo.toml`, as Cargo does for path dependencies outside the building workspace.
- The oracle's own manifest also uses `version.workspace = true`, so permitted edit 1 must include `[workspace.package]`. That is within "the `[workspace]` table".
- The lock copied from `native/Cargo.lock` will be pruned of `pyo3` and similar entries on the first unlocked build.
- `exclude = ["oracle"]` plus the oracle's own `[workspace]` means nothing in the main workspace can name it. `cargo metadata` and `cargo test` from `native/` skip it, so no names collide.
- The constraint-spelling accessor is edit 4.

## 2. Changed-range analysis (revision 2 → revision 3)

The diff confirms the RemPlan's list:
- §2.2: the oracle moves into its own workspace, conformance no longer depends on it, and the line labels are corrected.
- §2.3: every request carries an `EdgeLabel`. Answers from completed outcomes are free and are not checked against the limit.
- §2.4: an outcome is `Run` if any condition is a limit, and `Anchor::Requester` replaces `failure_at_callsite`.
- §§2.5–2.7: mandatory operands, pending, the owned-set and member-probe rules, the narrowed barrier row, and new authoritative programs.
- §2.8: shared or projected cycles by edge label, limit derivations, and `effects` in the `Creation` key.
- §2.9: the `Apply` family and `instance_count()`.
- §2.10: lint-residue edits.
- §2.11: DR-2 and DR-8 marked for re-confirmation; DR-12's default flipped to "not owned"; DR-13 added.
- §3: the oracle layout and six permitted edits, `Step::Apply` and `SetParam`, the comparison, the capture contract, the case-scope table, the generators and exceptions, and the lint method.
- §4: steps 0.1a–b, 0.7, 1.2a–c, 4.20, 5.2 and 5.4, with reordering.
- §§1.1, 1.3 and 6.

**Safety reading of the material changes**

- **`EdgeLabel` and shared/projected cycles.**
  - Labels decide only cycle reporting and the cycle outcome's lifetime. A projected cycle in an SCC that contains a concept is `Run`, so it cannot leak across entries.
  - The memo key is unchanged. No order-dependent stable state is introduced beyond the documented flip semantics.
- **Free answers from completed outcomes, and `Run` on any limit condition.**
  - These make the pinned flip (`:220-240`) and the concept non-flip (`:271-298`, 8 against 88 levels) derivable.
  - A selection exhaustion caused by a limit stays `Run` through the "read a `Run` outcome" clause, even though `any` drops the limit condition.
  - No stuck or degraded path follows.
- **DR-12's flipped default.**
  - It now deliberately departs from c9255ad behaviour, under contract line 7 and D-22/D-25. The departure is filed as an "oracle wrong" entry under a decided rule, not as a silent difference.
  - It is "Proposed" and must be accepted before the Phase 0 exit. That is gated, and it widens no authorised component.
- **Separate oracle workspace.** It removes the round-2 collision and dependency-check concerns. Its residuals are P3-17 and P3-18.

**No NEW-ARCHITECTURAL root cause.** The four new findings below are all NEW-NON-ARCHITECTURAL.

## 3. New findings

### [P3-17] NEW-NON-ARCHITECTURAL — The oracle's instrumentation is frozen in step 0.1b, before the format and comparison it implements exist

- **Location:** §3.1 permitted edits 2 and 6 ("made in step 0.1b and never again"); steps 0.1b, 0.2 and 0.3; §3.2 ("The replay binary computes [the order class] under the comparison of section 3.3").
- **Evidence:**
  - Step 0.1b writes the capture module, renderer and replay binary.
  - Step 0.2 only afterwards defines the case format, the comparison and the rendering specification with its reference renderings. The capture itself runs in step 0.3.
  - The replay binary lives in a separate workspace from `garns_conformance/src/compare.rs`. Nothing says whether it path-depends on `garns_conformance` (pulling evolving main-workspace crates into the "frozen" oracle) or duplicates the comparison.
- **Consequences:**
  - Any fix found while capturing in step 0.3 breaks the "never again" rule.
  - A duplicated comparison that drifts from `compare.rs` silently misclassifies order classes, which would reopen the P2-11 vacuity.
- **Remedy:**
  - Freeze the oracle edits at the Phase 0 exit, not at step 0.1b.
  - State how the replay binary obtains the case format and the comparison. A path dependency on a format-and-compare module of `garns_conformance` that does not depend on the engine is one option.
  - Add a Phase 0 exit check that the replay binary and `compare.rs` classify a fixed sample identically.

### [P3-18] NEW-NON-ARCHITECTURAL — The oracle workspace's build output is not ignored

- **Location:** §3.1 layout; step 0.1b; §0 "May change"; §7 ("Commit at the end of each step").
- **Evidence:**
  - As its own workspace, the oracle builds into `native/oracle/target/`.
  - The only ignore rules at c9255ad are `/target/` in the root `.gitignore` and in `native/.gitignore`. Both are anchored to their own directory, and `native/resolver` has no `.gitignore` of its own to copy.
  - No permitted edit adds an ignore rule, and `native/.gitignore` is not in "May change".
- **Consequence:** A routine add-and-commit at the end of a step can stage gigabytes of build output, against the repository rule on generated output.
- **Remedy:** Add `native/oracle/.gitignore` (`/target/`) to permitted edit 1, or `/oracle/target/` to `native/.gitignore`, and list that file under "May change".

### [P3-19] NEW-NON-ARCHITECTURAL (residual of P2-12) — Step 5.2's listed test edits do not match its "every target builds" check, and the facade's `RouteAudit` counting breaks `route_audit.rs`

- **Location:** step 5.2; step 5.3a ("The other integration tests…"); the §2.9 `RouteAudit` row.
- **Evidence:**
  - Step 5.2's pre-commit check runs `cargo test -p garns_resolver`, which builds and runs every test target. Its enumerated edits name only:
    - `support/mod.rs`;
    - `scheduler_variadics.rs`;
    - `resolved_graph.rs:61`;
    - the `application.rs` in-file tests.
  - Many other test files read `s.store.counters` or `s.uses`; 43 files in all, including those listed. For example, `scheduler_components.rs:19` reads `counters.instances`.
  - Five files call `templates::replay_plain`, which is deleted, and four call `route_selections()`. `scheduler_growth.rs` calls `report_retained_proofs()`. None of these exists on the facade.
  - Step 5.3a ("the other integration tests") is sequenced after step 5.2.
  - Separately, the facade "adds 1 to `scheduler["entry"]` per root query". At c9255ad the count is per executed source task, and warm roots served from the memo do not count (`source_task.rs:110-112`, `:327-331`). So `route_audit.rs:37` (`assert_eq!(s.route_audit.scheduler, cold)` after warm repeats) compiles but fails when run.
- **Consequence:** Read narrowly, step 5.2 cannot be committed. Read broadly ("every test edit needed"), it silently absorbs step 5.3a's scope and also has to fix tests that fail when run, not only tests that fail to compile.
- **Remedy:**
  - State that step 5.2 includes every compile-level and run-level test edit, including deleting the five parity test files and dropping the `route_selections` and `report_retained_proofs` callers. Step 5.3a then restores the work assertions through `Db::metrics()`.
  - Make the facade count executed roots only, not memo hits, or list `route_audit.rs:37` as an edit.

### [P3-20] NEW-NON-ARCHITECTURAL — A slice growth generator can satisfy the bound vacuously

- **Location:** Phase 3 gate row 4; §3.7 Generators; step 0.7.
- **Evidence:**
  - The source tests pair their bounds with asserted outcomes, for example:
    - `scheduler_growth.rs` `work`: `A` resolves to `Integer`, and `report == 2n+4` for `forward`;
    - `g6au_nested_supports_growth.rs` `chain`: `Text` or `Integer`, or `E_TEMPLATE_REQUIREMENT`.
  - The ported generators and the gate require only the bound.
  - A thin engine that fails early on a generator program (for example `requires evaluate(N > 0)` in `chain`, or value patterns in `rejection_work`) does constant or linear work and passes.
- **Consequence:** The gate's growth evidence can be empty without anyone noticing.
- **Remedy:** Port each generator with its source test's expected outcome. Count a bound result only when both sizes produce that outcome. A wrong outcome fails the gate row.

## 4. Invariant analysis and verdict

**Attacks that failed (the text held)**
- Capture of every graph and application session, through edit 3 plus an `Apply` step.
- Order invariance of the comparison.
- 5.4-relevant binaries compiling on the 5.2 candidate.
- Isolation of the separate workspace, and its path dependencies inheriting fields from their own root.
- Lint coverage of all carried files.
- Counter neutrality, backstopped by the Phase 0 exit.
- The stale-wheel path being closed.
- The 16 probe entries now having closable rules.
- Lifetime soundness for the flip and non-flip cases.
- `effects` in the `Creation` key preventing a warmed creation from being served read-only.
- DR-10 to DR-13 gated before their consumers.
- No unauthorised component and no new external dependency.
- No push, merge or tag outside §7.

**Residual risks below the finding bar**
- A graph golden that changes because the new engine fixes an "oracle wrong" case is not among step 5.4's accepted classes ("representation-only or intended"). If that happens, file it as intended under the same rule.
- `QueryRef` omits the lookup scope, so the replay derives it by convention: the members scope after `=`, else the declaration's scope. A mismatch is caught by the Phase 0 replay exit, not missed silently.
- Capture files carry lane-prefixed test names, such as `g6au_retained_*`. If the corpus is kept under `native/conformance`, the banned-words rule may need a data-path exemption.

**Verdict: GO.** There are 0 P0, 0 P1 and 0 P2. P3-17 to P3-20 are bounded, fixable in the text, and do not block. Address them in step 0.1b or in a later edit of the text before Phase 0 starts.
