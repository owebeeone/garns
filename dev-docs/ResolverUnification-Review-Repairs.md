# Review repairs on resolver-unification

The operator authorized fixing R1–R3 in the new lane while preserving the
independent review of the frozen original checkpoint. Deliverables: scheduler-only
regressions, corrections using existing lookup/pattern completion/binding owners,
focused verification and affected review. Editable: native/resolver and its tests,
these development notes. Grammar/parser, syntax/values, Python and external
dependencies remain reference-only. General production migration is not part of
this repair batch. No new old-evaluator tests or expected-answer changes.

Base: workspace 6603db6, GARNS e6f7502, branch codex/resolver-unification.
The original frozen review is copied as RustResolver-Deferred-Review.md.

## Corrections

- **R1, public surfaces:** lookup retains the Surface projection flag and excludes
  private members regardless of lexical access. Ordinary lexical private reads
  remain valid. Compatibility continues to use its existing semantic key; no
  caller scope, error location or rejection permission is added to the cache.
- **R2, family patterns:** the existing pattern argument completer accepts either
  written inputs or formed prefix/tail views. Completed formal arguments are
  rebound to each supplied signature, preserving formal defaults, supplied extra
  defaults, pack shape and deduced variables. Family-view layers are iterative
  and depth-budgeted. Default/scalar formation requests the existing graph value
  operation with its expected slot type. No concrete body selection or alternate
  binder/evaluator is introduced during pattern formation.
- **R3, symbolic tails:** the existing source binding state and graph driver run
  only through definitely positioned fixed-prefix arguments. Prepared values are
  reused when retaining symbolic segments. Defaults past an unknown expansion
  are not demanded, and known suffix positions are not guessed. Substituted
  failures still check later independent expressions before propagating.
- The strengthened R2 test exposed a related request-payload issue: source binding
  had resolved a slot for the current earlier bindings, but written/default
  requests still carried the signature's original slot. Both now carry the
  already-prepared slot. This is necessary for `list[T]=[]` when an earlier `T`
  default has become Integer; the existing slot/formation owners remain shared.

## Regression evidence and review

The frozen review probes originally failed four tests (private Surface, two
supplied-signature shapes and pending prefix), with one identity control passing.
`tests/review_closeout.rs` now has nine passing strict scheduler tests. Controls
cover inside/outside ordering and warm reads, public and ordinary-private access,
variadic and extra-default supplied families, dependent/computed/contextually
typed defaults, deduced variables, known captured prefix expansion, earlier-formal
constraints, typed empty-list prefixes, module auto-application, unknown-position
suffixes and undemanded failing defaults. Root and nested legacy audits are empty.

Final affected debug tests: **69 passed, 0 failed, 0 ignored**:
13 `g6au_decisions`, nine `review_closeout`, 10 `scheduler_growth`,
28 `scheduler_variadics`, nine `variadic_closeout`. Golden sources and expected
answers are unchanged. Exact-composition verification on the three scheduler
semantic targets passes **46 tests**. Release checks pass **19 tests** (nine
review regressions and 10 growth checks). All named growth gates retain their
existing bounds; no gate or counter classification changed.

A separate reviewer accepted the affected R1–R3 corrections with no additional
actionable P0/P1/P2. Its appended disposition is in the copied review report.
The original 14 focused proof checks remain independent review evidence. This
completes the bounded review TODOs without closing formal ARCH/global findings.

Formatting/syntax and whitespace checks cover changed Rust files. No conditional
attributes were introduced. `source_binding.rs` retains CRLF line endings; its
existing large-file relocation remains separate work.

Final full resolver regression: **460 passed, 0 failed, 1 ignored**, across 49
result records. The sole ignore is the existing load-sensitive environment timing
test; all four formerly held semantic tests remain active on the scheduler.
This run covers the final reviewed code, after the prepared-slot correction.
The operator subsequently authorized committing and pushing these reviewed
implementation and documentation corrections through GWZ. No production entry switch or
legacy-evaluator retirement was performed during this repair batch.
