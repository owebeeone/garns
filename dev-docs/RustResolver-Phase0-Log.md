# Rust resolver: Phase 0 log

Phase 0 of RustResolver-ImplementationPlan-DRAFT.md (reference fixes, report and harness
work, candidate-route inventory, baseline, freeze), 31 October 2026, in the `variadic`
lane. The operator approved the plan in full the same day.

## 1. Depth-2 member-reference error: fixed in Python

**Cause.** `templates.canonical` follows a `type` declaration to its underlying type
and guarded the walk by *declaration* uid. `C[list[list[Integer]]].R` leads to
`C[list[Integer]].R`, the same declaration `R` with other bindings, so the guard
treated it as a cycle and returned `R` unresolved. At depth 1 the next step is a
different specialization's `R`, so it worked. `representations.domain` had the same
guard on the same declared-type chain.

**Fix** (commit `6dd92bc`). Both guards use instance identity (`Ref.identity()`), with
a step bound equal to the alias-expansion limit, so a non-repeating chain still stops.
Past 32 steps the behavior is unchanged (unresolved), as for alias chains; the Rust
resolver replaces that bound with R4.

**Evidence.** A new test,
`test_specialization.SpecializationTests.test_declared_type_recursion_follows_instances_not_declarations`,
fails on the old code exactly at depth 2 and above, and passes with the fix. The unit
suite passes, and the report harness shows 0 differences on all 1,810 recorded calls:
no existing program recursed through declared types beyond depth 1.

## 2. Inheritance cycles by instance identity: Rust only (listed difference)

Implementing this in Python was not small, so per the plan it is a listed expected
difference that only the Rust resolver implements.

**What was tried.** `validate_inheritance` keyed by instance identity, the member-lookup
guard in `Resolver.members` keyed by identity instead of (declaration, name, creation
path), a bound on `contributes_storage`, and skipping dependent bases while validating a
generic definition. Terminating recursive inheritance was then accepted, including
member lookup through it. But a self-cycle and a runaway chain hit `RecursionError` or
hung inside `Ref.identity()`. That function is recursive and uncached; on these
programs identities nest inside identities and shared parts are recomputed, so the cost
explodes. Using it in hot guards is not viable in Python. All of it was reverted.

**Expected differences for the Rust resolver (R8):**

| Program shape | Python reference | Rust resolver |
|---|---|---|
| `C[N]` inherits `C[N-1]` (or a specialization does), ending at a specialization | `E_INHERITANCE_CYCLE` | accepted |
| member lookup through that chain (`x.Base`) | `E_INHERITANCE_CYCLE` ("cyclic member lookup") | resolves |
| a true cycle (`A inherits B`, `B inherits A`; `C[N] inherits C[N]`) | `E_INHERITANCE_CYCLE` | `E_INHERITANCE_CYCLE` |
| runaway growth (`C[T] inherits C[list[T]]`) | **hangs** (existing defect) | budget diagnostic `E_INHERITANCE_LIMIT` (new code, by analogy with `E_ALIAS_LIMIT` and `E_CREATION_LIMIT`) |

**Other declaration-keyed guards** found while doing this (`host_only_type`,
`Resolver.derives`, `base_entries`' `('bases', uid)` key, the member-lookup key). In the
Rust resolver every cycle check uses instance identity (R4); none of these currently
gives a wrong result in the test suite.

## 3. Report canonicalization: done differently from the plan text

The plan said work-dependent logs would be deduplicated and ordered by content *in the
report*. Tests rely on some logs' production order (`report['relation_checks'][-1]`,
`report['renamer_proposals'][0]`), so changing the report's order would break tests that
are part of the parity target. Instead:

- **In the report** (commit `e3a3472`): only `resolutions` changes, to the number of
  distinct resolved references, because a bare count of lookups can't be compared any
  other way. No test reads it.
- **In the harness:** `selection_trace`, `template_applications`, `candidate_rejections`,
  `dependent_obligations`, `external_bindings`, `relation_checks`, `read_dependencies` and
  `representation_checks` are compared as deduplicated, content-ordered sets. Order
  that consumers rely on stays checked by the tests that use it.

## 4. Harness extension

`tools/report_harness.py` (commit `e3a3472`) now records four routes:

| Route | Entry point | Notes |
|---|---|---|
| `promoted` | `Resolver.run` | the check report |
| `analysis` | `analyze_resolved` | **previously unrecorded**: the analyzer builds its own `Resolver` and never calls `run` |
| `graph` | `from_documents` | walked through the public API classes in `resolved_graph/api.py`, after the test finishes so the walk cannot change what the test sees |
| `candidate` | `ComponentCreationPass.run` | route being retired; not part of parity |

Plus `record-corpus`, which runs every public example application in-process through
`promoted`, `analysis` and `graph`. The corpus suite itself runs `python -m garns check`
in subprocesses that in-process hooks cannot see.

**Canonical form.** To make two runs of unchanged code identical, these are
normalized:
- temporary-directory names, the member root, and the `/virtual` root (drive-dependent);
- random UUIDs and 64-hex hash IDs (alone or prefixed, as in `field:<hash>`), renumbered
  by first appearance; some of them hash temporary paths;
- shared and cyclic objects, as numbered back-references.

Two defects found and fixed on the way:
- the graph adapter builds a fresh view object on every access, so views are numbered by
  their stable `identity` instead of by object;
- freed temporaries' ids were being reused, creating false back-references, so visited
  objects are kept alive.

**Sensitivity.** A one-word change to one candidate-route warning gave 19 differences.
Changing one graph property (`implementation_kind`) gave 10 graph differences and
nothing else.

## 5. Candidate-route inventory

The unit suite was run with every program given to the candidate collector captured,
together with its candidate outcome, and also run through the promoted resolver. 180
test methods ran 739 candidate-route programs (708 distinct).

| Test file | Covered | Carried over | Routes disagree |
|---|---|---|---|
| `test_concepts` | 1 | 0 | 0 |
| `test_concepts_acceptance` | 8 | 0 | 0 |
| `test_concepts_candidate` | 3 | 17 | 0 |
| `test_concepts_candidate_boundaries` | 3 | 27 | 5 |
| `test_concepts_validity` | 2 | 0 | 0 |
| `test_constant_arguments` | 6 | 0 | 0 |
| `test_creation_diagnostics` | 0 | 3 | 0 |
| `test_creation_sfinae` | 0 | 14 | 5 |
| `test_generic_declarations` | 30 | 0 | 0 |
| `test_module_collector` | 0 | 6 | 1 |
| `test_module_creation` | 0 | 18 | 2 |
| `test_module_freezing` | 0 | 1 | 0 |
| `test_native_candidate` | 0 | 3 | 0 |
| `test_static_path_admission` | 10 | 0 | 0 |
| `test_target_naming` | 5 | 0 | 1 |
| `test_template_acceptance` | 9 | 0 | 0 |
| **Total** | **77** | **89** | **14** |

- **Covered:** every program the method runs is also run, unchanged, by a promoted-route
  test.
- **Carried over:** 198 programs were only ever checked through the candidate route.
  `tests/test_candidate_carryover.py` with `tests/fixtures/candidate_carryover.json`
  now pins the promoted resolver's diagnostic codes for each. These are the parity
  target once the candidate tests are retired (Phase 7).
- **Routes disagree:** 16 programs. 10 are not rule conflicts:
  - 5 where the candidate route reports `UNSUPPORTED` (the promoted route is right);
  - 4 where the promoted route reports `E_NAME` for a predicate body such as
    `=Unknown`, which the candidate route never checks (the program is invalid; the
    promoted route is right);
  - 1 collector-only test with a missing import file.

### Open decision P0-1: five rule disagreements (six programs)

In these, the two routes implement **different language rules** (rule 1 appears in two
programs). Because the candidate
route is retired, the operator must choose which rule the Rust resolver implements. This
is needed before Phase 3 (templates) and Phase 4 (concepts), not before.

| # | Program shape | Candidate route | Promoted route (current reference) |
|---|---|---|---|
| 1 | `supports(Target[M])` where `Target[type T]` and `M` is a dependent module | failed probe: the candidate is rejected | hard `E_ARGUMENT_KIND` |
| 2 | two specializations whose dependent paths are equivalent (`X.Item` / `Y.Item`), differing in another argument (`V` / `Integer`) | ordered by the other argument: the more specific one is selected | `E_SPECIALIZATION_AMBIGUOUS` |
| 3 | a primary's `public` formal after partial specialization (`create Provider[list[Text]] as provider`, then `provider.Item`) | visible | `E_MEMBER` |
| 4 | an undeducible specialization parameter (`specialize[type X] module Choose[X.Item]`, `create Choose[Text]`) | candidate rejection; the primary is used | hard `E_UNBOUND_SPECIALIZATION_PARAMETER` |
| 5 | a type cycle (`type X = Y`, `type Y = X`, used by a field) | `CYCLE` | **accepted silently** |

Case 5 looks like a defect in the promoted route either way. Until the decision is
taken, the carry-over test pins the promoted outcomes, marked `routes_disagree`.

**Decisions (operator):**

1. **Rule 1, 31 October 2026: the promoted rule.** A probe whose failure is certain from
   declared kinds or arity, for every possible binding, is a hard error at the
   declaration (`E_ARGUMENT_KIND`, `E_ARITY`), reported even with no `create`. Only
   failures that depend on the actual arguments make a probe false and drop the
   candidate, as with `supports(M.Key)`. Same reasoning as C++: substitution failure is
   soft, but a requirement that would always fail makes the program ill-formed, and
   compilers diagnose kind and arity mismatches at the definition.
2. **Rule 2, 31 October 2026: the candidate rule.** Patterns are first-order terms; a
   dependent path such as `X.Item` is the term "member `Item` of variable `X`", so
   `X.Item` and `Y.Item` compare equal under unification and ordering proceeds on the
   remaining arguments. In the example, `Specific` is selected. C++ partial ordering
   agrees. **Listed difference:** the Python reference reports
   `E_SPECIALIZATION_AMBIGUOUS`.
3. **Rule 3, 31 October 2026: the candidate rule.** A primary's `public` formal is a
   member of every instance of the family, bound to that instance's argument, whichever
   body is selected. A selected body that also declares a member with that name is a
   duplicate-member error. **Listed difference:** the Python reference reports
   `E_MEMBER`.
4. **Rule 4, 31 October 2026: the promoted rule.** A specialization parameter that is
   not deducible (appearing only inside dependent paths such as `X.Item`) is a hard
   `E_UNBOUND_SPECIALIZATION_PARAMETER` at the declaration, as in C++ ("template
   parameters not deducible in partial specialization").
5. **Rule 5, 31 October 2026: report the cycle.** A cycle of declared types
   (`type X = Y`, `type Y = X`) is `E_ALIAS_CYCLE` at the declaration. The Python
   reference currently accepts it silently, a defect to fix in the reference.

Rules 1 and 4 share one principle: a declaration that can never apply is an error where
it is written, never a candidate that silently drops out.

## 6. Baseline

Recorded at lane commit `2382018` (Python 3.13.5 in the lane `.venv`, Lark 1.3.1,
native parser wheel `garns_native_parser 0.1.0`, Windows 11):

| Recording | Calls | Determinism |
|---|---|---|
| Unit suite (783 tests, 0 failures, 1 skip) | 2,285: `promoted`, `analysis`, `graph`, `candidate` | two runs identical, 0 differences |
| Corpus (13 public example applications, all `ok`) | 52: `promoted`, `analysis`, `graph` | two runs identical, 0 differences |

The recordings are not committed: they are generated output, and the frozen Python
frontend reproduces them exactly. Re-record with
`python tools/report_harness.py record OUT unit` and
`python tools/report_harness.py record-corpus OUT` at this commit. A full unit recording
takes about 4 minutes; the corpus takes about 12, most of it walking the resolved
graphs.

One more harness defect was fixed while recording: integers over 4,300 decimal digits
(used by the exact large-integer template tests) could not be serialized as decimal
JSON. They are now recorded in hex.

## 7. Freeze

From commit `e3a3472` there are no new features in the Python frontend; the baseline is at `2382018`. Changes are
limited to the Phase 0 items above and to fixes needed for the reference.

## 8. Findings that support the plan

- **Python identity is expensive.** `Ref.identity()` is recursive and uncached, and it
  explodes on nested and shared structure. The Rust design's interned identities (R1)
  address exactly this.
- **An existing hang:** runaway inheritance growth (`C[T] inherits C[list[T]]`) never
  finishes in Python.
- **An existing silent acceptance:** the promoted route accepts `type X = Y`,
  `type Y = X`.
