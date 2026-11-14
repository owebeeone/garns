# ResolverEngine-Redesign-DesignAndPlan — CONSISTENCY-AXIS RE-VERDICT, ROUND 4

**Review object:** `/Volumes/projects/limbo/garns-wz/garns/dev-docs/ResolverEngine-Redesign-DesignAndPlan-DRAFT.md`, sha256 `cc294515924ade6a5220fda958e02c8ac949e48c90f2d0c336e8f4bb82dc3e84`, revision 4, dated 15 November 2026.

**Tuple check.** Every hash was checked at the start and at the end, and none changed:
- `RemPlan-3.md`: `3bf6242e7b1b…`
- `evidence/DRAFT-revision-3.md`: `de7d459eeaa5…`
- `ReviewSafety-3.md`: `2e0719b07535…`
- `ReviewConsistency-3.md`: `04c5c3d28b26…`
- the five evidence files, unchanged

**Baseline:** garns `c9255ad5e2ee0a01e610a49c9dee29b932d5c471`. Code was read only through `git show c9255ad:<path>` in `garns-wz-resolver-unification/garns`.

**Date:** 15 November 2026

**Axis:** Consistency: the document against its controlling graph. Independent, adversarial, read-only. Same reviewer as rounds 2 and 3, with context intact. The Safety round-3 report was read as context only. Filed verbatim by the lane owner.

**Verdict: GO.** 0 P0, 0 P1, 0 P2, 0 P3. P2-8 and P3-18 are closed, and every earlier closure still holds after the edits. The changes from revision 3 to revision 4 are text corrections only, and no root cause is architectural.

---

## 1. Prior-finding closure table

| ID | Disposition claimed | Re-run on revision 4 | Status |
|---|---|---|---|
| P2-8 | §2.6 splits boundaries into candidate and instance kinds. A new row gives an instance-boundary `supports` probe the instance's whole environment as its owned set. DR-12 and principle 4 are restricted to candidate boundaries. The Holder case code is corrected, row 13 states its step, and §2.5 names the superseded rules. | All six derivations below give the pinned or specified result. The §2.5 list of superseded rules (R2b, R14, and R15's validation test) also closes the round-3 residual note on "normative" R1–R21. | Closed |
| P3-18 | §2.8: each stalled SCC has an id; projection replaces only the outcomes of that SCC's own cut keys; a selection reports its first hard candidate in registration order; the literal-first row is re-derived. | `:580-625` derives in both orders (below). The round-3 notes are applied: the shared anchor uses (rank, file, position) as at `RS/source_task.rs:913-963`, and the member-probe label takes precedence over `Source`. | Closed |
| Earlier closures | P2-1 to P2-7 and P3-1 to P3-17 from rounds 1–3 | The edits touch §2.5 (supersession list only), §2.6 (owned-set table and instance-boundary text), §2.7 (rows 13 and Holder), §2.8 (labels, anchor, SCC id), §2.9 (`RouteAudit`), §2.11 (DR-12), §3.1, §3.7, §3.10, §4 and §6. The checks I re-ran are listed under "Earlier closures re-checked" below. | Hold |

**P2-8 derivations, from §2.6 and §2.7 as now written**

- **D-9 row 1** (`Need[module X] requires supports(X.Key)`, `Need[Missing]`):
  - `Need`'s requirement probe sits at an instance boundary, which owns `X`.
  - `X.Key` fails on `(X, M)`. The failure is soft, so the probe is false with V `(X, M)`, and `Need` fails `E_TEMPLATE_REQUIREMENT` (R18).
  - At `Choose`'s candidate probe, `X` projects to the written `Missing`, which is closed.
  - Result: hard `E_TEMPLATE_REQUIREMENT`, as pinned.
- **D-9 row 13** (`Outer[M, Missing].Need[M]`):
  - The instance boundary owns the inherited `Y`, so the probe is false with V `(Root(Y), M)`, and `Need` fails `E_TEMPLATE_REQUIREMENT`.
  - At `Choose`'s probe, R5 looks `Y` up in the receiver `Outer[M, Missing]` and finds `Missing`, which is closed.
  - Result: hard `E_TEMPLATE_REQUIREMENT`, as pinned.
- **Trailing program** (`probe_sources.rs:312-323`):
  - `A`: inside `Need[Missing]` the instance boundary gives false, with cause `(X, M)`, and `Need` fails `E_TEMPLATE_REQUIREMENT`. At `Forward`'s candidate probe `X` projects to `Forward`'s captured `M`, which is owned. The failure is soft, the guard is false, the candidate is rejected, and the primary gives `Integer`, so `A = D`.
  - `B` (`Literal[Present]`, `supports(Need[Missing])`): the cause projects to the written `Missing`, which is closed, so the result is hard `E_TEMPLATE_REQUIREMENT`.
  - `C`: as `A`.
  - All three match the pins.
- **`Holder[Missing].Result`:**
  - `Need`'s instance boundary owns the inherited `Y`, so the probe is false with V `(Root(Y), M)`, and `Need[Missing]` fails `E_TEMPLATE_REQUIREMENT`.
  - `Select` is inside the same `Holder` instance, so at `Select`'s candidate probe the atom passes through as an ambient atom (R5). Ambient atoms are not owned at a candidate boundary (DR-12).
  - Result: hard `E_TEMPLATE_REQUIREMENT`, as now recorded in §2.7.
- **`Closed[Good].Result`:**
  - The member probe is not a boundary of its own. The body of alias `Read.Result` fails `E_MEMBER` on `(Root(M), M)` and is transparent (R20).
  - At the site `Read[Missing]` (R21), `M` projects to the written `Missing`, which is closed. `Closed`'s candidate probe therefore sees a hard failure.
  - Result: hard `E_MEMBER`.
- **`scheduler_aliases.rs:144-182`:**
  - `Pick`'s guard is a candidate check, and the inherited `M` is not owned there, so the candidate is hard and keeps its cause.
  - `Direct` gives hard `E_CONSTANT_RUNTIME`.
  - At `Use`'s candidate probe, `Root(M)` projects through `Outer[M]` to `Use`'s own `M`, which is owned. The failure is soft, so `Probe` gives `Text`.
  - `Good` gives `Integer`.

**P3-18 derivations, from §2.8 as now written** (`:580-625`)

| Order | Derivation | Pinned |
|---|---|---|
| Literal first | Two SCCs form: A = {`C[1]`, `M[1]`} and B = {`M[0]`, `C[0]`}, the second through `M[0]`'s candidate 1. `M[0]`'s candidate 0 receives SCC A's diagnostic for `C[1]` (re-entered at 4:60). That diagnostic is kept, because it comes from another SCC. Candidate 0 is `M[0]`'s first hard candidate, so `Zero` is `E_CONCEPT_CYCLE` 4:60. `C[0]` is re-entered by `M[0]`'s candidate-1 edge at 4:60. `M[1]` is re-entered at 1:40. | `Zero` and the `Concept*` queries: 4:60; `One`: `E_ALIAS_CYCLE` 1:40 |
| Generic first | `M[0]`'s first hard candidate, candidate 0, fails from SCC B's own cut key. That failure is replaced by `M[0]`'s own projection: re-entered by `C[0]`'s edge, `E_ALIAS_CYCLE` 1:40. `C[0]` and `C[1]` are re-entered at 3:60. | `Zero` and `One`: 1:40; the `Concept*` queries: 3:60 |

Both orders match the pins. They also match `c9255ad`'s mechanism: one token per SCC, and `Plan::project_cycle` replaces only errors that carry its own SCC's token.

**Earlier closures re-checked**
- The other D-9 rows now rely on the instance-boundary row. I checked rows 3 (own default owned; the callee's omitted default projects to closed), 6, 12 (soft inside `Peel`'s instance boundary, closed at `Choose`) and 19. All still give hard `E_TEMPLATE_REQUIREMENT`.
- E1–E5 involve no `supports` boundary, and are unchanged.
- `g6au_admission` (both tests) and `g6au_nested_supports.rs:243-287`, where the specialization's own closed default is owned, are retained in the candidate row.
- The six-order test, both halves, still holds.
- `scheduler_review_regressions.rs:259-302` still holds: ambient zip participants are not owned at a candidate probe.
- `scheduler_variadics.rs:621-633` keeps its three pinned roots.
- The W3 programs (all top-level callers) still hold.
- The P3-11 authoritative case still holds.
- The four cycle tests from P2-6 still hold, with the SCC-id rule added.
- Lint, accounting and the step 5.2 contents still hold. The step 5.2 / 5.3a overlap I noted in round 3 is now resolved: step 5.2 removes every work read, and step 5.3a restores them through `Db::metrics()`.

## 2. Changed-range analysis (revision 3 to revision 4)

The diff is 143 lines. Every change maps to a disposition in `RemPlan-3.md`:

| Area | Change | Source |
|---|---|---|
| Consistency P2-8 | §2.1 principle 4; §2.5 supersession list; §2.6 two boundary kinds, new instance-boundary row, per-row "not owned" column, instance-boundary output paragraph; §2.7 row 13 and the Holder case; §2.11 DR-12 restricted to candidate boundaries; §6 risk wording | Consistency P2-8 |
| Consistency P3-18 and round-3 notes | §2.8 SCC-id and registration-order rules, literal-first row, member-probe label precedence, ranked shared anchor | Consistency P3-18 |
| Safety P3-17 | `garns_cases` crate (§0, §2.2, §3.1, §3.10 scope and exemption path, steps 0.2 and 0.2b, Phase 0 exit) | Safety P3-17 |
| Safety P3-18 | `.gitignore` and `[workspace.package]` in permitted edit 1 | Safety P3-18 |
| Safety P3-19 | step 5.2 test edits; step 5.3a restores work assertions; `RouteAudit` counts executed roots only | Safety P3-19 |
| Safety P3-20 | §3.7: generators keep their expected outcome | Safety P3-20 |
| Safety notes | step 5.4 accepts closed oracle-wrong entries | Safety notes |

**Spot checks on the Safety-axis edits:**
- `RouteAudit`: at `c9255ad` a root answered from `source_results` returns before the counter (`RS/source_task.rs:110-112`), and the counter is at `:327-331`. `tests/route_audit.rs:36-39` compares the scheduler map from the cold run with the map after warm repeats. The facade rule satisfies this, and the Python test needs only `scheduler["entry"] > 0` on a live graph.
- `garns_cases`: it is a main-workspace crate with no engine dependency, and the oracle reaches it through a path dependency. That is consistent with §2.2's direction lines.

**Outside the dispositions:** nothing.

**Architectural classification.** The query contract, condition algebra, `classify` function and runtime are unchanged. The SCC id is used by the cycle policy over the existing stall report (runtime change 4 in §2.3); it adds no new runtime element. The instance-boundary row restores what `c9255ad` and pinned D-9 row 13 already do. It does not introduce a new mechanism.

**NEW-ARCHITECTURAL root causes: none.**

## 3. New findings

None at P0–P3.

**Notes below the finding bar, for the implementer:**
- **SCC identity in failures.** §2.8 does not say how a failure carries its SCC id through the intermediate `Check` and `Candidate` outcomes to the selection. `c9255ad` carries it on the diagnostic. Putting it in the cycle fault's `Detail` fits §2.4. Step 4.17 should state this.
- **Step 2.3's list.** Step 2.3's "only edits to `execution.rs`" list does not mention the SCC id. That is consistent if the id is assigned by the engine's stall handler rather than by the runtime.

## 4. Verdict

**GO.** P2-8 and P3-18 are closed as specified, which honours my round-3 pre-commitment. No earlier closure regressed, and no architectural root cause was found in this round.
