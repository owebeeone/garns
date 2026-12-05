# Findings outside the backend admission increment

## Direct insertion is missed by reference coverage

Confirmed defect, discovered 28 October 2026. The concrete
`tests/backend_fixtures/atomic-writes.garns` schema inserts into both LeftRows and
RightRows inside a mutation. Semantic instantiation succeeds, but the selected
reference report emits E_REFERENCE_RELATION for both resources.

Evidence: `new_effect` resolves its target as type syntax. The coverage observer
in `frontend/references.py` filters expression observations to identifier/path/call
forms, so it does not record the actual write represented by that target. The
earlier identity-parameter mutation regression does not cover direct insertion.

Impact: mutation-only resources can receive false unused-relation diagnostics.
The previously generated public reports are review findings, not a certified count
of missing application behavior; direct-write cases need rechecking after repair.

Suggested improvement: observe confirmed mutation targets at the writable/effect
boundary, preserving selected instance and target membership. Add direct new,
upsert, ensure, update and delete regressions rather than adding fake reads to
schemas. Re-run public diagnostics after fixing it.

This does not block the backend contract or capability-admission tests: those
require semantically instantiated fixtures, not a claim that usage coverage has
no findings. The frontend repair is outside this backend increment and has not
been implemented here.
