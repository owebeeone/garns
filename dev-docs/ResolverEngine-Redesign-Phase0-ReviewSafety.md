# Resolver redesign Phase 0 exit — SAFETY-AXIS REVIEW

**Review object:** Phase 0 deliverable, garns c9255ad..cc14917, root 8b03a12
**Baseline:** lane `/Volumes/projects/limbo/garns-wz-resolver-redesign`. garns `cc14917368568ade611909342d669d633e7d7442`, root `8b03a1206771ed53676ac064a38927f7933f7cc1`. `git status --short` in garns was empty at the start and the end. The tuple did not move. Sources were read in the lane, and c9255ad content through `git show` / `git archive` into the scratch directory. The plan is checked at sha256 `cc294515924ade6a…3dc82e84`.
**Date:** 2026-11-15
**Axis:** SAFETY (evidence): what this test net lets go wrong. That means false confidence, lost obligations, wrong expectations, and gate conditions that can be met without the property they stand for. The review also performs the required ledger closure at the gate. Independent, adversarial, read-only. Filed verbatim by the lane owner.

**Verdict: GO** — 0 P0, 0 P1, 0 P2, 5 P3. All 19 proposed oracle-wrong entries pass the three closure tests and are CLOSED by this review (table in §0.3).

---

## 0. Evidence base

### 0.1 Commands run (all offline, outputs only in `…/scratchpad/review-p0-safety/`)

| Command | Result |
|---|---|
| `cargo build --offline --locked --bin garns_oracle_replay` [native/oracle] | up to date |
| `cargo test --offline --locked` [native/oracle], capture off | 563 passed, 0 failed, 1 ignored |
| `GARNS_CAPTURE_DIR=<scratch>/capture cargo test --offline --locked --no-fail-fast` [native/oracle] | 563 passed, 0 failed, 1 ignored. 1,273 files, 403 tests, 24,381 steps. **0 incomplete**, 0 `.tmp` left, 0 `garns capture:` fault lines. `git status` clean afterwards, so goldens and `tests/data` are unchanged |
| `classify_captured <scratch>/capture <scratch>/classified growth-tests.txt` [native] | "independent 970, order-dependent 16, excluded 287, errors 0". `diff -r` against the committed `conformance/cases/captured` gives **IDENTICAL**. The corpus is reproducible byte for byte from a fresh capture |
| Full conformance: `GARNS_ORACLE_REPLAY=$R GARNS_CASE_DIR=$PWD/conformance/cases/captured cargo test --offline -p garns_cases -p garns_conformance -- --nocapture` [native] | exit 0; all suites pass. Summary lines quoted below |
| `GARNS_GROWTH_CAPTURE=<scratch>/capture cargo test … --test growth generators_reproduce_their_captured_sessions` | 1 passed |
| `cargo run --offline -q -p garns_conformance --bin size_report -- $PWD` | cases 1213/800 (+51%); conformance 2555/2000 (+27%); steps as recorded |
| `cargo test --offline -p garns_resolver -p garns_values -p garns_syntax` [native] | 576 passed, 0 failed, 1 ignored |
| `cargo metadata --offline --no-deps` [native] | syntax, resolver, values, parser, cases, conformance; no oracle |
| `python3 -I baseline_measure.py <c9255ad export>/native/resolver …/tests` | 48 rows, identical to `baseline.md`. S11 = 58, and 57 excluding `stack.rs` |
| Hand-made replay requests (`tools/probe.py`, `runcase.py`, `od.py`) | see §0.3, §2 and the findings |

Quoted summary lines of the full conformance run:
- `165 cases, 19 failed; rows 140/140 pass; probes 10/26 pass` (`authoritative_cases_against_the_oracle ... ok`)
- `sample of 113 cases, 0 classified differently`
- `986 cases (970 independent, 16 order-dependent), 0 failed`
- `102 generators, 204 cases, 6 tests dropped`
- `204 generated cases against the oracle, 0 failed`
- `structure lint: 27 files`

### 0.2 Exit criteria (§4 Phase 0 "Exit"), reproduced

| Criterion | Reproduced? | Is the evidence the property or a proxy? |
|---|---|---|
| Capture on and off give the same result; 0 incomplete; goldens unchanged | Yes: 563/0/1 both ways, 0 incomplete, clean tree | Property |
| Every Independent case in 3 orders (cold and warm); every OracleOrderDependent case in recorded order | Yes: 986/986 | Property as the plan words it. Weakened for 12 order-dependent cases by dropping the warm pass and the agreeing positions (P3-3) |
| 140/140 rows | Yes | Property. Expectations are read from the oracle's copy of `tests/data/templates/*.expected`, which is byte-identical to c9255ad (`cmp` per file) |
| Probes 10/26; the 16 closed under DR-7 and DR-13 | Yes, 10/26. The 16 are closed in §0.3 | Property |
| Coverage table has no unexplained zero | Yes. Totals check: 343 + 60 + 86 = 489. 403 tests create session steps. The growth sessions are 204 mapped + 83 in dropped tests = 287 | Property, with plan-sanctioned deferred dispositions (§2) |
| Replay and runner classify a fixed sample identically | Yes: 113/113 | **Proxy.** Both use `garns_cases::order::classify` through the same `Replay`, so agreement holds by construction. The real evidence is `oracle_cases_reproduce` (986/986), which shows the runner's `check_case` accepts every case in its class |
| Oracle edits frozen | The edits match permitted edits 1–6 exactly (`diff -rq` of the c9255ad `native/resolver` export against `native/oracle`). Nothing under the reference-only paths changed | The freeze is prose only (P3-4) |

### 0.3 Ledger closure at the gate (plan §3.5)

Closure tests:
- (a) The rule is decided. DR-7 is accepted (plan §2.11). DR-12 and DR-13 were accepted on 2026-11-15 (Verdict lines 72-74, owner: "Accept all four"). D-25 was decided as option (a) in `RustResolver-DecisionRequests.md:279`, which reads "Member aliases are transparent to evidence. Concrete failures remain hard". Contract line 7 of `RustResolver-CausalContract.md` (status ACCEPTED) begins, verbatim, "Only an actual-argument-dependent failure in an allowed immediate context may reject a candidate". The same line contains "Mandatory independent-sibling validation still applies after a dependent failure".
- (b) The case's expectation follows from the rule as the plan states it.
- (c) The oracle's result was observed by replaying each case in all three orders, cold and warm (`ow_runs.txt`). It differs from the expectation as the entry says.

The probe programs and expectations were compared mechanically with every `check(...)` call in `evidence/gap_probable_defects.rs`: 26 tests, 30 calls, all equal.

| Entry | Case | (a) Rule | (b) Expectation follows | (c) Oracle observed | Decision |
|---|---|---|---|---|---|
| OW-01 | bm4 one-element | DR-13 | §1.1 W1 row: `Pair[Text, Integer]` | E_INTERNAL 2:48 "binder operand was not scheduled", every order | **CLOSE** |
| OW-02 | bm4 empty expansion | DR-13 | W1: `Pair[Integer, Text]` | E_INTERNAL 2:48, every order | **CLOSE** |
| OW-03 | bm4 written/expansion/written | DR-13 | W1: `Triple[Boolean, Text, Integer]` | E_INTERNAL 2:59, every order | **CLOSE** |
| OW-04 | bm4 value formals | DR-13 | W1 "value formals": `Pair[3, 7]` | E_INTERNAL 2:48, every order | **CLOSE** |
| OW-05 | bm4 `Lead[type A, ...Rest]` | DR-13 | W1: `Lead[Integer, Text]` | E_INTERNAL 2:48, every order | **CLOSE** |
| OW-06 | bm4 graph-entry subject, as a session query | DR-13 | `Pair[Text, Integer].Second` = `Integer` under W1 concatenation | E_INTERNAL 2:48, every order | **CLOSE** (the graph-level half remains owed at step 5.4) |
| OW-07 | f5 alias template, dependent failure first | DR-7 | Hard E_MEMBER. Plan §4 Phase 0 exit puts all 4 failing f5 tests under DR-7 | `Text` (fallback selected silently), every order | **CLOSE** |
| OW-08 | f5 member alias, As supplied | DR-7 | W3 as stated: hard E_MEMBER | `Text`, every order | **CLOSE** |
| OW-09 | f5 member alias, Bs supplied | DR-7 | Hard E_MEMBER | `Text`, every order | **CLOSE** |
| OW-10 | f5 two callers | DR-7 | Hard E_MEMBER for `A` (B is already correct) | `A` = `Text`; `B` = E_MEMBER 5:27, every order | **CLOSE** |
| OW-11 | aa alias argument (surface) | DR-13 | W2: same as direct, `Integer` / E_CONSTRAINT | E_INTERNAL 13:32 and 14:36 "structural compatibility …", every order | **CLOSE** |
| OW-12 | aa query-order | DR-13 | W2 ("the answer changes once the direct spelling has been asked") | `through` and `bad_through`: E_INTERNAL in reverse and alone, cold. Recorded order is correct | **CLOSE** |
| OW-13 | aa alias template | DR-13 | W2 "alias templates" | E_INTERNAL at all 4 positions, every order | **CLOSE** |
| OW-14 | aa signature | DR-13 | W2 "signature … constraints": E_CONSTRAINT as direct | E_INTERNAL 7:32 in reverse and alone, cold | **CLOSE** |
| OW-15 | aa record | DR-13 | W2 "record constraints": `Integer` as direct | E_INTERNAL 6:32 in reverse and alone, cold | **CLOSE** |
| OW-16 | aa graph entry, as a session query | DR-13 | W2: `through` = `Integer` | E_INTERNAL 14:32 in reverse and alone, cold | **CLOSE** (graph-level half at step 5.4) |
| OW-17 | `derivations/closed_member_probe` | D-25 | §2.7 revision-3 program 1. The `Missing.Key` failure inside `Read[Missing].Result` passes through the transparent member alias. It reads only the written `Missing`, not Closed's `M`, so it is concrete. D-25(a): "Concrete failures remain hard". Hard E_MEMBER. The plan also cites contract line 7; the single D-25 id is sufficient | `Text` (fallback `Closed.Result`), every order | **CLOSE** |
| OW-18 | `derivations/inherited_binding_at_candidate_probe` | DR-12 | §2.7 program 2. `Need[Missing]` is false at its instance boundary with an atom on the inherited `Y`. That atom is not owned at Select's candidate probe (DR-12), so the result is hard E_TEMPLATE_REQUIREMENT | `Text`, every order | **CLOSE** |
| OW-19 | `derivations/mandatory_boolean_operand` | contract line 7 | §2.7 program 3. The mandatory operand `Empty.Key` gives a closed E_MEMBER. "Mandatory independent-sibling validation still applies" makes it hard | `Text`, every order | **CLOSE** |

The lane owner applies these closures (`state: closed`, `closed_by`: this review). The ledger was not edited by this review.

## Problem, requirement provenance, and scope

- **Requested outcome:** the old engine made measurable through a neutral runner, with no engine code (plan §4 Phase 0, owner "Start Phase 0"). The authority chain was verified: plan rev 4 accepted; DR-10..13 accepted on 2026-11-15; step 0.1a's git operations authorised; one commit per step per §7.
- **Component authorisation:**
  - Oracle changes map exactly to permitted edits 1–6: hooks in `source_task.rs` (two calls), `build.rs` (two lines), `model.rs` accessor, `mod.rs` declaration, three test registrations, the bin, and the `Cargo`/lock/`.gitignore` files.
  - `git diff --stat c9255ad cc14917 -- native/resolver native/syntax native/parser native/values grammar tests frontend` is empty.
  - `native/Cargo.toml` changes only members and exclude. `native/Cargo.lock` gains only the two new packages.
  - `garns_cases` depends on `serde_json` only; `garns_conformance` on `garns_cases` and `serde_json`. No new external dependency.
- **Process rules:**
  - No AI attribution in any commit message, garns or root (`git log --format=%B` grep is empty).
  - No tag points at or contains the work.
  - No `origin/resolver-redesign` remote-tracking ref exists in either repository, so nothing was pushed or merged.
  - A sample of the documents in the captured application and visibility cases shows synthetic programs from the repository's own tests only (the matching words are module names such as `Secret`). No private application material.
  - The new Rust sources show no unbraced control-flow bodies and no `cfg` attributes (grep heuristic).
- **Additions to the plan's case model:**
  - `OrderClass::Unclassified`: harmless. `check_case` fails it.
  - `Case.complete`: harmless. Fails as `Incomplete`.
  - The EnvRef `Context` form: necessary. With the flat `E` form, 17 of 17 application sessions were ambiguous.
  - `Rendered::Stated`: necessary, because the oracle cannot supply full renderings where it is wrong. It is also a real contract change: stated positions take no part in `dependent` or identity comparison, and the form `ok` accepts any term. For the rows and probes this equals the source's strength (mechanically checked). Where it loses an outcome, see P3-1.
- **Out of scope, not reported:** line-count overruns; DR-2 and DR-8 re-confirmation; Phase 1+ scheduled work.

## 1. Findings

### P3-1 — `probe_sources/shared_constructor` generator states `ok`, so the source test's expected outcome is lost
- **Location:** `native/conformance/src/growth/sources.rs:77-83` (`.q("A", "ok")`). Recorded only as "the identity is not stated" in Phase0-Record step 0.7, "Stated forms cannot carry two assertions".
- **Invariant violated:** plan §3.7: "Each generator keeps its source test's expected outcome … A wrong outcome fails the gate row."
- **What the source asserts:** `probe_sources.rs:25-28` at c9255ad asserts `resolve(A) == resolve(B)` with `B = Integer`. The candidate's `X.Key` failure depends on Choose's own pack, so the candidate is rejected softly and the fallback `Integer` is selected. That is a contract-line-7 outcome.
- **Why it is lost:**
  - The raw result is an `Alias` whose environment holds n copies of an n-deep alias. It renders as `Oversize(limit=1048576)` at both n = 256 and n = 1024, so no summary exists.
  - The stated `ok` therefore accepts `Text`, which is the wrong-selection answer the test exists to forbid.
  - The growth sessions are excluded from the captured corpus, so no other case carries this outcome.
- **Reproduction:** `tools/probe.py` replay of the same program.
  - n = 2, 4 and 8: rendering length 2,319 / 7,733 / 28,955, and the target is the builtin `Integer`.
  - n = 256: rendering `Oversize(limit=1048576)`.
- **Impact:** an engine that picks the specialization wrongly passes this generator's outcome check. The bound is then applied to a wrong-outcome run.
- **Required correction:** keep the outcome executable. Either:
  - add an authored case of the same program at a small n (for example 4) that states `Integer` under contract line 7; or
  - state `Integer` and let the stated comparison read the alias target before the size cut.

  Also record the loss as an outcome loss, not only an identity loss.
- **Closure test:** the generator, or its sibling case, fails when the observation is `Text`. A one-line negative in `tests/growth.rs`, like the existing mutation checks, covers this.

### P3-2 — The §0 resolution of the constructed limit script leaves the plan's §2.8 cost table and derivation contradicted, and the case mislabelled as independent evidence
- **Location:**
  - `authoring/cycles_limits.json` `completed_outcome_is_free` (Shallow, Edge = `Loop[108]` must fail, Deeper = `Loop[107]` must succeed);
  - plan §2.8 lines 513-530, unchanged, which still says `Loop[112]` succeeds;
  - Phase0-Record, "Phase 0 exit preparation".
- **Assessment of the disposition (required check):**
  - Applying §0 is legitimate. The root's depth charge is language-observable, and no D-, DR- or contract rule fixes it. The plan's arithmetic was a reading of c9255ad (review round 2 "by reading"), and the reading was wrong. The old behaviour is therefore the default.
  - The rewritten case is not a weakening. The cold control is real:
    - Cold `Loop[59]` succeeds and `Loop[60]` fails. Cold `Loop[107]` fails.
    - After `S48`, `L107` succeeds and `L108` fails. After `S47`, `L107` fails and `L106` succeeds. After `S49`, `L108` succeeds.
    - With an explicit childless base (`specialize module Loop[1,true] {}`) the cold boundary is unchanged at 59/60. So the terminal request is not charged.
    - Hence, in the oracle, `L107` after `S48` puts the last charged request (`L49`) at depth 63 and the completed `L48` at depth 64. `L48` is answered without a check.
    - Edge plus Deeper together form a two-sided boundary. An engine passes only if completed outcomes are free *and* the root charge equals c9255ad's.
  - What it does silently is pre-decide the open question the step 0.4 finding handed to "step 1.2b or step 4.18" in favour of c9255ad:
    - An engine that implements §2.8's cost table as written gives `Loop[108]` success, and so fails `Edge`.
    - The accepted plan text and an authoritative case now contradict each other. The note sits only in the record and the case `cite`. It is carried to steps 1.5 and 4.18, but not to step 1.3, where `cost` is fixed in the query catalogue.
    - The case keeps `status: authoritative` and counts as §3.6 independent evidence, though its numbers now come from the oracle.
- **Impact:** a later implementer following §2.8 literally produces a "defect" against an authoritative case. Alternatively, a later reviewer "corrects" the case back to the plan. The provenance does not show which side is authority.
- **Required correction:**
  - Record a plan erratum or a dated note against §2.8's cost table and constructed derivation, pointing at this case and the rule-index gap "root depth charge".
  - Name step 1.3 (`cost`) as well as 1.5 and 4.18.
  - Mark in the case or spec that its numbers are oracle-derived under §0, so the §3.6 status counts do not include it as independent.
- **Closure test:** the plan or record cross-reference exists; the step 1.3 catalogue entry for `cost` cites the case.

### P3-3 — The order-dependent class drops checks the oracle itself passes, and replay faults are silently classed as order dependence
- **Location:**
  - `conformance/src/lib.rs` `check_case`: OracleOrderDependent means recorded order, cold only;
  - `conformance/src/bin/classify_captured.rs` and `garns_cases::order::classify`: no special handling of `E_REPLAY_*`;
  - `coverage.md`, order-class table.
- **Invariant:** the class should withhold only the checks the oracle fails. Plan §3.2 says an order-dependent case "must match the recorded outcome at each position". A replay fault should not count as evidence of the oracle's order dependence.
- **Reproduction (`tools/od.py`, all 16 cases × 3 orders × cold and warm):**
  - All 10 `application_graph` cases differ only where the replay answers `E_REPLAY_ENVIRONMENT`.
  - All 10 agree in recorded order warm. So do the two `structured_edge…cyclic…` cases.
  - In reverse cold, about 30 of the 75 application positions agree but are never checked in reverse.
  - The record's statement "No order-dependent case is a capture or replay fault" conflicts with the 10 cases being order-dependent only because the replay cannot place their environments.
- **Impact:**
  - For 12 cases (83 positions), the new engine's warm answers are never compared, although the oracle agrees warm. A memo-coherence defect on application `Apply` steps, the S1/S2 failure family, would pass those cases.
  - A future recapture (P3-21 path) in which the replay cannot place a step in a non-recorded order would be silently downgraded to order-dependent, not reported.
- **Required correction:**
  - Store per case the set of (order, pass) that agreed at classification (or per-position agreement). Have `check_case` require all of them.
  - Make `classify_captured` report any `E_REPLAY_*` observation and require an explicit listed disposition, not a silent class.
  - Fix the record's wording.
- **Closure test:** re-checking the 10 application cases includes recorded warm. A synthetic case whose replay returns `E_REPLAY_SITE` in reverse makes `classify_captured` stop or list it.

### P3-4 — Phase 0 freezes and the P3-21 `garns_cases` protocol are prose only, and the oracle checks pass vacuously when their variables are unset
- **Location:**
  - `tests/driver.rs` `oracle_cases_reproduce` and `a_fixed_sample_keeps_its_recorded_class`;
  - `tests/authoritative.rs` `authoritative_cases_against_the_oracle`;
  - `tests/growth.rs` (two tests). Each prints "skipped" and **passes** without `GARNS_ORACLE_REPLAY` / `GARNS_CASE_DIR`. `cargo test -p garns_conformance` gives 31 passed with no oracle run.
  - Record, "Oracle permitted edits, frozen" and "Open item P3-21".
- **Invariant:** a gate condition should not be satisfiable without the property:
  - "oracle edits frozen";
  - "any `garns_cases` change must rebuild replay, rerun four checks, record a ledger line";
  - authoritative expectations that are independent of the oracle.
- **Reproduction:** run the four named checks without the variables: all green. Edit `native/oracle/src/**`, `native/cases/src/**`, or a probe expectation in `authoring/probes.json` and regenerate with `author_cases`. `cargo test` stays green. Nothing ties the probes spec to `gap_probable_defects.rs`, or the oracle tree to its frozen state. `ledger::decided` is syntactic too: `contract line 9999` and `owner ruling 2099-01-01` pass.
- **Impact:** the P3-21 disposition can be satisfied by an unrecorded or vacuous rerun. An edit to the oracle or to independent expectations reaches a later gate unannounced. Only review guards it.
- **Required correction (bounded):**
  - A `GARNS_REQUIRE_ORACLE=1` switch that turns each skip into a failure, used in every documented exit command.
  - One test that hashes `native/oracle` (excluding `target/`) and `native/cases/src` and compares with values recorded in the ledger file. This forces the ledger line P3-21 requires.
  - One test that checks the probes spec against the `check(...)` arrays of `gap_probable_defects.rs`, as this review did.
- **Closure test:** each tripwire fails on a one-byte edit of the guarded input.

### P3-5 — Dropped growth generators remove engine-caused work bounds with no recorded owner item
- **Location:** `cases/growth-generators.txt` drop lines 78, 109, 111.
- **What is dropped:**
  - `environments.rs` `f2_programs_keep_name_lookup_and_time_linear`;
  - `template_sources.rs` `many_defaults_referencing_the_first_formal_do_not_rescan_the_prefix_chain`;
  - `template_sources.rs` `discovering_many_nested_specializations_has_linear_work_counts`.
- **Assessment:**
  - The drops follow §3.7's rule: the metric is not in `Db::metrics()`.
  - The metric is a declaration counter, but the work it bounds is caused by the engine's request pattern. The test names say so ("do not rescan the prefix chain").
  - Step 5.2 removes non-`Db::metrics()` reads, and 5.3a restores only `Db::metrics()` reads. So these bounds are never restored.
  - Their outcomes are otherwise covered: every session of every kept growth test is mapped (204 + 83 dropped = 287, checked against my capture), and the f2 programs are carried by the other `environments/f2:*` generators. The decl-lookup growth property is the one gated by nothing.
- **Impact:** a new engine that rescans the default chain quadratically passes every Phase 3–5 gate.
- **Required correction:** record this as an explicit open item for the owner, at step 1.3 or 3.1: whether `Db::metrics()` exposes declaration work caused by queries. Do not keep the generators against the plan.
- **Closure test:** the item appears in the record with the three tests named.

## 2. Invariant analysis

- **Independent evidence carries the original expectations.**
  - Rows are read from fixtures byte-identical to c9255ad. The probes equal the evidence file mechanically. The §2.7 and §2.8 programs come from the captured sessions, with the plan's expectations.
  - No authoritative case states `ok`. The one `dependent` (`Open`) matches the source's `contains_dependent`.
  - Identity assertions in §2.7 sources (for example `probe_sources.rs:312-323` A = D, and E5) became summary equalities. Their captured twins still carry class identity and count through Phase 4, so nothing is lost there.
  - The only outcome actually lost is P3-1. `nested/ambient:success` ("not dependent") is effectively carried, because a summary of `F0[1]` cannot come from a dependent term.
  - The only post-0.4 authoritative change is the limit case (`git diff e6a08c4 cc14917`).
- **E_REPLAY can never count as agreement.**
  - No case file contains `E_REPLAY` (grep: 0). Captured expectations come from live sessions, so a replay error always mismatches.
  - The residual risk is classification masking (P3-3).
- **Order classes.** The 6 non-application order-dependent cases (depth-limit history, cycle-entry line) are genuine oracle order dependence. Recorded-order checking of the cycle line matches DR-8 and is recorded for step 5.4.
- **Coverage.**
  - Dispositions match §3.4:
    - 280 support/helper tests captured and 59 are growth tests (339 = 298 + 41);
    - 63 graph-entry tests captured, among them `application_graph.rs` (12/12) and the 19 graph-golden-only tests of `scheduler_variadics.rs`;
    - the 2 graph-entry probes filed as session queries, with graph halves at step 5.4;
    - 24 parity-only tests, and the 25th is captured.
  - Per-test dispositions of the 29 Store-level and 20 declaration-level tests, and of the 3 unassigned in-source tests, are deferred to step 1.5 and recorded. That is acceptable under "kernel where carried, otherwise dropped".
  - The in-source zip-failure counterexample and Findings.md's R1–R3 and D-29 are not authoritative cases. R1–R3 are closed and D-29 is pinned in captured tests (for example `retained_structural_paths`), so they are not lost.
- **Growth.**
  - The five Phase 3 slice generators are present and faithful (`work:peel`, `work:forward`, `causal_work:x14_projected`, `selection_records/rejection_work`, `nested/chain:*` checked against the source).
  - The six drops follow §3.7. Two are the plan's own `report_retained_proofs` example; the remaining decl/graph-counter drops are discussed in P3-5.
  - Exact counts, warm no-work checks and nonzero checks are not carried. That is consistent with §3.7 and steps 5.2/5.3a, and recorded.
  - Not carrying the source's 6.0x map allowance makes the bound *stricter*, not weaker.
  - `work.ordering_pairs` at 20.25x is looser than the source's exact `n(n-1)/2` (≈16.2x at 64 to 256). No generator currently exercises it. Noted, not a finding.
- **Latent replay issue.** `order::schedule` Reverse moves a mid-script `SetParam` relative to queries. No case has one (checked: 8 cases with leading parameters only). Noted for future authored cases.
- **Baseline (0.6).** Re-measured from a fresh c9255ad export: all 48 rows match `baseline.md`. The S11 count of 58 against 57 is explained correctly: `stack.rs:35` is `std::hint::black_box(&marker) as *const u8 as usize`, a stack-position probe and not a key.
- **Failed attacks, recorded:**
  - capture altering behaviour (counts equal, Drop is a no-op unless bound);
  - private material in cases;
  - push, tag or merge;
  - AI trailers;
  - reference-only edits;
  - growth sessions silently unmapped;
  - the fixed sample hiding a runner/replay divergence (the full 986 check covers it);
  - the rows' summary view being weaker than the old runner's `result` (same alias stripping, pack flattening and constant printing).

## 3. Risks and next action

- **Next action for the lane owner:**
  1. Apply the 19 closures of §0.3 to `ledger.json`.
  2. Fix P3-1, either the small-n `Integer` case or the stated target.
  3. File the P3-2 cross-reference and the P3-5 owner item.
  4. Schedule the P3-3 and P3-4 tripwires before the first `garns_cases` change (that is, before or at step 3.1). That is when P3-21's protocol first bites.
- **Residual risks into Phase 3:**
  - The new engine's adapter must resolve `Context` environments itself. Until it can, the 10 application sessions are checkable only in recorded order.
  - The graph-level halves of the two graph-entry probes remain owed at step 5.4.
  - The root-depth-charge decision (P3-2) must be taken consciously at step 1.3, not discovered at step 4.18.
