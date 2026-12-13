# Local proof remediation - 2 November 2026

## Scope and preserved checkpoint

The operator authorized committing/pushing the reviewed Magenta checkpoint,
pulling it into the Mac root workspace, and repairing the outstanding X-14,
X-15 and X-17 cases locally. The coordinated checkpoint is workspace `1f8bc4a`,
GARNS `029d8c0`. Both were pushed and pulled successfully. The operator subsequently
instructed committing these local repairs with independent review deferred as a
TODO. They are not part of the independently reviewed Magenta snapshot.

The operator approved 6x for exact-reporting cache image entries and cache hits
over 64 -> 256 inputs. Other measured end-to-end work retains 4.5x. This does not
approve the pre-existing 8x storage-primitive structural-work allowance or claim
a global complexity bound.

Editable: `native/resolver`, its tests, and these continuation/findings documents.
Grammar/parser, syntax/values, Python and external dependencies remain
reference-only. Production switchover and complete legacy retirement remain
outcome two. M4C-W1 remains stashed on Magenta; it was not applied.

## Reproduced defects and fixes

### X-14: a captured module must not expand its proof at every caller

The earlier positive generator passed a global `Test.TT` to each inner family.
Changing the outer callers to accept that same module as `G_i[module M]` and
probe `supports(F_i[M].Result)` exposed another quadratic boundary. At 64 -> 256,
materialized proof atoms were 4,224 -> 66,048 and recipe instantiations were
12,928 -> 199,168. This was a failing scheduler-only test, not an old-evaluator
comparison.

The existing member producer now has distinct value and support modes in its
operation, evaluation-owner and completed-result keys. A support member requests
the same child selection and member task, evaluates its body using the existing
source-probe producer, and composes canonical causes directly. It does not
instantiate a large intermediate evidence tree just to abstract it again.
No alternate binder, evaluator or scheduler was added.

Unseen lexical bindings also use the existing `fallback_argument` helper. This
retains virtual pack metadata and construction-backed certificates instead of
creating an unstructured argument that forces an otherwise closed region eager.
Explicit captured bindings still take precedence over fallback.

The final captured-module generator has zero semantic proof materializations,
192 -> 768 recipe instantiations, 576 -> 2,304 structural atoms and
20,418 -> 81,474 retained use records. Shared failing-child variants pass too.

### X-15: fixed parameters beside a pack must not force eager reporting

The exact mapper previously required a single-formal signature. A family such
as `Rec[value K:Integer,...Xs]`, recursively probing `Aux[K,0,T...]`, therefore
fell back to eager reporting despite its persistent pack storage. Its report
visited 8,698 -> 133,114 atoms at 64 -> 256 inputs.

The mapper now identifies the sole pack formal among fixed formals. Only direct
elements of that pack may use the shared image cache. Fixed-formal atoms and
their mixed ancestors remain context-specific and use the exact projection.
Multiple-pack signatures still decline this optimization rather than guessing.

Final fixed-parameter reporting measurements:

| Counter | 64 | 256 | Bound |
| --- | ---: | ---: | ---: |
| Actual mapped/visited atoms | 762 | 3,066 | 4.5x |
| Map steps (including formal scans) | 26,533 | 115,017 | 4.5x |
| Emitted report nodes | 6,849 | 28,413 | 4.5x |
| Cache image entries | 750 | 3,566 | operator-approved 6x |
| Cache hits | 557 | 2,797 | operator-approved 6x |

### X-17: production premises, exact causes and observation

The checkpoint's production structural certificates remain mandatory. The
extended mapper does not cache fixed-root evidence, permission booleans, mixed
ancestors, or unknown projections. The negative primitive now exercises both
pack-only and fixed-plus-pack signatures, compares with the exact composition
definition, varies root/fixed context and rejects shortened inputs.

Scheduler controls compare normalized, exact report witnesses with eager
verification enabled and disabled. Neither report may contain deferred
placeholders; report preparation must not add semantic tasks; a repeated report
must be identical within the same session. Snapshot-local node numbers and join
association are not promised identical across different evaluation histories;
the complete authored witness sets at every root are compared instead.

Member support/value cache isolation is tested using zero and false values:
both are present values. Missing members on dependent inputs reject softly;
independent body failures remain hard. A shared missing-member failure is
re-anchored at each support call site in both query orders and warm repeats.
Argument formation causes and transient caller dependence are retained together.

## Validation and limits

- Broad resolver regression: 437 passed, 0 failed, 5 existing ignores across
  47 result records. A subsequent equivalent cleanup made source-probe operands
  explicit; the final affected targets were rerun below rather than duplicating
  every broad test.
- Final affected debug targets: 66 library + 28 scheduler acceptance + 9 growth
  tests = 103 passed, 0 failed, 0 ignored.
- Final release growth: 9 passed, 0 failed, 0 ignored. All collected counters in
  the named evaluation shapes meet 4.5x; the two named report-cache counters use
  the approved 6x. Captured-module success/failure and fixed-parameter recursion
  supplement the original shapes.
- The ten original fixture source/expected pairs remain unchanged and active;
  their tests require empty root and nested legacy-route audits.
- Rust formatting/syntax and whitespace checks cover the changed files. No new
  conditional-compilation attributes or unbraced control-flow bodies were added.
- The earlier independent Magenta review covers its committed checkpoint, not
  these subsequent local edits. This local repair has tests and a source audit;
  no new independent review or final acceptance is claimed.

The named scheduler cases above are repaired. Do not promote that into full
production retirement, closure of ARCH rows, or a bound for arbitrary proof
transforms. Original legacy consumers remain migration debt, and unsupported
mixed report transforms can still use exact eager work. Global X-14/X-15/X-17
closure stays separate from this measured repair.

The existing four ignored semantic cases (known zip mismatch, two pending-index
checks, typed candidate keys), the ignored timing test, family-result/default
limits and unproved recursive formed-family forwarding are unchanged. They do
not become prerequisites for this narrower proof repair by being listed here.

## Separate follow-up observed during the check

A direct scalar alias body containing `supports(...)`, for example
`module Checked[value N] {public alias Result=supports(Need[N])}`, currently
declines with `E_SCHEDULER_UNSUPPORTED: causal scalar form supports_expr is not
migrated`. This is a confirmed remaining source-scalar limitation, not proof of
an error in the supported member-value cases. No new expected outcome was
weakened to accept that diagnostic, and no extra language form was implemented
as part of this repair. It does not block the named X-14/X-15 growth cases.

## Independent review — completed for the bounded repairs

The initial checkpoint was committed with review deferred at the operator's
request. The operator subsequently requested a separate agent review. That review
is now complete: the named X-14/X-15/X-17 repairs have no additional actionable
finding, and 14 independent focused checks pass. See
[RustResolver-Deferred-Review.md](RustResolver-Deferred-Review.md).

- [x] X-14: member support/value cache separation, canonical cause sharing,
  caller-specific diagnostics and captured-module success/failure growth.
- [x] X-15: fixed-formal context isolation, pack mapper eligibility and counted
  signature/projection/reporting work, using the approved two-counter 6x limit.
- [x] X-17: production certificates, exact witnesses across preparation histories,
  shortened-input rejection and hard/soft failure boundaries.

The same review found three separate coverage-closeout defects. Their bounded
corrections in the resolver-unification lane have received an affected review,
with no new actionable P0/P1/P2 and 69 focused tests passing. See
[the repair handoff](ResolverUnification-Review-Repairs.md). These completed reviews
do not close global findings or ARCH acceptance rows, nor establish arbitrary
program complexity or production legacy retirement.
