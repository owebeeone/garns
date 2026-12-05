# ResolverEngine-Redesign-DesignAndPlan — CONSISTENCY-AXIS REVIEW, ROUND 2

**Review object:** `/Volumes/projects/limbo/garns-wz/garns/dev-docs/ResolverEngine-Redesign-DesignAndPlan-DRAFT.md`, sha256 `97da2678bd70ae982acac87d6184f3ee327cb0f11b6e4c51209a3f462b66dfb6`, revision 2, 954 lines, dated 15 November 2026. The hash and every other hash in the tuple were checked at the start and at the end of the review, and none changed.

**Baseline:** garns `c9255ad5e2ee0a01e610a49c9dee29b932d5c471`. Code was read only with `git -C /Volumes/projects/limbo/garns-wz-resolver-unification/garns show c9255ad:<path>` and `git grep … c9255ad`. Controlling documents were read with `git show c9255ad:dev-docs/<file>`. Review evidence came from `garns/dev-docs/codebase-review-2026-11-14/evidence/`.

**Date:** 15 November 2026

**Axis:** CONSISTENCY. The review checks the document against its controlling graph: the code at `c9255ad`, the causal contract, the decision records, the zip and expression-value designs, the remediation plan and its own sections. It is independent, adversarial and read-only. I am a fresh reviewer replacing the round-1 Consistency reviewer. The other axis runs in parallel, and nothing here relies on it. The lane owner files this report verbatim.

**Verdict: NO-GO.** Counts: 0 P0, 0 P1, 2 P2 (P2-6, P2-7, both new) and 8 P3 (P3-3 carried open; P3-11 to P3-17 new). Neither P2 is architectural. The round-1 dependence-model defect (P2-1) is closed: every derivation I re-ran gives the pinned outcome. I pre-commit to GO on a revision that resolves P2-6 and P2-7 as specified.

---

## Prior-finding closure table

| ID | Disposition claimed | Verified on revision 2 | Status |
|---|---|---|---|
| P2-1 | Fixed. The atom is `(InputPath, Facet)`, R1–R21 are adopted, §2.7 has a derivation table, and step 1.2 and the slice set are extended. | I derived these from §2.5 and §2.6 as written plus the normative R-rules: D-9 rows 4, 6, 9, 13, 15, 16 and 19; `g6au_admission.rs:63-87` and `:113-127`; E1–E5 (`probe_sources.rs:331-359`); `g6au_retained_concept_permissions.rs:143-169`; and the constructed `Outer[V, V].Broken[1]`. Every one equals the pinned outcome (§2 below). Step 1.2's exit names §2.7's rows. Two residuals, not findings: step 1.2's chains state the atoms by hand, so they test `project` and `classify` but not derivation; and the slice set covers 8 of the 20 D-9 rows and none of E1–E5. | Closed |
| P2-2 | Fixed. Each `Condition` has its own `Fault`, `permits_rejection` is per condition, and a reporting rule is stated. | The receiver-`"1"` test, the `zip_failures/tests.rs:335-348` unit test and the `Holder[1]` half of the six-order test derive with the pinned code. The `outer = Holder` half (pending `Ys...`) is not derived, and the design has no rule for it (P3-12). | Partly closed. The root cause is fixed; the remainder is P3-12. |
| P2-3 | Fixed. `Hard(Failure)`, `owned` per boundary, a completion table and `any`. | `scheduler_aliases.rs:144-182` derives: `Outer` is hard and `Use` gives `Text`. The worked example gets there through a boundary that is not in the owned-set table, and that mechanism mis-derives a variant (P2-7). | Closed for its closure test. The new mechanism defect is P2-7. |
| P2-4 | Fixed. `cst`, `intern` and `stack` move into `garns_decl`, and re-exports are given. | Every `crate::` import in `declarations/**`, `cst.rs`, `intern.rs` and `stack.rs` resolves inside `garns_decl`. The carried kernel files import only `intern`, `declarations::model`, `packs` and carried siblings. No inherent `impl` on a moved type exists outside `declarations/`. The graph is acyclic. | Closed |
| P2-5 | Fixed. `prototype.rs` and `RouteAudit` are kept, and the paths are kept by re-export. | `native/parser/src/*.rs` imports `prototype::{resolve, Outcome, Term}`, `stack`, `declarations::core_dump` and `resolved_graph`, and all are kept or re-exported. The Python test reads only `scheduler["entry"]`, `root` and `in_task`. | Closed (a Rust-test residue is in P3-13) |
| P3-1 | Fixed. Citations were re-derived. | About 50 citations in W1–W3 and S1–S14 were checked (§2 below), and all show the claimed construct. One wording is loose: `SU/recovery.rs:99-101` drops an untyped-empty-list sibling, not necessarily a soft one. | Closed |
| P3-2 | Fixed. The surface is enumerated. | Every `session.*` and `store.*` member used by `application.rs` and `resolved_graph/**` appears in §2.9. Step 5.3b repeats a "tests run unchanged" claim that is false (P3-13). | Closed for its closure test |
| P3-3 | Fixed. The lint has a scope, rules and exemptions. | Carried files fail the stated lint with their stated edits: `unreachable!` in `model.rs` and `binding.rs`, and banned words in `model.rs`, `matching.rs` and `execution/tests.rs`. | **Open** (re-filed as P3-3) |
| P3-4 | Fixed. 5,873 + 562 + 15,764 + 9,449. | The figures sum to 31,648 in 87 files. 30,455 + 1,030 + 50 + 113 is confirmed against the tree. | Closed (a label note is in §2) |
| P3-5 | Fixed. Sizes are reported against targets. | Phase 2 and Phase 4 exits report sizes. The Phase 3 gate stops above 7,000, which is 100% over 3,500, the same rule as §3.9. | Closed |
| P3-6 | Fixed. `close`, its sites and its tests. | The barrier sites were spot-checked (`completion.rs:231-238`, `call_task.rs:115-117`, `source_uses.rs:353-359`). The member-node row conflicts with the transparency sentence (P2-7). | Closed. The tension is part of P2-7. |
| P3-7 | Fixed. Labelled edges, per-entry projection, `retire_on_cycle`, `Run` for concept SCCs, and "the departure from the sketch is stated". | The edges, labels and projection are present. The departure from the adjudication sketch is not stated anywhere in the document (I searched for sketch, `on_cycle`, `Volatile` and adjudication). `:91-150` cannot be derived, because the shared-versus-projected predicate is keyed on families that §2.9 merges (P2-6). | Partly closed; the remainder is P2-6 |
| P3-8 | Fixed. `FaultKind` in the kernel; edits listed; shim. | The imports of every carried file resolve inside the crate table. `recipe_sets.rs`, `matching.rs` and `rules::` calls are covered. | Closed |
| P3-9 | Fixed. DR-10 and DR-11. | Each bullet of §1.3 cites a DR and a step: DR-9/1.4, DR-10/4.3, DR-11/4.10, DR-12/4.6. The X-6 citation (`Continuation-Log.md:582-585`, `Findings.md:12`) is accurate. | Closed |
| P3-10 | Fixed. `SessionParams`, scripts and order classes. | `max_depth` and `verify_deferred_composition` are in the case. `template_sources.rs:909` sets the depth before any query. `:220-240` classifies as `OracleOrderDependent` under the three replays. | Closed |

## Changed-range analysis

Revision 2 rewrites all of sections 0–7.

**What changed:**
- §0: scope now keeps `prototype.rs` and `RouteAudit`, and adds the oracle crate, `Cargo` files, re-exports and follow-ups.
- §1: rewritten from `section1-citations.md`.
- §2.2: new crate layout with `garns_decl`.
- §2.3: five runtime changes, `cost` and `retire_on_cycle`.
- §§2.4–2.8: new architecture.
- §2.9: families and an enumerated surface.
- §2.10: accounting and edit lists.
- §2.11: DR-10 to DR-12, plus text changes to DR-2, DR-3, DR-4, DR-5 and DR-8.
- §3: case, observation, capture and ledger models.
- §4: failure actions, slice set and steps 5.3a–c.

The RemPlan discloses two items that no reviewer raised: `Lifetime` and DR-12. Four further changes fall outside the stated dispositions:
1. **The mandatory-sibling formation rule.** Revision 2 drops c9255ad's local soft test (C0'). That is a behaviour change, not only a representation change, and it is not disclosed (P3-11).
2. **The supports ownership model.** The P2-3 worked example adopts c9255ad's member-probe-node classification (P2-7).
3. **The cycle predicate.** It is re-keyed on new family names (P2-6).
4. **DR-2's accepted outcome text.** It is replaced and still marked accepted (P3-17).

In addition, the RemPlan's statement under P3-7 that the departure from the sketch is stated has no counterpart in the document.

**New architectural root-cause candidates:**
- **`Lifetime { Stable, Run }`:** attacked against every pinned limit and cycle case I could find. It was not refuted for the pinned outcomes (§2). Only specification gaps remain (P3-15).
- **DR-12:** a decision default, not architecture (P2-7(b)).
- **P2-6 and P2-7:** defects in rules stated inside the new architecture. Each has a bounded text remedy that leaves the runtime, query contract and condition algebra unchanged.

I label none of the findings NEW-ARCHITECTURAL.

## 0. Evidence base

Nothing was built, run or written.

**Read in full:**
- revision 2;
- the RemPlan;
- the round-1 Consistency report;
- `dependence-rules-and-d9.md`;
- `pinned-cases.md`;
- the round-1 Safety report's dispositions (via the RemPlan);
- revision 1's structure and DR table.

**Code read at `c9255ad`:**
- `retained_support_composition.rs` 50-130 and 355-480;
- `zip_failures.rs` 200-294 and `zip_failures/required.rs` 6-26;
- `rules.rs` 1-80 and 130-205;
- `source_binding.rs` 225-300, 686-732, 795-840, 990-1095 and 1118-1124;
- `RS/source_contract.rs` 30-66, `binder.rs` 104-110 and `admission.rs` 33-55;
- `SU/application.rs` 896-966 and 1104-1110;
- `RS/value_task.rs` 100-160;
- `RS/member_task.rs` 140-190 and 330-372; `RS/tasks.rs` 445-460;
- `retained_value_frames.rs` 186-215; `retained_candidate.rs` 118-128, 205-230 and 480-510; `retained_selection.rs` 205-230 and 336-354;
- `RS/source_task.rs` 225-256 and 336-354; `RS/support_task.rs` 60-147;
- `RS/completion.rs` 229-239; `RS/call_task.rs` 112-118; `RS/source_uses.rs` 352-360 and 403-462;
- `SU/recovery.rs` 60-112 and `SU/builtin.rs` 72-84;
- `guard_projection.rs` 28-44; `execution.rs` 1-6; `templates/mod.rs` 1-56;
- the imports of every carried kernel file and every `garns_decl` file;
- the `garns_resolver::` imports of `native/parser/src` and `examples/`;
- `native/parser/src/resolved_graph.rs` 520-535.

**Tests read:**
- `probe_sources.rs` 212-362;
- `scheduler_review_regressions.rs` 200-302;
- `g6au_retained_concept_resources.rs` 1-90, 150-330 and 570-625;
- `g6au_retained_concepts.rs` 380-425;
- `retained_member_values.rs` 40-82;
- `template_sources.rs` 228-240 and 900-920;
- `tests/support/mod.rs` (imports and internals use);
- the internals use of `resolved_graph.rs`;
- `tests/test_resolved_graph_native.py` 155-245;
- review evidence `gap_probable_defects.rs` 250-430.

**Documents read:**
- `RustResolver-CausalContract.md` 5-20;
- `Resolver-ZipFailure-Design.md` lines 15 and 33;
- `ExpressionValues-DRAFT.md` 249-310;
- `RustResolver-DecisionRequests.md`, searched for inherited, enclosing and lexical (D-20, D-22, D-25, D-26);
- `RustResolver-Continuation-Log.md` 578-588;
- `RustResolver-Continuation-Findings.md` 10-26.

**Counts re-run that match the document:**

| Item | Count |
|---|---|
| Templates | 30,455 lines in 84 files |
| `packs.rs`, `intern.rs`, `stack.rs` | 1,030 + 50 + 113 = 31,648 in 87 files |
| `garns_decl` | 2,894 + 167 + 50 + 113 = 3,224 |
| Carried kernel files | 12 files, 5,873 lines |
| Phase 3 and Phase 4 step totals | 2,900 and 8,050 (10,950) |
| `unreachable!(` | 85 |
| `let Output::` | 30 |
| `impl … Session` | 37 |
| `use super::*;` | 73 files |
| `E_SCHEDULER_UNSUPPORTED` | 15 + 2 |
| Pointer-cast keys | 57 |
| `host.borrow` | 497 |
| Files over 1,000 lines | 7 |
| `rules.rs` functions | 13 |
| 74 in-source tests split | 40 / 5 / 5 / 17 / 4 / 3 |

`Session` fields counted 51 by my regex against 50 stated, which is within tolerance.

## Problem, requirement provenance, and scope

**Requested outcome.** One Markdown document holding the exact failures, a design that addresses them, the way the existing engine and tests are reused as tests, and a phased plan. Operator messages (1)–(5) authorise this.

**Observed problem.** §1 is reproduced. Its citations hold at `c9255ad`.

**Necessity and route.** The rebuild route, the Phase 3 go/no-go gate with an in-place probe, and the §5 fallback are unchanged from revision 1, which round 1 accepted. I found no new unsupported prerequisite.

**Scope.**
- New workspace crates are DR-4, accepted. Revision 2 changes only their layering, as round 1 required.
- `native/values` and `native/parser` remain reference-only and are now actually preserved: every path they use is accounted for.
- No new external dependency is added.
- `tools/template_*.py` is correctly recorded as an out-of-scope follow-up.

**New decision rows.**
- **DR-10 and DR-11** respond to round-1 P3-9. Their defaults coincide with §0's general rule, so they are needed only as the owner rulings P3-9 asked for. DR-11's default is reasonable for X-6, whose controlling expectations conflict (`Continuation-Findings.md:12`).
- **DR-12** is needed, because the owned set under `supports` must be defined. Its default conflicts with the controlling contract (P2-7(b)).

**Provenance gap.** DR-2's accepted outcome text changed without re-confirmation (P3-17).

**Deferred items respected.** Nothing is reported against the outcomes of DR-1 to DR-9 or against the stop rule.

**Evidence gaps.**
- Where I state what `c9255ad` does on a constructed program (P2-7, P3-11, P3-15), the result comes from reading the code, not from a run.
- No run was permitted.

## 1. Findings

### [P2-6] The cycle policy decides "shared versus per-entry" by query family, but §2.9 merges the families that carried that distinction (NEW-NON-ARCHITECTURAL)

**Location.** §2.8 Cycles, bullets 2–5. §2.9 Families: the `Reference`, `Member` and `Value` rows, and "One evaluator. Every reference returns `Outcome<TermId>`". §2.3 `retire_on_cycle`.

**Violated invariant.** DR-8 (code, line and column are contract) and round-1 P3-7's closure test (`:91-150` derivable from §2.8). At `c9255ad` the split is by route:
- an SCC with any `Operation::Source` member gets one shared diagnostic (`retained_selection.rs:443-462`; `RS/source_task.rs:913-963`);
- otherwise each application is projected per entry (`RS/cycle_projection.rs:92-201`).

The concept and guard cycles pinned in `g6au_retained_concept_resources.rs:46-86`, `:91-150`, `:156-195` and `:580-625` contain only the retained `Guard`, `Call`, `Concept` and `Member` operations (`pinned-cases.md` §(g)).

**Evidence in the document.**
- §2.8 defines the shared branch as "SCC containing a source-like key (`Reference`, `Symbol`, `Member`, `AliasBody` or `Creation`)".
- §2.9's `Member` family replaces both `Source::Member` and the retained `Operation::Member`. The retained one is the operation whose edges carry phases 5 and 7 in the per-entry projection (`cycle_projection.rs:30`, `:62-80`). Yet §2.8's own label order still lists a Member phase, which only the projection branch uses.
- `Symbol` is not a family in §2.9; it was merged into `Reference`.
- §2.9 says every reference is evaluated by one evaluator, and `Reference` replaces `Source::Reference`.

**Reproduction.** Use `:91-150` part 1:

```
concept C[value N:Integer] = supports(M[N])
module M[value N:Integer] {}
specialize[value K:Integer] module M[K] requires evaluate(C[K]) {}
```

The pinned results are `Concept` → (E_CONCEPT_CYCLE, 3, 60) and `Module` → (E_ALIAS_CYCLE, 1, 40), in both orders.

- **Reading A.** Written applications inside concept bodies and guards are `Reference` queries, as "every reference" says. The SCC then contains `Reference` keys, so every member is retired with one shared failure. Its code is E_CONCEPT_CYCLE, because a concept is a member, and it is anchored at the least source member. That gives one diagnostic for both entries, and `Module` cannot get E_ALIAS_CYCLE at (1, 40). The mutual case of `:46-86` (line 2 for `Bad`, line 1 for `Peer`) fails the same way.
- **Reading B.** `Value` requests `Selection` and `Concept` directly. The pinned tests can then pass. But any concept SCC that runs through a member probe (`supports(F[a].X)`) now contains a `Member` key. It loses per-entry projection, which contradicts both the Member label phase and `c9255ad`.

**Impact.** Step 4.17 cannot be built from §2.8 without a routing decision that §2.8 does not make. Under reading A, four pinned contract diagnostics fail. Under the Phase 3–5 failure rule, the query-contract change needed at that point stops the plan.

**Required correction.**
1. Define the split on data the new runtime has. For example: shared when the stalled SCC contains an `AliasBody` or `Creation` key, or an edge whose label is not a selection phase; projected otherwise.
2. State how a written application inside a guard, a requirement or a concept body is requested, and make the predicate agree with that.
3. Remove `Symbol` from the list.
4. Say how member-probe keys are classified.
5. Optionally, state the departure from the adjudication sketch, as the RemPlan claims.

**Closure test.** §2.8 derives `:46-86` (both modes and orders), `:91-150` (both parts), `:156-195` and `:580-625`, with code, line and column, naming each SCC member by its §2.9 family.

### [P2-7] Ownership under `supports` is copied from c9255ad's environment-wide probe token, not from the actual-argument rule (NEW-NON-ARCHITECTURAL)

**Location.**
- §2.6: the owned-set table (three boundary kinds); worked example steps 2–3; the barrier row "A member alias body on the retained member node" beside "member aliases … are transparent"; the unconditional outcomes.
- §2.5 R17.
- §2.11 DR-12, and the last bullet of §1.3.

**Violated invariant.**
- Contract line 7: "Only an actual-argument-dependent failure in an allowed immediate context may reject a candidate".
- D-25's disposition (`DecisionRequests.md:279`): "Concrete failures remain hard; a permitted failure genuinely depending on the enclosing candidate's input may reject that enclosing candidate".
- D-22 (`:276`): "An enclosing probe still needs genuine decisive dependence under D-9".
- `guard_projection.rs:33-35`.
- §0's own rule that old-engine behaviour is the expectation only where the decided rules are silent.

**(a) The member-probe node.**

The worked example classifies the failure at "the member-probe node of `Outer[M].Result` [which] owns all of Outer's inputs". That boundary is not a row of the owned-set table. Step 3 then has `Use` reject "on a false guard whose V projects to its own M". R17 and §2.6's unconditional outcomes say instead that a false guard rejects with no dependence test.

At `c9255ad`:
- the member probe evaluates the alias right-hand side as a probe in the member's own frame (`RS/tasks.rs:451-456`; `RS/member_task.rs:144-171`);
- the node is keyed by (application, name, probe) and shared by every caller;
- the false value rejects without looking at the dependent bits (`retained_value_frames.rs:207-209`), which `member_task.rs:347-366` computes but nothing consults.

*Reproduction.* Take the program of `scheduler_variadics.rs:624`, add

```
module Closed[module M] {public alias Result=Text}
specialize[module M] module Closed[M] requires supports(Read[Missing].Result) {public alias Result=Integer}
```

and query `Closed[Good].Result`.

- The member-probe node for `Read[Missing].Result` is the same node the pinned `missing` root computes as `false`: `Pick[Missing]` reaches `Read[M]` with `M = Missing`, pinned `Text`.
- With the worked-example mechanism and R17, the result is `Text`.
- With the design's general rules (R20 transparent alias, R21 projection at the site, R14 classification at `Closed`'s probe with its owned set), `Missing` is written closed. The result is hard E_MEMBER, which D-25 and contract line 7 require.
- All three pinned roots (`good`, `missing`, `independent`) come out the same under either reading.
- By reading, `c9255ad` gives `Text`, so the differential cannot see this.

**(b) DR-12's default.**

The inconsistency is real at `c9255ad`:
- support-guard composition sets `dependent = true` for any child-cause root that is not a child formal (`retained_support_composition.rs:393-397`, `:450`; the comment reads "Preparation decorates that inherited use environment with this inner probe token");
- zip facts test against the candidate seed's token (`zip_failures.rs:237-256`), so inherited participants are fixed. This is pinned by `scheduler_review_regressions.rs:259-302`, `transparent_aliases_do_not_soften_independent_zip_failures`.

*Reproduction.*

```
module Missing {}
module Holder[module Y] {
  public module Need[module Z] requires supports(Y.Key) {}
  public module Select[module X] {public alias Result=Text}
  specialize[module X] module Select[X] requires supports(Need[X]) {public alias Result=Integer}
  public alias Result=Select[Missing].Result
}
module Test {public alias A=Holder[Missing].Result}
```

`Need`'s cause `(Root(Y), M)` is ambient to `Need`. Under DR-12's default it is owned at `Select`'s probe, so the failure is soft and the answer is `Text`. `Y` is not `Select`'s actual input, so contract line 7 gives hard E_MEMBER. The DR row offers "keep both" without saying that one of the two behaviours contradicts contract line 7 and `guard_projection.rs:33-35`. The fact sheet itself notes that conflict under "Could not establish".

**Impact.** Both parts give a silent fallback on a failure that is fixed for the classifying candidate. That is the D-9 and W3 defect family the redesign exists to remove. It would be written into the rule index and ported, and the differential cannot see it.

**Required correction.**
1. Remove the member-probe boundary from the worked example and derive `scheduler_aliases.rs:144-182` through R20 and R14 at `Use`'s probe. That derivation gives the pinned `Outer` hard and `Use` `Text`.
2. State that a member-alias failure under `supports` is projected to the probing boundary (D-25). Restrict the member-node `close` row to non-probe consumers.
3. Restate DR-12 with both options and the controlling sentences. Recommend "not owned for either kind", which matches the pinned zip rule and contract line 7, and record the c9255ad ordinary behaviour as an oracle-wrong candidate with its isolating case. If the owner keeps the current default, record it as an explicit override of contract line 7.
4. Add both programs above as `Authoritative` cases.

**Closure test.**
- §2.6 derives `Closed[Good].Result` and `Holder[Missing].Result` from the owned-set table alone, with no producer-frame boundary.
- `scheduler_aliases.rs:144-182` still gives `Outer` hard and `Use` `Text`.
- `scheduler_variadics.rs:621-633` keeps its three pinned roots.

### [P3-3] The structure lint still rejects carried files as listed (round 1, open)

**Location.** §3.10 (`unreachable!` is allowed in `garns_kernel` only at `packs.rs` (6) and `recipe_sets.rs` (1); banned words apply to identifiers and comments) and §2.10's edit lists.

**Evidence at `c9255ad`:**
- `unreachable!(` at `model.rs:295`, `:300`, `:374` and `binding.rs:482`;
- `retained` at `model.rs:200`, `:248-249` (method `retained()`) and `:911-913`;
- `matching.rs:1090`, a carried recorder test whose name is `recorded_hard_failure_is_retained_without_a_rejection_cause`;
- `execution/tests.rs:736`, a comment.

None of these is in an edit list or an exemption.

**Consequence.** Phase 2's exit, "The lint is clean, with its listed exemptions", cannot hold.

**Correction and closure.** List these edits or exemptions. Closure is unchanged: every §2.10 file passes the stated lint.

### [P3-11] The caller-independent sibling rule contradicts normative R15 and changes outcomes that §6 says are unchanged (NEW-NON-ARCHITECTURAL)

**Location.** §2.5 Mandatory siblings; the R15 row of `dependence-rules-and-d9.md` §2, adopted as normative ("If that failure is dependent and permitted, the remaining operands are still evaluated"); §6, risk 5.

**Evidence.** At `c9255ad`, later siblings are examined only when the first failure is soft for the current token: `SU/application.rs:911-913`, `source_binding.rs:821-833` and `RS/value_task.rs:119-128`, `:147-153`. The design forms siblings whenever the first failure is not fixed.

**Reproduction.** In `scheduler_aliases.rs:144-182`, change Pick's guard to `evaluate(M.Key=="key" and Empty.Key==1)`, with `module Empty {}`.
- At `c9255ad`, Pick's frame does not own the inherited `M`, so `dependent[0]` is false. The second operand is never evaluated, and `Probe` stays `Text`.
- In the design, the operand failure is not fixed, so `Empty.Key` is formed and gives an `AnyOf(∅)` E_MEMBER condition. That makes `Probe` hard E_MEMBER under either derivation in P2-7.

The design's answer is arguably what contract line 7 requires. The defects are elsewhere:
- §6's statement that outcomes are unchanged is false;
- R15's "dependent" has no caller-independent meaning;
- "mandatory operand" is undefined, so it is unclear whether Boolean operands are included;
- the change has no ledger route.

**Correction.** Define "mandatory operand". Amend R15 to the caller-independent test. Cite contract line 7 as the decided rule. Add the program as an `Authoritative` case. Correct §6.

**Closure.** §2.7 derives the program above.

### [P3-12] Pending is absent from the algebra, so half of the six-order test is underived (NEW-NON-ARCHITECTURAL)

**Location.** §2.4 `Pending(Obligations)`; the §2.5 operations; the §2.6 completion table; §2.7's row for `scheduler_review_regressions.rs:206-257`; R17.

**Evidence.** The test is `pending_pack_does_not_hide_a_hard_sibling_after_soft_formation_failure`, and `outer` ranges over `Holder` (with `Ys...` pending) and `Holder[1]`.
- For `Holder`, the `Items.AlsoMissing...` variant must reject (`Text`) and the hard variants must be E_MEMBER, even though a sibling is pending.
- `c9255ad` skips the pending sibling and keeps the failure (`SU/application.rs:933-935`).
- Selection returns Pending first when actual arguments are dependent (`RS/completion.rs:341-344`).
- D-20 (2a) keeps a pending guard eligible and ranked.

None of these is stated. Step 1.2's module has no Pending, so it cannot reproduce the row.

**Correction.** State Pending precedence for formation, for Boolean operators (R15 "unknown"), for classification, for selection completion and for guards. Then derive the `Holder` half.

**Closure.** Both `outer` values are derived in §2.7.

### [P3-13] Step 5.2's commit gate needs test edits that the plan places in 5.3a, and 5.3b's "run unchanged" is false (NEW-NON-ARCHITECTURAL)

**Evidence.**
- `tests/support/mod.rs:33` sets `verify_deferred_composition`, which is not in the §2.9 surface. `:66-207` reads `store.counters`, which step 2.4 removes from the kernel `Store`. 43 test files use this module.
- One of those files is `scheduler_variadics.rs`, which holds 20 golden checks and 30 counter or `route_audit` uses.
- `resolved_graph.rs:61` asserts `graph.route_audit().scheduler["symbol"] > 0`. The facade writes only `"entry"` (§2.9), so that index panics.

**Consequence.** Step 5.2's precondition, step 5.4's "graph goldens match", cannot run without the 5.3a edits, and the "one change, one revert" property of 5.2 does not hold.

**Correction.** Move the `support/mod.rs` and golden-test edits into 5.2 or earlier. Either edit `resolved_graph.rs:61` or have the facade also write `"symbol"`. List `verify_deferred_composition`.

**Closure.** Every test target that 5.4 runs compiles against the facade at 5.2.

### [P3-14] The hard-closing exceptions omit the failed slot (NEW-NON-ARCHITECTURAL)

**Evidence.** §2.6 lists two exceptions. `pinned-cases.md` §(b) and the code list three: `retained_candidate.rs:494-502` sets closed evidence for a failed slot.

**Consequence.** A slot failure that reads an earlier parameter (`value X:T`, with `T` supplied by the caller) keeps its cause in the design and can be softened by an outer probe. At `c9255ad` it is hard.

**Correction and closure.** Add the exception, or justify the change with a rule and a case.

### [P3-15] The limit rule charges memo hits and leaves "limit failure" undefined for conjunctions (NEW-NON-ARCHITECTURAL)

**(a) Memo hits.** §2.8 charges "+1 for the first request in the run of a child application selection" and says this "reproduces today's rule". At `c9255ad`, completed results are served before any budget check (`RS/support_task.rs:90-103`; `RS/source_task.rs:339-348`, "Reusing a completed producer … does not consume another expansion frame"). The design does not say whether a request to an outcome that became `Stable` in an earlier run is charged or checked.

*Construction.* Take `countdown()` from `g6au_nested_supports_resources.rs:186-196` with `max_depth` 64, add `public alias Deeper=Loop[112,true]`, and run the script `Shallow`, `Deeper`.
- `c9255ad` succeeds: `Loop[49]` at depth 63 reads the completed `Loop[48]` at no cost.
- The design gives E_ALIAS_LIMIT if that edge is checked.

**(b) Conjunctions.** "Run if it is a limit failure" is ambiguous when `Limit` is a later condition and another condition is reported. An example is `and(c1, Limit)` at a boundary that does not own `c1`. If that outcome is `Stable`, a depth-dependent condition is memoised across runs.

**Correction.** State that completed outcomes are free and unchecked, and that an outcome is `Run` if any condition is `Limit`.

**Closure.** The constructed script is derived.

**Note.** §2.4 also lists `failure_at_callsite` as a reuse flag. It is a re-anchoring flag (`retained_candidate.rs:222-223`), and its role is taken by `Anchor::Requester`.

### [P3-16] The `Creation` key has no `effects` bit (NEW-NON-ARCHITECTURAL)

**Evidence.**
- §2.8 says "source-like keys keep an `effects` bit" and "`Creation` with `effects == false` fails".
- §2.9's key is `Creation { site, environment }`.
- Principle 1 says a key is its whole input.
- At `c9255ad`, `effects` is part of the memo and depth keys (`RS/source_task.rs:254`, `:345`; `pinned-cases.md` §(i)).

**Consequence.** After `Real` warms a creation, a read-only request for the same key gets the memoised allocation. That contradicts `scheduler_components.rs:227-256`, which pins E_SCHEDULER_UNSUPPORTED "after Real warmed the creation".

**Correction and closure.** Add `effects` to the key, or move the refusal to the requester and delete the `Creation`-side rule.

### [P3-17] DR-2's accepted outcome was rewritten and still marked accepted (NEW-NON-ARCHITECTURAL)

**Evidence.**
- The operator accepted revision 1's default text: "Atom granularity: whole formal, or pack element ranges | Element ranges, as today."
- Revision 2 states the outcome "`(InputPath, Facet)`, as at `c9255ad` (accepted as 'as today' …)".
- Step 1.1 asks for owner decisions only on DR-10 to DR-12.
- DR-8 likewise widens "position" to "related positions".

**Consequence.** The central atom choice rests on an acceptance given to different text. Original authority (4) accepted the defaults as written.

**Correction and closure.** Mark DR-2 and DR-8 as changed, and include them in step 1.1's owner confirmation.

## 2. Invariant analysis

**Attacks that failed (the document held):**

**D-9 and the P2-1 rows.** I derived these from §2.5 and §2.6 as written and from the normative R-rules:
- Row 4: `(X.<Y>, M)` projects to `Missing`.
- Row 6: R15 decisive `(N, V)` projects to `-1`.
- Row 9: `(Xs[0], M)` and `(Xs, S)` both project into a written list.
- Row 13: R5 looks up `Y` in the receiver and finds `Missing`.
- Row 15: the capture path `Root(Y)` leads to `Missing`.
- Row 16: the choice uses Kind facets only; `M`'s Kind is closed by R1.
- Row 19: `fam(Item)` and `(Item.<X>, K)`, both closed.
- Admission `:63-87`: structural `E_CONSTRAINT` reads Member, which is closed for `Holder[M]`. Verified at `rules.rs:159-177` and `source_binding.rs:1065-1092`.
- Admission `:113-127`: a value slot reads Type, and the constraint dependence is closed. Verified at `source_uses.rs:405-446`.
- E1–E4 are hard and E5 is soft.
- The concept-permission case reads T, which is closed.
- The constructed zip has fixed lengths 2 and 1, so it is hard.

All of these are hard as pinned, except E5, which is soft as pinned. §2.5's R1 summary omits the unconstrained `value F` case (T equals V), which the receiver-`V` variant depends on. The normative R1 covers it.

**`Lifetime` against limits.**
- `g6au_nested_supports_resources.rs:220-240`: cold `Deep` is all `Run` and leaves nothing stable. `Shallow` gives a `Stable` suffix. `Deep` again reaches `Loop[48]` at depth 48, below 64, so it succeeds. Session 2 passes.
- The concept countdown `:271-298` does not flip, because `Shallow` covers only 8 levels while `Deep` needs 88, which is over 64.

**`Lifetime` against cycles.**
- `:46-86` and `:91-150` are per application with `Run` and pass under reading B of P2-6.
- `:156-195`: `Root` is outside the SCC, and the first hard candidate wins.
- `:198-228`: a `Stable` E_NAME before a `Run` cycle gives the right code in both orders.

**"First requester fixes depth; sound because only Run outcomes observe it."** This holds across runs, apart from P3-15. Within one run, whether a limit occurs still depends on scheduling order. DR-3's root reporting makes that acceptable, and it is the same as `c9255ad`.

**Dropping formation-time classification.** I found no pinned outcome that changes. The six-order `Holder[1]` half, receiver `"1"` and W3 (`f5_*`, all written inputs, no ambient) all hold. The constructed change is P3-11.

**R-rules against code.**
- R3 matches `rules.rs:159-177` and `source_binding.rs:1065-1092`.
- R1 matches `source_uses.rs:405-462`.
- R15's validation pass matches `value_task.rs:118-153`.
- C1 and C2 match `zip_failures.rs:204-288`.

**Section 1 citations.**
- W1: `source_binding.rs:227-247`, `:241-242`, `:261-276`, `:290-299`, `:686-731`, `:714`.
- W2: `SU/application.rs:1107-1108`, `RS/source_contract.rs:35`, `:54-64`, `binder.rs:108`, `source_binding.rs:1122`, `admission.rs:42`, `:47-52`.
- W3: all 7 callers (`retain_required_failure` at the cited lines), `required.rs:11-18`, `SU/builtin.rs:75-82`, `SU/recovery.rs:99-106`, `:133-139`.
- S1: `retained_selection.rs:185`, `RS/tasks.rs:312`, `:489`, `RS/call_task.rs:26`, `RS/value_task.rs:18`.
- S2: `retained_selection.rs:435`, `RS/source_task.rs:120`, `:163`, the eviction at `:336-354`.
- S3: the enum spans.
- S6: `uses.rs:106-111`, `zip_failures.rs:20-21`, `:42-46`, `reference_uses.rs:15-19`, `RS/source_alias.rs:25-28`, `guard_proofs.rs:512`, `:543`, and the zip quote at `:15`, which is verbatim.
- S7: `execution.rs:3-5`, `RS/source_uses.rs:53-57`, `reference_uses.rs:9-13`.
- S10: `RS/source_task.rs:252-255`.
- S4, S11, S12 and S14 counts.

All hold.

**Crates, surface and accounting.**
- The crate graph is acyclic, and the re-exports cover the parser, the examples and the tests (P2-4, P2-5).
- The surface is complete for product code.
- The figures sum to 31,648.
- One label is wrong: §2.10's "copied into `garns_kernel`" row includes `intern.rs` and `stack.rs` (163 lines), which §2.2 places in `garns_decl`. As a result, the kernel's carried baseline is 5,710 lines, and the product crate shrinks by 31,485 lines, not 31,648, at step 5.2. This is negligible.

**Internal traceability.** Every W and S item maps to a design element and a step:
- W1 and W2 to steps 3.3 and 2.9;
- W3 to steps 3.5 and 2.5;
- S1 to 3.1; S2 to 2.3; S3 to 1.3; S4 to 2.2; S5 to 3.4; S6 to 1.2; S7 to 3.5; S8 to 3.2; S9 to 3.3;
- S10 to 4.18; S11 to 4.17; S12 and S14 to the lint; S13 to 5.2.

The probe arithmetic holds (26 − 2 = 24 in the slice), and the RemPlan's numeric claims match the document.

**Attacks that succeeded.** P2-6, P2-7, P3-3 and P3-11 to P3-17.

## 3. Risks and next action

**Residual risks below the finding bar.**
- Step 1.2's chains state atoms by hand, so derivation (R1–R21 during evaluation) is first exercised in Phase 3 on 8 D-9 rows, and E1–E5 not until Phase 4.
- The conformance runner must compare diagnostic codes, while its own crate is inside the "no `.code` comparison" lint. That needs a struct-equality idiom or an exemption.
- P2-7(a) suggests `c9255ad` itself softens fixed member-alias failures under member probes. That is an oracle defect the differential cannot reveal. It should be filed as an independent expectation.

**Next action.**
1. Revise §2.8's cycle predicate (P2-6), with derivations of the four pinned cycle tests.
2. Revise the §2.6 worked example, the member-node barrier row and DR-12 (P2-7), with the two programs as `Authoritative` cases.
3. Then fold in the P3 text fixes, giving priority to P3-11 and P3-12, which touch the condition algebra.

Re-review should cover §2.6, §2.8, §2.11 and steps 1.1, 1.2 and 5.2–5.3 against the closure tests above.
