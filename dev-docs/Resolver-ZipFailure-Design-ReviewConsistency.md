# Resolver-ZipFailure-Design — CONSISTENCY-AXIS REVIEW

**Review object:** `garns/dev-docs/Resolver-ZipFailure-Design.md`, DRAFT, at `440f704ae90c1d085a0f0dcb087783811f5eed6b`, 3 November 2026.  
**Baseline:** Workspace root `b4d5fffdc352b803dd8097fe9ad8f2505e606868`; GARNS `440f704ae90c1d085a0f0dcb087783811f5eed6b`; reference-only Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Sources read from the checkout, with committed scope checked using `git diff`.  
**Date:** 3 November 2026  
**Axis:** Consistency: internal coherence, agreement with controlling requirements, representation sufficiency and satisfiability of required evidence. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — no P0, P1, P2 or P3 findings. This verdict accepts the design only; it does not close the implementation finding or authorize source changes.

---

## 0. Evidence base

Inspection only. No files were written, no Git state was mutated, and no builds or tests were run.

Read:

- Root `AGENTS.md`, `AGENTS_GWZ.md`, `garns/AGENTS.md`, the review-loop skill and its canonical prompt/report template.
- All eight sections of `Resolver-ZipFailure-Design.md`, lines 1–140.
- `RustResolver-CausalContract.md`: principle, vocabulary, zip/pending rows, decision-record constraints, Stage 3 slices, qualified G6AU amendment and D-28 retained-execution amendment.
- `RustResolver-CausalContract-Cells.md`: T-L018/T-L020 and surrounding expansion cells, approved cell-amendment mapping and T-S21.
- `RustResolver-DecisionRequests.md`: qualified D-17, D-24 and D-25 decisions and their authority statement.
- Complete prior-object final reports `Resolver-Scheduler-Phase2-ReviewCode-4.md`, `Resolver-Scheduler-Phase2-ReviewState-4.md`, and merged `Resolver-Scheduler-Phase2-ReviewVerdict.md`. These establish the stopped implementation object; neither is a current peer report.

Principal source inspection, relative to `garns/`:

- `native/resolver/src/templates/expansion_uses.rs:21–207`: probe normalization, individual shape evidence, selected-pair storage and mismatch construction.
- `native/resolver/src/templates/resolve.rs:419–527`: lexical pack collection, deduplication by formal symbol, pending handling and concrete length comparison.
- `native/resolver/src/templates/reference_uses.rs:9–19`: current context and failure carrier.
- `native/resolver/src/templates/retained_selection/source_alias.rs:13–275`: canonical record, producer identity, failure storage, caller projection and recipe composition; also inspected argument/pack/environment projection.
- `native/resolver/src/templates/guard_proofs.rs:13–57,512–597`: distinct evidence/recipe references, facets, abstraction and instantiation.
- `native/resolver/src/templates/guard_projection.rs:157–175` and `retained_value_frames.rs:21–49`: canonical markers, permission ownership and ownerless frames.
- `native/resolver/src/templates/retained_support_composition.rs:14–160`: shared composition contexts and permission dependence.
- `native/resolver/src/templates/retained_support.rs:13–65,205–248,385–431`: support carriers, diagnostic reductions and rejection boundaries.
- `native/resolver/src/templates/retained_selection/source_uses/scalar.rs:11–32`: current ordinary rejection classifier.
- `native/resolver/src/templates/retained_selection/source_uses/application.rs:762–834,896–963`: partial expansion and mandatory sibling recovery.
- `native/resolver/tests/scheduler_review_regressions.rs:330–351`: preserved ownership counterexample.

`git diff 18d714c..440f704ae90c1d085a0f0dcb087783811f5eed6b --stat` reports only the new 140-line design document. The reviewed change contains no source/test modifications.

All three HEADs matched the specified tuple at both start and end. Final root status was clean; GARNS had only the two authorized untracked review prompts.

## Problem, requirement provenance, and scope

The requested outcome is a reviewed design for repairing canonical zip-failure causality after implementation stopped. The supplied operator authority explicitly permits reviewing the proposed retained-length/shape-proof design. It does not authorize further source remediation.

The observed problem is concrete: the canonical alias retains an As/Cs mismatch for lengths `(1,1,2)`. When only As is candidate-dependent, that witness permits rejection while the omitted fixed Bs/Cs contradiction requires a hard error. I independently retraced the committed fixture and the source path that loses the alternative contradiction. This conclusion rests on the accepted causal principle and qualified D-25, rather than merely the test assertion.

Localized alternatives were assessed. Replacing the selected pair cannot support every ownership assignment. Unioning all causes incorrectly permits rejection when either fixed contradiction survives. Token normalization cannot recover discarded facts. Adding caller permissions to canonical identity or rerunning the body conflicts with the required sharing model. Retaining per-operation lengths and separate shape causes addresses the demonstrated information loss without requiring a general Boolean proof language or scheduler replacement.

No dependency or infrastructure prerequisite is proposed. Existing planner output, typed evidence/recipe references and deferred composition provide a supported implementation route to investigate within GARNS. Performance remains an acceptance obligation, not a claimed result.

Authorized editable components are GARNS developer documents and GWZ-managed checkpoint metadata. Rust source/tests, Taut, parser, grammar, dependencies, phase-three application migration, push and release remain reference-only. The reviewed diff respects that boundary. No optional external shortcoming is promoted into a blocker, and no scope-authority gap blocks this design.

## 2. Invariant analysis

- **The retained facts are sufficient for the stated classifier.** With an already diagnosed mismatch, the all-unequal-pairs condition fails exactly when two noneligible facts have different lengths. The single fixed-length scan detects precisely that condition. For `(1,1,2)`, it keeps As-only and Bs-only callers hard while permitting Cs-only and As/Bs callers to reject. Equal and zero lengths do not invalidate the argument.

- **The design preserves operation and input identity.** Section 2 retains facts separately for each failed expansion and prohibits merging unrelated operations. Its “existing planner identity” corresponds to the current planner’s formal-symbol deduplication, rather than deduplicating distinct formals merely because their immutable pack contents happen to be equal.

- **Known failures and unknown inputs remain compatible with D-17.** The actual partial planner collects known packs separately from its unknown flag and checks concrete mismatches. Design lines 35 and 129 preserve that behavior: known contradictory facts can diagnose now, while unknown packs are neither fabricated as empty nor forced.

- **Canonical facts remain separate from caller permissions.** Lines 37, 68–72 and 110 exclude caller tokens and first-caller disposition from producer identity and canonical storage. The distinction between an ownerless canonical frame and an unpermitted root directly addresses the inspected `permission_owner=None` behavior.

- **Probe decoration cannot supply false eligibility.** Section 4 requires classification against the original semantic permission basis before extra successful-input decoration. It also preserves the argument-formation versus supplied-interface distinction and lexical-support controls. Thus the richer representation does not simply reproduce the previous normalization defect per fact.

- **Transport obligations cover the actual lossy seams.** The integration inventory includes `UseFailure`/use answers, alias records, support/candidate/requirement records, source-task answers and scalar/value/description adapters. Those obligations matter because current code reduces several failures to diagnostics or ordinary evidence. Lines 49–64 and 120 explicitly require typed local versus canonical references and an inventory before producers switch. The proposal does not claim these existing carriers already preserve structured failures.

- **D-25 and hard boundaries remain coherent.** Transparent member aliases forward constraints; explicit hard boundaries close them under existing rules. Root observation follows disposition. Producer-owned probes may classify only when their ownership is fixed independently of future consumers. This avoids both universal alias hardening and premature caller-specific Boolean caching.

- **Complexity claims are appropriately bounded.** O(k) retained fact references and O(k) fact checks do not claim constant-time proof projection. Section 5 explicitly counts projection, composition, traversal and view creation, while retaining the original growth limits. Lazy forwarding views avoid prescribing a fresh k-entry array at every alias boundary. Actual compliance remains unproved and is correctly deferred to implementation measurement.

- **The evidence plan is concrete and internally satisfiable.** Section 7 covers all eight eligibility masks, caller orders, warm reuse, one canonical body, permutations, repeated occurrences, partial known packs, ordinary/indexed consumers, nested aliases, hard barriers, resource retirement and healthy recovery. Its separate variation of input dimensions is consistent with the complexity caveat. The stated 55,608 abstract assignments is arithmetically consistent with mismatching length vectors over 2–6 packs and all eligibility masks; the document correctly limits that evidence to the Boolean rule.

- **No controlling semantic clause is silently superseded.** The design proposes a different internal failure representation while preserving causal eligibility, pending rules, authoritative execution, diagnostic boundaries and original growth gates. Historical cell descriptions of union evidence are implementation observations accompanied by the fixed-contradiction requirement, not authority to retain the demonstrated defect.

- **Design acceptance and implementation closure remain separate.** Lines 3, 9, 120 and 140 consistently leave implementation stopped and require subsequent implementation authority. The preserved red regression is therefore neither concealed nor falsely counted as closed.

## 3. Risks and next action

The central remaining implementation risks are loss of structured causes in diagnostic-only adapters, incorrect reconstruction of the permission basis, and projection costs exceeding existing gates. The design identifies these obligations and requires direct tests and measurement; inspection cannot establish their implementation closure.

The next action is to merge this independent verdict with the Safety verdict on the same committed design revision. This GO supplies no authority to resume source implementation, push or release.
