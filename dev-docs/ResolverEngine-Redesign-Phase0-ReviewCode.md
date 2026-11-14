# Resolver redesign Phase 0 exit — CODE-AXIS REVIEW

**Review object:** Phase 0 deliverable, garns c9255ad..cc14917, root 8b03a12
**Baseline:** lane `/Volumes/projects/limbo/garns-wz-resolver-redesign`. garns HEAD `cc14917368568ade611909342d669d633e7d7442`, root HEAD `8b03a1206771ed53676ac064a38927f7933f7cc1`, garns status empty. I checked all three at the start and again at the end, and none had moved. The oracle was compared with `git archive c9255ad native/resolver`, extracted into the reviewer scratch directory and checked with `diff -r` and `diff -u`. Everything else was read from the clean working tree at cc14917. All scratch output is under `.../scratchpad/review-p0-code/`.
**Date:** 2026-11-15
**Axis:** CODE: architecture, interfaces, call graphs and how compatibility actually works in the Phase 0 harness. Independent, adversarial, read-only. Filed verbatim by the lane owner.

**Verdict: NO-GO** — 0 P0, 0 P1, 1 P2, 2 P3. I pre-commit to GO on a revision that resolves P2-1 as specified. It can be resolved either by the code correction or by the recorded owner ruling described there.

---

## 0. Evidence base

Commands I ran myself, with their results:

| Command | Result |
|---|---|
| `cargo build --offline --locked --bin garns_oracle_replay` [native/oracle] | up to date; 10 pre-existing lib warnings |
| `GARNS_ORACLE_REPLAY=$R GARNS_CASE_DIR=$PWD/conformance/cases/captured cargo test --offline -p garns_cases -p garns_conformance -- --nocapture` [native] | exit 0. Summary lines: `165 cases, 19 failed; rows 140/140 pass; probes 10/26 pass`; `sample of 113 cases, 0 classified differently`; `986 cases (970 independent, 16 order-dependent), 0 failed`; `102 generators, 204 cases, 6 tests dropped`; `204 generated cases against the oracle, 0 failed`; `structure lint: 27 files`; every test binary `ok` (cases 8, rendering 2, authoritative 3, driver 6, growth 5, structure_lint 8) |
| `GARNS_CAPTURE_DIR=<scratch>/capture cargo test --offline --locked --no-fail-fast` [native/oracle] | 563 passed, 0 failed, 1 ignored. 1,273 session files, 0 incomplete, 0 `.tmp` left, 0 `garns capture:` fault lines. `git status` of garns empty afterwards, so the goldens are unchanged |
| `cargo test --offline --locked --no-fail-fast`, capture off [native/oracle] | 563 passed, 0 failed, 1 ignored |
| `cargo test --offline -p garns_resolver -p garns_values -p garns_syntax` [native] | 576 passed, 0 failed, 1 ignored |
| `classify_captured <my capture> <scratch>/classified growth-tests.txt` | `independent 970, order-dependent 16, excluded 287, errors 0`; `diff -r` against committed `cases/captured`: **byte-identical** |
| `author_cases $PWD conformance/authoring <scratch>/authored` | `diff -r` against committed `cases/authoritative`: **identical** |
| `GARNS_GROWTH_CAPTURE=<my capture> cargo test ... --test growth generators_reproduce_their_captured_sessions` | 1 passed. All 204 generated cases equal their captured sessions in documents, session parameters and sites, and their stated outcomes hold |
| `size_report` | cases 1213/800 (+51%); conformance 2555/2000 (+27%); step rows as in the exit record |
| `cargo metadata --offline --no-deps` [native], and full metadata [native], [native/oracle] | main workspace: syntax, resolver, values, parser, cases, conformance, with no oracle. Oracle workspace root is `native/oracle`; its local packages are garns_cases, garns_resolver, garns_syntax, garns_values |

Probes I wrote, all in scratch and none touching the tree:

- **`scripts/corpus.py`** scans all 986 captured cases.
  - 6,526 positions: 16 `Apply`, 67 with an EnvRef, 0 `Oversize`, 0 `SetParam` after the first query.
  - 2 rendering collisions: equal `Term` text but different oracle class in one session (P2-1).
- **`scripts/probe_od.py`** replays each of the 16 order-dependent cases in all three orders, cold and warm, through the replay binary, and lists the positions that disagree.
- **`lintprobe/main.rs`** is the lint's own functions, copied verbatim and compiled with rustc, run against evasion inputs (P3-1).
- **Driver test with `GARNS_CASE_DIR` set to an empty scratch directory** (P3-2).

## Problem, requirement provenance, and scope

- **Requested outcome** (plan §4 Phase 0): the old engine can be measured through a neutral runner, and no engine code is written. The concrete requirements this axis tests are §3.1 (frozen oracle, permitted edits 1–6, isolation), §3.2–§3.4 (case model, comparison, capture), §3.7 (generators and bound), §3.10 (lint) and the exit bullets.
- **Component authorisation:**
  - `git diff --stat c9255ad cc14917 -- native/resolver native/syntax native/parser native/values garns tests` is empty.
  - Changes under `native/oracle` exist only in commits a030ad9 (0.1b) and dc32113 (0.2b).
  - `native/Cargo.toml` adds the two members and `exclude = ["oracle"]`.
  - `native/Cargo.lock` adds exactly the `garns_cases` and `garns_conformance` entries.
  - The oracle's lock equals c9255ad's `native/Cargo.lock` with packages pruned, `garns_cases` added, and `"syn 3.0.9"` becoming `"syn"` once one syn version remains.
  - No new external crate: `garns_cases` and `garns_conformance` depend only on serde_json.
  - No commit carries an AI trailer. No push, tag or merge was observed.
- **Mapping of oracle edits** (diffed against the c9255ad export):

  | Edit | Changes |
  |---|---|
  | 1 | `Cargo.toml` `[workspace]`/`[workspace.package]`, `Cargo.lock`, `.gitignore` (`/target/`) |
  | 2 | `templates/capture.rs`, `capture/{render,replay}.rs`, `pub mod capture;` |
  | 3 | two 3-line hooks in `source_task.rs`, two lines in `build.rs` |
  | 4 | `Store::constraint_tokens`, `pub(super)` and read-only |
  | 5 | `tests/support/mod.rs` (+3), `template_sources.rs` (the inline array becomes a `sources` binding, plus an install), `g6au_retained_concept_resources.rs` (`move` closure, plus an install) |
  | 6 | `src/bin/garns_oracle_replay.rs`, plus the `garns_cases` path dependency |

  One literal excess: `Cargo.toml` also appends `[profile.release] debug = false`, which is not among edit 1's named tables. It mirrors `native/Cargo.toml`'s own `[profile.release]` so the oracle builds with c9255ad's root profile. It is release-only, and debuginfo is not `debug_assertions`. It has no behavioural effect on the suite. It is disclosed in the 0.1b record but not named in the exit freeze table. I rate it harmless and do not file it.
- **Additions to the case model, judged:**
  - `Case.complete`: necessary. It is the §3.4 incomplete mark.
  - `OrderClass::Unclassified`: harmless. `check_case` fails such a case explicitly, and generated cases never go through `check_case`.
  - EnvRef `Context` form: necessary. The implementers showed that `E` cannot place environments.
  - `Rendered::Stated`: an additive contract change. It is confined to authoritative and generated expectations, engines never produce it, and the oracle never matches `Rendered` exhaustively. I judge it necessary for authoritative cases the oracle cannot supply, and acceptable.
  - Generated cases labelled `CaseStatus::Captured` with stated expectations: a mislabel, but they live in memory only. Harmless.
- **Scope verdict:** no out-of-scope change found. P2-1 is a defect in the in-scope renderer, which is frozen at this exit. It is not a demand for a broader redesign.

## 1. Findings

### P2-1 — Term renderings drop an environment's owner and instance, so the rendering does not keep apart terms the oracle keeps apart

- **Location:**
  - `native/oracle/src/templates/capture/render.rs:237-251` (`environment`, the `E` form).
  - It is used by `Bound`, `Family`, `FamilyView`, `PendingExpansion`, `PendingValue`, `PendingPackIndex`, and by `Instance.environment` (`:137-161`, `:191-202`, `:275-281`).
  - The specification is `native/cases/RENDERING.md`, the shared form `E`.
- **Violated invariant:**
  - RENDERING.md says a rendering is "total (every variant, every field)", and §3.3 rests the comparison on `result` equality.
  - The oracle's `Environment` is `{instance, parent, owner, bindings}` (`model.rs:180-185`), and `Term::Bound` and the others are interned by `EnvironmentId`.
  - `E` keeps only the flattened bindings. Two terms that differ only in their environment's owner or instance are distinct oracle terms (different `TermId` and class) but render to identical bytes.
  - The Record's step 0.2b establishes this ambiguity ("`E` cannot tell component and owned environments apart"; 17 of 17 application sessions ambiguous). It fixed it only for `EnvRef` and left `E` "unchanged inside term renderings".
- **Reproduction** (committed corpus, no code change). In `native/conformance/cases/captured/application_graph/selected_application_matches_fixed_graph_json__0.json`:
  - Positions 9 and 10 resolve `Key` in `App.left`'s `Data[Text]`; they have class 8.
  - Positions 13 and 14 resolve `Key` in `App.right`'s `Data[Text]`; they have class 10.
  - Neither class lists the other in `equivalent_to`.
  - All four `result` strings are byte-equal: `Bound(symbol=Sym(path="Data.Key",…),environment=Env(bindings={Bind(formal=…Data.T…,value=Nominal(…Text…))}),category=record)`.
  - `scripts/corpus.py` finds exactly this collision across the corpus.
  - Exposure: 2,025 term positions in 447 `Independent` cases render a `Bound` or `Family` with a non-empty `E`, so the owner and instance of their environment are never compared.
- **Impact:**
  1. **One-session-per-query mode compares `result` and `dependent` only (§3.3).** Every `Independent` case is checked in this mode at Phases 3–5. A new engine that returns a member bound in the wrong component or owned environment passes whenever the bindings flatten equally.
  2. **Full mode does not close the gap.** It catches a merge or split of classes, but not a consistently wrong owner or instance, nor a single such position with no sibling class to contrast with.
  3. **Replay in non-recorded orders can match the wrong environment.** `find_environment` / `take` match by rendering, and `Context.instance` embeds `E`. So a reverse or one-session replay can silently select a different environment with an equal rendering. The capture-time check (`capture.rs:267-271`) guards the recorded order only.
  4. **Capture and replay agreement cannot reveal the defect.** Both sides use the same renderer, so 986 of 986 agreeing is no evidence against it.
  5. **The renderer is a permitted edit and freezes at this exit.** After the freeze the defect cannot be fixed without an owner exception. The exit criterion "the runner reproduces every case" is met, but on a comparison weaker than the oracle's own identity, and that weakness is not recorded as a limitation.
- **Required correction** (before the freeze). Either:
  - **(a) Code.** Give term-embedded environments their identity-bearing fields, for example by rendering `E` as the `Context` form or adding `owner=`/`instance=` to each layer. Then:
    - update RENDERING.md and `tests/rendering.rs`;
    - re-capture, re-run `classify_captured` and regenerate `cases/captured`;
    - re-run `author_cases` and the authoritative, driver and growth checks. `summary` ignores environments, so stated expectations are unaffected.

    This is bounded: one renderer function, one grammar row, regenerated data.
  - **(b) Ruling.** The owner accepts the non-injectivity as a known limitation. The record and the ledger must then name its consequence: environment identity is checked only through the Full-mode class partition and is unchecked in one-session mode. The rendering's "total, every field" claim must be corrected in RENDERING.md.
- **Closure and regression test:**
  - A `garns_cases` integration test over `cases/captured`: within every case, two `Term` positions with byte-equal `result` must have the same class or be related by `equivalent_to`. This fails today on the case above.
  - Under (a), a reference rendering with two `Bound` terms differing only in environment owner or instance, which must differ.

### P3-1 — The structure lint's "no code or message comparison" rule misses the codebase's most common code comparison

- **Location:** `native/conformance/tests/structure_lint.rs:135-146` (raw `E_` literal rule: only `==`/`!=` adjacent, or `matches!` on the same line) and `:153-178` (`.code`/`.message` operand of `==`/`!=`).
- **Violated invariant:** §3.10 rule "No code or message comparison", in scope for `garns_kernel` and `garns_engine`, tests included. The plan's detection column names `==`, `!=` and `matches!`, and the implementation follows that text exactly. The rule's purpose is still defeated by the standard Rust forms of the same comparison.
- **Reproduction.** The lint's own `lint_file` and helpers, copied verbatim into `scratchpad/review-p0-code/lintprobe/main.rs` and compiled with rustc:

  | Input | Violations reported |
  |---|---|
  | `assert_eq!(d.code, "E_ALIAS_LIMIT");` | `[]` |
  | `d.code.eq("E_X")` | `[]` |
  | `const C = "E_X"; … let c = &d.code; c == C` | `[]` |
  | `matches!(` split over lines with `"E_X"` | `[]` |
  | `d.code == "E_X"` (control) | both rules fire |

  Instances of the same class in other rules: `unreachable! (…)` and `unreachable!{}` give `[]`; `std::ptr::from_ref(p).addr()` gives `[]` (the form the oracle capture itself uses for its address key); a `static AtomicUsize` gives `[]`.
- **Impact:**
  - The oracle has 122 single-line `assert_(eq|ne)!(… .code, "E_…")` sites, 5 of them in `src/` in-source tests.
  - §3.4 carries 40 in-source tests with their files and re-expresses 17 more into the kernel and engine.
  - Those ported tests, or new engine code written in the same idiom, pass the lint while comparing codes. That is the code-steered behaviour the rule exists to prevent. The lint has gated since step 0.5.
- **Required correction:**
  - Extend the raw rule: an `E_` literal that is an argument of `assert_eq!`/`assert_ne!`/`debug_assert_eq!`, the receiver argument of `.eq(` or `.ne(`, or anywhere inside a `matches!(…)` span measured on the blanked text's parentheses, not just the same line.
  - Extend the blanked rule: `.code`/`.message` as an argument of those macros or as the receiver of `.eq(`/`.ne(`.
  - Optionally record the `unreachable!` spacing and brace forms and the `.addr()` pointer-key form as known evasions, or extend those rules too.
- **Closure test:** add negative cases to `code_and_message_comparisons_fire_unless_exempt` for each form above, with the `compare.rs` exemption still holding.

### P3-2 — The oracle-dependent driver checks pass vacuously on an empty case directory

- **Location:** `native/conformance/tests/driver.rs:88-103` (`oracle_cases_reproduce`) and `:109-130` (`a_fixed_sample_keeps_its_recorded_class`).
- **Violated invariant:** these tests are the exit evidence for "the runner reproduces every `Independent` case …" and "the replay binary and the runner classify a fixed sample … identically". Neither asserts that any case was loaded.
- **Reproduction:** with `GARNS_ORACLE_REPLAY` set and `GARNS_CASE_DIR` pointing at an empty existing directory:
  - output: `0 cases (0 independent, 0 order-dependent), 0 failed` and `sample of 0 cases, 0 classified differently`;
  - result: `2 passed`.
- **Impact:** a mis-set `GARNS_CASE_DIR`, or a corpus lost at a later regeneration, gives a green exit or gate check. The figure 986 is only printed, never checked.
- **Required correction:**
  - Assert a non-empty load.
  - Better: assert the committed corpus's counts, or that every case under the directory is classified and complete.
  - Apply the same guard to `authoritative_cases_against_the_oracle` and `generated_cases_have_their_outcomes_against_the_oracle`, which are protected only because they read committed specs.
- **Closure test:** the driver test fails when pointed at an empty directory.

## 2. Invariant analysis

### Area 1: oracle fidelity and permitted edits — attack failed, apart from P2-1 being in edit 2

**Hook-time work is pure.**
- `unalias`, `equivalent` and `contains_dependent` are array reads of vectors that are only appended to at intern time (`model.rs:638`, `:667`, `semantic.rs:59-95`), so evaluating them at drop equals evaluating them at query time.
- `site`/`locate` use `Core::symbol`, `symbols`, `scope`, `note` and `file_scopes`, none of which bumps a counter. `scope_path` deliberately avoids `scope_file`'s `counters.provenance.bump()` (`declarations/mod.rs:294`).
- Nothing is interned by the capture.

**Rendering and counters.**
- Rendering happens at `Session` drop, after the test body. `Store.counters`, including its `Cell` fields, is saved and restored.
- Pack work is not restored. That deviation is disclosed and unobservable, because the session is gone.
- My capture-on and capture-off runs both give 563/0/1, with goldens unchanged.

**Capture off.**
- `test_name()` returns `None`. `install` still copies the source strings (an inert allocation).
- `install_parsed`, `query` and `Drop` each do one thread-local access and nothing else.
- serde_json features are unchanged (both `"1"`, default features), so the oracle's graph JSON cannot shift through feature unification.

**`impl Drop for Session`.**
- Field drop order is unchanged, because `Drop::drop` runs first.
- While unwinding, `finish` skips rendering, so there is no double panic, and it still writes an incomplete file.
- A renderer panic outside unwinding propagates through `stack::run` into a failing test, not an abort.

**Residual hypotheses, with no instance found.**
- If a session moves after its first query, or a second session is created after the first is dropped on the same thread, that session is lost silently: faults are printed only in `finish`, and no file is written.
- No test does this today. Every session-creating path holds the session in place or borrows it (`Builder { session: &mut session }`). The per-file coverage reconciles 343 + 60 tests.

### Area 2: capture completeness — attack failed

Cases traced back to their test source:

| Case | Test | What the case encodes |
|---|---|---|
| support funnel | `scheduler_components.rs:7` | A, B, A with classes 0, 1, 0, so east ≠ west and A is stable |
| support funnel | `selected_members_…:27` | A = T, B = I, EC ≠ WC |
| own Session | `template_sources.rs` imported aliases | depth 4096, A and B with class 0 (the asserted identity) |
| own Session | `g6au_…deep_countdown` | one session at depth 65,536, on the test's own thread |
| re-executed child | `scheduler_review_regressions.rs` | `…resource_limit__0`: depth 64; A gives `E_ALIAS_LIMIT` and Good gives Integer, twice. The child writes 4 files under its own process sequence; the parent creates no session, so names do not collide |
| application graph | `selected_application_matches_fixed_graph_json__0` | Query/Apply pairs with receivers 0 and 3, and EnvRefs |
| graph golden | `scheduler_variadics.rs` via `graph_golden::check` | forward and reverse request sessions both captured |

- **`SetParam`:** `template_sources.rs:909` sets `max_depth = 16`, which is captured as a leading `SetParam`. `G6AU_VERIFY_COMPOSITION` would surface the same way.
- **Receiver mapping:** the entry index equals the script position, because `Param` entries emit `SetParam` one for one.
- **Raw versus stripped result:** the raw result is recorded and identity is taken on the alias-stripped term. This is a superset of what the tests observed (see §3).

### Area 3: replay soundness — attack failed for sites, partly succeeded for environments (P2-1)

- **Sites:** `locate` is checked at capture against the actual node (`ptr::eq`) and scope. A colliding or misrouted `QueryRef` would therefore mark the case incomplete. There are 0 incomplete cases, so no collisions exist in the corpus.
- **Environments:** the first-environment-with-equal-rendering rule is verified only for the recorded order (P2-1, item 3).
- **Independence of the check:** capture and replay share `observe` and `render`. Their agreement proves determinism and that sites and environments can be reconstructed, not that the rendering is correct.
- **Oversize:** two different oversized terms do compare equal. There are 0 in the corpus, and the generators state only `ok` for the one oversize result (`probe_sources/shared_constructor`), so this has no present consequence. The class partition still applies.
- **Variants never rendered in the corpus:** 4 of 23 never occur in captured results (`PackBuiltin`, `FamilyVariable`, `Sequence`, `DependentPack`). The oracle renderer is untested on them, because `tests/rendering.rs` checks only the `Doc` printer. There is no current consequence.

### Area 4: comparison and order classes — attack failed

- **Per-position comparison:** `result` and `dependent` per position; diagnostics on code, file, line, column and related, with messages excluded.
- **Identity:** the class partition plus a union-find over `equivalent_to`. It is invariant under relabelling and symmetric, so capture computing equivalents at drop (all classes) while replay computes them per step (earlier classes only) gives the same relation, because semantic roots are immutable.
- **Errors excluded from identity:** this cannot hide a mismatch, because a term/error disagreement is already a `Result` mismatch.
- **False `Independent`:**
  - `classify` requires all three orders, cold and warm, to match the captured expectations.
  - Mid-script `SetParam`s would persist into the warm pass. That only makes `Independent` stricter, and there are 0 in the corpus.
- **The 16 order-dependent cases:** I re-probed all of them, and the disagreements are exactly as recorded.
  - For the 10 application-graph cases, the only disagreements are `E_REPLAY_ENVIRONMENT`. That is harness inability, not oracle order dependence, and these cases get the stricter recorded-order check.
- **`Stated`:**
  - Authoritative cases use summary 660, error with position 158, error code only 198, `dependent` 1, and never `ok`.
  - `error CODE` with an odd number of trailing words is rejected.
  - Summary matches `b836420`'s `result` (`unalias` equals the `Alias.target` chain, `Declared` is shown by its reference).
  - A wrong term passes only where its summary equals the stated text, which is the stated rule's own reach.

### Area 5: isolation — attack failed

The main workspace cannot see the oracle, and `cargo test` from `native/` does not run it. `native/parser` is untouched and the lock delta is exactly the two new members, so the wheel's closure is unchanged.

### Area 6: lint — partly succeeded (P3-1)

- Raw-text rules run before blanking.
- The scope is `native/{kernel,engine,cases,conformance}` with `target` skipped.
- The exemptions are exactly the plan's. The `execution/tests.rs` value of 740 caps that file below the default 800; that is stricter, not looser.
- A planted `// retained`, or `e.code == "E_X"`, in a real crate file would be caught, as the control row shows.
- The tree passes (27 files).

### Area 7: runner and adapter — attack failed except P3-2

- **Protocol:** stdin is written in full and then dropped. `wait_with_output` drains stdout and stderr concurrently, so there is no deadlock.
- **Failures are failures, not skips:** a non-zero exit, unparseable output or an `{"error"}` response becomes `Failure::Engine`. A replay panic becomes `E_INTERNAL` through `stack::run`, then `Err`.
- **Skips:** they happen only when the variables are unset.
- **Fixed sample:** it meets the exit criterion in substance. Order classes were computed by `classify_captured` through the same `Replay` adapter and `garns_cases::order::classify`. One implementation exists by construction, so the check is a determinism re-run, as the Record itself states.

### Area 8: growth — attack failed

- **Fidelity:** verified independently against my own capture.
- **Bound:** `b·den > max(a,1)·num`, which gives 4.5×, `pack.node_visits` 8×, and `work.ordering_pairs` 81/4.
- **`ordering_pairs`:** 4.5² = 20.25 is a defensible reading of "quadratic by definition". It is the square of the linear allowance. It admits the source's exact n(n−1)/2 at the smallest source size n = 4 (ratio 20), whereas 16×1.125 = 18 would reject it. The plan does not fix the number, so the owner may wish to confirm it.
- **`Metered`:** it lives in `garns_conformance` with `Metrics = BTreeMap<String,u64>`. Step 3.1 can implement it over `Db::metrics()` with no change to `garns_cases`.

### Area 9: code quality — attack failed

- **Sizes:** every file is under 800 lines and every function under 120. `capture.rs` is 447 lines and `render.rs` 328.
- **Panic paths outside tests:** only `w.join().unwrap()`, which propagates a worker panic.
- **Rules:** no `cfg` attributes in new code. The braces rule does not apply (Rust and Python only).
- **Duplication:** the `selected` closure is repeated three times in `replay.rs`.
- **Dead code:** `Doc::opt` is used only by tests. Both are minor and not filed.

## 3. Risks and next action

- **Next action:** resolve P2-1 before the oracle's permitted edits freeze, by option (a) or (b). Fixing P3-1 and P3-2 is cheap and can land in the same revision.
- **Not assessed on this axis:** closing ledger entries OW-01..19, which are still `proposed`. The exit's gate condition requires no open or proposed entries, and a reviewer closes them.
- **Raw results versus the ledger:** cases record the raw, alias-wrapped result, which is stricter than what the tests observed. §3.5's "representation only" normalisations do not cover alias-wrapper shape, so a new engine that is identical up to alias wrapping would need an owner "intended change". Decide by step 1.5 whether that normalisation belongs in the ledger.
- **Pack metrics at the Phase 3 gate:** the source test bounds `structural_storage` and `power_steps` at 8× as well (`packs.rs:953-954`), but the plan carries only `node_visits`. If the kernel reports those metrics, they face 4.5×. This is a plan-level item to watch at the Phase 3 gate, not a finding.
- **Harness limits labelled as oracle order dependence:** `E_REPLAY_*` positions are classified as oracle order dependence. Only `E_REPLAY_ENVIRONMENT` occurs, in 10 application cases. If later corpus changes introduce other replay faults, they would be absorbed into `OracleOrderDependent` instead of failing. Consider having `classify_captured` treat any `E_REPLAY_SITE` or `E_REPLAY_RECEIVER` as an error.
