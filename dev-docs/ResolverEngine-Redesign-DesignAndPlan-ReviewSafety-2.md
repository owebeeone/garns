# ResolverEngine-Redesign-DesignAndPlan — SAFETY-AXIS REVIEW, ROUND 2

**Review object:** `/Volumes/projects/limbo/garns-wz/garns/dev-docs/ResolverEngine-Redesign-DesignAndPlan-DRAFT.md`, sha256 `97da2678bd70ae982acac87d6184f3ee327cb0f11b6e4c51209a3f462b66dfb6`, revision 2 (954 lines), dated 15 November 2026, uncommitted.
**Baseline:** garns `c9255ad5e2ee0a01e610a49c9dee29b932d5c471`. Sources were read only through `git show` / `git grep` / `git ls-tree` in `/Volumes/projects/limbo/garns-wz-resolver-unification/garns` and through the plain-file export `…/scratchpad/review/snap-c9255ad/`. The three non-commit test files and `native/target/` were ignored. No code or tests were read from the lane working tree.
**Date:** 15 November 2026
**Axis:** SAFETY. This axis asks what the text permits to go wrong: degraded and mixed-version paths, irreversible steps, stuck states, gates that pass falsely, and widened blast radius. The review is independent, adversarial and read-only. It is by a fresh reviewer replacing the round-1 Safety reviewer. The other axis runs in parallel, and nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — 0 P0, 0 P1, 4 P2 (two are round-1 residuals, two are new), 9 P3. Every new finding is NEW-NON-ARCHITECTURAL. I pre-commit to GO on a revision that resolves P2-3, P2-7, P2-11 and P2-12 as specified.

---

## Prior-finding closure table

| ID | Disposition claimed | Verified on revision 2 | Status |
|---|---|---|---|
| P2-1 | §2.9 inbound-dependency disposition | Every `garns_resolver::` path used by `native/parser/src` is kept: `prototype`, `stack::{guard,reservation}`, `declarations::core_dump`, `resolved_graph::*` and `route_audit()`. `prototype.rs` is kept. `RouteAudit` is kept, and the facade increments `scheduler["entry"]`. That satisfies `test_resolved_graph_native.py:161, 230-240` and `build.rs:224`. No step edits a reference-only path. | **Closed** (one residual on `native/resolver/tests` only: P3-12) |
| P2-2 | `cst`/`intern`/`stack` move with `declarations/` | `declarations/**` uses only `crate::{intern,stack,cst}` (24 sites). The kernel files use only `crate::{intern,packs,declarations::model}`. The DAG is acyclic. There are 14 `pub(crate)` items, and none of `impl`, `macro_rules!` or `include!` crosses the boundary. | **Closed** |
| P2-3 | Hook at `resolve_scheduled`/`apply_scheduled`; 339 S/H tests; coverage table | Holds for the 339 support/helper tests. It does not hold for the graph and application entries the text claims: their sessions are created at `resolved_graph/build.rs:126` with no document registration, `Source::Apply(TermId, u32)` cannot be named by `QueryRef`, and the case model has no graph mode. | **Partly closed — residual P2 (below)** |
| P2-4 | Session parameters, scripts, computed order class | `g6au_nested_supports_resources.rs:220-240` is expressible and computes as `OracleOrderDependent` with per-position expectations. | **Closed** for its counterexample; the order-class computation itself is defective (P2-11) |
| P2-5 | Id-free rendering of 23 variants, class, equivalence | 23 variants are confirmed (`model.rs:75-168`) and `Store::equivalent` exists (`:689`). Within one session in recorded order, the cited `assert_ne!` pairs differ in `class`. | **Closed within a session**. Cross-order comparison is defective (P2-11). Constraint spelling is unreadable within the edit budget (P3-8). |
| P2-6 | Four ledger classes, states, 5.2 precondition, 6.1 | Present: who files, evidence, who closes, states, the 5.2 precondition, and 6.1 with its no-finish rule. | **Closed**. Applying it creates P3-14 and P3-15. |
| P2-7 | `Work` record, named generators, numeric bound, negative control | The bound is numeric and step 1.2 has a quadratic negative control. However, the Phase 3 gate criterion covers "the slice cases' generators", and the slice set contains no generator. | **Partly closed — residual P2 (below)** |
| P2-8 | Lint scope, detection and exemptions | Scope is stated and exemptions are listed by path. Carried `model.rs` and `execution/tests.rs` still violate rules that no listed edit or exemption covers (P3-11). The detection method contradicts three rules (P3-10). | **Partly closed** (residual P3) |
| P2-9 | 24 session probes, time box, lint rule, 3.7 input | Each gate row names its artefact. The graph-probe "graph mode" is undefined and is carried under P2-3. | **Closed** (except as noted) |
| P2-10 | Facet atom; failure actions; Phase 3–5 rule; fallback plan | The concept-permission case is in §2.7 and step 1.2. Every phase exit has a failure action. The gate failure path returns to the owner with step 3.7's result. | **Closed** |
| P3-1 | Targets reported; totals reconciled; 5.3 split | Phase 3 sums to 2,900 and Phase 4 to 8,050. | **Closed** |
| P3-2 | Ordering and owners | Steps 2.4, 2.5 and 2.6 are still coupled. Phase 2 names no shared-file owner. Step 1.2 has three goals in 900 lines. | **Partly closed** (P3-16) |
| P3-3 | Copies until 5.2 | Stated in §2.2. | **Closed** |
| P3-4 | Commit per step; push only via gwz on request; no merge or tag | Stated. Minor gap: c9255ad is absent from the `garns-wz/garns` clone (`rev-parse` fails), so step 0.1 implies a fetch of `codex/resolver-unification` that it does not name. | **Closed** |
| P3-5 | Manifests, lock file, whole-crate oracle with four edits, dependency check | Stated, but the four edits cannot produce a building oracle as written (P3-8). | **Partly closed** |
| P3-6 | 5.2 runs 5.4's checks before commit; revert as rollback | The rule is stated but cannot be executed: the 5.4 golden check cannot run on the 5.2 candidate. | **Partly closed — see P2-12** |
| P3-7 | 74 in-source tests; 575 composition | 74 tests are accounted for. (The 575 figure includes values and syntax, so "the oracle's suite" is slightly mislabelled.) | **Closed** |

## Changed-range analysis

Revision 2 rewrites §§0–7. The material changes are:
- the atom becomes `(InputPath, Facet)` with R1–R21, a `Failure` of conditions, `classify`/`close`/`any`, and `Lifetime {Stable, Run}` replacing `Abort` and the reuse flags;
- the crate table is relaid;
- the oracle becomes an in-workspace whole-crate copy with four edits;
- capture moves to `resolve_scheduled`/`apply_scheduled`;
- the case model gains scripts and order classes, and the observation gains a `class` column;
- the ledger has four classes;
- the `Work` record and growth bound are new, as are the lint home and scope;
- step 5.2 becomes a prepared change;
- DR-10 to DR-12 are new.

Everything new falls within the RemPlan dispositions except the two items the RemPlan itself flags. I attacked both:
- **`Lifetime`.** The concept non-flip at `g6au_retained_concept_resources.rs:291-298` is consistent with it. `Countdown[8]` memoised still leaves 88 levels for `Countdown[96]` at limit 64, whereas the alias flip has 48 of 96 left. No defect.
- **DR-12.** The default keeps both c9255ad behaviours and is gated before step 4.6. No blast-radius change.

No new architectural root cause was found on this axis. The four P2s and nine P3s are text-fixable defects in the test net, the cutover sequence and step specification.

## 0. Evidence base

No cargo, pytest, build, write or fetch was run.

**Tuple.** `shasum -a 256` of the object, RemPlan, both round-1 reports, revision 1 and the five fact sheets matched the pinned values at the start and at the end.

**Repository state**
- `garns-wz-resolver-unification/garns` has c9255ad, `codex/resolver-unification` and `preserve/…` locally and on origin.
- `garns-wz/garns` is at `e6f7502` with only `main`. `rev-parse c9255ad` fails there.

**Documents read**
- The object in full.
- The RemPlan, the round-1 Safety report in full, and the Consistency report by reference.
- `surface-and-crates.md` §§1–5; `test-capture-inventory.md` in full; `pinned-cases.md` (h) and (i).
- Revision 1 §2.3–2.4 and its headings.
- `AGENTS.md`, `AGENTS_GWZ.md` and `garns/AGENTS.md`.

**Code at c9255ad**
- Manifests:
  - `native/Cargo.toml`;
  - `native/resolver/Cargo.toml` (no `[lib]`, no build script, no `links`).
- Resolver sources:
  - `src/lib.rs` and `src/stack.rs` (in full);
  - `templates/resolve.rs:25-110` and `:175-300`;
  - `RS/source_task.rs:1-175`;
  - `model.rs:1-200`, `:525-600` and `:680-1000`, plus the method list;
  - `binding.rs:1-40` and `:450-495`;
  - `matching.rs:580-640` and `:1095-1110`;
  - `packs.rs:925-960` and its counting `Cell` sites;
  - `application.rs:95-135`; `resolved_graph/build.rs:100-140` and `:215-230`.
- Tests:
  - `tests/support/mod.rs` (in full) and `support/graph_golden.rs` (in full);
  - `application_graph.rs:1-60`; `scheduler_variadics.rs:1-20` and `:520-560`; `template_goldens.rs:1-12`;
  - `resolved_graph.rs:50-62`, plus the three graph probe files at their scheduler lines;
  - `selection_records.rs:136-200`; `templates.rs:585-620`; `scheduler_growth.rs:15-70`; `g6au_retained_concept_resources.rs:236-302`;
  - `tests/test_resolved_graph_native.py:225-245`.

**Greps**
- `garns_resolver::` in tests and examples: 55 files, 4 of them examples.
- `pub(crate)`, `pub(super)`, `impl`, `macro_rules!`, `#[cfg` and `include!` in the moved and carried files.
- Banned words and `unreachable!` in the carried kernel files.
- Callers of `resolve_scheduled`, `apply_scheduled` and `Session::new`.
- `graph_golden::check` counts: `scheduler_variadics.rs` 20, `template_goldens.rs` 1, `resolved_graph.rs` 1.
- `dev-docs/RustResolver-DecisionRequests.md` D-rows.

## Problem, requirement provenance, and scope

**Requested outcome.** The operator asked for one document stating the failures exactly, a design, the use of the existing engine and tests as tests, and a phased plan (14–15 November). Markdown is authorised. Rebuild is permitted ("if we have to start from scratch, I'm okay with that").

| Component the steps change or create | Authority | Conclusion |
|---|---|---|
| `garns_decl`, `garns_kernel`, `garns_engine`, `garns_conformance` | DR-4 (accepted); §0 | Authorised. The step 2.1 move is feasible: 14 widenings, no foreign inherent impls, no cross-boundary macros or includes. |
| `native/oracle` whole-crate copy | Operator "use it kind of tests"; §0; §3.1 | Authorised. The edit budget is insufficient as written (P3-8). Copying in-repo test data and goldens has precedent (`tests/data`) and is not private material. |
| `native/Cargo.toml`, `Cargo.lock` | §0 | Authorised. No new external package: `garns_decl` needs `serde_json`, which is already locked. |
| `native/resolver/tests`, examples, `application.rs` tests | §0 "may change" | Authorised. Step 5.3b's "unchanged" claim is false (P3-12). |
| `native/parser`, `native/values`, `native/syntax`, Python, `tools/` | Reference-only | No step edits them. Step 5.4 asserts the parser is unchanged. The `tools/template_*.py` scripts are recorded as a follow-up. |
| Structure lint (std-only) | In scope under "precise, not bulky"; no `syn` | Authorised. It does not add a dependency. Defects are listed in P3-10 and P3-11. |
| DR-10 to DR-12 (new, not accepted) | Step 1.1 obtains them before steps 4.3, 4.6 and 4.10 | Their defaults keep c9255ad behaviour, and no scope widens. Correctly gated. |
| Branching, pushing, tags | §7, DR-5 | They match the standing git and gwz rules. Step 0.1 should name the fetch of `codex/resolver-unification` into the new lane. |

No unauthorised expansion or unsupported prerequisite was found. The blocking defects are about whether the net and the cutover work as written.

## 1. Findings

### [P2-3] (residual of round-1 P2-3) Graph and application sessions cannot be captured or replayed, so the `Source::Apply` route first meets the new engine at cutover

- **Location.**
  - §3.1 permitted edit 4;
  - §3.2 `Step { query: QueryRef, environment: EnvRef }`;
  - §3.4 coverage row "19 graph-golden tests and the 12 `application_graph.rs` tests — Captured at the session level";
  - Phase 0 exit ("The 2 graph-entry probes run through the adapter's graph mode");
  - the §2.9 family table;
  - step 5.4.
- **Violated invariant.** Every session-driven test the text lists as "Captured" yields a replayable case, and no engine route is first exercised after `templates/` is deleted.
- **State sequence.**
  1. Graph and application tests enter through `resolve_program` and `resolve_application_program` (`support/graph_golden.rs:17-22`; 13 calls in `application_graph.rs`). These build their own `Session` at `resolved_graph/build.rs:126`, not through `support::program`.
  2. Edit 4 registers documents only in `tests/support/mod.rs` and two named tests. The hook fires in these sessions with no documents, so any case it writes cannot be replayed.
  3. `apply_scheduled(receiver: TermId, at, scope, env)` (`source_task.rs:90-99`) runs `Source::Apply(TermId, u32)` (`:19`). Its only caller is `application.rs:126`. A `QueryRef` (file, line, column, alias name) cannot name the receiver term.
  4. The §2.9 family table maps no family to `Source::Apply`.
  5. The case model has no graph-request or graph-result form.
  6. `garns_conformance` does not depend on `garns_resolver`, so "graph mode" has nothing to call at step 5.4.
- **Impact.**
  - 31 tests and both graph-entry probes have no replayable case. Their zero is "explainable", so the Phase 0 exit passes.
  - Application-target completion has no case anywhere in Phases 3–4. It is first run at the 5.2 pre-commit check.
  - If it needs a family, that is a query-contract change. Under the Phase 3–5 rule, the plan then stops at cutover. This is the same failure mode round-1 P2-3 described, now for the graph and application routes.
- **Required correction.** Do one of the following, and in either case map `Source::Apply` in §2.9:
  - (a) Add a permitted edit that registers documents in the oracle's graph entry. Add to `Step` a graph form (a `RootRequest` list with rendered root outcomes) and an apply form (the receiver given as the result of an earlier script position).
  - (b) State that these 31 tests and the 2 probes are not captured. Then add a step before the Phase 4 exit that runs them against the new engine through a pre-cutover facade build (step 5.1 moved before the Phase 4 exit).
- **Closure test.** Either the step 0.3 coverage table shows replayable cases for `application_graph.rs` and the 19 golden tests, or the plan names the pre-5.2 step where those tests and both graph probes run against the new engine. `Source::Apply` appears in §2.9.

### [P2-7] (residual of round-1 P2-7) The Phase 3 growth criterion ranges over an empty set

- **Location.** Phase 3 gate row "Growth bound on the slice cases' generators"; the slice set; §3.7.
- **Violated invariant.** A go/no-go criterion fails when growth is super-linear.
- **Reproduction.**
  - The slice set is:
    - the 24 session probes;
    - D-9 rows from `probe_sources.rs:216-308`;
    - `g6au_admission.rs:63-87` and `:113-127`;
    - `scheduler_aliases.rs:144-182`;
    - three `scheduler_review_regressions.rs` ranges;
    - hand-written rows.
  - None of them comes from a growth generator. The growth tests in `probe_sources.rs` are at `:6, :55, :95, :143, :485…`, not `:216-308` (`test-capture-inventory.md` §6).
  - The criterion therefore evaluates nothing. Only step 1.2's standalone algebra module is bounded. Per-site projection and selection plumbing in the engine, where S7's 955 lines of rebasing and the hidden quadratic of `support/mod.rs:63-64` arose, is not measured before the gate.
- **Impact.** The owner rules go or no-go on about 8,050 further lines with no engine-level growth evidence. Super-linearity surfaces at the Phase 4 exit.
- **Required correction.**
  - Add named generators and sizes to the slice set, at least one per slice area. Candidates:
    - `scheduler_growth.rs` `work(n, "peel")` and `"forward"`;
    - `causal_work(n, "x14_projected")`;
    - `zip_failures/tests.rs:160`;
    - `selection_records.rs` `rejection_work`;
    - `g6au_nested_supports_growth.rs` `chain`.
  - State that a bound failure on any of them fails the gate.
- **Closure test.** The gate row names its generators. A deliberately quadratic per-site projection in the slice engine fails the gate.

### [P2-11] NEW-NON-ARCHITECTURAL — Observations are compared across orders by an order-dependent `class`, so almost every case becomes `OracleOrderDependent` and the three-order obligation disappears

- **Location.** §3.2 order class (line 606: "Independent when all three agree"); §3.3 (line 629: `class` numbers results "in order of first appearance"); Phase 0 exit; Phase 3 gate row 1; Phase 4 exit.
- **Violated invariant.** The order class reflects the oracle's semantics, not an artefact of numbering. For order-independent behaviour, the new engine must hold in all orders, cold and warm.
- **Reproduction.**
  - Take a script `[A, B]` with distinct results.
    - Recorded order gives classes `(0, 1)`.
    - Reverse order gives `B = 0, A = 1`.
    - One session per query gives `(0)` and `(0)`.
    - Compared as written, the three disagree, so the case is `OracleOrderDependent`.
  - This holds for every script with two or more distinct results. That is the dominant test form: "equality with a second query in the same session" (`test-capture-inventory.md` §3; for example `scheduler_components.rs:7-24`, `template_sources.rs:64-72`).
  - If "agree" instead means `result` only, the text never says so. Identity is then never compared outside recorded order, and the expected `class` for a reverse replay is undefined.
- **Impact.**
  - For nearly all captured cases, the new engine is checked only in recorded order. The differential cannot see order-dependence defects of the S1/S10/W2 kind.
  - The Phase 0 claim "reproduces 100% of Independent cases in three orders" becomes near-vacuous.
  - The Phase 4 exit and the 5.2 precondition pass with such defects present.
- **Required correction.**
  - Define the comparison per position on `result` and `dependent`.
  - Compare identity order-invariantly, as the partition of script positions induced by `class`, with `equivalent_to` as a relation between positions.
  - In one-session-per-query mode, compare `result` and `dependent` only.
  - Define `Independent` on that basis.
- **Closure test.**
  - `[A, B]` with distinct results classifies as `Independent`.
  - `scheduler_components.rs:13` (east ≠ west) is checked in reverse order.
  - `g6au_nested_supports_resources.rs:220-240` remains `OracleOrderDependent`.

### [P2-12] NEW-NON-ARCHITECTURAL — The 5.2 pre-commit check cannot run: 20 of 22 graph goldens live in a binary that does not compile until step 5.3a

- **Location.** Steps 5.2, 5.3a, 5.3b and 5.4; §2.9 facade fields; step 2.4.
- **Violated invariant.** A step's own completion rule must be executable. This was the remedy for round-1 P3-6.
- **State sequence.**
  1. Step 2.4 removes `Counters` from the kernel `Store`. The facade's `Session` exposes `core`, `store` and `route_audit`, but no `uses`.
  2. Step 5.2 deletes the old engine.
  3. `tests/support/mod.rs:67` (`let c = &s.store.counters;`) and `:78-83` (`s.uses.*`) no longer compile. Every `mod support;` binary fails to build.
  4. That includes `scheduler_variadics.rs` (`mod support;` at line 5; counters at `:66-69`), which holds 20 of the 22 `graph_golden::check` calls.
  5. Step 5.2 says: "Before committing, run step 5.4's checks on it. If they fail, it is not committed". The first 5.4 check is "graph goldens match". The re-expression that makes those files compile is step 5.3a, which comes after 5.2. Step 5.3b's "run unchanged" cannot hold for that file.
- **Impact.** One of three outcomes:
  - the cutover cannot be committed under its own rule (a stuck state);
  - 5.2 is committed with the product crate's tests unbuildable and 20 goldens unchecked, defeating P3-6;
  - 5.2 silently absorbs 5.3a, exceeding its figure and merging steps.
- **Required correction.**
  - Put the compile-level test adjustments into the 5.2 prepared change: `support/mod.rs`, and the 5.3a re-expression for the files that host goldens. Alternatively, move the golden checks into support-free binaries before 5.2.
  - State that 5.2's pre-commit check includes building `cargo test -p garns_resolver`.
  - Re-sequence 5.3a and 5.3b to match.
- **Closure test.** For the listed 5.2 change, every test binary that the 5.4 checks rely on compiles on the 5.2 candidate.

### [P3-8] NEW-NON-ARCHITECTURAL — The oracle's "exactly four permitted edits" cannot produce a building oracle, or the specified rendering

- **Location.** §3.1 (package renamed `garns_resolver_oracle`, "exactly four, made in step 0.1 and never again"); §3.3 rendering ("constraints by their spelling"); §2.2.
- **Evidence.**
  - `native/resolver/Cargo.toml` has no `[lib]` section, so renaming the package renames the library target. 55 test and example files (123 occurrences) import `garns_resolver::`, and all of them stop compiling.
  - Keeping `[lib] name = "garns_resolver"` avoids that. But it gives two workspace library targets with the same name, plus four duplicated example names, which produces cargo output-filename collisions. `garns_conformance` would then need a `package =` rename if it ever depends on both crates (step 5.4's graph probes).
  - `Store.constraint_spellings` is private (`model.rs:543`) and has no reader, so rendering spellings needs a fifth edit.
- **Consequence.** The implementer must break the "never again" rule or stop and ask.
- **Remedy.** State the `[lib]` name, the extern naming in `garns_conformance`, and either a reader edit or rendering constraints by term.

### [P3-9] NEW-NON-ARCHITECTURAL — The capture's operational contract is unspecified: naming, gating, location, neutrality, incomplete sessions

- **Location.** §3.4 Writer; Phase 0 exit.
- **Evidence.**
  - **Naming.** `stack::run` names its worker `"garns-resolver"` (`stack.rs:52`). Every support session runs on it, so "test thread name (which is the test name)" is false.
  - **Gating and location.**
    - No gate or output directory is stated.
    - The oracle is a workspace member, and `cargo test --release` from `native/` (`native/parser/README.md:42`) runs it.
    - Unlike `graph_golden.rs:67-71` ("ordinary test execution never rewrites evidence"), an always-on writer rewrites capture output on every routine run.
  - **Neutrality.**
    - Natural render paths move the oracle's own asserted counters:
      - `Store::binding` (`model.rs:895-909`) moves `environment_steps` and `binding_cache`;
      - pack iteration (`packs.rs:604-612`) moves `traversed_elements`.
    - Those counters are asserted by the oracle's own tests (`support::counters`; `scheduler_growth.rs` `counts`).
    - A broken assertion ends the session by panic, and it is recorded "incomplete".
    - No Phase 0 exit criterion rejects incomplete sessions or requires the instrumented suite to pass. Step 2.1 checks only later.
- **Consequence.** The corpus can be silently truncated or churned.
- **Remedy.**
  - Gate the writer by an environment variable and give it an explicit output directory.
  - Take the test name in support before `stack::run`.
  - Require renders to use non-counting accessors.
  - Add to the Phase 0 exit: the instrumented suite passes and there are zero incomplete sessions.

### [P3-10] NEW-NON-ARCHITECTURAL — The lint's detection method contradicts three of its rules, and its scope covers the crate that must compare codes

- **Location.** §3.10.
- **Evidence.**
  - "It blanks comments and strings, then matches". Yet three rules need exactly what is blanked:
    - "a string literal beginning `E_`";
    - "`.contains("UNSUPPORTED")`";
    - banned words "in … comments".
  - The scope includes `garns_conformance`, whose runner compares diagnostic `code` but not `message` (DR-8). Field-wise comparison is a `.code` operand in a comparison, and no exemption is listed.
- **Consequence.** Implemented literally, the S4 rule passes vacuously at the Phase 2 exit and the Phase 3 gate. Implemented correctly, the runner fails the lint.
- **Remedy.** Run the string and comment rules before blanking. Exempt or rescope the runner's DR-8 comparison by path, with a reason.

### [P3-11] (residual of round-1 P2-8) Carried kernel files are not lint-clean under the listed edits and exemptions

- **Location.** §2.10 edit lists; §3.10 kernel allow-list ("only … `packs.rs` (6) and `recipe_sets.rs` (1)"); Phase 2 exit.
- **Evidence.**
  - `model.rs` has `unreachable!` at `:295`, `:300` and `:374` (in `LayerIndex`, which is not removed by any edit).
  - Banned words remain in `model.rs`: `fn retained` at `:249`, with its call at `:913`, and comments at `:200`, `:248` and `:911`.
  - `execution/tests.rs:736` has a comment containing "retained".
  - None of these is in an edit list or an exemption.
- **Consequence.** "Lint clean with its listed exemptions" fails, or is met by unlisted edits.
- **Remedy.** Add these to the 2.4 and 2.3 edit lists, or to the allow-list with reasons.

### [P3-12] NEW-NON-ARCHITECTURAL — The facade obligations miss what steps 5.2 and 5.3b claim

- **Location.** §2.9 `RouteAudit` row; step 5.2 ("an instance-count accessor"); step 5.3b ("run unchanged").
- **Evidence.**
  - `resolved_graph.rs:61` asserts `scheduler["symbol"] > 0`. Indexing a `BTreeMap` with an absent key panics, and the facade writes only `"entry"`.
  - No `Store` instance-count accessor exists at c9255ad (see the `model.rs` method list), and no Phase 2 step adds one. Adding it in step 5.2 is a kernel change, which the Phase 3–5 rule says stops the plan.
- **Consequence.** Step 5.3b fails as written, and step 5.2 trips its own stop rule.
- **Remedy.** Add the accessor to step 2.4. Either list `resolved_graph.rs:61` as a test edit or have the facade record per-family keys.

### [P3-13] NEW-NON-ARCHITECTURAL — The 5.4 Python check can pass against a stale installed wheel

- **Location.** Step 5.4 ("The wheel builds with `--locked`. The Python unit suite passes."), which is used as 5.2's pre-commit check.
- **Evidence.** The suite imports `_garns_native` from the installed wheel (§3.1). Nothing requires installing the wheel just built.
- **Consequence.** An environment that still holds the c9255ad wheel passes vacuously. That is a mixed-version false pass at the step that deletes 31,648 lines.
- **Remedy.**
  - Install the built wheel into a fresh environment.
  - Assert the loaded extension's path, or a build identifier.
  - Then run the suite.

### [P3-14] NEW-NON-ARCHITECTURAL — The Phase 0 exit files W1 and W2 as "oracle wrong" without the decided rule §3.5 demands

- **Location.** Phase 0 exit ("the other 16 are marked 'oracle wrong' under W1–W3"); §3.5 (a rule-index gap does not count); §2.11.
- **Evidence.**
  - Only DR-7 (W3: `f5_`, 4 probes) is a decided rule.
  - The `bm4_` (W1) and `aa_` (W2) failures, 12 probes, cite no D-number, DR row or dated ruling.
  - `RustResolver-DecisionRequests.md` D-1 to D-27 contain none for either.
- **Consequence.** 12 entries stay "proposed". "A phase gate passes with no open or proposed entries" then fails at Phase 0, before step 1.1 can obtain a ruling.
- **Remedy.** Add a DR row for the W1 and W2 expectations (or cite the governing decided rules) and obtain it before the Phase 0 exit.

### [P3-15] NEW-NON-ARCHITECTURAL — The scope of the differential per phase and per step is undefined, and the rule-id requirement contradicts the case type

- **Location.** §3.5 ("The new engine runs every case"; the gate condition "no defects"); §3.11 ("Every case … cites a rule id"); §3.2 `rule: Option<RuleId>`; step 6.1; Phase 4 ("closes on its cases").
- **Evidence.**
  - At the Phase 3 gate, the thin engine fails every non-slice case. Read literally, the general gate condition makes the gate unpassable and contradicts the gate table.
  - `Captured` cases carry no rule until step 6.1, so a Phase 4 step cannot identify "its cases".
  - "A defect blocks its step" cannot be attributed to a step.
- **Consequence.** Step closure is unverifiable, and the corpus differences arrive en bloc at the Phase 4 exit.
- **Remedy.**
  - State the case set per phase: the slice set at Phase 3; at each Phase 4 step, authoritative cases by rule and captured cases by test file; everything at the Phase 4 exit.
  - Reconcile `Option<RuleId>` with §3.11.

### [P3-16] (residual of round-1 P3-2) Step structure: coupled "parallel" steps and multi-goal steps

- **Location.** Phase 2 steps 2.4, 2.5 and 2.6 (∥); steps 1.2 and 0.1.
- **Evidence.**
  - Step 2.4 splits `model.rs` and defines the `Work` record. Step 2.5's `matching.rs` (`use super::model::*`, `:10`) and step 2.6's `binding.rs` (`:3`) depend on both.
  - Phase 2 names no shared-file owner. The named owner files are engine files.
  - Step 1.2 holds three goals (algebra with laws, the §2.7 chains, the growth bound) in 900 lines.
  - Step 0.1 holds five goals.
  - The operator rule is one goal per step, with an aspirational budget under 500 lines.
- **Consequence.** The ∥ markers are false. The critical-path step cannot be split among agents.
- **Remedy.**
  - Order steps 2.5 and 2.6 after 2.4, or name the owner of the parent module and the work record.
  - Split step 1.2 into 1.2a, 1.2b and 1.2c, and split step 0.1.

## 2. Invariant analysis

**Attacks that failed (the text held)**
- **The step 2.1 move.**
  - Visibility: only the 14 listed `pub(crate)` items cross the boundary, and the `pub(super)` items are internal to `declarations`.
  - Coherence: there are no inherent or foreign-trait impls on the moved types elsewhere in the crate.
  - No `macro_rules!` or `include!` crosses the boundary. `garns_decl` needs only `garns_syntax` and `serde_json`.
  - The re-exports keep `crate::stack`, `cst`, `intern` and `declarations` resolvable for `prototype.rs`, `application.rs`, the old engine, the parser, the examples and the tests.
- **Owner's conditional-compilation rule.** Every `#[cfg(test)]` in the moved and carried files encloses a braced `mod tests { … }`. Compliant.
- **Parser and Python surface after cutover.** The `route_audit()` maps, the `entry > 0` count, observation not mutating the audit (`.py:238`), and imported graphs being empty are all preserved by §2.9.
- **Oracle copy mechanics.** Fixture paths keep the same depth. The child-process test uses `current_exe()`. The Python-spawning test path resolves.
- **Lifetime against pinned limits.** The alias case flips and the concept case does not (Countdown 8 against 96 at limit 64). Both are consistent with `Stable`/`Run`.
- **Renderer feasibility.** All 23 variants are reachable from the capture module if it is placed under `templates/` (`pub(super)` fields such as `selected` and `syntax_nodes`). The only exception is constraint spelling (P3-8).
- **Dependency closure.** The oracle is reachable only through `garns_conformance` as a dev-dependency. The wheel's closure excludes it. No new external package.
- **Disclosure.** The corpus derives from the repository's synthetic test programs. Committed goldens are precedent. No credential, private schema or history is involved.
- **Irreversibility.** Phases 0–4 leave the product engine untouched. Step 5.2 is one revertible commit on a feature branch. No merge, tag or unrequested push.
- **Stuck states with defined exits.** Each of the following has a defined failure action:
  - Phase 1 (returns to DR-1 and DR-2);
  - phase exits (return to the owner);
  - the gate (returns with step 3.7's result; the fallback needs its own plan);
  - Phase 6 not finishing (the oracle stays and rulings are reported).
- **DR-10 to DR-12.** The defaults preserve c9255ad behaviour and are gated before their steps, so they do not widen scope.

**Attacks that succeeded**

| Area | Findings |
|---|---|
| Completeness of the test net | P2-3, P3-9 |
| Integrity of the differential | P2-11, P3-14, P3-15 |
| Gates that pass falsely | P2-7, P3-10, P3-13 |
| Cutover executability | P2-12, P3-12 |
| Buildability as described | P3-8, P3-11 |
| Step rules | P3-16 |

## 3. Risks and next action

**Residual risks below the finding bar**
- **Growth generators.**
  - The capture cannot learn a generator's identity within the edit budget, so §3.7 implies porting about 40 file-local generators into `garns_conformance`. That work is unbudgeted.
  - `scheduler_growth.rs` reporting shapes measure `report_retained_proofs()`, which has no case form.
- **Bound exceptions.** "For every metric" has no exception mechanism. The carried pack store's `node_visits` is n log n by design (`packs.rs:950-953` allows 8×), and `ordering_pairs` is documented as quadratic (`templates.rs:597`).
- **Indefinite oracle.** If step 6.1 never finishes, every `cargo test` from `native/` runs about 560 more tests indefinitely. A `GARNS_UPDATE_GRAPH_GOLDENS=1` run also rewrites the "frozen" oracle's goldens.
- **Local-only lane commits.** Commits stay local until the owner asks for a push, so a lane cleanup is the main loss path.

**Next action.** Revise to resolve P2-3, P2-7, P2-11 and P2-12 as specified, taking the P3 items in the same pass. Resubmit the new hash for round-2 re-review on this axis. No phase should start from revision 2.
