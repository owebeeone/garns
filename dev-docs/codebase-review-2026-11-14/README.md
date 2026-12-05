# GARNS code base review and way forward, 14 November 2026

Status: review and recommendation for the owner. It authorises nothing. No code,
test, grammar or dependency was changed, and nothing was committed or pushed.

Detailed per-component findings with file and line evidence are in
[Findings.md](Findings.md). Raw reviewer output, the shared facts sheet and two
new probe test files are in [evidence/](evidence/).

## 1. Answer in brief

1. **The trees have not forked, but the latest work is unsaved.** `garns-wz/garns`
   (`e6f7502`, 2 Nov) is a strict ancestor of the `garns-wz-resolver-unification`
   lane. The lane is 42 commits ahead (`c9255ad`, 3 Nov) plus 133 uncommitted
   paths holding about 42,000 lines. The lane's remote is at `079e9a1`, so 21
   commits and all the uncommitted work exist on one disk.
2. **The Rust variadic work does mostly work, on its own fixtures.** At `079e9a1`
   and `c9255ad` the Rust suites are green and all 140 hand-written expectation
   rows pass. Three basic shapes outside those fixtures give wrong answers
   (section 3.3).
3. **The design is the problem, not the test results.** Reviewer and skeptic
   both rate most of the engine "rewrite" on structure. A single adjudication of
   the whole engine at `c9255ad` reached the same verdict.
4. **The bulk is not variadic work.** Committed resolver source is about 40,000
   lines at both `e6f7502` and `c9255ad`. The other 31,700 lines were written in
   about 3.5 hours on 3 November: a native port of the Python application
   checker and a second graph format. Run on the 13 real applications, that
   layer accepts none of them, and it has no consumer.
5. **Behaviour has diverged between the two implementations.** Production is
   the Python frontend, which rejects every pack form. Rust has packs and lacks
   much of the ordinary language. No real application uses packs, concepts or
   guards.
6. **Recommendation: neither finish in place nor restart everything.** Preserve
   the work, settle four scope and rule questions, write one language reference
   and a neutral test corpus, then rebuild the resolver engine on the small
   sound kernel with the committed engine kept as a frozen test oracle. A
   one-week vertical slice decides whether the rebuild goes ahead; the fallback
   is a deep repair from `c9255ad`. Section 7 has the phases.

## 2. What was reviewed and how

- **Trees.** Lane working tree (primary), lane commits `079e9a1` and `c9255ad`,
  and `garns-wz/garns` at `e6f7502`.
- **Round one, 46 agents.** Twenty units (eleven Rust resolver areas, the small
  crates, the Python frontend and tools, both test suites, the language
  documents, the design records, history, and Rust-versus-Python behaviour).
  Each unit had a reviewer and then a skeptic who re-opened the cited lines.
  Three way-forward proposals, two judges and a completeness critic followed.
- **Round two, 9 agents.** The critic's gaps: Python suite, hand-written
  expectations, three suspected defects, the Rust route on real applications,
  consumer needs, the earlier restart, the cost of the failure rule, and one
  verdict for the engine at the committed baseline (the last two with skeptics).
- **Yardstick.** Nine criteria: boundaries, one mechanism per concept, no
  transitional debt, size proportional to the problem, precise data model, test
  evidence, cost model, readability, traceability. Scores are 1 to 5.
- **Tests were run in exported scratch copies**, never in the trees.

Two statements in `evidence/shared-facts.md` were later corrected: an offline
Python environment is available through `uv`, and the working tree has 16
failing test targets, not 18.

## 3. Verified facts

### 3.1 Test results (14 November)

| Tree | Rust tests | Notes |
|---|---|---|
| `e6f7502` | 464 passed, 0 failed, 1 ignored | Legacy routes still present beside the scheduler |
| lane `079e9a1` | 532 passed, 1 failed, 1 ignored | The failure is an artefact of my export; see below |
| lane `c9255ad` | 575 passed, 1 failed, 1 ignored | Same artefact |
| lane working tree | 882 passed, 67 failed, 1 ignored | Two more test targets do not compile |

- The single failure at the two lane commits needs the Python package, which my
  export omitted. It passes from a full export.
- In the working tree, 21 of the 67 failures are one comparison against graph
  JSON snapshots that were never regenerated for the changed format. Every
  rule-level variadic target passes there. The stale snapshots equally prevent
  showing that the semantics are intact.
- **Python at `c9255ad`:** 1,036 of 1,036 unit tests pass with the native wheel
  built from the same commit (CPython 3.12 and 3.14); SQLite 24 of 24.
  PostgreSQL and MongoDB groups were not run.
- **Python on the real corpus:** 12 of 13 applications accepted. `tenantmind` is
  rejected with `E_CONSTANT_RUNTIME`, at least since 29 October, although the
  corpus manifest records it as passing. Three manifest hashes are stale.
- **Install instructions are wrong.** `requirements.txt` omits `yidl-dataclass`,
  which the production check route imports; following the README gives 434
  failing tests.

### 3.2 Where the growth came from

| Point | Resolver source lines | Tests |
|---|---|---|
| First Rust resolver commit, 31 Oct | 0 | |
| `e6f7502`, 2 Nov | 39,969 | 16,439 |
| `c9255ad`, 3 Nov (committed) | 39,898 | about 20,200 |
| Lane working tree, 3 Nov | 71,574 plus 6,218 generated | 30,874 |

- Between the two committed points the code rose to 43,005 lines, lost 9,448 in
  the legacy retirement, and grew back.
- Of 56,138 source lines ever committed, 16,240 were deleted within 70 hours.
- The engine went through three architectures in three days: a prototype, a
  recursive resolver with two evaluators, then a scheduler that forms were
  migrated onto one at a time.
- The lane holds 474 process documents; documentation grew by about as many
  lines as code.

### 3.3 Three defects in basic shapes

New probe tests (`evidence/gap_probable_defects.rs`) give 10 passed and 16
failed at both lane commits.

| Shape | Expected | Actual | Since |
|---|---|---|---|
| Written argument after an expansion bound to a fixed formal, e.g. `Pair[Xs..., Integer]` | `Pair[Text, Integer]` | `E_INTERNAL` "binder operand was not scheduled" | After `e6f7502`; passes there |
| Alias passed directly to a structurally constrained formal | Same answer as the direct spelling | `E_INTERNAL` "structural compatibility must be requested from the scheduler" | After `e6f7502`; passes there |
| Two ordinary failures through an alias inside a `supports` guard, one independent of the caller | Hard `E_MEMBER` | Silently selects the fallback; the answer flips with argument order in the alias body | Present at `e6f7502` too |

The third expectation rests on reading the causal contract with decisions D-24
and D-25; the owner may want to confirm it.

### 3.4 Rust on real applications

- The Rust parser matches the Python parser on 201 of 201 files.
- The native checker (uncommitted) returns a report for all 13 applications and
  accepts none: 4,975 diagnostics, about 93% saying a form is not implemented.
  It stops on everyday forms: union value types, `object[...]` fields,
  `default {}`, set-membership literals, `shared inherit`.
- It also raises 341 plain errors in 12 applications that Python accepts.
- Native graph publication fails on all 13.
- The corpus (71,619 lines) contains no packs, no concepts, no `supports` or
  `evaluate` guards, one specialization and 46 simple template headers.

### 3.5 Divergence

- **Between trees:** none in git terms; the lane is ahead, not forked.
- **Between implementations:** yes, in both directions. Python-only: roughly 29
  to 45 semantic diagnostics' worth of the ordinary language. Rust-only: all
  variadics, constant list indexing, pending selections. On the shared part, at
  least ten differences were approved by dated decisions, one is unresolved and
  20 concept cases have no ruling.
- **Between design and code:** the plan approved on 31 October specified plain
  memoised recursion and forbade async frames. Decisions D-28 and D-31 replaced
  that a day later with the scheduler; the plan was never amended. The plan's
  rollback-journal mechanism for candidates was never built.
- **Measured agreement is old and thin.** Declaration linking matched 1,458 of
  1,458 programs on 1 November. Template queries matched 1,662 of 1,701
  replayable ones, which is 6% of recorded Python resolutions. Nothing was
  re-measured after the 3 November rewrite.

## 4. Component verdicts

Sizes are lane working-tree lines. "Essential" is the reviewers' estimate of
what a careful implementation would need.

| Component | Lines | Reviewer | Skeptic | Essential |
|---|---|---|---|---|
| Engine core (scheduler adapter, session, model) | 6,018 | rewrite | rewrite | 3,500 to 3,800 |
| Binding and matching | 4,721 | repair | rewrite | 2,300 to 2,400 |
| Uses, packs, proofs, zip failures | 5,300 | rewrite | rewrite | 2,000 to 2,600 |
| Retained values and support | 6,344 | repair | repair | 2,500 to 2,800 |
| Source tasks A | 7,968 | rewrite | rewrite | 3,200 to 3,800 |
| Source tasks B, report hooks, parity | 8,215 | rewrite | rewrite | 2,500 |
| Graph model and transport | 16,882 | rewrite | rewrite | 3,000 to 3,500 |
| Graph build | 4,449 | rewrite | rewrite (high confidence) | 1,800 to 2,200 |
| Application checker core | 8,303 | rewrite | rewrite | 3,000 |
| Application checker resource checks | 4,670 | rewrite | rewrite | 1,800 to 2,500 |
| Declarations and top level | 4,872 | repair | repair | 2,700 to 2,900 |
| Small crates (syntax, values, bindings) | 4,956 | repair | repair | 2,600 to 2,800 |
| Python frontend | 10,683 | rewrite | rewrite | 6,000 |
| Python tools and remaining package | 16,631 | repair | repair | 4,000 to 4,500 |
| Rust tests | 30,874 | repair | repair | 7,000 to 8,000 |
| Python tests and corpus | 17,289 | repair | repair | 5,000 to 5,500 |
| Language documents | 8,431 | rewrite | rewrite | 2,600 to 3,300 |
| Design records | n/a | rewrite | rewrite | about 3,000 |

All verdicts carry medium confidence except where stated. The first six rows
were scored on the working tree. The adjudication at `c9255ad` confirmed that
every structural engine finding holds there too, on a tree 7,079 lines smaller.

**One verdict for the engine at `c9255ad`:** rebuild on the lifted kernel with
the old engine as a frozen oracle. The skeptic agreed at roughly 60:40 over a
deep in-place repair, with low confidence in every size figure:

| Route | Expected engine size |
|---|---|
| Today at `c9255ad` | 31,648 |
| Minimal repair | 25,000 to 27,000 |
| Deep repair | 20,000 to 23,000 |
| Rebuild on the kernel | 16,000 to 19,000 |

## 5. Why it went wrong

### 5.1 Structural causes in the engine

- **Tasks are not functions of their keys.** They pass results through shared
  mutable candidate frames, per-run side tables and write access to a Session of
  50 fields (65 in the working tree).
- **Two memo layers.** A new runtime is built per root query, so the real memo
  is about ten hand-synchronised Session maps.
- **Untyped results.** One 12-variant output enum serves every key; 67
  destructurings end in `unreachable!()`.
- **Failure kind is encoded three ways:** evidence tokens, recipes, and
  comparisons of diagnostic code strings.
- **Two evaluators are braided together,** a plain one and a causal one, across
  about 11,000 lines in 25 files.
- **Migration debris remains:** 53 counters named `retained_*`, a route audit,
  an 826-line prototype exported to Python, 1,796 lines of parity harness, and
  45 functions over 120 lines (27% of the engine).

### 5.2 The design decision that drove most of it

Candidate rejection is decided by causal dependence on the caller's arguments,
tracked per token and per caller, while results must also be shared across
callers and pass linear-growth gates. That combination forced a separate
evidence structure through every operation, and it is where the phase-two
architectural stop and the third defect above arose.

- The machinery specific to this rule is about 17 to 19% of the engine (the
  first estimate was 25 to 31%; the skeptic measured lower).
- The project's own sizing found the rule changed 4 of 164 recorded outcomes.
- Neither motivating example program changes under a simpler rule.
- A simpler rule is available: reject a candidate when substituting its own
  arguments into its interface fails, and report a failure that needs no
  arguments as an error where it is written. This matches how C++ treats the
  immediate context. It gives up hard errors on 7 adversarial programs and most
  of the D-9 list, and it adds errors for closed code in conditionally reached
  positions. Every outcome under it is a reading, not a run.

### 5.3 Process causes

- **Scope entered through agent-written plans.** The Rust resolver, the
  scheduler, the graph transport and the native checker each arrived as the
  next step of a plan. The checker was in the plan but had no design; eight
  parallel owners wrote it in one afternoon, and its design was replaced twice
  that same afternoon.
- **Migration under test parity** left dead code behind flags and successive
  "bounded repair" verdicts. Three reviews in three days said "keep the
  foundation"; the foundation was replaced the next day each time.
- **Volume exceeded what one person can read:** about 13,000 code lines and 22
  commits a day, with ten direction changes in nine days.
- **This would be the fourth time running GARNS code is set aside since July.**
  The same sequence precedes each stop: a small core appears in hours, is
  labelled reviewed the same day, and scope widens before anything downstream
  executes. The one generation that converged (the 8,008-line compiler of 4
  September) had a frozen grammar and brief. It implements a different
  language, so it is a model for size and evidence, not a code source.

## 6. What to salvage

**Keep as code**

- The grammar (`garns/grammar.lark`, 233 rules, conflict-free) and the parser
  runtime. One suspected quadratic on long Boolean chains is unmeasured.
- The generic execution runtime and cycle classification (about 780 lines with
  good tests), the interner, canonical identity, the pack store, persistent
  recipe sets: 3,063 lines.
- The store-level matcher and binder (about 2,810 lines), after removing their
  imports of the evidence model.
- The declarations layer and the values crate, with local repairs.

**Keep as behaviour to port by reading, not as structure**

- About 17,000 lines of engine logic: selection order, cycle projection,
  soft-versus-hard classification, zip ownership.
- Decisions D-9 to D-29, the D4 and H2 worked tables, and the recorded
  counterexamples (the zip lengths 1, 1, 2 case; D-29; the deferred-review
  programs).

**Keep as tests**

- The 140 hand-written expectation rows and their restored runner
  (`evidence/handwritten_rows.rs`).
- The 16 failing probe tests as the first acceptance cases.
- Roughly a third to two thirds of the Rust template tests are source-driven
  and survive a rebuild; the rest pin counters and route audits.
- 1,458 captured programs and the Python unit suite for the ordinary language.
- The 13-application corpus, once its manifest is corrected.

**Keep running**

- The Python frontend as the production checker and as the baseline for the
  ordinary language. It should not be an authority: it has been overruled by
  decision in at least seven places and was edited during the migration.

**Do not carry forward as code**

- Graph format version 2, its importer and validation, the publisher, and the
  native application checker (about 31,700 uncommitted lines). Preserve them on
  a branch; their test programs and unsupported-form lists are useful.
- The prototype, the parity harness, the route audit and the migration counters.
- Draft Architecture One: it is a file layout with every signature open.

## 7. Recommended way forward

The two judges split. The precision judge preferred a restart from the
specification (7, against 6 for the hybrid and 4 for finishing in place). The
delivery-risk judge preferred the hybrid (6.5, against 6 and 4). Both asked for
the same grafts, and the engine adjudication supports the hybrid's cut line.
The plan below is the hybrid with the restart's scope discipline.

**Boundary.** Deliverables are a language reference, a neutral test corpus and
a rebuilt resolver engine. The grammar, the parser runtime and external
dependencies stay reference-only. The Python frontend keeps running unchanged.
Graph transport, a native checker and Python bindings are separate phases that
need their own authorisation.

### Phase 0: preserve and measure (1 to 2 days)

- **Step 0.1** Owner-directed git operations: put the lane working tree on a
  preservation branch, push it and the 21 local commits, and decide what to do
  with the uncommitted moves in `garns-wz/garns` and the old workspace.
- **Step 0.2** Tag `c9255ad` as the test oracle, and `e6f7502` as the reference
  for the two regressions.
- **Step 0.3** File the baseline sheet (sizes and structural counts) as the
  numbers a new engine must beat.

### Phase 1: owner rulings (owner time; blocks Phase 3 only)

Put one at a time, each with the affected cases shown.

1. **First-version scope.** Are packs, concepts and guards first-version
   requirements, given that no real application uses them and the corpus asked
   for indexes, referential actions and call-site type checking instead?
2. **Failure rule.** The current causal rule, or the positional rule with a
   definition-time check (section 5.2).
3. **Goal for Rust.** Replace the Python frontend, or resolve templates only
   while Python remains the checker.
4. **Serialized graph.** No existing or planned consumer needs it; planned
   consumers take a fully concrete lowered bundle and refuse dependent input.
   Drop it until a consumer is named, and confirm or withdraw the 3 November
   selection of Taut records.

### Phase 2: one reference and one corpus (4 to 6 days)

- **Step 2.1** One language reference for the template, variadic, concept and
  constant-value core. Every rule has an id and a decided or open status. No
  code paths and no "as the existing implementation does".
- **Step 2.2** A neutral case format (source, query, expected outcome, rule id)
  and a runner that any implementation can sit behind.
- **Step 2.3** Seed the corpus: the 140 rows, the 16 probe cases, the
  source-driven Rust cases, the review counterexamples.
- **Step 2.4** Baseline the corpus against `c9255ad` and the Python route, and
  record every difference by rule id.
- **Step 2.5** Correct the corpus manifest and the install instructions.

Lookup, inheritance, creation and world selection have no written rules today;
they are specified only by Python behaviour. They get their own reference
chapter before any engine code depends on them.

### Phase 3: kernel and vertical slice, the go or no-go gate (one week, time-boxed)

- **Step 3.1** Extract the kernel into its own crate so the compiler enforces
  dependency direction.
- **Step 3.2** Define the typed key-to-outcome contract and an immutable result
  snapshot. Nothing above the snapshot may add state or hooks to the engine.
- **Step 3.3** Build a thin new engine that resolves an alias, a pack
  application, specialization selection and soft-versus-hard guards, including
  the zip case and the three defect shapes, in both query orders.
- **Step 3.4** In the same week, a two-day in-place probe on a `c9255ad` branch
  (typed request wrappers, depth charged in the runtime), so the gate compares
  two measured numbers.

**Gate.** The slice passes if it is typed, has no shared mutable frame between
tasks, and stays under about 3,500 new lines. The owner rules on the gate. If
it fails, the fallback is a deep repair from `c9255ad`: delete the located
debris (about 4,000 lines), then typed outcomes and one failure classifier.

### Phase 4: engine for the template core (8 to 12 days)

One slice per rule group, each under 500 lines where possible, each closing on
corpus cases:

- binding and admission;
- matching and specialization ranking;
- guards and the failure model;
- concepts;
- aliases and member lookup;
- packs: expansion, zip, indexing, peeling.

Exit: the template corpus passes in both query orders; a differential against
the frozen oracle has every difference classified by rule id, with the
reference winning; engine size within the agreed ceiling (16,000 to 19,000
lines under the current failure rule, less under the simpler one).

### Phase 5: one real application (separately authorised)

Take one application from the corpus through the new engine as a thin
composition and lookup slice, baselined against the Python route. This is the
first point at which Rust would serve a real program, so it comes before any
graph or checker work.

### Guardrails for every phase

- One implementer on the resolver crate; at most two reviewers per gate.
- A replacement lands in the change that deletes what it replaces. No
  candidate, legacy, retained or version-suffixed names in product paths.
- Mechanical checks from the first commit: no comparison of a diagnostic code
  for control flow, no `unreachable!()` on result destructuring, no pointer
  casts as keys, no JSON values as stored facts; files under 800 lines and
  functions under 120.
- A milestone more than 15% over its line budget stops and reports.
- Nothing uncommitted overnight and nothing local-only.
- Tests may not read engine internals. Cost gates live in a separate target.
- One ledger line per gate in place of per-round prompt and review files.
- A milestone is defined by what newly executes.

## 8. What this review did not establish

- **No size or effort figure is measured.** Every estimate is a reading; nobody
  has built either route. Phase 3 exists to replace the estimates with numbers.
- **The working tree's variadic semantics are neither shown broken nor shown
  intact,** because its snapshots are stale.
- **Rust-versus-Python agreement was not re-measured** against the current
  engine.
- **Outcomes under the simpler failure rule were classified by reading,** not
  by running a prototype.
- **Not run:** PostgreSQL and MongoDB test groups, lints, release-mode tests,
  any platform other than macOS.
- **Not checked:** whether another machine holds newer work. No fetch was run.
- **The Python frontend also drew a "rewrite" verdict** (two routes inside it,
  one unreachable in production). The plan above leaves it running and does not
  address that.
