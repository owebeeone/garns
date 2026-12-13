# Canonical zip-failure constraints — SAFETY-AXIS REVIEW

**Review object:** `garns/dev-docs/Resolver-ZipFailure-Design.md`, DRAFT at GARNS `440f704ae90c1d085a0f0dcb087783811f5eed6b`, 3 November 2026. Design only; implementation remains stopped.

**Baseline:** Workspace root `b4d5fffdc352b803dd8097fe9ad8f2505e606868`; GARNS `440f704ae90c1d085a0f0dcb087783811f5eed6b`; reference-only Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`. Design read from the checkout and verified with `git show 440f704a:dev-docs/Resolver-ZipFailure-Design.md`; supporting sources read from the checkout.

**Date:** 3 November 2026

**Axis:** Safety: structured-cause loss, premature classification, caller contamination, pending/resource paths, sharing, lifecycle and authorized scope. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — zero P0, P1, P2 or P3 findings. This verdict accepts the design’s safety contract only; it does not close the implementation finding or authorize source changes.

---

## 0. Evidence base

Inspection only: no writes, builds, test runs or Git mutations.

Read:

- Root `AGENTS.md`, `AGENTS_GWZ.md`, `garns/AGENTS.md` and `/Users/owebeeone/.claude/skills/review-loop/SKILL.md`.
- Complete design, lines 1–140, including retained facts, transport inventory, classification, lifecycle, migration and acceptance requirements.
- `RustResolver-CausalContract.md` §§1–2 and §§9–10: actual dependence, authoritative facets, pending decisions, transparent aliases, retained execution, publication and growth obligations.
- `RustResolver-CausalContract-Cells.md` T-L018/T-L020, with their approved-amendment precedence.
- `RustResolver-DecisionRequests.md`: original D-17/D-24/D-25 entries and qualified dispositions at lines 271, 278–279.
- Complete final phase-two `ReviewCode-4`, `ReviewState-4` and `ReviewVerdict` documents. These are prior-object evidence; no current-round peer report was consulted.
- `native/resolver/src/templates/expansion_uses.rs:21–206`: current normalization, concrete fact collection and selected-witness loss.
- `templates/resolve.rs:410–522`: lexical pack identity, unknown-pack handling, stable ordering and length checking.
- `templates/retained_selection/source_alias.rs:13–17,40–197,212–275`: canonical failure storage and nested projection.
- `templates/guard_projection.rs:31–59,83–176`; `retained_value_frames.rs:21–49`: ownerless canonical frames, per-input markers and permission ownership.
- `templates/guard_proofs.rs:12–72`; `retained_support_composition.rs:50–145`: typed Shape projection and existing shared composition.
- `templates/retained_selection/source_uses.rs:615–670`; `source_uses/scalar.rs:11–32`: fresh probe decoration and current token-based classification.
- `source_uses/application.rs:770–960`: known-pack checking, pending forwarding and mandatory sibling recovery.
- `native/resolver/tests/scheduler_review_regressions.rs:257–350`: independent alias controls, genuine dependence and the preserved ownership counterexample.

`git diff --stat 18d714c 440f704a` showed only the new 140-line design document. No source or test change forms part of this object.

All three HEADs matched the exact tuple at the beginning and end. Final root/Taut status was clean; GARNS contained only the two authorized untracked review prompts. The tuple did not move.

## Problem, requirement provenance, and scope

The authorized outcome is a reviewed repair design after the previous implementation’s architectural stop. The operator proposed retaining lengths and input-relative shape proofs, then authorized review of that design. This does not authorize another implementation correction.

The observed defect is concrete: for lengths `(1,1,2)`, retaining only the `As/Cs` mismatch lets a caller owning `As` reject the candidate despite the independent `Bs/Cs` contradiction. The committed regression and prior final reports establish that problem. Its required hard disposition follows independently from causal-contract §1, T-L018/T-L020 and qualified D-25.

The design addresses the missing information directly. Retaining each participating length with its own Shape recipe allows classification after caller projection. A different permanently selected pair or a union cannot preserve every caller’s classification. Caller-sensitive producer keys, body reruns and universally hard alias failures conflict with existing sharing, authoritative-execution or dependent-rejection requirements.

The existing planner already exposes the concrete facts needed for this localized remedy (`resolve.rs:431–498`; `expansion_uses.rs:105–206`). Existing recipe/composition structures provide a supported route for shared views. No dependency or infrastructure change is established as necessary, and none is required by the proposal.

Editable components for this task are GARNS developer documents and GWZ-managed checkpoint metadata. Rust source/tests, Taut, parser, grammar, dependencies, application migration, push and release remain reference-only. The design preserves that boundary explicitly at lines 3, 9 and 140.

No unsupported prerequisite or unauthorized component expansion was found. No optional external shortcoming is promoted into a blocker.

## 2. Invariant analysis

- **Fixed contradictions survive caller changes.** Lines 31–35 require every participating concrete fact, rather than a selected pair. For `(1,1,2)`, ownership of `As` alone leaves fixed lengths `1` and `2`, therefore Hard. Ownership of `Cs` alone leaves equal fixed lengths, therefore permitted rejection. More generally, the scan returns Hard exactly when an unequal pair has neither endpoint eligible. This is the stated existing causal abstraction, not a new satisfiability semantics.

- **Repeated references do not erase distinct causes.** The existing planner deduplicates by lexical `SymbolId`, not interned pack contents (`resolve.rs:458–465`). Different formals containing the same semantic pack therefore remain separate facts with potentially different recipes. Repeated occurrences of one lexical formal read the same binding and Shape property. The design’s reference to existing planner identity is sufficient here.

- **Transparent nesting cannot reduce the payload prematurely.** Lines 41–64 require a typed cause across source answers, alias records, captured environments, adapters and retained records. Nested aliases compose shared views; diagnostic-only transport and silent conversion to ordinary evidence are expressly prohibited. An adapter without a permission basis must forward the cause.

- **Ownerless frames cannot cache false or Hard for future callers.** Lines 68–72 distinguish canonical abstraction from an unpermitted root. A producer-owned probe may close only when its semantic ownership is fixed independently of future consumers. A fresh globally applied probe token does not establish eligibility. This directly rejects the current dangerous shortcut visible in probe decoration and scalar token membership.

- **Successful supplied-interface behavior remains protected.** Line 70 preserves the distinction between failure during argument formation and failure in an already supplied interface. Lines 127–128 require lexical-support and genuine-dependence controls alongside hard-barrier controls. The proposal does not repair the counterexample by making all alias failures hard.

- **Unknown packs cannot fabricate facts or suppress established failures.** Line 35 retains existing partial-planner diagnosis and pending behavior. The current planner returns all known concrete packs alongside an unknown flag; its caller can check the known lengths before deferring. Thus a known contradiction remains classifiable without treating unknown packs as empty or forcing their elements.

- **Hard boundaries and independent siblings remain mandatory.** Lines 51, 87 and 118 retain ordinary hard-closing rules, D-25 transparency and sibling recovery. The integration inventory includes candidate/probe boundaries and intermediate carriers, preventing legacy evidence fields from remaining an alternative authority.

- **Abort and retry cannot poison canonical state.** Lines 87 and 112 require projection/resource errors to remain contextual and nonreusable, forbid partial decision publication, and keep canonical facts immutable. Any optional decision memo includes the complete projection mapping and permission basis; canonical-ID-only classification caching is forbidden.

- **Sharing and resource claims are bounded honestly.** Lines 106–110 require one retained fact array per failed operation and shared forwarding views. The document does not equate one scan with constant-time proof projection: it counts all traversal, view and classification work and preserves existing growth/time gates. Its arithmetic enumeration is explicitly limited to the abstract classifier.

- **Diagnostic observation remains separate from permission.** The origin and ordered facts remain attached to the operation. A selected pair may be used for presentation but cannot decide rejection. Existing codes, positions and graph output remain compatibility requirements.

These attacks exposed implementation obligations, but no concrete execution permitted by the design that violates its controlling safety invariants.

## 3. Risks and next action

The largest residual risks are implementation mistakes in permission projection, loss through a diagnostic-only adapter, contextual-error reuse and excessive repeated proof traversal. The design identifies these paths and makes their tests and measurements acceptance requirements; this review supplies no passing implementation evidence.

The single next action is to merge the two independent design verdicts on this exact revision. If both are GO, present the reviewed design to the operator and obtain or confirm implementation authority. The previous implementation remains NO-GO, with its enabled red regression preserved.
