# Concepts Gate C remediation round 1

Status: bounded correction plan after the initial settled review. Reviewed tuple:
member `cddc7a4e889baee08482892bda792a179fe7e2c9`, workspace
`cfdc7c8bf2c83e8f3af28527de6ca182dfc07512`.

State returned GO with no findings. Code returned NO-GO with one blocking P2
and one P3. Reports are filed verbatim as Concepts-GateC-ReviewCode.md and
Concepts-GateC-ReviewState.md. This is the first of at most two remediation
rounds; no architectural redesign or third review axis is introduced.

## Consolidated corrections

| Finding | Root and correction | Required closure |
|---|---|---|
| Code P2-1 | Generalized neutral reference syntax reached static-only consumers without admission. Add shared, positioned hard checks before using dotted-name views; audit nullable static_names and blind token slicing in static slots across both frontend routes. Do not discard suffixes or restrict intentional expression/type reference spines. | Both engines and the public validator must reject call/index/application labels and static aliases with positioned diagnostics, never host TypeError/E_INTERNAL. Retain dotted field binding and ordinary alias success; cover additional audited slots. |
| Code P3-1 | Native guide omitted uninstall/distribution naming. Document removal with the same interpreter selector, Python fallback after removal, and clearing forced-native selection. | First-day build/install/use/force-Python/remove walkthrough requires no metadata inspection or guessing. |

The P2 is one local admission-boundary root cause, not evidence for another
parser architecture. The native grammar/table need not change if semantic
admission can enforce the existing static-only role. The public API, raw CST,
source spans, concept failure boundaries and shared specialization owners remain
the controlling contracts.

## Evidence and re-review

Add adversarial positive/negative regressions and rerun the corresponding
concepts, collections, graph/native and SQL tests, then the complete unit suite
when the patch is settled. Commit one correction slice, record its tuple, and
return it to the same two reviewers for focused closure and cross-boundary
checks. No acceptance is claimed until the blocking finding is closed and the
lane owner merges the verdicts.

## Correction evidence

The shared static admission helper is used by both frontend routes and the public
inventory extractor. Static-only labels, aliases, keys, inheritance and metadata
are checked without discarding postfix syntax. Dedicated callable paths remain
supported. The optional dotted-name view remains conservative for dynamic lineage.
No grammar, native table, parser ABI or evaluator semantics changed.

- New admission plus inventory checks: 30 tests passed (13.378 seconds).
- Public validator plus direct admission: 14 tests passed (53.656 seconds), with
  both installed native and Python engines and positioned non-internal errors.
- Existing focused consumer checks: 193 tests passed with one existing Windows
  symbolic-link privilege skip (implementer evidence).
- All 201 public corpus files passed the new admission walker, covering 10,514
  static name slots without a false rejection.
- Complete settled unit suite: 769 tests passed, one existing Windows symbolic-link
  privilege skip, 164.503 seconds.
- Native guide now names the distribution, installation/removal symmetry, engine
  selection, automatic Python fallback and the fresh-process caveat.

The independent reviewer must still close the original findings; these passing
checks do not self-close them.
