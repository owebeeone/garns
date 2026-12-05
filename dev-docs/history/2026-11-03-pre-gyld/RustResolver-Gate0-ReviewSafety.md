# Rust resolver Gate 0 — SAFETY-AXIS REVIEW

**Review object:** commits ad0cc73..6f7fa8e and dev-docs/RustResolver-Gate0-Checkpoint.md at 8042c21, garns member; Gate 0 checkpoint for review; 2026-11-01
**Baseline:** Sources were read only from git history (`git show`, `git diff`, `git log` at the listed commits) and from a scratch export of 6f7fa8e made with `git archive`. Rust checks ran in that export with a scratch `CARGO_TARGET_DIR`. The member working tree was not used, except for the member `AGENTS.md`, which matches 6f7fa8e by digest. The workspace-root `AGENTS.md` and `AGENTS_GWZ.md` were read in place.
**Date:** 2026-11-01
**Axis:** Safety. This review asks what the text and code permit to go wrong: degraded and mixed-version paths, irreversible steps, stuck states, unverifiable claims and blast radius. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — 0 P0, 0 P1, 7 P2, 6 P3. I pre-commit to GO on a revision that resolves P2-1, P2-2, P2-3, P2-4, P2-5, P2-6 and P2-7 as specified.

---

## 0. Evidence base

**Tuple.** `git rev-parse ad0cc73 6f7fa8e 8042c21` resolved all three, both at the start and at the end:
- ad0cc73b61e7…
- 6f7fa8e6c33b…
- 8042c21574b4…

`git log ad0cc73..6f7fa8e` lists the six commits named in the brief. `git diff --stat` reports 33 files. 8042c21 adds only the gate document.

**Commands relied on**
- `git show` of each commit, and `git diff ad0cc73 6f7fa8e` per path.
- `git show <sha>:<path>` for:
  - the plan at 6f7fa8e and at ad0cc73;
  - the Phase 0 log at 46c327e;
  - the variadic plan (§1, D1, 5.1) at 6f7fa8e;
  - the depth findings §1;
  - the gate document at 8042c21;
  - frontend sources at ad0cc73, 2382018 and 6f7fa8e.
- `cargo test --locked -p garns_resolver -p garns_syntax` (debug build, rustc 1.96.0, aarch64 macOS): 9 tests passed.
  - `packs` unit tests: 2.
  - `tests/prototype.rs`: 6.
  - `syntax/tests/linear.rs`: 1 (9.9 s).
- `cargo run --release --locked -p garns_resolver --example gate0`, three runs:

  | Measure | Chain | Peeling |
  |---|---|---|
  | Stack per level (every run) | 928 B | 928 B |
  | Work units per level | 8.00 | 9.00 |
  | Work growth per 4× depth | 4.00× | 4.00× |
  | µs per level at 65,536 (three runs) | 7.56 / 1.51 / 1.42 | 11.27 / 1.92 / 5.19 |
  | Resolve time at 65,536 (three runs) | 495 / 99 / 93 ms | — |
  | Parse time at 65,536 (three runs) | — | 1,166 / 381 / 440 ms |

- `git branch -r --contains 6f7fa8e` returns `origin/main`; the remote is github.com/owebeeone/garns.
- Toolchain sources consulted for platform behaviour:
  - Rust 1.96 std `sys/thread/unix.rs`, lines 67–106: a rejected stack size returns `InvalidInput` and does not panic.
  - PyO3 0.27.2 `src/panic.rs`, lines 6–16: `PanicException` derives from `BaseException`.

**Not reproduced.** No environment on this host can import the Python reference (Lark and the native wheel are absent), and nothing was installed. These claims were not reproduced:
- the unit suite result (783 tests);
- every harness recording and every "0 differences" claim;
- two-run determinism and the two sensitivity experiments;
- `tests/test_pack_syntax.py` and `tests/test_candidate_carryover.py`;
- the generator and safety tests (7);
- the handoff percentages.

Python-side conclusions come from code at the cited commits. No custom probe programs were run, because the brief limits the command list. Reproductions marked "derived" are traced through cited code and were not executed.

## Problem, requirement provenance, and scope

**Requested outcome.** Plan §5 at 6f7fa8e (lines 191–238) asks for Phase 0 and Phase 1 plus the go/no-go measurements.
- Phase 0: reference fixes, canonicalization, harness extension, candidate-route inventory, baseline, freeze.
- Phase 1: D1 grammar, workspace, interners, depth-counted thread, one prototype shape, measurements.

The concrete problems come from ResolverDepthAndPerformance §1:
- the depth-2 member error (§1.1);
- quadratic per-level costs (§1.3);
- the need for a sized thread with a depth counter (§1.5).

**Provenance**
- Operator approval is stated on plan line 3 and Phase 0 log line 5. The approval line was written in 46c327e together with requirement-level edits:
  - R4 gained the new code `E_INHERITANCE_LIMIT`;
  - Phase 0 canonicalization moved from the report to the harness, and grew from five logs to eight.

  §8 (lines 308–311) still states the pre-edit approach. These edits have no approval record of their own (P3-3).
- The 16 KB-per-level thread factor and the lazy PyO3 handoff are Gate 0 decisions (gate lines 98–107), not operator decisions. Their evidence is examined in P2-5, P2-6 and P2-7.
- No dependency or infrastructure prerequisite was added. The `Cargo.lock` diff adds only the workspace crates, which is consistent with gate decision 2.

**Component authorization.** The brief lists these as editable: the Python reference only for R8 and canonicalization, the grammar and table, the native runtime, new crates, tools and tests.
- **Within bounds:** the harness, probe and tests; `grammar.lark` and `table.json`; the syntax runtime; the new crates; the `resolutions` line in `resolver.py`.
- **Authorized component, unlisted effect:** the R8 edits to `templates.py` and `representations.py` change accepted programs beyond the listed difference (P2-1).
- **Outside the listed editable set:** `garns/cst.py` (3e7dbbe). It may be read as part of Phase 1's "add the CST roles". It is also the edit that turned a fail-closed `CSTError` into a silently skipped step in the supported validator (P2-4).
- **Widened surface:** the production `_garns_native` wheel now exports `prototype_resolve` and `ResolvedPrototype`. Phase 1 allows this ("usable from Python"). However, the crate README at 6f7fa8e (line 54) still says the extension "does not execute semantic or runtime code", and the export has an abort path (P2-6).
- **Blast radius:** the object is on the public member's `origin/main`. `garns/AGENTS.md` names `python -m garns check` "the supported semantic validator". P2-1 and P2-4 therefore affect the shipped validator, not only a local lane.

**Deferrals honoured.** No finding challenges the outcome of a plan §1 decision or a P0-1 decision. P2-5 challenges only the sizing evidence and what the depth counter covers. Plain recursion on a sized thread is accepted as decided.

## 1. Findings

### [P2-1] The R8 fix caps every declared-type chain at 32 steps, including chains of distinct declarations that used to resolve

**Location.** Commit 6dd92bc.
- `garns/frontend/templates.py` 351–366 (`canonical`; the guard is at 357–359).
- `garns/frontend/representations.py` 71–80 (`domain`; the guard is at 77–79).
- Both guards read `r.alias_expansion.limit`, which is `ExpansionGuard(limit=32)` (`substitution_context.py` 121–125, `resolver.py` 52).
- The claim under test is Phase 0 log (46c327e) lines 16–19.

**Violated invariant.** R3 and R8 (plan 87–97 and 139–146): reference changes are limited to listed differences. The log claims "Past 32 steps the behavior is unchanged (unresolved), as for alias chains".

**Reproduction (derived).**
1. Take this program:
   ```
   module M {public type A0 = Integer public type A1 = A0 … public type A40 = A39}
   module Need[type V:Integer] {}
   create Need[M.A40] as k
   ```
2. At ad0cc73 the guard is `ref.symbol.uid in seen`. Every step is a different declaration, so `canonical` follows all 41 steps to `Integer`. `compatible` (templates.py 492: `a, e = canonical(r, actual), canonical(r, expected)`) then accepts the program.
3. After 6dd92bc, the guard `len(seen) >= 32` stops at `A8` and returns it unresolved. `a.symbol is e.symbol` is false, so the program gets `E_CONSTRAINT`.
4. In the same way, `domain` raises `E_REPRESENTATION_DOMAIN` ("cyclic or unproved numeric domain") on any non-cyclic chain of 33 or more steps.

Supporting facts:
- Before the fix, distinct chains were limited only by Python's recursion limit. There is no `setrecursionlimit` anywhere in garns, tools or tests.
- The new regression test (test_specialization.py 101–119) checks depths 2, 5 and 30 and one cycle. It never reaches 32 and never uses distinct declarations.
- The before/after harness check (1,810 calls) covered the unit suite only. The corpus recorder arrived later, in e3a3472.

**Impact.**
- The supported validator on public main rejects or mistypes valid programs with declared-type chains from 33 to several hundred steps.
- The parity baseline, recorded after the fix, records this unlisted behaviour as "existing behavior".
- The Rust resolver under R4 (limit 65,536) will differ on such programs, and no recorded program will reveal it.

**Remedy.** Choose one:
- Bound revisits of the same declaration instead of total chain length: count steps whose declaration uid repeats, and stop at the limit or on an identity repeat. Distinct chains resolve as before and the R8 fix is kept.
- Or list "declared-type chains over 32 steps are unresolved" as an R8 expected difference, with operator approval, and correct log lines 16–19.

No baseline program is affected by either option.

**Closure test.**
- The 40-step distinct chain is accepted, or it is pinned as a listed difference.
- Boundary cases at 32 and 33 steps for both `canonical` and `domain`.
- The existing depth-2 tests still pass.

### [P2-2] The order-free harness comparison renumbers hash IDs separately for each entry, so entries that differ only in which instance they reference become one

**Location.** `tools/report_harness.py` at 2382018 and 6f7fa8e.
- `_order_free` (164–168) builds a fresh `Canonical()` for every entry.
- `Canonical.__call__` (104–111) renumbers 64-hex IDs as `sha#0`, `sha#1`, … within that instance.
- This applies to the eight fields listed at 157–161, on both the promoted and analysis routes.

**Violated invariant.** R3: the harness must detect every outcome difference on promoted, analysis and graph calls except listed ones. Gate lines 34–35 claim the harness is "sensitive to deliberate changes".

**Reproduction (derived).**
1. `read_dependencies` and `relation_checks` entries embed `selected(r, ref)` (collections.py 235 and 314). Its `reference_id`, `arguments` and `bindings` are SHA-256 IDs (collection_types.py 12–30). Argument names are not in the entry.
2. Take two instantiations of one generic read, `Store[Integer]` and `Store[Text]`, written on one source line, as most unit tests are. Their entries differ only in those IDs.
3. With per-entry renumbering both entries produce the same JSON, so the comparison set holds one element.
4. A resolver that records only one of them, or binds the read to the wrong instantiation, produces the same set and the same field digest: 0 differences.

The link to `relation_references`, which is numbered by the shared canonicalizer, is also lost. The recorded sensitivity experiments (log 98–100) touched only the candidate and graph routes, never an order-free field.

**Impact.** Regressions that change the count or the instance binding of entries in eight report logs are invisible to the R3 parity check. That check is the acceptance instrument for Gates A–C.

**Remedy.** Keep set semantics, but give each entry an identity that is unique across the whole report and independent of order. For example:
- resolve each ID through `relation_references` to path-normalized content before comparing; or
- number IDs by sorted content rather than per entry.

Add a harness self-test.

**Closure test.**
- Two synthetic entries that differ only in a 64-hex ID stay two set elements.
- Deleting one of them changes the field digest.
- A deliberate edit to a promoted order-free field produces a difference.

### [P2-3] `dependent_obligations` is compared as a set, but its order and count become the order and count of CLI `E_INCOMPLETE` diagnostics

**Location.** `tools/report_harness.py` 157–161 puts the field in `ORDER_FREE_REPORT_FIELDS`. Consumers at 6f7fa8e:
- `garns/validator.py` 69–81 emits one `E_INCOMPLETE` per obligation, in report order, under `--require-complete`. The summary line at 89–90 prints the obligation count.
- `garns/analyzer.py` 50–53 does the same.
- `diagnostics.emit` (133–142) does not sort.

The claim under test is log lines 67–68: "Order that consumers rely on stays checked by the tests that use it."

**Violated invariant.** R6, plan line 134: "Diagnostic codes, messages, positions and order" are kept.

**Reproduction (derived).**
1. A program with two pending obligations, run through `check --require-complete --diagnostic-format=jsonl`, emits two `E_INCOMPLETE` records in obligation order.
2. A resolver that produces the obligations in another order, or duplicates one, yields the same deduplicated, content-ordered set. The harness reports 0 differences.
3. The only tests touching these records check the set of codes (test_concepts_entrypoints.py ~75) or the first record's code (test_diagnostic_output.py ~116). None checks the order of several records.

**Impact.**
- The R3 instrument cannot detect a violation of an R6 contract.
- The log's assurance is false for this consumer.
- Python deduplicates obligations as it inserts them (resolver.py 474), so the baseline carries a precise first-occurrence order that nothing protects.

**Remedy.** Choose one:
- Compare `dependent_obligations` as an order-preserving first-occurrence sequence, or remove it from the order-free set.
- Or obtain an operator-approved R6 amendment that sorts `E_INCOMPLETE` records in the CLI.

Either way, add a test pinning the order of several records from both `check` and `analyze`, and correct log lines 67–68.

**Closure test.**
- Swapping two obligations, or duplicating one, in a recorded report produces a harness difference.
- The new CLI order test passes on the baseline.

### [P2-4] D1 syntax reaches the supported Python validator with no fail-closed handling: pack indexing is silently ignored and pack formals are silently dropped

**Location.**
- 3e7dbbe `garns/cst.py` 149–155 adds the new `pack_index` step. At ad0cc73, lines 148–151 raised `CSTError('unexpected reference syntax child')` for any unknown suffix.
- `garns/frontend/semantics.py` 134–174: the step loop has branches for member, bracket, call, index and without, and no default branch.
- `garns/frontend/resolver.py` 197: `children(formals, 'template_parameter')` skips `pack_parameter` nodes.
- `garns/resolved_graph/adapter.py` 380–381 treats a reference as "named" unless it has `call` or `index` steps.
- `substitution_context.py` 110–115 (`depends_on`) ignores `pack_index`.

**Violated invariant.**
- Variadic plan §1 (lines 43–50): forms outside the language "produce a positioned error, not undefined behavior … Nothing is silently dropped."
- The freeze (plan line 218).
- R6: "the expression syntax the backends walk" (line 132) is kept.

**Reproduction (derived).**
- **Pack index.** `module U { predicate P(x:Integer) = x...[0] == 1; }` parses under D1.
  - Predicates are callable kinds (model.py 155), so `check_symbol` evaluates the body (semantics.py 957–965).
  - The comparison branch evaluates `x...[0]`. The `pack_index` step falls through the loop, and the result is the type of `x`. No diagnostic is raised; D5 requires `E_EXPANSION_NOT_PACK`.
  - The graph adapter then presents the operand as a `_Name` for `x`.
- **Pack formals.**
  - `module F[public ...A] {}` and `module F[...A, ...B] {}` are accepted with zero formals. Section 7 and D2 require `E_PACK_PUBLIC` and `E_PACK_MULTIPLE`.
  - `module F[...A, type T] {}` is accepted with `T` as the only formal. D2 requires `E_PACK_POSITION`.

Before 3e7dbbe all of these were syntax errors. With the grammar change alone, the old `reference_spine` would have raised `CSTError`, which surfaces as `E_INTERNAL` through `validator.py` 49. `tests/test_pack_syntax.py` covers parsing only.

**Impact.** Until the Phase 7 switch-over, the supported `check`, `resolve_garns` and `from_documents` on public main:
- accept some invalid variadic programs with a wrong meaning;
- misrepresent their expressions to backends.

No existing program is affected (plan line 99).

**Remedy.**
- Until the Rust resolver is wired in, reject every D1 role (`pack_parameter`, `pack_expansion`, `pack_index`) in the Python frontend with one positioned diagnostic that uses an existing code, for example `E_UNSUPPORTED_REFERENCE_CONTEXT`.
- Give step-kind dispatch a default branch that raises an error.

This is a reference fix the freeze allows, and the baseline is unaffected.

**Closure test.**
- Every accepted form in `test_pack_syntax.py`, plus the three programs above, gets a positioned error from `check` and from `resolve_garns`.
- The harness still shows 0 differences on the baseline.

### [P2-5] The depth counter does not bound stack use per counted level, so 16 KB per level does not make overflow impossible by construction

**Location.** 6f7fa8e `native/resolver/src/prototype.rs`.
- `member` (630–655) is the only place `depth` increases.
- The uncounted recursion `eval` (381–411) → `path` (427–449) → `apply` (470–509) → `actuals` (453–468) → `eval` runs once for every nested application in an alias body.
- `STACK_BYTES_PER_LEVEL` is 16 KiB (719); `resolve` is at 722–739.
- Gate decision 3 (lines 105–107) sizes the thread at 16 KB per level against a measured 1.0–1.3 KB.

**Violated invariant.** R4 (plan 111–115): "A depth counter raises the budget diagnostic before the stack can run out … impossible by construction."

**State sequence.**
1. An alias body such as `public alias T = Box[Box[…Box[C[N-1].T]…]]`, with k nested applications, keeps about 4k extra frames live at every counted level.
2. Each nesting costs 4 CST levels: `boolean_sequence`, `path`, `postfix_part`, `bracket_arguments` (grammar 162, 196, 211, 384). With `MAX_CST_DEPTH = 128` (syntax lib.rs 56), about 30 nestings are possible.
3. Measured here, the 4-frame cycle for k = 1 costs 928 B, about 230 B per frame. Extrapolating, roughly 17 nestings exceed 16 KiB per level.
4. At the default limit the reservation is 65,536 × 16 KiB + 16 MiB ≈ 1.02 GiB. A program at that nesting overflows after about 1.02 GiB ÷ (per-level cost) levels, before the counter fires, and aborts the process.

This was not executed, because no custom probe was allowed. Both measured shapes (gate0.rs 11–27) have k = 1. The measurement is release-only, while `cargo test` builds in debug mode.

**Impact.**
- The safety margin adopted at this gate is unverified for shapes the prototype already supports.
- Decision 3 plans to "re-measure its own cost per level". If that again measures typical shapes, it repeats the gap.

**Remedy.** Choose one:
- State the sizing rule as: reservation ≥ limit × (worst-case stack per counted level) + margin. The worst case must include the maximal source-shaped nesting between counted entries, measured in every build profile that runs depth tests.
- Or count every repeating entry (application, evaluation) against the depth counter.

This changes the evidence and what the counter covers only; plain recursion on a sized thread stays as decided.

**Closure test.** A maximal-nesting variant of the chain is added to gate0 and to the depth tests. Run in debug and release at the default limit and at limit + 1, it gives the budget diagnostic with no abort.

### [P2-6] The protection boundary (sized thread plus panic catch) covers only resolution; walks over results and accessors run unprotected on the Python thread

**Location.**
- `prototype.rs` `resolve` (722–739):
  - parsing runs on the caller's thread (724);
  - the sized thread and the `join` wrap only `Resolver::run`;
  - the panic payload is discarded (737).
- `Outcome::render` (108–126) recurses through nested instance terms.
- `native/parser/src/prototype.rs`:
  - `summary` (32–59) calls `render` at line 42, on the Python thread, for every mode (line 99);
  - `prototype_resolve` maps the resolver's error to `ValueError` (line 96).
- Gate decision 1 (lines 98–100) adopts lazy PyO3 accessors.

**Violated invariant.**
- R4: "A stack overflow aborts the process … must be impossible by construction."
- R8: "a panic never escapes to Python … becomes … E_INTERNAL".
- Depth findings §1.2 (line 59) lists walks over argument terms as recursion that grows with depth. §1.5 (line 133) records a Windows main-thread overflow at 10,000 levels.

**Reproduction (derived).**
1. Take this program, P:
   ```
   module Box[type T] {}
   module C[value N:Integer] {public alias T = Box[C[N-1].T]}
   specialize module C[0] {public alias T = Integer}
   module Use[type V] {}
   create Use[C[60000].T] as k
   ```
2. Call `_garns_native.prototype_resolve(P)` with the default `max_depth` (65,536). Resolution succeeds on the sized thread (60,001 counted levels).
3. `summary` then calls `render` on `Use[Box^60000[Integer]]`. That is about 60,000 nested recursive calls, each with its collect and closure frames, on the Python thread. The default stack there is about 8 MiB on Linux and macOS (`ulimit -s` = 8176 KiB here) and smaller on Windows.
4. The stack overflows and the process aborts. No exception is raised and no `E_INTERNAL` is produced.
5. Separately, a panic in `summary`, in `copy` or in any `#[pymethods]` accessor surfaces as PyO3 `PanicException`. That is a `BaseException`, which `validator.py`'s `except Exception` (line 49) does not catch.

**Impact.**
- The production wheel exports a function that can kill the host Python process on a well-formed program within the depth limit and within the prototype's own supported shapes.
- Decision 1 runs every graph accessor on the caller's thread, so the real adapter inherits this gap unless the text forbids it.
- The crate README (line 54) still describes the extension as parse-only.

**Remedy.**
- Require that every recursive traversal of resolver results (rendering, copying, adapter accessors) runs inside the same sized, panic-catching boundary, or is bounded by the depth limit.
- Move `summary`'s rendering into the resolver thread's work.
- Convert panics in every binding entry point to `E_INTERNAL`, keeping the payload text.
- Correct the README.

**Closure test.**
- The Box program at 60,000 levels returns normally through `prototype_resolve`.
- A panic injected in an accessor yields `E_INTERNAL`, not `PanicException`.

### [P2-7] "Go" was declared with the handoff target missed at 1,024 levels, and the target was narrowed after measurement

**Location.**
- Gate line 88: "met with the lazy handle from 4,096 levels up; at 1,024 a fixed cost of a few ms dominates".
- Gate line 94: "Decision: go".
- Gate lines 98–100: decision 1, "cheaper option in every measurement".
- Plan lines 237–238.

**Violated invariant.** The plan's Phase 1 go/no-go: "a handoff that adds at most 20% to resolution time on the prototype programs. Missing a target means stopping to re-plan, not lowering the target quietly." The operator's instruction to continue unless an issue is architectural (gate lines 10–11) does not waive a go/no-go criterion, and the handoff design is itself architectural (plan §4, open decision 1).

**State sequence.**
1. 1,024 is one of the four measured prototype sizes, and the target is missed there.
2. The gate restricts the criterion to 4,096 levels and above, and declares go without an operator ruling.
3. The 1,024 numbers are not reported.
4. The measured handoff includes `summary`, which finds each creation's term by scanning every term (parser/src/prototype.rs line 41). That is O(creations × terms), and the prototype programs have one creation each, so the measurement cannot show it.
5. Most existing programs, single-line unit tests, produce results far smaller than the 1,024-level prototype results. The regime where the fixed cost dominates is therefore the common case, and it is neither measured nor explained.

**Impact.**
- Decision 1, and the Phase 6 adapter built on it, rest on evidence that excludes realistic result sizes.
- The text allows later gates to narrow their criteria the same way.
- The go hides the safety obligation that decision 1 carries (P2-6).

**Remedy.**
- Record the 1,024 numbers as a missed target.
- Measure the handoff on realistic result sizes (for example the public applications) and explain the fixed cost.
- Obtain and record an operator ruling, either a size-qualified target or a re-plan, before decision 1 is relied on.

**Closure test.** The revised gate shows the 1,024 row, the realistic-size measurement and the operator ruling. The go/no-go row says "met" only against the ruled target.

### [P3-1] The baseline cannot be verified later, and following the documented re-record steps no longer recreates the original environment

**Location.** Log (46c327e) lines 159–178; gate lines 38–39.

**Violated invariant.** Plan Phase 0 ("Record the harness baseline … at a fixed commit") and R3, which needs a target that can be verified.

**Evidence.**
- No recording, digest or file size is kept.
- The wheel is identified as `0.1.0`, a version that never changes (the workspace version).
- At 2382018, auto mode falls back to Lark on a grammar-fingerprint mismatch (`parser.py` 101–123, `native_parser.py` 58–64). The lane's wheel has since been rebuilt for D1. Re-recording at 2382018 today would therefore parse with Lark, and the native class in `tests/test_native_parser.py` would run and fail with `NativeUnavailable`.

**Impact.** The original environment cannot be recreated without rebuilding the wheel at 2382018, a step the log omits. With no digest, nobody can confirm that any re-recording equals the original baseline.

**Remedy.**
- Log, for each recording: a SHA-256 (or one over the sorted `(test, index, route, hash)` list), the call count per route, the parser engine used and the wheel's grammar fingerprint.
- Document the wheel rebuild at 2382018, or pin `GARNS_PARSER_ENGINE`.

**Closure test.** A re-record by the documented procedure matches the logged digests.

### [P3-2] The Phase 0 freeze is undefined, unenforced, and contradicted by the object's own Phase 1 edits

**Location.** Plan line 218; log lines 180–183.

**Evidence.**
- After e3a3472, commit 3e7dbbe changes `garns/grammar.lark` (new syntax reaching the supported validator) and `garns/cst.py` (a new public step kind). Neither is one of "the Phase 0 items above" or a reference fix.
- There is no list of frozen paths, no definition of "feature" and no check.
- The harness cannot see new syntax, because no recorded program uses it.
- Open decision 4 leaves other lanes unbound.

**Impact.** The freeze did not prevent P2-4, and future feature drift in the Python frontend would go undetected.

**Remedy.** Define the freeze as a list of paths plus the allowed change classes: R8 fixes, the listed canonicalization, and D1 grammar with fail-closed handling. Log every post-freeze Python change with its class.

**Closure test.** A checklist item or test flags any unlisted change to a frozen path.

### [P3-3] Requirement-level plan edits were committed under a status line that says "approved by the operator in full"

**Location.** 46c327e diff of the plan:
- line 3, the status line;
- lines 108–109, the new code `E_INHERITANCE_LIMIT`;
- lines 200–204, canonicalization moved into the harness and widened to `selection_trace`, `template_applications` and `candidate_rejections`;
- §8 lines 308–311, not updated and now contradictory.

**Violated invariant.** Requirement provenance (the common check and the workspace `AGENTS.md` scope rule). R6 lists diagnostic codes as external contracts.

**Evidence.** The pre-approval text (ad0cc73) deduplicated and content-ordered five logs in the report itself. Log §3 and §2 disclose the deviation and the new code, but no operator approval of either is recorded.

**Impact.** An auditor cannot tell operator-approved requirements from agent adjustments. The adjustment also replaced an approved, verifiable change in report order with an order nobody checks, which feeds P2-3.

**Remedy.** Mark every post-approval edit with its date and status (pending, or confirmed with a reference). Reconcile §8. Obtain confirmation for `E_INHERITANCE_LIMIT` and for the harness-side comparison.

**Closure test.** Every requirement-level change after the approval line carries an approval reference.

### [P3-4] R3 has no exception category for P0-1 outcomes, and the carry-over test pins every routes-disagree case unconditionally, including a known defect

**Location.**
- Plan R3, lines 87–97. The only exceptions are retired candidate tests, depth-limit tests and R8 fixes.
- Plan open decision 6, lines 325–327.
- `tests/test_candidate_carryover.py` 27–33 applies the same assertion to all 198 cases.
- The fixture case `type X=Y type Y=X` has `promoted_codes: []` and `routes_disagree: true`.
- Log lines 156–157 say this case "looks like a defect in the promoted route either way".

**State sequence.**
1. The operator rules a P0-1 case for the candidate rule, or someone fixes case 5.
2. The Rust implementation then fails the carry-over test and shows harness differences.
3. R3 permits neither, so the only way forward is an unrecorded amendment.

**Impact.** The parity target requires reproducing silent acceptance of a type cycle. The `routes_disagree` flag has no effect on the assertion.

**Remedy.** Add "decided P0-1 differences, listed like R8" to R3. Give routes-disagree cases a decision field that the test requires once Phase 3 starts.

**Closure test.** After the Phase 3 marker, the carry-over test fails for any routes-disagree case without a decision, and R3 lists the category.

### [P3-5] Thread-spawn failure has no specified degraded behaviour, and the default limit reserves about 1.02 GiB per resolution

**Location.** `prototype.rs` 717–739; gate decision 3; plan R4, which sets no upper bound on the option and no rule for spawn failure.

**Evidence.**
- Each call reserves 65,536 × 16,384 + 16,777,216 = 1,090,519,040 bytes.
- `spawn_scoped` fails in any of these environments:
  - an address-space limit (RLIMIT_AS) below the reservation plus the process size;
  - strict memory overcommit;
  - a 32-bit address space.

  Every resolution then returns "cannot start the resolution thread", which the binding raises as `ValueError`.
- Rust 1.96 std returns an error instead of panicking (unix.rs 71–93). No `rust-toolchain` file pins that behaviour.

**Impact.** In constrained CI or containers, the future resolver fails every check at default settings. The user sees an internal-style error rather than a positioned diagnostic naming `--max-template-depth`.

**Remedy.** Specify the spawn-failure diagnostic, naming the limit and the option. State the platform assumption. Consider capping the option. Pin the toolchain.

**Closure test.** An injected spawn failure (for example, an unreservable limit) yields the specified diagnostic, with no panic and no abort.

### [P3-6] Pack interning becomes quadratic under hash collisions that can be deliberately constructed

**Location.** `native/resolver/src/packs.rs`:
- line 15: a fixed odd base, arithmetic modulo 2^64;
- lines 60–65: the slice hash;
- lines 88–111: every slice with an equal hash is compared against all earlier candidates.

**Violated invariant.** R1 (plan 46–63): no algorithm worse than O(n log n) without a documented exception.

**Evidence.**
- Take a Thue–Morse word t_k over two term IDs and its complement. Then H(t_k) − H(comp t_k) = (x − y)·∏_{n<k}(B^{2^n} − 1).
- For odd B and n ≥ 1, B^{2^n} − 1 is divisible by 2^{n+2}. At k = 10 the product is therefore divisible by 2^64, so packs of length 1,024 (an R2 test size) collide.
- Substituting colliding blocks inside longer packs gives 2^m distinct packs with equal hashes. Interning m′ of them costs Θ(m′²·L) element comparisons.
- Concatenation and elementwise expansion can build such packs from small source programs.

Correctness holds, because a full comparison runs whenever hashes match.

**Impact.** A denial-of-service-class slowdown that the depth limit does not bound.

**Remedy.** Use a deterministic hash that resists collisions, for example by adding a second modulus 2^61 − 1 with a fixed base (R5 forbids randomness). Otherwise, document an R1 exception with a bound and a growth test.

**Closure test.** Interning many colliding Thue–Morse-derived packs keeps comparison counts linear, or within the documented bound.

## 2. Invariant analysis

**Valid pre-D1 programs parse identically.** Holds.
- The strict LALR check runs on every uncached `make_parser` (parser.py 71–74).
- An unambiguous LALR grammar that extends the old one preserves every old derivation.
- `...` cannot appear in an old valid program. Every `.` is followed by a name or by `*` (grammar 211, 290, 406, 724, and `WILDCARD_SUFFIX` at 786). `NUMBER` needs a digit after `.` (391).
- The native lexer's terminal order is copied from Lark's per-state lexer (generate_native_parser.py 120–125, tested by test_generation.py 35–48).

Some acceptance-5.1 forms are untested, so the gate's "every new form" (lines 43–45) overstates the evidence. This is not a separate finding:
- `... Args`;
- `Args...[0]` inside an argument list;
- `Box[Args]...[0]`;
- `C[N > 0]` inside an expansion;
- `M.enabled` next to `Args...`;
- `.*` imports;
- `...` in a record body.

**Previously invalid programs.** These now parse and reach the Python validator (P2-4).

**Native CST depth limit and its diagnostics.** Unchanged.
- The linear tracking gives the same depth for every node within the limit.
- Propagation past the limit is at least as strict as before.
- The sticky `depth_limit` flag still yields `Failure::Limit`.
- The grammar has 0 `?_` rules, so the only edge case cannot arise.
- The Lark path is untouched.
- The exact boundary (128 against 129) is not pinned by a test; the safety tests use depth 500.

**Huge-integer encoding.** Sound. `{'__bigint__': hex}` is exact, cannot collide with canonical integers, strings or `__dict__` maps, and has its own ordering key.

**Harness determinism.** Backed by a check that would fail, but only for one environment.
- The two-run comparison would fail on any drift, with the hash seed pinned (`PYTHONHASHSEED=0`).
- It was not checked across seeds or machines.
- `relation_references` is compared in insertion order, because all its keys look alike (`'<sha>'`) to the sort. It therefore depends on visiting order. This produces spurious differences for Rust rather than hiding real ones.

**Harness sensitivity.** Not demonstrated for the parity fields (P2-2, P2-3).
- `VIEW_LIMIT = 50,000` truncation is not reported by `compare`.
- Whether any corpus graph walk was truncated is unknown.

**`resolutions` canonicalization.** It counts distinct `(file, symbol name)` pairs (resolver.py 436), not "distinct resolved references" as plan lines 198–199 and log lines 62–64 say. No code consumer reads the field, and a mismatch would show up as a harness difference, so this is not a finding.

**Pack identity.** Exact, because hash matches are confirmed by a full comparison (packs.rs 101). Its cost is not robust against collisions (P3-6).

**Depth counter prevents overflow.** Holds only for the counted recursion, and only if the cost per level is bounded (P2-5). Code outside the sized thread is not protected (P2-6).

**Panics become `E_INTERNAL`.** Only for panics on the resolver thread, and the payload is discarded (P2-6).

**Go/no-go numbers.**
- Stack and time targets are also met on this host: 928 B per level and at most 11.3 µs per level. The counters grow linearly.
- `gate0` subtracts a separately measured parse from a total that parses again, so peeling `resolve_ms` at 1,024 ranged from 0.3 to 5.4 ms across runs.
- The handoff could not be reproduced here (P2-7).

**New Rust dependencies.** None (`Cargo.lock` diff).

**Freeze.** Not honoured as worded, and not enforceable as written (P3-2).

## 3. Risks and next action

**Next action.** Fix P2-1 to P2-7. Each is a bounded text or code change, and none touches a recorded program. Then run a re-review, as remediation round 1 of at most 2.

**Risks to watch (not findings).**
- 6dd92bc calls the uncached, recursive `Ref.identity()` at every `canonical` step. The log itself (lines 36–39) calls identity in hot guards "not viable in Python", and no before/after wall-clock time was recorded.
- Frame sizes in debug builds may be larger than the release-measured factor assumes.
- Deferred graph walks run after the test ends, so they can observe state the test mutated later.

**Out-of-scope observation.** This does not block the requested outcome.
- **Observation:** all seven commits, 8042c21 included, carry a `Co-Authored-By: Claude …` trailer (`git log -1 --format=%B <sha>`). The operator's standing commit-message rule forbids AI attribution trailers.
- **Evidence:** the commits are on `origin/main` (`git branch -r --contains 6f7fa8e`).
- **Impact:** published history carries attribution the operator has prohibited. Removing it would mean rewriting published history.
- **Suggested improvement:** the operator decides whether any action is wanted, and the lane environment's commit-attribution settings are made to comply for future commits.
