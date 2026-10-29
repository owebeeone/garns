# Concepts Gate A: shared core and first adapters

Status: accepted within the scope and exact tuple recorded in
Concepts-GateA-Verdict.md. No claim of final concepts support or completion of
the implementation plan.

## Authority and scope

The operator authorized concepts implementation on main, useful parallel
implementation agents, and continuation through the remaining plan phases.
The accepted Concepts-DRAFT.md and Concepts-ImplementationPlan-DRAFT.md control
semantics and review gates; Concepts-IntegrationBaseline.md identifies the
accepted shared-template and target-naming dependencies.

This gate reviews BooleanValue, the shared value evaluator extension, explicit
condition mode dispatch, concept/guard grammar and positioned CST, and the first
concept/module adapters in both resolver representations. It checks the common
owners before expansion across all declaration kinds.

The complete language implementation remains subject to Gates B and C. In
particular, broad runtime callable probes, all-kind integration, graph exposure,
the complete minimum acceptance matrix and final language documentation are
remaining plan work. These are not claimed as delivered by this checkpoint.
Existing standalone candidate limitations remain recorded in the baseline note.
No backend, migration, naming-policy or identifier-alias implementation belongs
to this change. External dependencies remain reference-only.

## Shared owners

- `values/evaluator.py` owns recursive expression evaluation, Boolean logic,
  comparisons and short-circuiting. Its extension callback handles resolution
  constructs without evaluating supports operands first.
- `frontend/conditions.py` owns explicit-mode validation, local/family clause
  roles and shared condition dispatch.
- Existing template binding, pattern matching and ordering remain in
  `frontend/template_core.py`; representation adapters supply lookup, identity,
  probe boundaries and publication handling.
- Existing substitution contexts and expansion guards own rejection permissions,
  hard body barriers, rollback and cycle/budget handling.

## Required gate evidence

Before review dispatch, settle the source tuple and record focused tests in the
verdict. Reviewers receive the same committed object and independent Code/Surface
and State mandates. The Code reviewer checks the public syntax cold; both check
authority, necessity, common ownership, compatibility and concrete failure paths.
No broad implementation expansion proceeds before Gate A receives dual GO.

The implementation plan's acceptance matrix is a minimum for final delivery, not
a maximum and not replaced by aggregate test counts. Focused tests at this gate
must cover strict Boolean identity, explicit validity versus truth, short-circuit
suppression, named conditions, local versus family guards, guarded identical
patterns, selected false preservation, and bounded recursive concept expansion.
