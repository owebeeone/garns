# ResolverEngine-Redesign-DesignAndPlan — CONSISTENCY-AXIS REVIEW

**Review object:** `/Volumes/projects/limbo/garns-wz/garns/dev-docs/ResolverEngine-Redesign-DesignAndPlan-DRAFT.md`, sha256 `585e8c9733505a4b24cc47db2193a5f5e053c90067e971f6324ec254146cd704`, 540 lines, draft, uncommitted, dated 15 November 2026. The hash was verified at the start and at the end of the review and did not change.
**Baseline:** garns lane commit `c9255ad5e2ee0a01e610a49c9dee29b932d5c471`, read through the plain-file export `snap-c9255ad`. All 58+ `.rs` files under `native/resolver/src` and `native/resolver/tests` in the export were compared byte-for-byte with `git show c9255ad:<path>` and matched. Controlling documents were read with `git show c9255ad:dev-docs/<file>`.
**Date:** 15 November 2026
**Axis:** CONSISTENCY — the document against the code at `c9255ad`, the review it cites, and the causal and language rules it says it preserves. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — 0 P0, 0 P1, 5 P2, 10 P3. I pre-commit to GO on a revision that resolves P2-1 to P2-5 as specified. P2-1 needs worked derivations in the document, not only a changed definition.

---

## 0. Evidence base

Nothing was built, run or written. Every count below is from `grep`, `wc`, `awk` or an inline `python3 -I` script over the export.

**Tuple.** The four evidence hashes (`README.md`, `Findings.md`, `evidence/round2-gap-closure.json`, `evidence/gap_probable_defects.rs`) matched the pinned values at start and end. `c9255ad` resolves to the full hash above. The lane checkout is on `preserve/resolver-unification-working-tree` at `eb4ef1a`, as warned.

**Deviation to disclose.** I ran one `grep -rn retain_required_failure` and one `wc -l` over the lane working tree's `templates/` directory. The only purpose was to test whether line numbers the document attributes to `c9255ad` are working-tree numbers (finding P3-1). No judgement about the baseline rests on working-tree content.

**Code read at `c9255ad`** (paths under `native/resolver/src/templates/` unless stated):
- `execution.rs` 1–565 in full; `retained_selection.rs` 1–200 and 380–640; `retained_selection/cycle_projection.rs` 1–201.
- `retained_selection/source_task.rs` 1–420, 475–496, 913–955; `retained_selection/tasks.rs` 296–378, 484–492; `retained_selection/completion.rs` 10–52.
- `source_binding.rs` 215–300, 640–760, 834–852, 1068–1084; `admission.rs` 25–60, 134–146.
- `zip_failures.rs` 14–294; `zip_failures/required.rs` 1–163; `zip_failures/tests.rs` 1–359.
- `recipe_sets.rs` 1–40; `guard_proofs.rs` 12–24 and the cited ranges; `guard_projection.rs` 28–46; `reference_uses.rs` 10–24; `rules.rs` 140–152.
- `model.rs` 74–151 and its imports; imports and code-string sites of `matching.rs`, `binding.rs`, `binder.rs`, `semantic.rs`.
- `resolve.rs` 10–30, 172–202; `mod.rs`; `../lib.rs`.
- Outside `templates/`: `application.rs`, `resolved_graph/build.rs` 215–272, `resolved_graph/mod.rs` 20–60, every `crate::` import in `declarations/*.rs`, `native/parser/src/{lib,prototype,resolved_graph}.rs`, the three `Cargo.toml` files.

**Tests read:** `tests/support/mod.rs`; `probe_sources.rs` 1–372; `g6au_admission.rs` 60–139; `scheduler_aliases.rs` 132–182; `scheduler_review_regressions.rs` 30–142, 205–392, 448–488; `g6au_retained_concept_resources.rs` 86–232; `substitution.rs` 110–175; `template_sources.rs` 915–960; `tests/data/templates/nested_probes.garns` 1–80. Every test this report cites is `ok` in the earlier log `review/test-c9255ad.log` (67 targets, 575 passed, 1 failed, 1 ignored).

**Controlling documents read:**
- `RustResolver-CausalContract.md` in full.
- `RustResolver-DecisionRequests.md`: D-9, D-14, D-16, D-17, D-20, D-24, D-25 with their qualified dispositions, and D-28 to D-33.
- `Resolver-ZipFailure-Design.md` 1–80; `Resolver-Scheduler-Phase2-ReviewVerdict.md` in full; `ExpressionValues-DRAFT.md` 225–330.
- Review `README.md` in full; in `round2-gap-closure.json`, the answer and skeptic check for `engine-adjudication`, the `handwritten-oracle` results, and both conclusions of `causal-rule-cost`.

**Counts re-run that matched the document:**

| Claim | Result |
|---|---|
| Engine size | 31,648 lines in 87 files |
| `host.borrow` sites | 497 (210 + 287) |
| `unreachable!(` | 85 |
| `let Output::` | 30 |
| Pointer-cast keys | 58 |
| `impl Session` blocks | 37 |
| `E_SCHEDULER_UNSUPPORTED` exits | 15, at exactly the 15 cited lines |
| Distinct `E_*` codes | 48 |
| Files over 1,000 lines | 7 |
| `Operation` / `Source` / `Output` variants | 14 / 12 / 11 |
| Test files and tests | 58 files, 489 tests |
| Support-driven split | 40 files with 366 tests; 18 files with 123 tests, and the 18 match the four kinds in section 3.3 |
| Carried lines in section 2.8 | 1,193 + 1,523 + 242 + 105 + 1,038 + 1,110 + 662 = 5,873 |
| Parity harness; projection files | 1,796 lines; 955 lines |

Counts within script tolerance: files with `use super::*` (73 by my regex, 70 stated); `GuardProofs` accesses (257 in 25 files, 260 in 26 stated); identifiers containing `retained` (188, 186 stated).

## Problem, requirement provenance, and scope

**Requested outcome.** One document with the exact failures, a design that addresses them, the way the old engine and tests are reused as tests, and a phased plan. No code. Authority: operator messages of 14 and 15 November, quoted in the review brief. Markdown is authorised by message 2. Section 0 states deliverables, may-change components and reference-only dependencies, which satisfies the repository rule in `AGENTS.md`.

**Observed problem.** It is real and reproduced. Three wrong answers (16 of 26 probe tests fail at `c9255ad`) and the structural counts in section 1.2 hold, with the citation drift in P3-1.

**Necessity of the rebuild route.** The cited adjudication and its skeptic both reach "rebuild on the lifted kernel", at about 60:40 over deep repair and with low confidence in every size figure. The document reports that odds-and-fallback structure faithfully: a comparison probe (step 3.7), a go/no-go gate, and the fallback in section 5. I found no unsupported prerequisite in the choice of route. Localised repair was considered and kept as the fallback.

**Scope-changing items.**
- New crates: accepted by the owner as DR-4. As drawn they contain a dependency cycle (P2-4).
- `native/values`: kept reference-only under DR-6. Correct.
- `native/parser` and the Python tests: declared reference-only, but step 5.2 and the removal of `RouteAudit` break `native/parser` at compile time (P2-5). This is the one concrete conflict between the plan and its own authorised boundary.

**Deferred items respected.** I report nothing against the outcomes of DR-1 to DR-9 or against the 100%-over stop rule. Findings that touch a DR concern how the document describes or applies it: DR-2's "as today" in P2-1, DR-4's buildability in P2-4, and the stop rule's application in P3-5.

**Evidence gaps.**
- No run was possible. Where I say the document's model "gives" an outcome, that is a derivation from the definitions in section 2.5.
- The pack-shape program in P2-1 part (e) is constructed from the zip design text, not from a pinned test.
- Whether `c9255ad` enforces the non-alias body barrier on the scheduler route was not established (P3-6).

## 1. Findings

### [P2-1] The dependence model in section 2.5 is coarser than the rule it must preserve, and gives "soft" where pinned tests require "hard"

**Location.** Section 2.5 (definitions of atom and dep, `join`, `project`); section 2.4 (`Known { value, dep }`); DR-2 ("Element ranges, as today"); section 2.8 (`recipe_sets.rs` "renamed", `matching.rs` "evidence recorder detached"); step 1.2.

**Violated invariant.** Section 0 keeps D-9 to D-29 and the causal contract in force. Those rules place dependence on the decisive property of an input, not on the input as a whole:
- Contract section 9: "only the input property that decided the operation supplies dependence".
- Contract section 2 names six facets: value, kind, type, validity, shape, member.
- The zip design, line 33: "Recipes describe only the Shape facet; element values, element type evidence and caller token decorations cannot substitute for shape causes."
- The cited review states the same thing in `causal-rule-cost`: causes are "stored input-relative (Recipe over InputPath x Facet)".

The code agrees at `c9255ad`. `recipe_sets.rs:17-20` defines `Atom { path, facet }`. `guard_projection.rs` defines `InputPath` with `Root`, `Binding`, `Element`, `Slice`, `Argument`, `Family`, `Target`, `Reference` and `Surface`. `matching.rs` records `(InputPath, Facet)` at about fifteen sites.

The document instead defines an atom as "one of its formals, with an element range when the formal is a pack", gives a value one flat dep, and combines deps only by union. DR-2 calls this "as today". It is not what the code does today.

**Reproduction.** Each case passes at `c9255ad`. In each, the four operations as written classify the failure as soft, so the specialization is rejected and the primary is selected.

- **(a) Type facet.** `tests/g6au_admission.rs:113-127`:

  ```
  module Uses[value N:Types.Small] {}
  specialize[value N:Integer] module Choose[N] requires supports(Uses[N]) {...}
  ```

  Queried as `Choose[5].R`. Pinned: hard `E_CONSTRAINT`. The document's model: the admission failure has cause `AnyOf{N}` in `Uses`; projection replaces it with the dep of the written argument `N`, which is `{N}` of `Choose`; the caller owns it; soft. The pinned result needs the type of `N` (fixed by the declaration) separated from its value (supplied by the caller).

- **(b) Member facet and argument path.** `tests/g6au_admission.rs:62-87`, argument `Holder[M]` into `Need[module M:Required.Surface]`. Pinned: hard `E_CONSTRAINT`, because `Holder`'s member `T` does not depend on `M`. Model: `dep(Holder[M]) = {M}` by `join`; soft.

- **(c) The D-9 list.** `tests/probe_sources.rs:217-308`, 20 programs, every one pinned to hard `E_TEMPLATE_REQUIREMENT`. Under flat union deps, these come out soft:
  - `Need[Container[M, Missing]]`, with `X.Key` and with `X.Absent` (lines 231–238);
  - `Need[[0, M.N]]` with `Items[0] > 0` (271–274);
  - the four `Selected[...]` programs (275–290);
  - `Need[Holder[M]]` (291–294);
  - `Need[Selected[Types.Wrapped[Integer, M]]]` (295–298).

  In each, the failing property sits at a sub-path of the argument (argument index, head family, list element, selected member) that is written closed, while another part of the same argument mentions `M`.

- **(d) Decisive operand.** `tests/probe_sources.rs:333`: `requires evaluate(N > 0) and evaluate(false)` on `Positive[N]`, probed from `Choose[1]`. Pinned: hard. Line 239–242 of the D-9 list has the same shape: `supports(X.Key) and evaluate(N > 0)` with `Need[M, -1]`. The document's only combinator for values is `join`, "a value built from two inputs depends on both", which gives `{N}` or `{M}` and therefore soft. The document states no rule for Boolean operators, or for a guard whose result is a false value instead of a failure.

- **(e) Shape facet (constructed, not run).**

  ```
  module Outer[...As] { public alias Broken[...Cs] = Bag[Pair[As, Cs]...] }
  specialize[value V:Integer] module Pick[V] requires supports(Outer[V, V].Broken[1]) {...}
  ```

  Lengths 2 and 1 are both fixed by written argument lists. The model's entry `(2, dep(As))` projects to `(2, {V})`, so `L = 1` is "satisfiable" and the result is soft. The zip design requires shape causes only. `zip_failures/tests.rs:48` builds its facts from `shape_evidence`.

**Internal contradictions that follow.**
- Phase 2's exit requires "carried tests pass" for the matcher. The in-file tests at `matching.rs:947-1041` assert `Facet::Kind`, `Facet::Value`, `InputPath::Root` and `InputPath::Slice(_, 1, 3)`.
- `recipe_sets.rs` is carried as "renamed" while its `Atom` is the very type section 2.5 redefines.
- The W3 row in section 2.5 uses atoms `As` and `Bs`, which are formals of the enclosing `Outer` and `Inner`. They are not formals of the producer `Broken`, so the row contradicts the atom definition four paragraphs above it.
- `project` is defined on "the argument written there". It gives no answer for a defaulted formal (D-9 row at 227–230) or for an enclosing-instance binding (row at 267–270).

**Why step 1.2 does not catch this.** Step 1.2 is "a standalone kernel module with law tests and the ownership tables". A table fed with causes tests `classify`. The outcomes above are decided by how deps are derived during evaluation, which a standalone module does not do. The D-9 list is not in the Phase 3 slice set either. The first place the plan would see these failures is Phase 4, after the go/no-go gate. Section 2.5's sentence "Step 1.2 proves or refutes both before any engine code is written" is therefore not satisfiable as written.

**Impact.** This is the centre of the design. Built as specified, the engine silently selects a fallback in the class of programs that D-9, F1 and F3 were decided to keep hard. The cited skeptic counted that class as 16 of the 20 programs in this one test.

**Required correction.**
1. Define the atom as an input path with a facet, or show row by row that a coarser atom reproduces every pinned outcome.
2. State how a dep or cause is derived for: member access; admission (type and member facets); pack length; Boolean operators and false guard values (decisive operand, not union); defaults; enclosing-instance bindings.
3. Correct DR-2's description of "today".
4. Reconcile section 2.8 for `recipe_sets.rs` and `matching.rs` with the atom chosen.
5. Make step 1.2 an executable model that derives causes from programs, or add the D-9 list, the two `g6au_admission` tests and `probe_sources.rs:329-360` to the Phase 3 gate set.

**Closure test.** The revised document contains a table giving, for each of the 20 D-9 programs, the two `g6au_admission` tests and the four rows at `probe_sources.rs:331-338`, the derived cause and its classification, each equal to the pinned outcome. Step 1.2's exit names those rows.

### [P2-2] `Failure` carries one fault for a conjunction of conditions, so sibling faults are lost

**Location.** Section 2.4 (`struct Failure { fault: Fault, cause: Cause }`, `permits_rejection()` on `FaultKind`); section 2.5 (`and(cause, cause)`; "Nothing is discarded"; "A condition implied by another is dropped on construction").

**Violated invariant.** Today each mandatory failed operation keeps its own diagnostic and cause (`CheckRecipe { diagnostic, cause }`, `zip_failures.rs:37-41`). Two rules depend on that:
- **Classification is per check.** `zip_failures.rs:225-228`: if any check's code does not permit rejection, the whole failure is closed.
- **The reported diagnostic is caller-relative.** `zip_failures/required.rs:138-162`: "At an owning boundary select the first hard diagnostic".

**Reproduction.**
- `zip_failures/tests.rs:335-348`. A soft-capable `E_PACK_LENGTH_MISMATCH` joined with a fixed `E_MEMBER` must be hard, and `failure_for_caller(...).diagnostic.code` must be `E_MEMBER`.
- `tests/scheduler_review_regressions.rs:207-257`. In all six argument orders, the error must be `E_MEMBER` at the line and column of `Empty.Missing`. That is the hard sibling, wherever it stands in the list.
- `tests/scheduler_review_regressions.rs:450-488`, receiver `"1"`. The error must be `E_CONSTANT_OPERAND_TYPE` (the independent receiver failure), not the `E_PACK_LENGTH_MISMATCH` raised first.

With one `fault` per `Failure`, the model keeps the first failure's kind and anchor. It then reports the wrong code or position whenever the first failure is the soft one. It also consults only that one kind for `permits_rejection()`, so a never-soft sibling such as `E_CONSTANT_UNSUPPORTED` with an owned dep would be rejected softly. DR-8 makes code and position part of the contract.

**Impact.** Wrong diagnostics and wrong classification on mandatory-sibling failures. This is the defect family that W3 and the phase-two NO-GO belong to.

**Required correction.** Attach a fault to each condition. Classify with `permits_rejection()` per condition. State the reporting rule: the first condition in authored order that the classifying boundary cannot satisfy. State which diagnostic the W3 row yields in each argument order.

**Closure test.** The three tests above are derived in the document with the pinned code and position. The type in section 2.4 can represent them.

### [P2-3] `CandidateOutcome::Hard(Fault)` drops the cause, and `owned` is never defined

**Location.** Section 2.4 (`Hard(Fault)`; "Only `Candidate` turns a `Failure` into `Rejected` or `Hard`"); section 2.5 (`classify(cause, owned)`).

**Violated invariant.** One failure is classified at more than one boundary, and it can be hard at the inner one and soft at the outer one. The permission set of a candidate is its own actual inputs, not bindings inherited from an enclosing instance. This is stated at `guard_projection.rs:33-36` and applied at `retained_candidate.rs:359`.

**Reproduction.** `tests/scheduler_aliases.rs:144-182`, `enclosing_bindings_respect_each_candidates_rejection_permission`:

```
module Outer[module M] {
    public module Pick[value N:Integer] {public alias Result=0}
    specialize[value N:Integer] module Pick[N] requires evaluate(M.Key=="key") {public alias Result=1}
    public alias Result=Pick[1].Result
}
specialize[module M] module Use[M] requires supports(Outer[M].Result) {...}
```

Pinned outcomes: `Outer[TypeKey].Result` is a hard `E_CONSTANT_RUNTIME`, and `Use[TypeKey].Result` is `Text` (soft). `Pick`'s candidate does not own `M`, so it is hard there. `Use`'s candidate does own `M`, so the same failure rejects it.

In the document's types, `Candidate{Pick[1]}` yields `Hard(Fault)` with no cause. Nothing is left for `Use`'s candidate to project and classify. The only available reading is "fixed", which makes the probe hard and contradicts the pinned `Text`. The claim "A shared failure is neither soft nor hard" is contradicted by the document's own outcome type.

**Impact.** Wrong answers for every probe that looks through a nested selection whose guard reads an enclosing binding.

**Required correction.** `Hard` must keep the `Failure`, cause included. Define `owned` for each classifying boundary: the candidate's own actual inputs, excluding inherited lexical bindings and defaults. State how a failed `Selection` re-enters as a `Failure` for outer consumers. That includes the cause of an exhaustion failure built from several candidate rejections, for which the algebra has no disjunction.

**Closure test.** The test above is derived in the document at both boundaries.

### [P2-4] The crate split in section 2.2 contains a dependency cycle

**Location.** Section 2.2 (table and "Direction: `syntax` ← `values` ← `decl` ← `kernel` ← `engine` ← `resolver`"); steps 2.1 and 2.2; DR-4.

**Violated invariant.** Principle 6: "Dependencies point one way, and the compiler enforces it." Cargo rejects cyclic package dependencies.

**Evidence at `c9255ad`.**
- `garns_decl` is `declarations/` "moved unchanged". It imports `crate::intern` in seven files (`collect.rs:14`, `files.rs:25`, `link.rs:164`, `mod.rs:31`, `model.rs:18`, `packs.rs:33`, `parity.rs:12`, and `specializations.rs:13`) and `crate::stack` in `link.rs:20,47` and `parity.rs:32`.
- Section 2.2 puts "Interner, stack guard" in `garns_kernel`.
- The kernel's carried files import `crate::declarations::model::{Id, SymbolId}`: `model.rs:4`, `matching.rs:11`, `binding.rs:4`, `binder.rs:5`.

So `decl` needs `kernel` and `kernel` needs `decl`. The stated direction is violated under either reading of the arrows.

`cst.rs` (167 lines) is assigned to no crate. It is imported by six `declarations` files, by `cycle_projection.rs`, and by `tests/support/mod.rs:1`.

**Impact.** Steps 2.1 and 2.2 cannot both compile as described. The owner accepted DR-4 "as proposed" on a layout that cannot be built.

**Required correction.** Place `intern.rs`, `stack.rs` and `cst.rs` at or below `garns_decl`, in `garns_decl` or in a small base crate. Restate the direction line. Say whether the oracle crate carries its own copy of `declarations/` and `cst.rs`. Its engine source uses `crate::declarations::...` and is "never edited".

**Closure test.** The revised table assigns every file of `native/resolver/src` outside `resolved_graph/` to exactly one crate, and the listed imports are acyclic.

### [P2-5] Cutover removes items that the reference-only `native/parser` compiles against

**Location.** Section 0 ("Reference-only: ... `native/parser` ... the Python frontend and its tests"); S13 ("`RouteAudit` never written"); section 2.7; steps 5.2 and 5.4.

**Violated invariant.** The plan's own boundary, and the operator rule that changes outside the stated boundary need separate authorisation.

**Evidence.**
- Step 5.2 deletes "the prototype". `native/parser/src/prototype.rs:13` has `use garns_resolver::prototype::{resolve, Outcome, Term};`. `native/parser/src/lib.rs:3,185-187` registers `ResolvedPrototype`, `prototype_resolve` and `core_dump`. `prototype.rs:198` also calls `garns_resolver::declarations::core_dump`, a path that step 2.1 moves.
- `RouteAudit` is defined in `templates/resolve.rs:19-26`, which step 5.2 deletes. It is used by `resolved_graph/mod.rs:27,151,252` (public `ResolvedGraph::route_audit()`), `resolved_graph/build.rs:224,267`, `resolved_graph/import.rs:620` and `native/parser/src/resolved_graph.rs:525-531`.
- The Python test `tests/test_resolved_graph_native.py:161,230-240` reads `route_audit()["scheduler"]`.
- S13's "never written" is false for one field: `source_task.rs:327-331` increments `route_audit.scheduler`. The adjudication said only that `root` and `in_task` are never written.

**Impact.** After step 5.2, `native/parser` does not compile. Step 5.4 ("Python wheel builds") then fails unless a reference-only crate is edited.

**Required correction.** Either keep `prototype.rs`, `RouteAudit`, and the `stack` and `declarations` paths on the product crate and say so in section 2.7, or list the exact `native/parser` edits as may-change and ask for authorisation. Correct S13.

**Closure test.** Section 2.7 or section 0 accounts for every `garns_resolver::` path imported by `native/parser/src/*.rs`.

### [P3-1] Several line citations are working-tree numbers, not `c9255ad`; one quotation is not verbatim

**Location.** Header ("All line references below are to the lane commit `c9255ad`"); W1, W3, S5, S6.

**Evidence.**
- **W3 callers.** `source_uses/application.rs:1066-1070` is the argument list of `auto_apply`. `source_binding.rs:1071-1082` is a constraint-kind match. `scalar.rs:604-609` is an in-file test. The real callers of `retain_required_failure` at `c9255ad` are `application.rs:960`, `source_binding.rs:1059`, `scalar.rs:530`, `description.rs:350`, `recovery.rs:106`, `index_uses.rs:67` and `retained_value_eval.rs:490`. The cited numbers match the lane working tree (`:1070`, `:1082`, `:608`).
- **S5.** `source_uses.rs:861-883` is past the end of an 838-line file. `source_binding.rs:838-849` iterates inputs and classifies nothing.
- **W1.** "the test at `:737`" is a parameter line. The test is at `:714-720`.
- **S6.** The zip design's sentence is "a general new Boolean proof algebra is not adopted by this proposal" (line 15). The document quotes it without "new" and without "by this proposal".
- **S10 and section 2.3.** "45 `depth` parameters" is the adjudication's count for the 61 query-layer functions. The engine has 107 occurrences of `depth: usize`, and `Store::frame(depth)` is also charged in synchronous recursion (231 `depth + 1` sites).

**Consequence.** The operator asked for the failures "exactly". Step 0.6 files these as the baseline. An auditor opening the cited lines finds unrelated code. The underlying claims hold at the corrected lines.

**Remedy and closure.** Re-derive every citation in section 1 from the export. Closure: each cited range, opened at `c9255ad`, shows the claimed construct.

### [P3-2] Section 2.7's "the graph publisher and the tests do not change" contradicts sections 1.4, 3.3 and 5.3, and the surface list is incomplete

**Evidence.** Section 1.4 says 51 of 58 test files touch internals. Section 3.3 drops prototype, parity and evidence-model tests. Step 5.3 rewrites work-count assertions. Section 0 lists `native/resolver/tests` as may-change.

Uses outside `templates/` that are not in the list:
- `Session::constant_value`, used in the graph build;
- `store.counters`, used by `application.rs` in-file tests at lines 403, 419 and 477, while section 2.8 removes counters;
- `store.max_depth`, at `resolved_graph/build/application.rs:84,376`;
- `session.core`, 85 uses.

Tests also call `satisfies`, `route_selections`, `root_creation` and `verify_deferred_composition` directly.

**Consequence.** Step 5.1 is sized at 300 lines on a surface that is larger than stated.

**Remedy and closure.** Enumerate the surface from the code and replace the sentence with what does change. Closure: every `session.*` and `store.*` member used by `application.rs` and `resolved_graph/**` appears in section 2.7.

### [P3-3] The structure lint rejects the files carried "as code", so Phase 2's "lint clean" exit is not satisfiable as written

**Evidence.** Section 3.5 rejects "a file over 800 lines, a function over 120, and the words `retained`, `legacy`, `parity`, `v2`", "from the first commit".
- `packs.rs` is 1,030 lines with change "none". `model.rs` is 1,038 and `matching.rs` 1,110.
- `matching.rs::match_at` is about 209 lines. `execution/tests.rs::fixture` is about 126.
- `execution.rs:1` begins "Retained, local futures".
- `declarations/parity.rs` is "moved unchanged".
- The lint's scope is not stated. From the first commit the product crate still holds `templates/` (186 identifiers with `retained`), and the oracle is never edited.

**Consequence.** Step 0.5 and the Phase 2 exit cannot both hold with the changes listed in section 2.8.

**Remedy and closure.** State the lint's scope by crate. Either exempt carried files by name or list the splits as changes. Closure: every file in section 2.8 passes the stated lint with the stated change.

### [P3-4] The carry figures in section 2.8 double-count 2,810 lines and do not sum to the engine

**Evidence.** "About 17,000 lines ... ported by reading ... set b". The skeptic itemised set (b) at 17,267 lines including `model.rs`, `matching.rs`, `binding.rs` and `binder.rs` (2,810). The document already carries those "as code". 5,873 + 17,000 + (10,000 to 13,000) is 32,900 to 35,900, against 31,648. The skeptic's corrected "not carried" figure is about 9,950, with about 1,360 lines assigned to no set. The document's upper bound of 13,000 is the uncorrected figure.

**Consequence.** The port is overstated by about 2,800 lines. Phase 3 and Phase 4 step targets sum to 7,000 lines against a 13,000 ceiling. The gap is not explained.

**Remedy and closure.** Restate as about 14,500 ported and about 10,000 not carried, and place the unassigned 1,360. Closure: the three figures sum to 31,648.

### [P3-5] Phase exits state hard size limits that the accepted stop rule in section 3.5 says are only targets

**Evidence.** Section 3.5: "The ceilings are targets. Work stops and reports only when a crate is more than 100% over". Against that:
- Phase 2 exit: "kernel within 6,000 lines";
- Phase 4 exit: "engine within 13,000 lines";
- Phase 3 gate: "at most 3,500 new engine lines".

The kernel starts at 5,873 carried lines, plus 450 for step 1.2 and 250 for step 2.3, before any removal.

**Consequence.** Whether 6,001 kernel lines fails Phase 2 is undecidable from the text.

**Remedy and closure.** Phrase each exit as "reported against" the ceiling, or state which thresholds are gates. Closure: one rule governs every size threshold.

### [P3-6] The body barrier has no operation in the algebra, and the only test that names it is dropped

**Evidence.** Contract section 2 defines the body barrier. `ExpressionValues-DRAFT.md:266-267, 278-279` says dependence "does not propagate failure permission through the non-alias body barrier". D-25's disposition is "Ordinary non-alias body barriers remain intact".

Section 2.5 lists four operations and none closes a cause. Section 2.5 also removes the token table, which is what implements the barrier (`uses.rs:939-970`). The only test naming the rule is `tests/substitution.rs:118-160`. Section 3.3 drops "the parts that pin the removed evidence model" of that file.

I did not establish whether the scheduler route at `c9255ad` enforces the barrier. `Substitution::body` has no production caller there.

**Consequence.** A rule the plan promises to keep has no mechanism and no case.

**Remedy and closure.** Add the barrier as a named rule: where a cause is closed, and for which definition kinds. Give it a rule-index entry and a case. Closure: closure case 6 of `ExpressionValues-DRAFT.md` is derived in the document.

### [P3-7] `on_cycle` receives only the member keys, and the departure from the cited sketch is not stated

**Evidence.**
- Cycle diagnostics are entry-specific and pinned. `tests/g6au_retained_concept_resources.rs:88-150` expects `E_CONCEPT_CYCLE` at (3,60) for entry `C` and `E_ALIAS_CYCLE` at (1,40) for entry `M`, in both orders within one session: "must not publish one globally reusable code".
- Today this is achieved by a per-application projection over the cycle's call edges (`cycle_projection.rs:92-201`, using `job.call_targets`), with contextual results marked non-reusable (`retained_selection.rs:563,574`).
- Retirement is selective: only `Guard`, `Call` and source keys are cut (`cycle_projection.rs:39-61`; `execution.rs:483-495`).
- The adjudication's sketch had `on_cycle -> Volatile<Outcome>` and `Abort::Cycle`. The document changes both without comment.

A memoised per-member outcome can reproduce the pinned results only if each member computes its own entry projection. That needs the cycle's edges in authored order. `members: &[AnyKey]` and a `Db` with "no other tables" do not supply them. The runtime change list ("three things") omits this.

**Consequence.** The trait and runtime are fixed in Phase 2 and step 3.1. The cycle rule arrives in step 4.9.

**Remedy and closure.** State the rule: per-member entry projection; whether families may decline retirement. Add the edge data to the runtime changes. Closure: the test above is derived in the document.

### [P3-8] The change lists in section 2.8 omit what the carried files need

**Evidence.**
- Kernel files build failures from code strings: `binding.rs` (15 sites), `binder.rs:60,103`, `model.rs:509-523` and `:1028`. `matching.rs:379` calls `rules::family_signature_non_match(error.code)`. Section 2.4 says the code string "exists only in the renderer", and the lint bans code comparison. `FaultKind` therefore has to exist in or below the kernel in Phase 2, but faults are introduced in step 3.1 and placed in the engine row of section 2.2.
- `matching.rs:8-9` and `recipe_sets.rs:4` import `InputPath` and `Facet` from `guard_projection.rs` and `guard_proofs.rs`, which are not carried.
- DR-6 keeps the 562-line `retained_value_operator.rs` shim. It appears in neither table of section 2.8.

**Consequence.** Steps 2.5 and 2.6 ("300 edited", "150 edited", "No behaviour change") are understated and depend on a type scheduled for a later phase.

**Remedy and closure.** Place `FaultKind` in the kernel and add these edits and the shim to section 2.8. Closure: each carried file's imports resolve within the crate table.

### [P3-9] Two of the three open gaps in section 1.3 have no decision and no step

**Evidence.** "Requirement clauses are compared by token text ... undecided" and "One named-concept boundary difference and 20 concept cases have no ruling". DR-9 and step 1.4 cover only the 15 exits. No DR row and no step names the other two.

**Consequence.** Steps 4.3 and 4.5 would port both as oracle behaviour by default.

**Remedy and closure.** Add decision rows, or assign both to step 1.5 with an owner ruling before Phase 4. Closure: each bullet of section 1.3 cites a DR or a step.

### [P3-10] The case format in section 3.2 has no depth limit

**Evidence.** A case is "a GARNS source, a list of queries, an expected `Observed` for each, a rule id and a status", and the interface is `Resolver::run(program, query)`. `program_with_depth` is used 26 times in 8 support-driven files, with limits from small values to 32,768.

**Consequence.** Limit cases cannot be reproduced, so Phase 0's "100% of captured cases" cannot be met for them. Separately, with a session-lifetime memo and a path-dependent `Abort`, a case near the limit can differ between "one session per query" and warm runs. The claim that order independence is "a property of every case" needs an exception or a rule for such cases.

**Remedy and closure.** Add `max_depth` to the case, and state how limit cases are treated under the three orders. Closure: the capture of `scheduler_growth.rs` and the `*_resources.rs` files is reproducible from case files alone.

## 2. Invariant analysis

**Attacks that failed (the document held).**
- **Zip rule.** The "some length L" rule is equivalent to the pairwise rule pinned in `zip_failures/tests.rs:114-157` (seven length triples by eight masks) and to `mask & 4 != 0 || mask & 3 == 3` at line 89. Derived by hand, it also gives the pinned result for:
  - `unrelated_pack_cannot_soften_a_fixed_zip_contradiction` (hard);
  - `genuinely_dependent_zip_mismatch_remains_a_rejection` (soft);
  - `alias_zip_witness_must_survive_different_caller_input_ownership` (hard);
  - `shared_zip_failure_keeps_fixed_contradictions_across_query_orders` (A and B hard, C soft).

  This holds when each entry's dep is its shape dep; see P2-1 part (e).
- **D-29 and its extension.** `Use["x"]` with `supports(Sum[K, 1])` comes out soft, as do the nested-constructor paths.
- **D-9 rows needing only closed arguments, element ranges or alias projection.** The rows at lines 219–226, 243–266 come out hard.
- **Ordered requirement phases.** `requires all ... requires ...` at `probe_sources.rs:352` comes out soft, provided the phases are sequential.
- **Depth and memo purity.** A memoised `Ok` never depends on depth, because a limit is an unmemoised `Abort`. This is coherent with the existing cross-run memo, which also bypasses the budget (`source_task.rs:339-348`).
- **Memoised cycle outcomes.** I could not derive a contradiction with the two mixed-cycle tests once each member takes its own entry projection (P3-7 is the missing interface, not a refutation). `concept_guard_cycles_do_not_mask_earlier_candidate_errors` is satisfied by ordinary dependents, because `Pick` is outside the cycle.
- **`published_application` as a memo read.** It is a plain map read today (`resolve.rs:172-174`).
- **Counts.** 58 files, 489 tests, 40 and 18, 366 and 123, 15 exits, 48 codes, 5,873 carried lines and 31,648 total were all reproduced.
- **W1 and W2 mechanisms.** Confirmed at `source_binding.rs:227-246, 261-276, 710-720` and `admission.rs:35-52`.
- **Fidelity to the review.** Verdict, 60:40 odds, size ranges, the 16-of-26 probe result and the DR-7 caveat on W3 are reported faithfully. The exceptions are in P2-1 (granularity of the rule), P2-5 (`RouteAudit`) and P3-4 (set totals).

**Attacks that succeeded.** P2-1 to P2-5 and P3-1 to P3-10.

**Query-family mapping (section 2.6).** Every `Operation` and `Output` variant has a plausible home. Among `Source` variants, `Registration` and `PatternArguments` have no named family. The `effects` bit of `Key` and the `bool` of `Operation::Member` have no named field; `mode` is undefined. The document defers the final list to step 1.3, so I record these as inputs to that step and not as findings.

## 3. Risks and next action

**Residual risks below the finding bar.**
- **Depth cost.** Today's rule is relative to the parent: a reference costs one only when its site differs from the parent's (`source_task.rs:230-248`). A per-family `const COST` cannot express that. Which programs reach a limit may change, beyond the reporting change DR-3 covers.
- **Synchronous recursion.** `Store::frame(depth)` also guards synchronous walks. Projection and classification over deep causes need an iterative form or their own guard.
- **Effects.** `Key.effects` keeps creation out of probes. With one memo and interned instances, the document does not say how a probe is prevented from making a creation visible to `creation_sites`.
- **Oracle comparison.** No canonical term rendering exists yet. `Observed::Term(String)` depends on one for both engines.
- **Step sizes.** If the engine lands near the skeptic's 9,000 to 11,000 production lines, Phase 4's ten steps average about twice the aspirational 500-line step size.

**Next action.** Revise the document for P2-1 to P2-5, with P2-1's derivation table as the first item, since it decides whether the proposed algebra survives. Then re-review the amended sections 2.2, 2.4, 2.5, 2.7 and 2.8, and steps 1.2 and 5.2, against the closure tests above.
