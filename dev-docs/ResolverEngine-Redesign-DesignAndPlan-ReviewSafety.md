# ResolverEngine-Redesign-DesignAndPlan — SAFETY-AXIS REVIEW

**Review object:** `/Volumes/projects/limbo/garns-wz/garns/dev-docs/ResolverEngine-Redesign-DesignAndPlan-DRAFT.md`, sha256 `585e8c9733505a4b24cc47db2193a5f5e053c90067e971f6324ec254146cd704`, 540 lines, draft, uncommitted, dated 15 November 2026. The hash was verified at the start and at the end of the review and did not change.
**Baseline:** garns lane commit `c9255ad5e2ee0a01e610a49c9dee29b932d5c471`, read only through `git show` / `git grep` / `git ls-tree` in `/Volumes/projects/limbo/garns-wz-resolver-unification/garns` and through the plain-file export `…/scratchpad/review/snap-c9255ad/`. The three non-commit test files and `native/target/` were ignored. The lane working tree (eb4ef1a) was not read for code.
**Date:** 15 November 2026
**Axis:** SAFETY — what the text permits to go wrong: degraded and mixed-version states, irreversible steps, stuck states, gates that pass falsely, widened blast radius. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — 0 P0, 0 P1, 10 P2, 7 P3. Every blocking finding has a bounded remedy in the text. I pre-commit to GO on a revision that resolves P2-1 to P2-10 as specified.

---

## 0. Evidence base

No cargo, pytest, build, write or fetch was run. All counts are static counts from the commands below.

**Tuple checks**
- `shasum -a 256` on the object, `README.md`, `Findings.md` and `evidence/round2-gap-closure.json` matched the pinned values at start and end.
- `git rev-parse`: `codex/resolver-unification` = c9255ad; `preserve/resolver-unification-working-tree` = eb4ef1a (lane HEAD); garns `main` = e6f7502.
- `git merge-base --is-ancestor`: e6f7502 is an ancestor of c9255ad; c9255ad is an ancestor of eb4ef1a.
- `git -C garns-wz/garns rev-parse c9255ad` fails: the clone that holds the document and its evidence does not contain the baseline commit.

**Documents read**
- The object in full.
- `/Volumes/projects/limbo/garns-wz/AGENTS.md`, `AGENTS_GWZ.md`, `garns/AGENTS.md`.
- Review `README.md` lines 18, 69-70, 215-232, 258-272; `Findings.md` by search only (68 matches for "facet").
- `evidence/NOTES.txt` in full; `evidence/gap_probable_defects.rs` lines 21-155, 236-262, 579-594; `evidence/handwritten_rows.rs` lines 1-60.
- `dev-docs/TestSuiteGroups.md`, `tools/run_tests.py`, and `dev-docs/RustResolver-DecisionRequests.md` line 46 (D-9), all at c9255ad.

**Build layout at c9255ad**
- `native/Cargo.toml`: `members = ["syntax", "resolver", "parser", "values"]`, `resolver = "3"`.
- All four crate manifests; `native/parser/pyproject.toml`; `native/parser/README.md:8` (`maturin build --release --locked`).

**Inbound dependencies on `garns_resolver`** (`git grep garns_resolver` outside `native/resolver`)
- `native/parser/src/prototype.rs:13-14, :198`.
- `native/parser/src/lib.rs:3, :185-187`.
- `native/parser/src/resolved_graph.rs:7-8, :525-531`.
- `native/resolver/examples/{gate0,template_parity,core_parity,resolved_graph}.rs`.
- `tools/probes/gate0_handoff.py:98, :164`; `tools/core_parity.py:145`.
- `tests/test_resolved_graph_native.py:161, :230-240`.

**Resolver sources**
- `src/lib.rs`; `src/templates/mod.rs:1-56`; `resolve.rs:20-26, :255-293`.
- `retained_selection/source_task.rs:78-86, :320-332, :836-849`.
- `model.rs:76-136`; `recipe_sets.rs:1-60`; `guard_proofs.rs:11-19`; `matching.rs` import and proof sites.
- `execution.rs:1-48`; `declarations/model.rs:284-335`.
- `crate::` path references in `declarations/*.rs` and in the modules section 2.8 carries.
- Line counts: `templates/**` 30,455 + `packs.rs`/`intern.rs`/`stack.rs` 1,193 = 31,648. The table in section 2.8 sums to 5,873.

**Tests**
- `tests/support/mod.rs` (221 lines) and `tests/support/graph_golden.rs` (84 lines) in full.
- Heads and selected bodies of `scheduler_variadics.rs`, `variadic_closeout.rs`, `review_closeout.rs`, `scheduler_growth.rs`, `g6au_decisions.rs`, `environments.rs`, `template_goldens.rs`.
- `g6au_nested_supports_resources.rs:219-264`; `g6au_retained_concept_permissions.rs:136-166`; `scheduler_components.rs:7-45`; `scheduler_review_regressions.rs:150-200`; `template_sources.rs` identity assertions; `tests/data/templates/README.md`.
- A python3 script counted `#[test]`, `mod support;`, call sites and, per test, the transitive closure of file-local helper calls.

**Logs**
- `test-c9255ad.log`: 67 result lines; 575 passed, 1 failed, 1 ignored. The failure is `python_generated_records_write_a_fixture_that_rust_loads`, an export artefact (README:69-70). The 74 in-source unit tests were listed by module.
- `run_tests.sh`.

## Problem, requirement provenance, and scope

**Requested outcome.** The operator asked on 15 November for one document that states the failures exactly, the design that addresses them, how the existing engine and tests serve as tests, and a phased plan. No code. Markdown is authorised by the 14 November statement. The object is that document.

**Observed problem.** Three reproduced wrong answers (W1–W3, 16 of 26 probes failing at c9255ad per `NOTES.txt`) and fourteen measured structural failures. I did not re-derive section 1; that is not this axis.

**Does the remedy address the problem?** A rebuild on a kernel with the old engine as oracle is within the operator's words ("if we have to start from scratch, I'm okay with that") and within the cited review. The document keeps a localized alternative alive (section 5, step 3.7) and puts a go/no-go gate in front of the large spend. That structure is sound. The findings are about whether the gates and the test net work as written.

**Prerequisites and scope changes traced**

| Item | Source | Conclusion |
|---|---|---|
| Five-crate split, `declarations/` move | DR-4, accepted | Outcome deferred. Its application is defective (P2-2). |
| In-workspace oracle crate | Operator: use the existing engine as tests; section 0 "new crates under `native/`" | Authorised. Feasible: every relative fixture path in `native/resolver/tests` (`../../../tests/fixtures/…`, `../../../dev-docs/examples/…`, `../../garns/resolved_graph/records.py`) resolves identically from `native/oracle`. An out-of-tree oracle at a pinned checkout was not considered; the in-tree choice is a routine engineering choice, not a finding. Extent and manifest changes are unstated (P3-5). |
| Changes to `native/parser` and a Python test | None | Forced by steps 5.2 and 5.4 and by S13, but both are listed reference-only (P2-1). |
| Commit and push cadence in section 7 | Agent-authored | Conflicts with the standing push rule (P3-4). |
| `native/values` entry point | DR-6 | Correctly held as reference-only pending separate authorisation. |
| Structure lint, budget check, rule index, ledger | Agent-authored, serving "precise, not bulky" | In scope. Definitions are incomplete (P2-6, P2-7, P2-8). |

**Evidence gaps that block.** The document gives no feasibility evidence for the capture mechanism (P2-3), for the case and observation model (P2-4, P2-5), or for the crate layering (P2-2). The baseline contradicts each as written.

**Optional external shortcomings (not blocking, no action implied).** `tools/template_*.py` and `tools/probes/gate0_handoff.py` lose their Rust counterparts at cutover and become orphans. S13's "`RouteAudit` never written" is imprecise: `scheduler` and `helpers` are written (`source_task.rs:327-331`, `resolve.rs:274`); only `root` and `in_task` are never written.

## 1. Findings

### [P2-1] Cutover deletes or drops modules that reference-only `native/parser` compiles against and that a reference-only Python test asserts on

- **Location.** Section 0 (reference-only list), S13, section 2.7, section 3.3 ("graph tests: kept as they are"), steps 5.2 and 5.4, fallback item 1.
- **Invariant.** A step must not break a component the plan declares reference-only. Step 5.4 ("Python wheel builds; the Python unit suite passes") must be reachable without changing those components.
- **State sequence.**
  1. Step 5.2 deletes "the prototype". `native/parser/src/prototype.rs:13` has `use garns_resolver::prototype::{resolve, Outcome, Term};` and `lib.rs:185-186` registers `ResolvedPrototype` and `prototype_resolve`. The cdylib no longer compiles, so the wheel does not build.
  2. S13 classes `RouteAudit` as residue, and section 2.7's surface omits it. It is nevertheless public surface:
     - `resolved_graph/mod.rs:252` `route_audit()`;
     - `native/parser/src/resolved_graph.rs:525-531` exports its four maps to Python;
     - `tests/test_resolved_graph_native.py:231-233` asserts `root == {}`, `in_task == {}` and `scheduler["entry"] > 0`;
     - `tests/support/graph_golden.rs:24-43` asserts the same for every graph golden.
  3. Steps 2.1 and 2.2 move `declarations` and `stack` out of the crate. The parser uses `garns_resolver::declarations::core_dump` (`prototype.rs:198`) and `garns_resolver::stack` (`prototype.rs:14`, `resolved_graph.rs:8`). No re-export is stated.
- **Impact.** Step 5.4 cannot pass under section 0. The implementer must either edit reference-only code without authority or keep "residue" the plan says is deleted.
- **Remedy.** Add an inbound-dependency table for `garns_resolver` (the list in section 0 of this report). For each item choose one and say so:
  - keep it (`prototype.rs` needs only `intern`, `packs`, `stack`);
  - keep it by re-export (`declarations`, `stack`);
  - keep the `RouteAudit` type and the `scheduler["entry"]` count as a facade obligation;
  - or request explicit operator authorisation to change the named parser files and Python test.
  
  Add `route_audit` to section 2.7. State that "the parity harness" excludes `declarations/parity.rs`.
- **Closure test.** Every `garns_resolver::` path used by `native/parser/src/*.rs` and every `route_audit` read in `tests/*.py` at c9255ad appears in the table with a disposition. No step requires an edit to a reference-only path without a named authorisation.

### [P2-2] The crate layering in section 2.2 is cyclic for a "moved unchanged" `garns_decl`

- **Location.** Section 2.2 (contents and direction `decl ← kernel`), section 2.8, steps 2.1 and 2.2.
- **Invariant.** "Dependencies point one way, and the compiler enforces it" (principle 6). Cargo rejects package cycles.
- **Reproduction.**
  - `declarations/` uses `crate::intern` and `crate::stack` at 23 sites: `collect.rs:14`, `files.rs:25`, `model.rs:18`, `mod.rs:31, :234, :254`, `packs.rs:33`, `parity.rs:12, :32`, `link.rs:20, :47, :164`, `specializations.rs:13, :37`.
  - Section 2.2 puts the interner and the stack guard in `garns_kernel`, above `garns_decl`.
  - The kernel modules use `crate::declarations::model::{Id, SymbolId}`: `model.rs:4`, `matching.rs:11`, `binding.rs:4`, `binder.rs:5`.
  - So decl needs kernel and kernel needs decl.
- **Impact.** Step 2.1 cannot be done as "relocation only". Steps 2.1 and 2.2 are not independent. The accepted crate table has to change during implementation.
- **Remedy.** Put `intern.rs` and `stack.rs` in `garns_decl` (or in a base crate below it) at the same crate-relative paths, so `crate::intern`, `crate::stack` and `crate::declarations` keep resolving unchanged. Re-export them upward. Restate the DR-4 table and get it re-confirmed.
- **Closure test.** For each crate in section 2.2, every `crate::X` import of its listed source files at c9255ad resolves to the same crate or to a crate below it in the stated direction.

### [P2-3] The record mode sits where 68 of the 366 "support-driven" tests never pass, including every test in three variadic files

- **Location.** Section 3.3 ("40 of the 58 test files (366 of 489 tests) drive the engine through three functions … `program`, `reference`, `resolve`"), step 0.3, Phase 0 exit.
- **Invariant.** "Running the old suite once yields the corpus": every program, query and outcome of those tests is captured.
- **Reproduction.** The file-level counts hold: 58 files, 489 tests, 40 with `mod support;` (366 tests), 18 without (123). A per-test call closure over the 40 files gives:

  | How the test obtains outcomes | Tests | Where |
  |---|---|---|
  | Through `support::resolve` / `reference` | 298 | — |
  | Only through a file-local helper calling `Session::resolve_scheduled` | 40 | `review_closeout.rs` 9, `variadic_closeout.rs` 9, `scheduler_growth.rs` 10, `scheduler_variadics.rs` 8, `g6au_decisions.rs` 4 |
  | Only through `graph_golden::check` | 19 | `scheduler_variadics.rs` |
  | Both of the two rows above | 1 | `scheduler_variadics.rs` |
  | No resolve entry at all | 8 | `environments.rs` 7, `variadic_coverage_reconciliation.rs` 1 |

  For the 68 tests outside the first row, a record mode in the three functions captures a source at most, with no query and no outcome. `scheduler_variadics.rs` is also absent from the "graph tests" category in section 3.3, so its 19 graph tests belong to no category.
- **Impact.**
  - The Phase 0 exit ("reproduces 100% of captured cases") passes with the variadic closeout tests silently absent.
  - The new engine then meets them first at step 5.3, after `templates/` is deleted.
  - W1 is a variadic binding defect; this is the area with the least hand-written evidence (section 1.4).
- **Remedy.** Capture where every session-driven test converges. `Session::resolve` delegates to `resolve_scheduled` (`resolve.rs:286-293`), so capture either in the oracle adapter around that entry or by routing the five local helpers through support in the oracle's test copy. Correct the counts. Give `scheduler_variadics.rs` graph tests and the eight no-query tests an explicit disposition. Add an exit check: a per-file table of tests against captured cases, with every zero explained.
- **Closure test.** The Phase 0 exit lists, for each of the 40 files, tests run and cases captured. No file with query-bearing tests shows zero.

### [P2-4] The case model cannot express what the captured tests execute, and the three-order rule contradicts the oracle's order-dependent answers

- **Location.** Section 3.2 (the case definition, "three orders … cold and warm"), Phase 0 exit, S10, W2, section 2.3.
- **Invariant.** A captured case replays against the oracle with the recorded outcome. The Phase 0 exit must be satisfiable.
- **Reproduction.**
  - `g6au_nested_supports_resources.rs:221-240`: one program at `max_depth` 64 in one session. `Deep` returns `E_ALIAS_LIMIT`; then `Shallow` succeeds; then `Deep` succeeds. The comment says "A completed suffix may legitimately make Deep succeed".
  - The same (source, query) therefore has two oracle outcomes depending on order. A case holds one expected `Observed` per query and runs in declaration order, reverse order and one session per query.
  - `max_depth` is not part of a case. There are 21 `program_with_depth` call sites in 8 files.
  - The new design appears to keep this dependence: section 2.3 makes a limit a property of the path from the root and memoises `Ok`.
- **Impact.** The Phase 0 exit is unsatisfiable for these cases, or it is met by dropping them. Dropping them removes limit coverage before step 4.9 changes limit behaviour under DR-3. The ledger has no class for "the oracle disagrees with itself across orders". The `status` field of a case is undefined.
- **Remedy.**
  - Define a case as source plus session parameters (`max_depth`) plus an ordered script of queries with one expected outcome per position, as recorded.
  - Apply the three-order check only to cases marked order-independent.
  - Add a status "order-dependent in oracle" with the rule that decides the new engine's expectation.
  - Define the status values.
- **Closure test.** The test above is expressible as a case, replays against the oracle, and has a stated expectation for the new engine in each order.

### [P2-5] `Observed` cannot carry identity, and no renderer exists at the baseline to define `Term(String)`

- **Location.** Section 3.2 (`Observed`), section 3.3 (140 rows as cases), DR-8.
- **Invariant.** The differential detects the differences that matter: identity, pending outcomes, diagnostics.
- **Reproduction.**
  - At c9255ad the `.expected` rows "are no longer read by acceptance tests" (`tests/data/templates/README.md`). The text renderer was removed. The only one is the reviewer's `evidence/handwritten_rows.rs`.
  - That renderer prints `Nominal`, `Bound` and `Family` as the bare symbol name, follows `Declared` to its reference, and prints `<unrenderable …>` (a debug dump of internal ids) for every other variant.
  - `Term::Bound { symbol, environment }` is produced for any symbol reached in a non-empty environment (`source_task.rs:842-848`). Two instances of one nested declaration in different environments render the same.
  - Baseline tests assert identity that such a string loses:
    - `scheduler_components.rs:7-13` and `:39-42`: distinct components `east` / `west` and `east.child` / `west.child`, `Term::Component`.
    - `template_sources.rs:511-522`: `Contract.Surface` is distinct from `Contract`.
    - `template_sources.rs:64-72`: distinct but equivalent.
  - 118 references to pending terms in 21 support files have no `Observed` form.
  - `Diagnostic.related` and `file` are dropped without a ruling. DR-8 covers message text only.
- **Impact.** A new engine that merges two identities, or that returns a different pending obligation, compares equal to the oracle. The net described in section 6 does not see the class of error the redesign is most likely to introduce (canonical identity, environments).
- **Remedy.** Specify the rendering as a total, injective function of the canonical term, independent of internal ids:
  - variant tags and qualified symbol paths;
  - environment bindings for bound terms;
  - creation site for components;
  - surface and alias forms; pending obligations.
  
  Alternatively, add a per-session identity relation (equality classes over the queries of a case) to `Observed`. State which diagnostic fields are compared.
- **Closure test.** For each test cited above, the two terms the baseline asserts unequal render to different strings under the specification, and no rendering contains an internal id.

### [P2-6] A difference can be filed "oracle wrong" on the filer's own authority, and nothing gates cutover on reviewed expectations

- **Location.** Section 3.4, section 3.6, step 1.5, Phase 4 exit, step 5.4, Phase 6, section 6 (graph goldens).
- **Invariant.** A behaviour change enters the product only by an authoritative expectation or an owner decision.
- **State sequence.**
  1. A Phase 4 step differs from the oracle on case X because of a porting error.
  2. The implementer files "oracle wrong, rule R". R comes from the rule index the same workstream writes in step 1.5, and that index may list gaps.
  3. Unlike "intended change", this class needs no owner decision and no authoritative case. W3 itself needed DR-7.
  4. The Phase 4 exit ("agrees or is in the ledger") is met, and cutover proceeds.

  Further gaps:
  - Phase 5 has no precondition on reviewed expectations. Captured cases are "oracle outcome, until reviewed", and that review is required only for Phase 6.
  - Section 6 expects non-semantic byte differences in graph goldens. The three ledger classes have no place for them.
  - "Open entry" (Phase 6) is undefined.
  - Phase 6 has no bound and no step or budget for reviewing the captured corpus.
- **Impact.** The parity claim at cutover is unverifiable. The ledger can close by labelling.
- **Remedy.**
  - "Oracle wrong" requires a decided rule (a D-number or owner ruling, not an index gap), an authoritative case added to the corpus, and reviewer confirmation at the phase gate.
  - Add a fourth class for representation-only differences, with an objective test (equal after a stated normalisation).
  - Define the open and closed states of an entry.
  - State which ledger review is a precondition of step 5.2.
  - Give Phase 6 a step for expectation review.
- **Closure test.** For each ledger class the text names who may file it, what evidence it needs and who closes it. Step 5.2 lists the ledger state it requires.

### [P2-7] The growth gates are undefined and cannot see work done inside a task

- **Location.** Section 3.5 (growth gates), section 2.5 ("What is not yet shown"), step 1.2, Phase 3 gate, Phase 4 exit, section 6 first risk.
- **Invariant.** A go/no-go criterion is objectively evaluable and fails when growth is super-linear.
- **Reproduction.**
  - The gates read "unique tasks, requests, polls" (`execution.rs:45-48`) and pack store counts.
  - `project`, `classify`, set union and matching are pure functions inside a task. They move none of those numbers.
  - The baseline records this exact failure mode: `tests/support/mod.rs:60-61`, "omitting those once hid a quadratic".
  - The set store has its own metrics (`recipe_sets.rs:49-57`). The gate does not read them.
  - "Linear" has no threshold. "One larger size" is not given. No growth programs are named. The old growth tests either bypass capture (`scheduler_growth.rs`, P2-3) or generate sources per size, which capture flattens into unrelated cases.
- **Impact.** The document's first risk, that the cause algebra may not stay linear, is measured by a gate that does not look at the cause algebra. The Phase 3 gate can pass on a quadratic engine.
- **Remedy.**
  - Define the metric set to include kernel work counts: set-store node visits and unions, projection memo misses, matcher steps, environment steps.
  - Name the growth programs and sizes.
  - Define linear as a numeric bound on the ratio between sizes.
  - Say the same definition applies in step 1.2.
- **Closure test.** A deliberately quadratic `project` in the step 1.2 module fails the gate as defined.

### [P2-8] The structure lint has no scope, and it collides with files the plan carries unchanged

- **Location.** Section 3.5 (structure lint), section 2.8, step 0.5, Phase 2 exit and Phase 3 gate ("lint clean").
- **Invariant.** A gate criterion can be met without contradicting another part of the plan, and cannot be met by narrowing its own scope.
- **Reproduction.**
  - Only the `use super::*` rule says "in engine modules". The other rules have no scope, and the lint runs "from the first commit".
  - `packs.rs` is 1,030 lines with change "none". `matching.rs` is 1,110 and `model.rs` is 1,038, both carried with edits. All exceed the 800-line rule.
  - `declarations/parity.rs` ("moved unchanged") contains the banned word `parity`.
  - `packs.rs` has six `unreachable!` and `model.rs` three. "On an outcome" has no syntactic definition.
  - "Comparison of a fault code or message" and "a function over 120" have no stated detection rule or line measure.
  - The lint's own home and language are unstated. `tools/` is not in the "may change" list, and a parser dependency would be a new external dependency.
- **Impact.** The Phase 2 exit is unsatisfiable as written, or it is satisfied by an implementer-chosen scope. With the stop rule at 100% over, the lint is the main mechanical check on structure.
- **Remedy.**
  - State the lint's scope per rule (which crates, whether tests).
  - List the exemptions by path with a reason, or schedule the splits as steps and correct the "none" entries.
  - Define each rule's detection.
  - Say where the lint lives.
- **Closure test.** Applying the written rules and exemptions to the files listed in section 2.8 gives a result consistent with the "Change" column.

### [P2-9] Phase 3 gate criteria cannot be evaluated at Phase 3

- **Location.** Section 4 Phase 3 gate; section 3.3 (26 probes); step 3.7.
- **Invariant.** Each go/no-go criterion is checkable from artefacts that exist at the gate.
- **Reproduction.**
  - "All 26 probes": two probes observe the production graph entry — `bm4_through_the_production_graph_entry` and `aa_through_the_production_graph_entry` (`gap_probable_defects.rs:133-152, :236-256, :579-594`). They assert `state=complete diagnostics=[]` from `resolve_program`. The new engine reaches the graph publisher only through the facade of steps 5.1 and 5.2. Their observation is not an `Observed`. The same applies to "probes 10 of 26" at the Phase 0 exit through the runner.
  - "No shared mutable state between queries" has no test. The memo is itself shared mutable state.
  - "Time-boxed" has no box.
  - Step 3.7 produces a result that no criterion uses.
  - Whether "at most 3,500 lines" is absolute or subject to the 100% ruling is not stated.
- **Impact.** The gate the operator rules on is partly a matter of opinion. One criterion cannot be met without Phase 5 work.
- **Remedy.**
  - Restate the probe criterion as 24 session probes at the gate, with the 2 graph-entry probes moved to step 5.4.
  - Give the adapter a way to run graph-entry probes against the oracle in Phase 0.
  - Replace the shared-state criterion with a checkable rule, for example no interior mutability outside the runtime and interners, enforced by the lint.
  - State the time box.
  - State how the result of step 3.7 enters the decision.
- **Closure test.** Each gate bullet names the command or artefact that decides it.

### [P2-10] After the gate there is no stop rule, and the fallback is reachable only from the gate

- **Location.** Section 4 Phases 4 to 6; section 5; section 2.5; step 1.2; DR-2 ("as today").
- **Invariant.** From every point where the plan can stop, the text says what happens next.
- **State sequence.**
  1. Section 2.5 defines an atom as a formal with an element range, and `Known { value, dep }` carries one dep.
  2. At c9255ad an atom is an input path with one of six facets (`recipe_sets.rs:16-33`, `guard_proofs.rs:12-19`), and the matcher records facet-level reasons.
  3. `g6au_retained_concept_permissions.rs:140-166` depends on that distinction. The value of `C[K]` depends on `K`; its type does not. `C[K]+1>0` must be a hard `E_CONSTANT_OPERAND_TYPE`, not a rejection.
  4. Under the text as written, the operand's single dep is `{K}`, the candidate owns `K`, and `classify` returns soft.
  5. Step 1.2 checks `classify` on hand-written causes. It does not check how the engine derives a cause. Whether its "D-9 list" includes rows P3-005 and P3-006 is not stated. The slice set contains no such case.
  6. So Phases 1 and 3 can pass, and step 4.5 then meets a difference that needs a kernel change.
  7. The text says such a defect "blocks the step" and nothing else.
- **Impact.** A stuck state with two engines, no time box and no size trigger. Other unhandled stops:
  - Phase 0 exit (see P2-4).
  - Phase 2 exit (see P2-8).
  - A step 5.4 failure after step 5.2 has deleted `templates/`.
  - Phase 6 never closing.
  
  The fallback has five items, omits the evaluator merge it names as its largest step, and has no phases, exits or sizes. It reuses the step 1.2 module even when that module is the reason the gate failed.
- **Remedy.**
  - Add to step 1.2 and to the slice set at least one case per facet-discriminating outcome, or state the reduction that makes facets unnecessary. Correct "as today" in DR-2.
  - Add a rule for Phase 4: a step that needs a kernel or query-contract change stops and returns to the owner.
  - State what happens when each phase exit fails.
  - Say that a gate failure returns to the owner with the step 3.7 result, and that the fallback needs its own reviewed plan.
- **Closure test.** For each phase exit and for the Phase 3 gate, the text names the failure action. The concept-permission case appears in step 1.2 or in the slice set with its expected outcome.

### [P3-1] Numeric exits contradict the 100% ruling, and the step figures do not add up to the document's own estimates

- **Location.** Phase 2 and Phase 4 exits; Phase 3 gate; section 2.2; section 2.8; step 5.3.
- **Evidence.**
  - "Kernel within 6,000" and "engine within 13,000" are written as exits, while section 3.5 calls ceilings targets.
  - Kernel by the document's figures: 5,873 carried + 450 (step 1.2) + 250 (step 2.3) = 6,573 before removals.
  - Engine steps total 2,700 (Phase 3) + 4,300 (Phase 4) = 7,000, against a 13,000 ceiling and "about 17,000 lines" to port.
  - Step 5.3 is "per file" over 40 files and 14,841 lines.
- **Consequence.** Phase exits are ambiguous between 100% and 200% of a ceiling. Phase 4 steps are about twice their stated size. The plan cannot signal drift step by step.
- **Remedy.** Mark each number as report or stop. Reconcile the three totals. Split step 5.3 by file group.

### [P3-2] Steps marked parallel are not independent

- **Location.** Phases 0, 1, 2 and 4.
- **Evidence.**
  - Steps 0.3 and 0.4 write the case format that step 0.2 defines.
  - The type skeleton of step 1.3 depends on step 1.2's types and on which way DR-1 falls.
  - Step 2.1 depends on where step 2.2 puts `intern` and `stack` (P2-2).
  - All Phase 4 steps extend one evaluator, one `AnyKey`, one `FaultKind` and the `Candidate` / `Selection` path. Steps 4.9 and 4.10 are cross-cutting by definition.
- **Consequence.** "One implementer per file set" cannot hold for these steps.
- **Remedy.** Order steps 0.2, 1.2 and 2.2 first within their phases. Name the shared files and their single owner. Schedule steps 4.9 and 4.10 after the rule groups.

### [P3-3] Phase 2 does not say whether kernel modules are copies or moves while the old engine is still the product

- **Location.** Steps 2.2 to 2.6; section 2.8.
- **Evidence.** `templates/` stays in the product until step 5.2. It depends on the unedited `model.rs`, `matching.rs`, `execution.rs` and `recipe_sets.rs`. `recipe_sets.rs` imports `guard_proofs::Facet`, so "renamed" understates the change. The 40 test files read counters 392 times.
- **Consequence.** A literal move-and-edit breaks the product crate and its tests.
- **Remedy.** State that edited modules are copies and that originals stay untouched until step 5.2; that `intern`, `stack` and `packs` are re-exported; and how the budget counts the duplicates.

### [P3-4] Section 7 conflicts with the standing git rules, and the landing path is unstated

- **Location.** Section 7 ("Nothing uncommitted overnight; nothing local-only"); DR-5; steps 0.1, 0.4 and 3.7.
- **Evidence.**
  - "Nothing local-only" requires pushing unasked. The standing rule is push only when asked and only through gwz. The document does not mention gwz.
  - Step 3.7 creates a second branch that DR-5 does not cover.
  - The plan, the probes and the row runner (inputs to step 0.4) are uncommitted in `garns-wz/garns`, a clone that does not contain c9255ad.
  - Nothing says whether or when the branch merges.
- **Consequence.** An implementer following section 7 breaks an operator rule. Step 0.4's inputs can be lost or left off the branch.
- **Remedy.** Reword to "commit at the end of each step on the plan branch; push when the operator asks, through gwz". Say how the plan and its evidence reach the branch. Name both branches in DR-5. State that no merge or tag is part of this plan.

### [P3-5] Section 0 omits components the steps change, and the oracle's extent and dependency check are undefined

- **Location.** Section 0; section 3.1; step 0.1.
- **Evidence.**
  - `native/Cargo.toml` lists members explicitly. `Cargo.lock` is tracked and the wheel builds with `--locked`. Both must change.
  - `native/resolver/examples/gate0.rs` and `template_parity.rs` depend on deleted modules.
  - "The engine is copied" does not say whether `declarations/`, `tests/` and `tests/data` are included. If they are not, step 2.1 forces an edit to a crate described as "never edited". The record mode and the package rename are edits to the copy in any case.
  - The "no product crate depends on it" check does not say whether dev-dependencies count. The runner needs one.
- **Remedy.**
  - List the manifest, the lock file and the examples in section 0.
  - Define the oracle as a whole-crate copy including tests and data, with the three permitted edits: package name, record mode, capture hook.
  - Define the check as "absent from the normal and build dependency closure of every crate except the one that hosts the runner, and from the wheel's closure".

### [P3-6] Step 5.2 deletes before step 5.4 verifies

- **Location.** Phase 5.
- **Evidence.** Because product code has no switch between engines, the first run of the graph goldens, the wheel build and the Python suite against the new engine is after `templates/` is gone.
- **Consequence.** A step 5.4 failure leaves a branch whose product does not pass its own suite. The change is a single revertible commit on a feature branch, so this is bounded.
- **Remedy.** Run the step 5.4 checks on the step 5.2 candidate before it is committed. Name revert of that one commit as the rollback.

### [P3-7] The 74 in-source unit tests and the "575 green" figure are not accounted for

- **Location.** Sections 3.1 and 3.3; Phase 2 exit.
- **Evidence.**
  - Of the 74 library tests, 53 are under `templates::*`. Only "runtime 21, packs 8, matcher" are mentioned.
  - The five in-source matcher tests are all `recorded_*` evidence-recorder tests, so none of them carries.
  - "575" is 575 passed, 1 failed (export artefact) and 1 ignored, across resolver, values and syntax.
- **Remedy.** Add the in-source tests to the section 3.3 table with dispositions. Restate the figure with its composition.

## 2. Invariant analysis

**Attacks that failed (the text held)**

- **Oracle copy feasibility.** Every `include_str!`, `include!` and `CARGO_MANIFEST_DIR` path in `native/resolver/src` and `tests` is either crate-local or climbs to the repository root by a depth that `native/oracle` shares. `garns_syntax` embeds `../../parser/table.json`, which is unaffected.
- **File-level counts.** 58 files, 489 tests, 40 / 18 files and 366 / 123 tests are correct, as are 31,648 lines and every row of section 2.8. The defect is what "drive through three functions" means (P2-3).
- **Single entry.** `Session::resolve` is a one-line delegate to `resolve_scheduled`, so one capture point exists for all session-driven tests.
- **Section 1 evidence claims sampled.** 140 of 140 rows in three orders and 10 / 16 probes match `NOTES.txt`. Only 10 `.expected` files exist and no committed test reads them.
- **DR-8 on the Python side.** No Python test of the native graph or frontend asserts diagnostic message text from the engine; they assert codes.
- **Disclosure.** The corpus and the oracle are built from sources already in the repository. No external dependency, credential, private schema or old history is introduced.
- **`native/values`.** Held reference-only with a separate authorisation request (DR-6).
- **Reversibility of cutover.** One commit on a feature branch. `main` (e6f7502) and the preservation branch are untouched by a branch from c9255ad. The fallback stays reachable in practice until step 5.2 because `templates/` remains in the product.
- **Reviewer cap and owner gates.** Section 7 matches the two-reviewer rule. The Phase 1 exit and the Phase 3 gate return to the owner.
- **Phase 1 failure.** Defined: stop and return to DR-1.

**Attacks that succeeded**

| Area | Findings |
|---|---|
| Reference-only boundary | P2-1 |
| Buildability of the layering | P2-2 |
| Completeness and fidelity of the test net | P2-3, P2-4, P2-5 |
| Integrity of the differential | P2-6 |
| Evaluability of gates | P2-7, P2-8, P2-9 |
| Stuck states | P2-10 |

**What still detects drift under the 100% ruling.** The combined stop thresholds (kernel 12,000, engine 26,000) exceed the engine being replaced (31,648). The stop therefore cannot signal "not smaller than before". Detection rests on the Phase 3 line criterion, the lint's per-file and per-function caps, and the phase-exit report. The first is ambiguous (P2-9, P3-1), the second is unscoped (P2-8), and the third has no action attached. The operator accepted the ruling; this is recorded as a consequence, not a finding.

## 3. Risks and next action

**Residual risks below the finding bar**

- **Shared defects.** The new engine is ported by reading the oracle. A defect present in both is invisible to the differential. Only the 140 rows (2 expecting an error), the probes and the review counterexamples are independent. Section 6 states the uncovered-case risk but not this one.
- **Frozen oracle on live crates.** The oracle depends on `garns_syntax`, `garns_values` and shared fixture files that other work may change. With Phase 6 unbounded, "never edited" may not survive.
- **Slice width.** The probes need `requires supports`, specialization selection, nested member aliases and structural compatibility for surfaces, signatures and records. The gate may fail on breadth within 3,500 lines rather than on design, and trigger the fallback for the wrong reason.
- **Record mode concurrency.** 40 test binaries and worker threads behind `stack::run` write one corpus. One test re-executes its own binary (`scheduler_review_regressions.rs:179`). The case writer needs a stated scheme.
- **Graph golden bytes.** Node numbering may follow interning order. If so, all 22 goldens differ at cutover and the ledger needs the class asked for in P2-6.

**Next action.** Revise the document to resolve P2-1 to P2-10 as specified, taking the P3 items in the same pass, and resubmit the revised hash for re-review on this axis. No phase should start from the current text.
