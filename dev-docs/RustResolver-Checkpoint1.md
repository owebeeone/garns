# Rust resolver Checkpoint 1 package

Prepared 1 November 2026, 03:51 AEDT, under [the continuation instructions, revision 2](RustResolver-ContinuationInstructions-PROPOSED-2026-11-01-R2.md), for the operator's decision at Checkpoint 1. It summarizes; the controlling records are the ledgers, the causal contract, the decision record and the continuation log. Nothing here is decided until the operator accepts or amends it.

## What the operator is asked to do

1. Accept or amend the ledger rows below, including their owning phases and closing stages, and so freeze the row totals.
2. Accept or amend the causal contract: the enumerated table (186 rows), the decision-record schema and the Stage 3 slice list.
3. Nothing: every request is decided, each as recommended (RustResolver-DecisionRequests.md): D-7 and D-8 at 04:03, D-2 to D-6 and D-9 at 04:11, and D-10 at 04:27.
4. Set budgets for Stages 3, 5, 6 and 7, and authorize those stages.

## 1. Ledgers

| Ledger | Rows | Passed | Failing | Unimplemented | Unverified | Blocked |
|---|---:|---:|---:|---:|---:|---:|
| Gate A: Phase 3 and Phase 2 rows (RustResolver-Phase3-Acceptance.md) | 242 | 29 | 23 | 37 | 152 | 1 |
| Phase 4 (RustResolver-Phase4-Acceptance.md) | 46 | | | | | |
| Later phases, in the Phase 4 ledger | 53 | | | | | |

Gate A rows by closing stage: Stage 2, 4; Stage 3, 28; Stage 4, 2; Stage 5, 1; Stage 6, 206; and one row, P3-198 ("positioned declaration diagnostics for invalid pack and ellipsis use", owning phase 2), drafted as closing "later". **Proposed: Stage 6.** The Gate A ledger holds the 16 Phase 2 declaration-time rows because Gate A covers Phases 2 and 3; an assembly error first placed them under later phases, corrected at 03:55.

Seeding: 194 approved source items produced 323 drafted rows, plus 14 reserved rows from the targeted review and revision 2 (F1-F3, the seven Stage 3 closure cases, three Stage 2 deliverables, the Stage 5 replay). Seven source items are unmapped; each is listed with its reason in the Gate A ledger's source table. 51 rows depart from, or are not covered by, the Stage 0 owning-phase defaults; each states why in its row. The main groups are:

- the D2, D3 and D4 declaration-time checks (`E_PACK_POSITION`, `E_PACK_MULTIPLE`, `E_PACK_PUBLIC`, `E_PACK_UNEXPANDED`, `E_EXPANSION_NOT_PACK`, `E_PACK_NESTED_EXPANSION`, `E_PACK_PATTERN`, `E_PACK_DEFAULT`): **owning phase 2, closing Stage 6**, because plan line 246 puts them in Phase 2;
- excluded-by-design parse errors (section 7): **Phase 1**, already-delivered grammar evidence;
- R5 determinism (P3-035 to P3-037): **proposed Phase 3 seam rows** for Rust outputs, with full-suite determinism at Gate C;
- section 8 failure boundaries and the reused-diagnostic rows (P3-144 to P3-157): **Phase 3**, because candidate rejection and selection are Phase 3;
- separate creations stay separate instances: **Phase 5**.

The 152 unverified rows have a plausible existing test that does not assert the row's exact behavior; they become passed, failing or unimplemented as Stage 6 reads or writes their tests. They are counted, not hidden.

## 2. Causal contract

- **Enumerated table: 186 rows**, frozen on acceptance: 133 Gate A ledger rows that involve candidate rejection, pending behavior or a failure boundary; the 20 fail-closed seams; and the 33 diagnostic-code decisions at 32 distinct sites, six of them keyed on message text. Cells are open; they are filled as Stage 3 proceeds.
- **One owner for the rule lists** (contract section 4): one definition replaces the two copies of the 17-code rejection set, the admission codes, the hard codes, the code-to-facet selections and the six message-keyed checks.
- **Decision-record schema** (section 6, your proposal): per selection, the outcome, the bindings with their input paths, and one structured rejection entry per failed candidate (stage, reason code, position, inputs). It can render the reference's `candidate_rejections`, `selection_trace` and the reasons in its no-match message; exact wording stays Phase 6.
- **Stage 3 slices** (section 7): slice 1, unguarded matching plus primary fallback (closes F1 and closure cases 1-3); slice 2, one cache for condition results and proofs (closure case 6); slice 3, defaults, admission, non-deduced replay and guards (closure cases 4, 5, 7), a redesign whose mechanism is D-3.

## 3. Record parts for Stage 5

The extended capture of the full Python suite is validated: instrumentation changed none of 28,460 results, two runs are byte-identical, and changed or dropped rows fail comparison. It recorded 2,516 rejection-permission decisions.

| Part | Records | Touching `select` or `match_family` |
|---|---:|---:|
| 1. Speculative, opened by specialization selection | 260 | 0 |
| 2. Speculative, opened by a `requires`, `supports` or concept probe | 5,132 | 114 |
| 3. Not speculative, with bindings | 5,637 | 12 |
| 4. Not speculative, active frames only | 12,651 | 186 |
| Total contextual Phase 3 records | 23,680 | 312 |

**Recommended Gate A population (D-4, corrected): 458 records**, part 1 plus the `select` or `match_family` records of parts 3 and 4. Part 2 belongs to Phase 4.

## 4. Decisions

D-2 to D-9 were decided as recommended (D-7 and D-8 at 04:03, the rest at 04:11); D-9 becomes a counted approved difference after the Stage 5 replay. D-10 was decided at 04:27 as (b): `E_PACK_DEFAULT` is dropped from the plan and the parse error kept, which moved P3-241 from blocked to passed. The table keeps the recommendations as filed.

| ID | Decision | Recommendation |
|---|---|---|
| D-2 | Speculative visibility of decision records | Immutable facts with committed reachability; the capture found 25 rejection and 27 selection entries that the reference's rollback deletes, which become the test cases |
| D-3 | Mechanism for Stage 3 slice 3 | Keep the seeded re-run with a differential test first |
| D-4 | Gate A contextual population | 458 records, as above |
| D-5 | Measurement hosts | This Mac, plus a final Windows 11 release run |
| D-6 | H6 in value arguments and pack elements as Phase 3 bridge rows | Accept |
| D-7 | Gate 0 remediation round 1 | Authorize one merged revision, including the named reference-only fixes |
| D-8 | Rulings from Gate 0 | Ratify the three post-approval plan amendments; add a P0-1 difference category to R3; rule on the handoff target only after re-measurement |
| D-9 | The reference softens a failure that does not depend on the substituted argument | List the class as an approved difference under P0-1 rule 1, after the Stage 5 replay counts its existing-language records |

## 5. Gate 0

Round 1 is NO-GO on both axes with no P0 or P1 (RustResolver-Gate0-Verdict.md): seven blocking roots, three found independently by both reviewers. Both reviewers pre-commit to GO once their P2 findings are resolved. Remediation waits for D-7 and D-8.

## 6. Effort and proposed budgets

Adoption was at 02:58 AEDT; this package is about one hour of elapsed time, under the operator's unrestricted budget until about 04:58 (A-1). Stages 0 and 1 are complete; Stage 4 is in progress with a separate implementer; Stage 2 starts when Stage 4 releases `uses.rs`.

Proposed budgets, in working sessions, from the row counts. These are estimates for the operator to set, not predictions:

| Stage | Rows it closes | Proposed budget |
|---|---:|---|
| 3 | 28, in three slices | Slice 1: one session; slice 2: one; slice 3: two (a redesign) |
| 5 | 1 row over the accepted record population | One session |
| 6 | 206 | Three sessions, reviewed at each checkpoint against the frozen count; the stall rule applies |
| 7 | Gate A object and reviews | One session plus at most three review rounds |
