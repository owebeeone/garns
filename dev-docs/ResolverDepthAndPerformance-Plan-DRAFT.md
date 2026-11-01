# Resolver depth and performance: findings and plan

**Superseded as a plan (31 October 2026)** by RustResolver-ImplementationPlan-DRAFT.md:
the resolver is redeveloped in Rust instead of fixed in Python. Section 1 (findings)
remains the record of why, and is cited by that plan. Sections 2–6 below are kept for
history and are not pursued, except the reference fixes (depth-2 member error,
inheritance cycles by instance) and the harness baseline, which move to the Rust plan's
Phase 0.

Original status: plan draft, 31 October 2026, written in the `variadic` local lane. This is a
separate project from variadic templates. It is done in this lane, and the lane merges
to the root when this project is complete, **before any variadic implementation
starts**. The variadic plan (VariadicTemplates-ImplementationPlan-DRAFT.md) depends on
it through H4.

Scope: the existing frontend, both routes, as it is today. No language change. The
deliverables are a resolver whose cost is linear in instantiation depth, one
configurable depth limit, the removal of crashes, and three listed correctness fixes.

Baseline: lane commit `5741b5b`, Python 3.13.5 (lane `.venv`, native parser wheel
installed), Windows 11. Unit suite: 781 tests, 0 failures, 1 skip.

## 1. Findings

### 1.1 How deep recursion goes today

Probes recurse to depth `n` with today's syntax (`C[N]` refers to `C[N-1]`, with a
specialization at 0).

| Recursion through | Today |
|---|---|
| alias chain (`alias T = C[N-1].T`) | `E_ALIAS_LIMIT` past 32 (`ExpansionGuard`) |
| concept expansion | `E_CONCEPT_LIMIT` past 32 |
| candidate-route template selection | the same 32 guard |
| owned `create` inside a body | `E_CREATION_LIMIT` past 12 (`composition.check_creation`); candidate route `max_depth=100`, `max_components=1000` |
| `inherits C[N-1]` through specializations | `E_INHERITANCE_CYCLE` at any depth: `validate_inheritance` compares declarations, not instances |
| the same, past about 970 levels | uncaught `RecursionError`: `inheritance.contributes_storage` recurses one frame per level, before the cycle check runs |
| member reference (`type T = C[N-1].T`, field `C[N-1].Row`) | correct at depth 0–1, **wrong from depth 2** (`E_CONSTRAINT`); also with plain type peeling `C[list[U]]` → `C[U].R` |
| candidate route, template inheritance and constraints | "not yet supported" |

### 1.2 Which functions recurse

A tracer recorded, per function, the most copies of itself on the stack at once. In
two probes at depths 4 and 10, the functions whose count grew with depth link one
instance to the next (1–4 frames per level). Across the full unit suite, 122 functions
nest at least three deep. They form three groups:

1. **Shaped by the source text** (~45 functions): bounded by the parser's
   `MAX_CST_DEPTH = 128`. Safe; no change. Examples: `freeze_syntax`, the parser's
   `encode`, `tokens`, `model.walk`, `semantics.expression`, expression visitors.
2. **Instance chains** (~35): grow with instantiation depth. Concept expansion
   (`evaluator.evaluate`, `evaluate_condition`, `CreationConditions.evaluate`,
   `concepts.evaluate`), alias chains (`dereference`/`composition.alias`;
   `CreationBinder.resolve`/`resolve_reference`/`_resolve_named`), owned creation
   (`check_symbol`/`attempt`; `ensure`/`expand`; scope freezing), selection and
   binding (`resolve_type`, `apply`, `select`, `bind_formals`, `formal_argument`),
   inheritance (`contributes_storage`, `validate_inheritance`, `members`), and walks
   over the component graph.
3. **Walks over argument terms** (~20): recurse over values the resolver builds, such
   as `Box[Box[Box[Integer]]]`. Growing-argument recursion deepens the term by one
   level per instantiation, so these grow with depth too: `Ref.identity`,
   `Symbol.uid.render`, `specialization.dependent`, `term`, `match_pattern`,
   `canonical`, `compatible`, `semantic_key`, `data_shape`, the graph adapter's
   `_readonly`.

### 1.3 Cost per level

With every depth limit lifted, in a 255 MB worker thread, the alias chain took 5.5 s at
2,000 levels and roughly an hour (extrapolated) at 65,536: the cost is quadratic. Causes
found by profiling, each confirmed by an in-memory fix with the full unit suite passing:

| Cause | Location |
|---|---|
| `occurrence not in r.applications` scans a growing list of dicts | templates.py:326 |
| `trace not in r.selection_trace` scans a growing list of dicts | specialization.py:420 |
| name lookup searches the whole active-instance stack | resolver.py:378 and :395 |
| the whole alias chain is expanded twice: `resolve_reference` dereferences a member result only for a world-access check and discards it; `bind_one` dereferences the same reference again | templates.py:146 and :260 |
| `Symbol.uid` rebuilds its string on every call (68 calls per level) | model.py:85 |
| syntax views (`reference_spine`, `scalar`, `boolean_chain`, `name`) are recomputed for the same immutable nodes | cst.py |
| about 100 function-level `from .x import y` per level re-enter import machinery | templates, resolver, specialization, semantics |
| the garbage collector rescans a growing heap (about 16%) | — |

Alias chain, 65,536 levels, as fixes were added in memory:

| Fixes | Per level | 65,536 levels |
|---|---|---|
| none | grows with depth | about an hour |
| three scans | 706 µs | 46.3 s |
| + symbol IDs, syntax views, imports | 568 µs | 37.2 s |
| + no repeated alias expansion | 292 µs | 19.2 s |

All paths with every in-memory fix applied:

| Route | Path | Result |
|---|---|---|
| promoted | alias | linear; 65,536 in 18.7 s |
| promoted | concept | linear but slow; 65,536 in 75.0 s (1.1 ms/level) |
| promoted | owned `create` | quadratic: 2.2 → 9.4 ms/level from 1,000 to 4,000; over 150 s at 16,000 |
| promoted | `inherits` | quadratic: 0.8 → 8.2 ms/level up to 16,000 (and wrongly a cycle error) |
| promoted | member reference | not exercised: the depth-2 bug stops recursion |
| candidate | alias | linear; 65,536 in 25.2 s |
| candidate | concept | linear; 65,536 in 19.8 s |
| candidate | owned `create` | quadratic: 0.6 → 7.5 ms/level up to 16,000 |
| candidate | member reference | quadratic: 0.6 → 7.1 ms/level up to 16,000 |
| candidate | `inherits` | unsupported in this route |

No path produced a `RecursionError` within a 255 MB thread stack at the depths it
reached.

### 1.4 Platform and mechanism facts

- There is no Python command-line option for recursion depth or stack size.
  `sys.setrecursionlimit` raises the Python frame limit; `threading.stack_size` sets the
  native stack of new threads. On this Windows Python, `threading.stack_size` refuses
  256 MB and above; 255 MB is accepted.
- A standalone explicit-stack coroutine driver (an executor that runs `async def`
  frames depth-first on its own list, with `await need(request)` at every instance
  crossing) ran 65,536 levels in 0.65 s and 38 MB, and 1,000,000 in 11 s. A direct
  `await child()` chain crashes like plain recursion, because CPython resumes nested
  awaits recursively. Exceptions, `try` and `finally` propagate normally through the
  driver.

### 1.5 Recursion depth in Rust

A standalone benchmark (Rust 1.96, Windows, release build, standard library only)
recursed through four non-inlined functions per level (`resolve_type` → `apply` →
`select` → `member`) with typical locals (a small array, a heap string, a short vector,
a hash-map insert). A heavy variant added 1 KiB of locals per level.

| Stack | Depth | Result |
|---|---|---|
| main thread (default 1 MiB) | 1,000 | ok |
| main thread | 10,000 | stack overflow, process aborted |
| spawned thread, default (2 MiB) | 10,000 | stack overflow |
| 64 MiB thread | 65,536 | ok, 0.05 s, 29 MiB used |
| 1 GiB thread | 1,000,000 | ok, 0.8 s, 443 MiB used |
| 8 GiB thread | 10,000,000 | ok, 9.0 s, 4.4 GiB used |
| 64 MiB thread, heavy frames | 65,536 | overflow (needs 81 MiB) |
| 256 MiB thread, heavy frames | 65,536 | ok, 0.09 s, 81 MiB used |

Stack cost is predictable (about 460 bytes per level, 1.3 KB with heavy frames), and
time is under 1 µs per level for this chain. Overflow aborts the whole process, so a
Rust resolver needs a thread sized from the depth limit and a depth counter that
reports the budget diagnostic first.

## 2. Requirements

1. **Linear cost.** Every instance-chain path costs O(depth) in time and memory. Test:
   time at 4n is at most 5× time at n, for n = 4,000, on every path in 1.3.
2. **One depth limit.** `--max-template-depth N` (default 2\*\*16 = 65,536) on
   `python -m garns parse`, `check` and `analyze`, and a `max_template_depth` keyword on
   the graph-API and candidate-route entry points, read identically by both routes. It
   replaces the alias and concept guards (32), the owned-creation limit (12) and the
   candidate route's `max_depth`. Each path keeps its existing diagnostic code,
   positioned at the recursion site, naming the limit and the option. Zero, negative or
   non-integer values are usage errors before input is read.
3. **Default reachable without crashing.** Every path in 1.3 reaches 65,536 levels with
   no Python exception or process crash. A `RecursionError` escaping resolution is a
   defect.
4. **Correctness fixes** (behavior changes, each with tests and listed expected
   differences):
   - recursion through member references resolves correctly at every depth;
   - inheritance cycles are detected by instance identity (declaration plus bindings),
     so terminating recursive inheritance is accepted and a true repeat is still
     `E_INHERITANCE_CYCLE`;
   - cycle detection everywhere uses instance identity.
5. **No other behavior change.** Everything else, including diagnostics with positions,
   the selection trace and the resolved graph, is identical to the baseline.

## 3. Design

- **Scope rule.** No recursion whose depth grows with instantiation depth or with
  argument-term size may depend on an unbounded Python stack. Recursion that follows
  the source text stays as it is.
- **Argument-term walks (group 3).** Compute identity, dependence and term keys when a
  value is built, from its children's stored results, so no walk recurses. Type checks
  over values (`compatible`, `data_shape`) become explicit-stack loops.
- **Instance graph walks** (`contributes_storage`, `validate_inheritance`, `bases`,
  `derives`, the creation-chain check) become explicit-stack searches keyed by instance
  identity.
- **Instance resolution chains.** Chosen per path from measurements after the speed
  fixes:
  - **a dedicated worker thread** with a 255 MB stack and a raised recursion limit,
    where the path's measured stack cost at 65,536 levels fits with margin;
  - **the explicit-stack coroutine driver** where it does not, or where independence
    from the platform stack is wanted. Its rules:
    - only the operations where one instance needs another's result are decorated;
      calling one returns a request that always goes through the driver, so the nesting
      trap cannot be written;
    - functions between request points are plain `async def`; everything else stays
      synchronous;
    - the driver is depth-first, so resolver state set by a paused parent is exactly as
      in today's recursion;
    - it owns the per-instance cache, cycle detection (a request already in progress)
      and the depth budget (its stack length);
    - guards: a Python stack-depth check at every resume (fails in tests if any
      unconverted recursion remains), errors for unawaited requests and coroutines,
      for calling a request point from synchronous code, and for re-entering the
      driver; no `asyncio` import anywhere in the frontend.
- **Per-instance cache.** Keyed by operation, instance identity and substitution mode.
  Checked by running the suite with the cache on and off; the reports must match.

## 4. Steps

Each step is one or more small commits. "Baseline-identical" means the unit suite
passes and `tools/report_harness.py compare` reports 0 differences against the
baseline recording.

**Step 0 — Harness and baseline.** `tools/report_harness.py` records a canonical
fingerprint of every frontend result (both routes) while the suites run: shared and
cyclic objects are numbered, random UUIDs renumbered, temporary-directory names
normalized, and `PYTHONHASHSEED` pinned. Two recordings of unchanged code match on
all 1,810 calls of the unit suite. A one-word change to one diagnostic is reported in
19 places. Remaining: add the corpus suite to the baseline.

**Step 1 — Speed fixes, baseline-identical.** One commit each:
1. reuse the dereference result when the same reference is dereferenced again in the
   same context (the `bind_one` double walk);
2. constant-time membership for `applications` and `selection_trace`;
3. an index from symbol to active instances for name lookup;
4. compute `Symbol.uid` once, recomputing if its inputs change (`kind` changes during
   collection);
5. remember syntax views per node;
6. move function-level imports to module level, or import once where a cycle prevents it;
7. profile and remove the remaining quadratic costs: promoted owned creation
   (`check_creation` scans every active frame), promoted inheritance, candidate owned
   creation, candidate member references;
8. profile the promoted concept path (1.1 ms per level);
9. tune garbage-collector thresholds if it remains significant.

**Step 2 — Correctness fixes**, each with new tests and its expected baseline
differences listed in the commit:
1. root-cause and fix the depth-2 member-reference error;
2. inheritance cycles by instance identity;
3. no `RecursionError` escapes resolution.

**Step 3 — Depth.**
1. Argument-term results stored at construction; type checks over values made
   iterative.
2. Instance graph walks made iterative.
3. Measure every path's stack cost; choose worker thread or driver per path (section 3).
4. The single `--max-template-depth` setting replacing every existing limit.
5. Depth tests at 2, 40, 1,000 and 65,536 levels on every path, in both routes, plus
   the linearity test in requirement 1.

## 5. Out of scope

- Language changes, including anything in the variadic plan.
- Implementing template inheritance or constraint checking in the candidate route.
  Their future code must follow section 3; depth tests are added when they land.
- Flattening recursion that follows the source text (bounded at 128 by the parser).

## 6. Review

Same tier and process as concepts: dual peer-blind Consistency and Safety review,
P0–P2 blocking, at most two remediation rounds per gate, verbatim reports and a merged
verdict.

- **Gate 1:** steps 0–1, with the harness comparison as evidence.
- **Gate 2:** steps 2–3, with the depth and linearity tests and the listed behavior
  differences.

After Gate 2 the lane merges to the root. The variadic plan's drafts merge with it,
unchanged and still marked as drafts. Variadic implementation starts only after that
merge.
