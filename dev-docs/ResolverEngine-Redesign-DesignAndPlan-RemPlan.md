# Resolver engine redesign: remediation plan, round 1

Object: `ResolverEngine-Redesign-DesignAndPlan-DRAFT.md`.

| | Content hash (sha256) | Notes |
|---|---|---|
| Revision 1, reviewed | `585e8c9733505a4b24cc47db2193a5f5e053c90067e971f6324ec254146cd704` | kept as `ResolverEngine-Redesign-evidence/DRAFT-revision-1.md` |
| Revision 2, this remediation | recorded when re-review is dispatched | |

Reviews:
- `ResolverEngine-Redesign-DesignAndPlan-ReviewConsistency.md`: NO-GO, 5 P2 and 10 P3.
- `ResolverEngine-Redesign-DesignAndPlan-ReviewSafety.md`: NO-GO, 10 P2 and 7 P3.

All findings from both axes are resolved in one patch, revision 2. The new evidence for that patch is five read-only fact sheets under `ResolverEngine-Redesign-evidence/`. Each sheet also lists corrections it found to the reviews; this plan adopts the relevant ones and states which.

**Blind convergence.** Both axes independently found five root causes:

| Consistency | Safety | Root cause |
|---|---|---|
| P2-1 | P2-10 | Atom granularity |
| P2-4 | P2-2 | Crate cycle |
| P2-5 | P2-1 | Cutover breaks reference-only `native/parser` |
| P3-3 | P2-8 | Lint collides with carried files |
| P3-10 | P2-4 | Case model has no depth or order |

## Dispositions

Every finding is accepted. None is disputed.

### Consistency axis

| Id | Disposition in revision 2 | Closure test (re-verified by the reviewer) |
|---|---|---|
| P2-1 | **Fixed.** Sections 2.5 and 2.7:<br>• the atom is `(InputPath, Facet)`;<br>• each value carries `Facets<Dep>`;<br>• derivation rules R1–R21 are adopted, citing `dependence-rules-and-d9.md` §2;<br>• the Boolean `decisive` operation, defaulted-formal binding (R4) and enclosing-instance lookup (R5) are stated.<br>Section 2.7 tabulates the 20 D-9 programs, rows E1–E5, the trailing program, both `g6au_admission` tests and the other pinned cases. DR-2's description of "today" is corrected. `recipe_sets.rs` and `matching.rs` are reconciled in §2.10, with the recorder kept. Step 1.2 now holds executable chains for every row of §2.7, and the Phase 3 slice set includes D-9 rows and both admission tests. | The §2.7 table gives, for each of the 20 D-9 programs, the two `g6au_admission` tests and the rows at `probe_sources.rs:331-338`, the derived atoms and classification. Each equals the pinned outcome. Step 1.2's exit names those rows. |
| P2-2 | **Fixed.** §2.4: `Failure` is a conjunction of `Condition`s, each with its own `Fault`. §2.6: `permits_rejection()` is evaluated per condition, and the reporting rule is "first condition, in authored order, that is not satisfiable". §2.7 derives the six-order test, the receiver-`"1"` test and W3. | `scheduler_review_regressions.rs:206-257` and `:449-488` and `zip_failures/tests.rs:335-348` are derived with their pinned code and position, and the §2.4 type represents them. |
| P2-3 | **Fixed.** §2.6:<br>• `Hard(Failure)` keeps the cause;<br>• `owned` is defined per boundary kind (candidate checks, `supports`, `evaluate`), including the specialization's own defaults and the unconditional outcomes;<br>• a failed selection re-enters consumers through the completion table, with `any` for exhaustion.<br>The `scheduler_aliases.rs:144-182` derivation uses the three classifications in `pinned-cases.md` §(b), adopting the fact sheet's correction to the reviewer's description. | `tests/scheduler_aliases.rs:144-182` is derived at each boundary, with `Outer` hard and `Use` giving `Text`. |
| P2-4 | **Fixed.** §2.2:<br>• `cst.rs`, `intern.rs` and `stack.rs` move into `garns_decl` with `declarations/`;<br>• the direction line is restated;<br>• the re-exports are given;<br>• the 14 visibility widenings are listed (`surface-and-crates.md` §4c).<br>The oracle carries its own whole-crate copy (§3.1). Kernel files are copied, not moved, until step 5.2. | Every file of `native/resolver/src` outside `resolved_graph/` is assigned to one crate (§2.2 and `surface-and-crates.md` §4d), and the imports are acyclic. |
| P2-5 | **Fixed.** §0 and §2.9:<br>• `prototype.rs` and `RouteAudit` are kept in the product crate;<br>• the `stack`, `declarations`, `intern` and `cst` paths are kept by re-export;<br>• the facade increments `scheduler["entry"]`;<br>• `native/parser` stays reference-only and unchanged.<br>S13 is corrected. | §2.9 accounts for every `garns_resolver::` path imported by `native/parser/src/*.rs`. |
| P3-1 | **Fixed.** Section 1 is rewritten from `section1-citations.md`: W1, W2 and W3 mechanisms, S5 sites, S6 quote verbatim, S8 two pairs of models, S10 counts, S12 counts, S13 corrections. | Each cited range shows the claimed construct at `c9255ad`. |
| P3-2 | **Fixed.** §2.9 enumerates the surface from the code, including `constant_value`, the `core` and `route_audit` fields, the mutating `Store` members and `max_depth`. The "tests do not change" sentence is removed. §3.4 gives test dispositions. | Every `session.*` and `store.*` member used by `application.rs` and `resolved_graph/**` appears in §2.9. |
| P3-3 | **Fixed.** §3.10 gives the lint's scope by crate, the detection rule for each rule, and exemptions by path. The `execution.rs:1` comment is edited. `model.rs` and `matching.rs` are split as listed changes. `declarations/parity.rs` is out of scope (`garns_decl`). | Every file in §2.10 passes the stated lint with its stated change or exemption. |
| P3-4 | **Fixed.** §2.10: carried 5,873, plus the 562-line shim under DR-6; ported 15,764; not carried 9,449. The sum is 31,648, from `surface-and-crates.md` §8. | The figures sum to 31,648. |
| P3-5 | **Fixed.** Size thresholds are reported against targets (§3.9). The Phase 2 and Phase 4 exits report sizes. The Phase 3 gate stops only above 7,000. | One rule governs every size threshold. |
| P3-6 | **Fixed.** §2.6 makes the body barrier the named operation `close`, lists its sites and pinned tests, and adds a rule-index entry. The fact sheet's correction is adopted: the barrier is enforced on the scheduler route by closing causes at consumers. | Closure case 6 is covered by the cited tests and the barrier table. |
| P3-7 | **Fixed.** §2.8: per-entry projection with labelled stall edges in authored order, `retire_on_cycle`, and `Run` lifetime for concept SCCs. The departure from the sketch in the cited review is stated. | `tests/g6au_retained_concept_resources.rs:91-150` is derivable from §2.8 and `pinned-cases.md` §(g). |
| P3-8 | **Fixed.** `FaultKind` is in the kernel (§2.2 and §2.4). The §2.10 edit lists cover code strings, `Facet`, `InputPath`, the `rules::` call and the test-only paths. The shim is in §2.10. | Each carried file's imports resolve within the crate table. |
| P3-9 | **Fixed.** DR-10 (token-text comparison) and DR-11 (concept differences, including X-6) are added, each with a step that needs it. The overlap between X-6 and the 20 cases is stated in §1.3. | Each bullet of §1.3 cites a DR row and a step. |
| P3-10 | **Fixed.** §3.2 and §3.8 put `max_depth` and the other session parameters in the case, plus scripts and order classes. | Cases from `scheduler_growth.rs` and the `*_resources.rs` files are reproducible from case files alone. |

### Safety axis

| Id | Disposition in revision 2 | Closure test (re-verified by the reviewer) |
|---|---|---|
| P2-1 | **Fixed.** Same root cause as Consistency P2-5. §2.9 is an inbound-dependency disposition derived from `surface-and-crates.md` §1, including the examples and the Python test. | Every `garns_resolver::` path used by `native/parser/src/*.rs` and every `route_audit` read in `tests/*.py` has a disposition. No step edits a reference-only path. |
| P2-2 | **Fixed.** Same root cause as Consistency P2-4. | The crate table resolves every listed file's `crate::` imports downward. |
| P2-3 | **Fixed.** §3.4: the capture hook is at `resolve_scheduled` and `apply_scheduled`, through which all 339 S and H tests pass. Source text is registered in the oracle's test support, including the two tests that build their own `Session`. A per-file coverage table is a step 0.3 exit, and the non-captured groups each have a disposition. The counts adopt the fact sheet's corrections: six helper functions plus three inline sites, and 25 parity tests that bypass the hook. | The Phase 0 exit lists tests and cases for each of the 40 files. No file with query-bearing tests shows zero. |
| P2-4 | **Fixed.** §3.2: a case holds session parameters and an ordered script. The order class is computed by replaying against the oracle. `OracleOrderDependent` cases are matched per position. Statuses are defined. | `g6au_nested_supports_resources.rs:220-240` is a case, replays against the oracle, and has an expectation for the new engine in each order. |
| P2-5 | **Fixed.** §3.3: a total, id-free rendering of all 23 variants, plus a per-session identity class and an equivalence relation. Diagnostic fields compared under DR-8. Pending is covered by the rendering and the `dependent` flag. | The tests asserting distinct terms (`scheduler_components.rs:13`, `:39-42`; `template_sources.rs:67-72`, `:517-522`) differ in `class`. No rendering contains an internal id. |
| P2-6 | **Fixed.** §3.5: four classes. "Oracle wrong" needs a decided rule and an authoritative case, and is closed by a reviewer. Representation-only has a stated normalisation. Entry states and the step 5.2 precondition are defined. Step 6.1 reviews expectations, and the plan states what happens if that review cannot finish. | For each class the text names who files it, its evidence and who closes it. Step 5.2 states the ledger state it requires. |
| P2-7 | **Fixed.** §3.7: the kernel `Work` record covers the pure functions. `Db::metrics()` is the only work source. The growth programs are named, with their sizes. The bound is `b ≤ 4.5 × max(a, 1)`. Step 1.2 includes a quadratic negative control. | A deliberately quadratic `project` in step 1.2 fails the bound. |
| P2-8 | **Fixed.** Same root cause as Consistency P3-3. | Same. |
| P2-9 | **Fixed.** The Phase 3 gate uses the 24 session probes; the 2 graph-entry probes run against the oracle in Phase 0 and against the facade at step 5.4. The shared-state criterion is a lint rule. The time box is 10 working days. Step 3.7's report is a gate input. Size is reported against the target. | Each gate criterion names its deciding artefact. |
| P2-10 | **Fixed.** Same root cause as Consistency P2-1 for the facet cases: the concept-permission case is in §2.7 and step 1.2. In addition:<br>• Phase 3–5 rule: a step that needs a kernel or contract change stops and returns to the owner;<br>• every phase exit has a failure action;<br>• a gate failure returns to the owner with step 3.7's result;<br>• the fallback needs its own reviewed plan.<br>The fact sheet's correction is adopted: rows 9, 10 and 12 need the `(Xs, S)` atom. | For each phase exit and the Phase 3 gate the text names the failure action. The concept-permission case is in step 1.2 with its expected outcome. |
| P3-1 | **Fixed.** Numbers are marked as targets reported against. Kernel, Phase 3 and Phase 4 figures are reconciled: about 10,950 against an engine target of 12,000. Step 5.3 is split into 5.3a–c. | Totals reconcile, and each number is marked as a report or a stop. |
| P3-2 | **Fixed.** Steps 0.3 and 0.4 follow 0.2, 1.3 follows 1.2, and 2.2 follows 2.1. Shared files have a single owner per phase. Steps 4.17–4.19 run after the rule groups. | Steps marked ∥ share no file without an owner. |
| P3-3 | **Fixed.** §2.2: copies, not moves, until step 5.2, with the reason. `recipe_sets.rs`'s dependency on `Facet` is stated in §2.10. | Stated. |
| P3-4 | **Fixed.** §7: commit per step; push only when the owner asks, through gwz; no merge or tag. DR-5 names both branches. Step 0.1 brings the plan and its evidence onto the branch. | Stated. |
| P3-5 | **Fixed.** §0 lists `native/Cargo.toml`, `Cargo.lock` and the examples. §3.1 defines the oracle as a whole-crate copy with four permitted edits, and defines the dependency check. | Stated. |
| P3-6 | **Fixed.** Step 5.2 runs step 5.4's checks before committing, and the rollback is a revert of that one commit. | Stated. |
| P3-7 | **Fixed.** §3.4 gives a disposition for all 74 in-source tests, and §3.1 gives the composition of the 575 figure. | Stated. |

## Changed range for re-review

Revision 2 rewrites §§0–7 of the document. Sections 2.4–2.8 are the architectural change: the dependence model, conditions, classification, lifetimes, cycles and limits. They change the controlling design, so the re-review should treat them as new material, not as a patch to revision 1.

Two items in the revision were not raised by either reviewer:
- **`Lifetime { Stable, Run }`**, which replaces both `Abort` for limits and the four reuse flags;
- **DR-12**, on whether an inherited binding is owned under `supports`.

Both come from the fact sheets. Under the review-loop rule, any new architectural root cause found in them is the reviewers' call to classify.
