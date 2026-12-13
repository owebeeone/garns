# Resolver engine redesign: Phase 0 record

Controlling plan: `ResolverEngine-Redesign-DesignAndPlan-DRAFT.md`, revision 4 (sha256 `cc294515…`), accepted in `ResolverEngine-Redesign-DesignAndPlan-Verdict.md`.

Phase 0 authorised by the owner on 2026-11-15 ("Start Phase 0").

Each step appends one section: what was built, the choices the plan left open, lines against the step's figure, the commands run with their results, deviations and open issues.

## Step 0.1a: lane, branch and documents

- Lane `garns-wz-resolver-redesign`, a gwz local lane in the `garns-wz` family.
  - `gwz local clone` refuses `garns-wz` itself: `scratch/public-applications/t2/.source-dependencies/spring-boot` is a partial clone (UnsupportedSourceLayout).
  - The lane was therefore cloned from the clean `garns-wz-resolver-unification` lane, which is in the same family.
- Branch `resolver-redesign`:
  - `garns` from `codex/resolver-unification` = `c9255ad`, confirmed equal to `origin` by `git ls-remote`;
  - root from root `codex/resolver-unification` = `a5dd5e2`, which descends from `garns-wz` `main` `6b06761`.
- Added: the accepted plan (byte-identical, sha256 checked), the verdict, all reviews and remediation plans, `ResolverEngine-Redesign-evidence/` and `codebase-review-2026-11-14/`.
- Commits: garns `192f9db`, root `2cbac69`.
- A stale coordinated stash remains in the lane: `stash_unix_ms_1794688368358`, the root `gwz.conf` pin made before the root branch switch. gwz re-recorded the pin at commit, so the stash is not needed.

## Step 0.1b: the oracle workspace

- `native/oracle` is `git archive c9255ad native/resolver`, verbatim: 231 files, and `diff -r` against `native/resolver` shows no difference.
- Permitted edit 1:
  - the `[workspace]`, `[workspace.package]` and `[profile.release]` tables appended to `native/oracle/Cargo.toml`;
  - `native/oracle/Cargo.lock`, copied from `native/Cargo.lock` and pruned offline by cargo to the oracle's closure. The only changes are removed packages (pyo3 family, `garns-native-parser` and its transitive dependencies) plus one dependency-list line;
  - `native/oracle/.gitignore` containing `/target/`.
- `native/Cargo.toml` adds `exclude = ["oracle"]`.
- Isolation: `cargo metadata --no-deps` from `native/` lists `garns_syntax`, `garns_resolver`, `garns_values` and `garns-native-parser` only. From `native/oracle` it lists `garns_resolver`, with the workspace root at `native/oracle`.

| Suite | Command | Passed | Failed | Ignored |
|---|---|---|---|---|
| Oracle | `cargo test --offline --locked`, from `native/oracle` | 563 | 0 | 1 |
| Main workspace, `garns_resolver` | `cargo test --offline -p garns_resolver` | 563 | 0 | 1 |
| Main workspace, all three crates | `cargo test --locked -p garns_resolver -p garns_values -p garns_syntax` | 576 | 0 | 1 |

  The plan's §3.1 baseline reads "575 passed plus 1 export-only failure". That failing test passes from a full checkout, so the two figures agree.
- Commits: garns `a030ad9`, root `d17935e`.

## Step 0.2: `garns_cases` and the runner

Two new members of the main workspace, `native/cases` (`garns_cases`) and `native/conformance` (`garns_conformance`), added to the `members` list of `native/Cargo.toml`. Cargo added their two entries to `native/Cargo.lock` offline; nothing else in the lock changed. The oracle and every reference-only crate are untouched.

### What was built

`garns_cases` (std and `serde_json` only; no serde derive):
- `src/lib.rs`: the §3.2 and §3.3 types: `Case`, `SessionParams`, `SessionParam`, `QueryRef`, `EnvRef`, `Step` (`Query`, `Apply`, `SetParam`), `OrderClass`, `Provenance`, `RuleId`, `CaseStatus`, `Observed`, `Rendered`, `DiagnosticView`; `Case::expected()`.
- `src/compare.rs`: `compare(expected, observed, Mode) -> Vec<Mismatch>`, `same_result`, `same_diagnostic`. Per position `result` and `dependent`; diagnostics on code, file, line, column and related positions, never the message (DR-8); identity as the partition of term positions by `class` plus the equivalence relation induced by `equivalent_to` (union-find over class labels, so it is invariant under relabelling); `Mode::ResultOnly` for one session per query.
- `src/order.rs`: `Order` (`Recorded`, `Reverse`, `OneSessionPerQuery`), `schedule`, `replay` (the session loop shared by every engine: each session runs cold then warm, observations returned in script order), `Run`, `check`, and `classify` (the order-class rule).
- `src/json.rs`: hand-written encode and decode for cases, observations, requests and responses (`case_to_json`, `case_from_json`, `parse_case`, `observed_*`, `request_*`, `response_*`), and the replay protocol in its module comment. Decoding rejects an `Authoritative` or `Reviewed` case without a rule id, and an `Apply` whose receiver is not an earlier position.
- `RENDERING.md`: the rendering specification, a total, id-free grammar for all 23 term variants (count confirmed against `native/oracle/src/templates/model.rs`, `Term` at lines 75-168). `src/render.rs`: `Doc`, which prints the grammar's lexical layer (quoting, sorted sets, the size limit). Step 0.2b's renderer must build `Doc`s, so the printing has one implementation.

`garns_conformance` (depends on `garns_cases` and `serde_json` only):
- `src/lib.rs`: the `Engine` trait (`run(case, order) -> Result<Run, String>`, cold and warm), `check_case` (the order-mode driver: an `Independent` case in all three orders, cold and warm; an `OracleOrderDependent` case in recorded order, cold; `Unclassified` and incomplete cases fail as such), `Failure`, and `load_dir` (every `.json` file under a directory, recursive, sorted by path).
- `src/oracle.rs`: `Replay`, the subprocess adapter. `Replay::oracle()` reads `GARNS_ORACLE_REPLAY`; one process per request, the request on stdin, the response on stdout.
- `src/fake.rs` and `src/bin/fake_replay.rs`: an in-process fake engine (its `Deep` fails until `Shallow` has run in the session, the shape of the order-dependent depth-limit tests), and the same engine behind the replay protocol, so the subprocess adapter is tested end to end.

### Choices the plan left open

- **Order of a script with `Apply` and `SetParam` steps.** A script splits into units: each `Query` starts one, each `Apply` joins its receiver's unit, each `SetParam` is its own unit. Reverse keeps the `SetParam` steps before the first query in front and reverses the remaining units, each unit in script order. One session per query runs each query unit in its own session after every `SetParam` recorded before it. So reverse and one-session runs never separate an `Apply` from its receiver.
- **Warm passes in the order class.** `classify` requires agreement in all three orders cold and warm. The plan requires an `Independent` case to hold cold and warm for the new engine, so a case the oracle itself fails warm cannot be `Independent`. An `OracleOrderDependent` case is checked in recorded order, cold only, because a warm rerun of a depth-limit script legitimately differs (`g6au_nested_supports_resources.rs:221-234`).
- **Identity takes term positions only.** Positions whose result is an error on either side are left out of the class partition and the equivalence relation; their results are already compared.
- **Additions to the case model.** `OrderClass::Unclassified` (a captured case before step 0.3 classifies it); `Case.complete` (the "incomplete" mark of the capture contract, §3.4); `Provenance::Test.session` (the sequence number of the session within its test, since one test may create several). The JSON form carries `"format": 1`.
- **Rendering details.** Symbols render as owner-walk path, declaration kind and declaring position; environments as their flattened bindings with the nearest binding winning; the selected specialization of an `Application` as `selected`; constraints as token texts when the formal has a spelling (token kinds are parser-table numbers and are left out). Shared subterms render in full. A rendering over 1 MiB is replaced by `Oversize(limit=1048576)`, which keeps the rendering total.
- **Oracle route.** The subprocess route of the brief, unchanged. A probe crate outside both workspaces (in the scratchpad, not committed) built and ran `garns_cases` as a path dependency offline, so the oracle's path dependency of step 0.2b is feasible.

### Lines

Physical lines of `.rs` files.

| Crate | Sources | Tests | Total | Crate target (§2.2) |
|---|---|---|---|---|
| `garns_cases` | 680 | 302 | 982 | 800 |
| `garns_conformance` | 184 | 97 | 281 | 2,000 |
| Step 0.2 | 864 | 399 | 1,263 | step figure 450 |

The step is 813 lines (181%) over its figure. `garns_cases` is 182 lines (23%) over its crate target counting tests, and under it counting sources only (680). Both are well inside the stop rule (100% over). The largest parts are the hand-written JSON codec (244 lines) and the reference renderings (171 test lines, mostly the 23 literal strings). `RENDERING.md` (81 lines) is documentation and is not counted. There are no case data files yet.

### Commands and results

From `garns/native`:

| Command | Result |
|---|---|
| `cargo build --offline -p garns_cases -p garns_conformance` | built, no warnings |
| `cargo test --offline -p garns_cases -p garns_conformance` | 14 passed, 0 failed (cases 7 + rendering 2; driver 5) |
| `cargo test --offline -p garns_resolver -p garns_values -p garns_syntax` | 576 passed, 0 failed, 1 ignored (as at step 0.1b) |
| `cargo metadata --offline --no-deps` | `garns_syntax`, `garns_resolver`, `garns_values`, `garns-native-parser`, `garns_cases`, `garns_conformance`; no oracle |

`oracle_cases_reproduce` (in `conformance/tests/driver.rs`) skips with a printed notice unless both variables are set. Once step 0.2b has built the replay binary and step 0.3 has written cases, it runs as:

```
cd garns/native && GARNS_ORACLE_REPLAY=<absolute path of the replay binary built from native/oracle> \
  GARNS_CASE_DIR=<absolute path of the case directory> \
  cargo test --offline -p garns_conformance --test driver oracle_cases_reproduce -- --nocapture
```

### Deviations and open issues

- No deviation from the plan's scope. The additions to the case model listed above are additions, not changes, to §3.2.
- For step 0.2b: the replay binary must speak the protocol in `garns_cases::json` (read the whole request, run it with `order::replay`, write the response) and build its renderings with `render::Doc` following `RENDERING.md`. The `class` and `equivalent_to` labels must come from the session's term identity and `Store::equivalent`. Whether a `Query` step records the raw or alias-stripped result is the capture's choice; `RENDERING.md` renders whatever the query returned.
- For step 0.2b: building a `Doc` for a term with heavy subterm sharing can take memory exponential in depth before the size limit applies. If a captured case hits this, the renderer should stop early and emit the `Oversize` form.
- For step 0.5: the new sources were written to the §3.10 rules (no `E_` literal comparisons, no `.code` or `.message` comparison outside `compare.rs`, no pointer keys, no banned words, every file under 800 lines, every function under 120 lines). The lint itself is step 0.5's.

## Step 0.2b: oracle capture, hooks, accessor, registration and replay

Only permitted edits 2 to 6 of §3.1 were made in `native/oracle`. `native/cases` changed in documentation only (`RENDERING.md` and one doc comment). The main workspace's `Cargo.toml` and `Cargo.lock` are unchanged.

### What was built

- **Edit 2, the capture module** (`src/templates/capture.rs`, declared `pub mod capture;` in `src/templates/mod.rs`):
  - `test_name() -> TestName`, read on the test thread. It is empty unless `GARNS_CAPTURE_DIR` is set, and empty on a thread named `garns-resolver`. It holds the test binary (the executable stem without its hash) and the libtest thread name.
  - `install(&TestName, &[(path, text)], max_depth)` and, for parsed documents, `install_parsed`. Each starts a thread-local recorder on the thread that runs the session.
  - `query(..)`, the hook. It binds the recorder to the first session that queries, by address. A change of `store.max_depth` or `verify_deferred_composition` since the last query becomes a `SetParam` step before the query. An `apply_scheduled` receiver becomes the latest earlier position whose alias-stripped result is the receiver. The hook also records the site, the environment, the result and any changes to `Session.selected`.
  - `impl Drop for Session`. When the bound session drops, the recorder renders its steps and writes one case file, `<dir>/<binary>__<test>__<n>.json`, through `.<name>.<pid>.tmp` and a rename. `n` is the test's session sequence number within the process. Provenance is `tests/<binary>.rs` and the test name, or `src/lib.rs` for the library's unit-test binary. `order` is `unclassified` and `status` is `captured`.
  - `render.rs`: the renderer of `RENDERING.md`. It builds `garns_cases::render::Doc`s and only reads; it interns and caches nothing. Each node charges a lower bound of its printed size before its children are built. A rendering over the 1 MiB limit therefore stops early as `Oversize(limit=1048576)`, which answers the step 0.2 issue on subterm sharing.
- **Edit 3, the hooks:**
  - one call after `run_source` in each of `resolve_scheduled` and `apply_scheduled` (`retained_selection/source_task.rs`);
  - two lines at the start of `resolve_document_selection` (`resolved_graph/build.rs`). `test_name()` runs before `stack::run`, and `install_parsed` is the first statement inside it.
- **Edit 4:** `Store::constraint_tokens(ConstraintId) -> &[(usize, String)]`, `pub(super)` and read-only (`model.rs`).
- **Edit 5, registration:**
  - `tests/support/mod.rs` reads `test_name()` before `stack::run` and calls `install` first inside it.
  - `template_sources.rs` (`imported_aliases_resolve_to_the_exported_family_identity`, the inline source array became a `sources` binding) and `g6au_retained_concept_resources.rs` (`deep_countdown_uses_one_retained_driver_on_a_fixed_stack`, the spawn closure became `move`) do the same around their own threads.
  - Line numbers at `c9255ad` are as the plan gives them: 730-744 and 326-362.
  - Nothing else in any test changed. The child of `scheduler_review_regressions.rs` registers through `support` in its own process.
- **Edit 6, replay:**
  - `src/bin/garns_oracle_replay.rs` reads one `garns_cases::json` request on stdin and writes the response.
  - The engine is `templates::capture::replay::serve`, in the library because it needs crate-internal session state (`selected`, `syntax_nodes`, `constants`). It runs `garns_cases::order::replay` on `stack::run(8192)`.
  - `garns_cases = { path = "../cases" }` is added to the oracle's `Cargo.toml`. Cargo added `garns_cases` to `native/oracle/Cargo.lock` offline; `serde_json` was already there.

### Choices the plan left open

- **Render at session drop, with selections as they were at the hook.** Rendering iterates packs, and pack iteration moves `PackWork.node_visits` and `traversed_elements`. Those counters sit in `Packs`, a private field of `Store`. No permitted edit can restore them, and `scheduler_growth.rs` bounds them.
  - The capture therefore renders after the test body, when the session drops, and restores the `Store` counters after rendering.
  - `Session.selected` can change during a session, and entries can be removed (`retained_selection.rs:354`). The hook therefore logs its changes, and each step is rendered with `selected` as it stood when that step's query returned.
  - The replay renders live, when each query returns, so both sides render the same state.
  - Nothing else that a rendering reads changes during a session.
- **Raw result, stripped identity** (the step 0.2 open issue). `result` is the raw term the entry returned. `class`, `equivalent_to` and `dependent` use the alias-stripped term (`Store::unalias`), which is what `support::resolve` gives the tests and what their identity assertions compare. Errors have class 0.
- **`EnvRef` is a new `Context` form**, `Context(owner,instance,bindings,parent)`, added to `RENDERING.md`.
  - The flattened `E` form cannot tell component and owned environments apart. With `E`, 17 of the 17 `application_graph` sessions captured were ambiguous.
  - `E` is unchanged inside term renderings.
- **Site rule for `QueryRef`, unchanged in type.**
  - With an alias name, the site is the first tree after that alias's `=`, resolved in the alias's members scope.
  - Without an alias name, the site is the outermost tree that starts at the position, below the innermost declaration around it. It is resolved in that declaration's members scope when the position follows the declaration's first `{` token, and in its declaring scope otherwise.
  - The hook checks the rule on every query: the located node and scope must equal the actual ones, or the case is marked incomplete and the fault is printed to stderr.
- **Environments the recorded session made outside any query.** A graph builder makes component environments between queries, and one test builds its own environments (`scheduler_variadics.rs:543`). Without help, these environments did not exist in a replay session.
  - The replay first looks for the first existing environment with an equal `Context` rendering. The capture checks that this lookup finds the original environment.
  - Failing that, it rebuilds the environment layer by layer, matching the owner, instance and binding values against existing symbols, instances and terms. It then calls the store's public `environment`, `owned_environment`, `extend_environment` or `component_environment`.
  - A `Variable` binding value that no query interned is interned from its rendering.
  - The replay answers a step it cannot place with an error observation: `E_REPLAY_SITE`, `E_REPLAY_ENVIRONMENT` or `E_REPLAY_RECEIVER`.
- **Documents of graph sessions.** `resolve_document_selection` receives parsed trees only. The registered text is laid out from the tokens: each token at its own line and column, with comments and gaps blank. The positions and the parse are the same; byte offsets and comments are not kept. All graph and application cases replay.
- **Incomplete.** `complete` is false when the session ended by panic, when a site or environment fails the capture-time check, when an application receiver is no earlier result, or when a second session queries on the same thread. A panicked session is written with an empty script. A complete session with no steps writes no file.

### Lines

Physical lines of `.rs` files.

| Part | Lines |
|---|---|
| `src/templates/capture.rs` (recorder, hook, drop, writer, site rule) | 447 |
| `src/templates/capture/render.rs` | 328 |
| `src/templates/capture/replay.rs` (including environment rebuilding, about 75) | 186 |
| `src/bin/garns_oracle_replay.rs` | 13 |
| Lines added to existing oracle files (hooks 8, module declaration 1, accessor 5, test registration 11) | 25 |
| Step 0.2b | 999, against the step figure of 300 |

- The step is 699 lines (233%) over its figure.
- The oracle has no crate target (it is frozen), so the §3.9 stop rule does not apply.
- The largest causes are three things the plan did not foresee: rendering at drop with a selection log (about 40 lines), the `Context` form with the site check (about 60 lines), and environment rebuilding in the replay (about 75 lines).
- `RENDERING.md` gained 22 lines of documentation. No case data files are committed; capture output is step 0.3's.

### Commands and results

From `garns/native/oracle`:

| Command | Passed | Failed | Ignored |
|---|---|---|---|
| `cargo test --offline --locked` (capture off) | 563 | 0 | 1 |
| `GARNS_CAPTURE_DIR=<scratch>/capture-full cargo test --offline --locked` | 563 | 0 | 1 |

- Both runs give the counts of step 0.1b.
- The capture run wrote 1,273 case files: 24,381 steps, 403 tests in 47 test files, 153 MB.
  - 0 are incomplete, and no fault was reported.
  - No temporary file was left.
  - The child of `scheduler_review_regressions.rs` wrote its own four files.
  - Both tests that build their own sessions were captured.
- `git status native/oracle/tests` shows only the three registration edits. `tests/data` is unchanged, and `GARNS_UPDATE_GRAPH_GOLDENS` was never set.
- From `garns/native`, `cargo test --offline -p garns_cases -p garns_conformance` gives 14 passed and 0 failed.
- The replay was checked with a scratch probe crate outside both workspaces, not committed. The probe uses `garns_conformance::oracle::Replay` and `garns_cases::order::{check, classify}`.
  - On a sample of 135 cases, up to three per test file: all 135 reproduce in recorded order, 133 are `Independent` and 2 are order-dependent.
  - On the 182 cases from `application_graph`, `resolved_graph`, `template_goldens`, `library_entry`, `scheduler_variadics` and `template_sources`: all 182 reproduce in recorded order, 172 are `Independent` and 10 are order-dependent. The 10 are application-graph sessions, whose steps feed each other.

The replay binary is built from `native/oracle` with `cargo build --offline --bin garns_oracle_replay`, at `native/oracle/target/debug/garns_oracle_replay`.

### Deviations and open issues

- **Deviation, `RENDERING.md`.** It gains the `Context` form for `EnvRef`, the site rule for `QueryRef`, and the observation conventions. It also now names `tests/rendering.rs` as the home of the reference renderings, correcting `src/render.rs`. The case types are unchanged.
- **Deviation, pack counters.** The contract asks rendering to save and restore pack work. Pack work cannot be restored within the permitted edits. Rendering at session drop keeps it unobservable instead, and the full capture run passes with the same counts.
- **Deviation, `impl Drop for Session` in the capture module.** It is what makes "renamed when the session is dropped" possible without a further edit. It forbids moving fields out of a `Session`; no code does.
- **Open, for step 0.3:**
  - classify all 1,273 cases;
  - decide whether to keep the 153 MB of growth-test sessions or filter them (§3.4: growth tests are not captured literally);
  - list the coverage dispositions.
- **Open, for step 0.3, the order-dependent cases.** Application-graph sessions are order-dependent by construction, because later steps use environments that earlier steps create. They are expected to classify as `OracleOrderDependent`.
- **Open, replay speed.** One replay process per request, and environment rebuilding renders every candidate. This is fine for the sample, but step 0.3 should measure the full corpus.
- **Open, the parity tests.** Parity tests enter at `run_source` and are not captured. The plan drops them.
- **Open, commit shas.** This section does not name its own commit shas.

## Step 0.3: the captured corpus, order classes and coverage

No change to `native/oracle`: none of permitted edits 2 to 6 was needed. `native/cases`, `native/Cargo.toml` and `native/Cargo.lock` are unchanged.

### What was built

- **`native/conformance/src/bin/classify_captured.rs`**, the step's tooling: `classify_captured <staging dir> <case dir> <exclusion list>`, with `GARNS_ORACLE_REPLAY` set (and `GARNS_JOBS`, worker threads, optional).
  - It reads every captured session in the staging directory. An incomplete session is an error.
  - It drops the sessions of tests named in the exclusion list.
  - It replays every other case through `garns_conformance::oracle::Replay` in the three orders, sets the order class with `garns_cases::order::classify`, and writes the case to `<case dir>/<file stem>/<test>__<session>.json`, with `json::case_to_json`, compact.
  - It prints the orders that disagree for each order-dependent case, then per source test file: tests with cases, cases, excluded tests, excluded sessions.
  - So classification uses the runner's oracle adapter and the shared order rule; there is one implementation.
- **`native/conformance/cases/growth-tests.txt`**: the exclusion list, the 60 growth tests on the session or graph entry from `test-capture-inventory.md` §6, one `<file> <test>` line each. Line numbers were mapped to test names in the sources at `c9255ad`. The inventory's `probe_sources.rs:532` is `captured_probe_arguments_keep_linear_pack_and_default_work` at `:542`, whose metric lines `:573-578` the inventory cites.
- **`native/conformance/cases/captured/`**: 986 case files in 42 directories, status `captured`, provenance as the capture wrote it (source test file, test name, session number), order class set. 4,665,868 bytes.
- **`conformance/tests/driver.rs` `oracle_cases_reproduce`**: now checks cases on one thread per core, each with its own `Replay`, and prints each failing case with its failures and the class counts. Its behaviour is otherwise unchanged.
- **`dev-docs/ResolverEngine-Redesign-Phase0/coverage.md`**: the per-file coverage table, the reconciliation with the inventory, the order-dependent cases and their causes, and the dispositions of the 74 in-source unit tests, with the 3 in unassigned files listed.

### Choices the plan left open

- **Growth sessions are filtered** (the step 0.2b open issue). §3.4 says growth tests are not captured literally; step 0.7 ports their generators. The capture still records them, which shows the suite passes with capture on. `classify_captured` drops them by the exclusion list.
  - 287 sessions of 60 tests were dropped: 152.7 MB of the 157.4 MB capture.
  - What is kept is 4.7 MB.
  - The off-entry growth tests (Store-level and declaration-level) create no sessions, so they are not listed.
- **Case directory layout**: one subdirectory per source test file. The file name is the test name and session number, so a case file names its source test.
- **The exclusion list is a data file, not source.** Test names contain words the §3.10 lint bans in sources, and case data is exempt.
- **No order-dependent case is a fault**, so no permitted edit was used. The 16 cases and their causes are below and in `coverage.md`.
- **Speed** (the step 0.2b open issue). One process per request is fast enough. Classifying 986 cases (2,958 replays, debug build) took 1 min 48 s on 12 cores. The runner's check (2,926 replays) took 2 min 6 s.

### Results

- Capture run: 563 passed, 0 failed, 1 ignored, the counts of steps 0.1b and 0.2b. It wrote 1,273 session files: 0 incomplete, no temporary file left, and no `garns capture:` fault line in the log.
  - All 1,273 files are byte-identical to step 0.2b's capture, so the capture is deterministic.
  - `git status native/oracle` is clean after the run, so `tests/data` and the goldens are unchanged. `GARNS_UPDATE_GRAPH_GOLDENS` was never set.
- Classification: 986 cases, 970 `Independent` and 16 `OracleOrderDependent`; 287 sessions excluded; 0 errors.
- Runner against the oracle: 986 of 986 reproduce. Every `Independent` case reproduces in all three orders, cold and warm, and every `OracleOrderDependent` case in recorded order. No case fails, and no case file holds an `E_REPLAY_` code.
- The 16 order-dependent cases. ~~No order-dependent case is a capture or replay fault.~~ Corrected in remediation 1 (Safety P3-3): the 10 `application_graph.rs` sessions are order-dependent only because the replay cannot place their environments outside recorded order (`E_REPLAY_ENVIRONMENT`), a harness limit and not oracle order dependence; see "Phase 0 exit remediation, round 1":

| Cases | Disagreeing orders | Cause |
|---|---|---|
| 10 `application_graph.rs` sessions | reverse and one session per query, cold | A later step's environment is built from an earlier step's result. Without that step first, the replay answers `E_REPLAY_ENVIRONMENT` at those positions, and nowhere else. This is order dependence by construction, as step 0.2b expected. The other 7 application sessions are `Independent`. |
| `g6au_nested_supports_resources.rs` `contextual_depth_failure_does_not_poison_a_shallow_suffix`, sessions 0 and 1 | recorded warm (session 0), reverse, one session per query | Depth-limit history (`E_ALIAS_LIMIT` at 64), the known order dependence at `:221-234` |
| `g6au_nested_supports_resources.rs` `structured_edge_keeps_the_whole_cyclic_dependency_closure`, sessions 0 and 1 | reverse and one session per query, cold | `E_ALIAS_CYCLE` is reported at the cycle member entered first: line 2 recorded, line 4 reversed. The test asserts only the code (`:173`). |
| `retained_formal_members.rs` `signature_sites_and_depth_limits_follow_the_contract`, sessions 6 and 7 | recorded warm, reverse | Depth limits 32 and 40: `A` fails cold and succeeds warm |

- Coverage, from `coverage.md`:
  - 489 integration tests in 58 files: 343 captured as 986 cases, 60 growth tests excluded, and 86 not captured with dispositions (20 declaration-level, 29 Store-level, 24 parity-only, 8 prototype, 4 with no resolver entry, and `library_entry.rs:82`, which fails before any query).
  - The 339 support and file-local-helper tests are all captured (280) or growth tests (59).
  - No unexplained zero.
  - The 74 in-source tests: none is captured, because the library's test binary registers no sources. They are disposed of per §3.4; the 3 in unassigned files are `retained_support/tests.rs:4`, `retained_requirements.rs:66` and `value_uses.rs:110`.

### Lines

Physical lines of `.rs` files.

| Part | Lines |
|---|---|
| `conformance/src/bin/classify_captured.rs` | 149 |
| `conformance/tests/driver.rs` (+19, −4) | +15 |
| Step 0.3 | 164, against the step figure of 150 (9% over) |
| `garns_conformance` total | 445, against the crate target of 2,000 |

Case data is reported separately: 986 JSON files (4,665,868 bytes) and `growth-tests.txt` (63 lines). The step adds `coverage.md` (118 lines) as documentation.

### Commands and results

Staging and outputs are in the session scratchpad (`<scratch>`), which is not committed.

| Command | Result |
|---|---|
| `cd native/oracle && GARNS_CAPTURE_DIR=<scratch>/capture-0.3 cargo test --offline --locked --no-fail-fast` | 563 passed, 0 failed, 1 ignored; 1,273 files, 0 incomplete, 3 min 48 s |
| `cmp` of every file against step 0.2b's `<scratch>/capture-full` | 0 differ |
| `git status --short native/oracle` | empty |
| `cd native && cargo build --offline -p garns_conformance --bins --tests` | built, no warnings |
| `cd native && GARNS_ORACLE_REPLAY=$PWD/oracle/target/debug/garns_oracle_replay ./target/debug/classify_captured <scratch>/capture-0.3 $PWD/conformance/cases/captured $PWD/conformance/cases/growth-tests.txt` | independent 970, order-dependent 16, excluded 287, errors 0 |
| `cd native && cargo test --offline -p garns_cases -p garns_conformance` | 14 passed, 0 failed (the oracle check skips without the variables) |
| `cd native && GARNS_ORACLE_REPLAY=$PWD/oracle/target/debug/garns_oracle_replay GARNS_CASE_DIR=$PWD/conformance/cases/captured cargo test --offline -p garns_conformance --test driver oracle_cases_reproduce -- --nocapture` | "986 cases (970 independent, 16 order-dependent), 0 failed"; 1 passed |

The replay binary is the debug build that `cargo test` in `native/oracle` produces (`cargo build --offline --bin garns_oracle_replay` builds it alone).

### Deviations and open issues

- **No deviation from scope.** The oracle is untouched in this step.
- **Growth sessions are not committed.** This follows §3.4. Step 0.7 must port the 60 listed tests as generators; their outcome expectations are not in any case file until then.
- **For step 5.4 and the Phase 4 gates: diagnostic line under order.** In the cyclic-closure cases, DR-8's line comparison holds the new engine to the recorded order's cycle entry (line 2), because order-dependent cases are checked in recorded order only.
- **For step 1.5: tests with no case.** The 86 tests that are not captured have the §3.4 dispositions given in `coverage.md`. For the Store-level tests (`templates.rs`, `environments.rs`, `substitution.rs`), "kernel where the subject is carried, otherwise dropped" is not yet decided per test. The same holds for the declaration-level `packs.rs` and `name_lookup.rs`, and for the parser-only `variadic_coverage_reconciliation.rs:142`. The same goes for the 3 in-source tests in unassigned files.
- **For the Phase 0 exit (the fixed sample).** Classification and the runner both go through `Replay` and `garns_cases::order`, so they classify identically by construction. The exit's fixed-sample check is not run here.
- **Commit shas.** This section does not name its own commit shas.

## Step 0.4: authoritative cases and the ledger

No change to `native/oracle`, `native/Cargo.toml` or `native/Cargo.lock`. The oracle's replay binary was rebuilt from unchanged oracle sources, because its path dependency `garns_cases` changed.

### What was built

`garns_cases`:
- `Rendered::Stated(String)`, JSON `{"stated": text}`: an authoritative expectation that states only what its rule states. Engines never produce it.
- `compare::stated(text, observed)`, used by `compare` for a stated position. The forms are `ok` (any term), `dependent` (a dependent term), `error CODE`, optionally followed by `line N` and then `column N`, or the summary of a term. A stated position takes no part in the `dependent` or identity comparison.
- `src/summary.rs`, `summary(rendering) -> Option<String>`: it parses the `RENDERING.md` grammar and prints the text view of the hand-written rows and probes (`b836420:tests/template_goldens.rs` `result`, as `evidence/handwritten_rows.rs` uses it). Aliases are stripped at every level, packs are flattened in application arguments, and constants print as values. Specified in a new section of `RENDERING.md`.

`garns_conformance`:
- `src/authoring.rs`, `build(spec, root) -> Vec<(name, Case)>`: authoritative cases from an authoring spec. An entry has a rule id, a citation and one of three sources:
  - `program` with `queries` (an alias of `module Test` and its stated outcome). The `QueryRef` is the first token after `alias NAME =`, as `support::reference` queries it;
  - `fixture`: a `.garns` and `.expected` pair;
  - `from`: a captured session range. Documents, session and script are copied, and `expect` gives each alias's stated outcome, or one outcome per occurrence.
- `src/bin/author_cases.rs`: writes every spec's cases, pretty-printed, to `cases/authoritative/<group>/`.
- `src/ledger.rs`, the ledger of §3.5:
  - `Entry`, with `Class` (`OracleWrong`, `IntendedChange`, `RepresentationOnly`, `Defect`) and `State` (`Open`, `Proposed`, `Closed`);
  - `parse`;
  - `decided(rule)`: D-9 to D-29, DR-1 to DR-13, `owner ruling YYYY-MM-DD`, `contract line N` or `contract T-…`;
  - `check(entries, cases)`, which enforces each class's evidence: an oracle-wrong entry needs a decided rule and an authoritative case under the same rule; an intended change needs the owner decision; a representation-only entry needs one of the three listed normalisations; `closed_by` is set exactly when the entry is closed;
  - `blocking(entries, counts)`, the gate condition.
- `check_parallel(cases, engine)` in `src/lib.rs`, a parallel `check_case`. `tests/driver.rs` now uses it, with the same behaviour.
- `tests/authoritative.rs`:
  - the committed cases equal what the specs build;
  - every case is authoritative with a rule;
  - the ledger checks, and no finding cites a decided rule;
  - the ledger checker's own rules;
  - with `GARNS_ORACLE_REPLAY` set, the run against the oracle. It prints the row and probe counts and asserts that the failing cases are exactly the ledger's oracle-wrong cases plus the findings.

Data (not Rust):
- `native/conformance/authoring/{rows,probes,derivations,cycles_limits}.json`: the specs, each entry with its rule id and citation.
- `native/conformance/cases/authoritative/`: 165 case files.
- `native/conformance/ledger.json`: 19 entries and 1 finding.

| Group | Cases | Source | Rule ids |
|---|---|---|---|
| `rows` | 10, one per row file; 140 query positions | `tests/data/templates/*.{garns,expected}` at `c9255ad` (the oracle's copy), every row in file order | per file: R4, R7, R10, R14 (3 files), R19 (2), R20 (2) |
| `probes` | 30, one per `check` call of the 26 tests | `evidence/gap_probable_defects.rs`, programs expanded from its preludes | W1 and W2 (`bm4_`, `aa_`): DR-13; W3 (`f5_`): DR-7 |
| `derivations` | 102 | Plan §2.7: the 20 D-9 rows, the trailing program, E1–E5, the other pinned cases (taken from their captured sessions), the constructed `Outer[V, V].Broken[1]`, and the three revision-3 programs. Also the §2.6 worked example. | D-9, D-17, D-22, D-25, DR-12, contract line 7, C2, R12 |
| `cycles_limits` | 23 | Plan §2.8 derivations of the pinned cycle and limit tests (cited as counterexamples by review rounds 1–4), and the constructed `Shallow, Deeper` script of review round 2 P3-15 | `plan §2.8 cycles`, `plan §2.8 limits` |

### Choices the plan left open

- **Stated expectations instead of full renderings.** The rows and probes state a short text view or an error code. A full rendering also pins symbol positions, kinds and environments, and the oracle cannot supply it where it is wrong. The stated form keeps each authoritative expectation to what its source states.
  - It is an addition to §3.3's `Rendered`. The oracle compiles unchanged, because it never matches `Rendered` exhaustively.
  - Its comparison lives in `compare.rs`, the lint's exempt file.
- **Specs plus a generator.** An authoritative case is written once, readably, with its citation, in a spec. The case files are generated and committed, and a test keeps the two equal. The `fixture` and `from` sources read the oracle's test data and captured cases. If those inputs are removed at Phase 6, the committed case files stand alone, and that test's spec half must then be dropped.
- **Pinned programs come from captured sessions.** For §2.7's and §2.8's pinned tests, the documents and scripts are those of the captured sessions, and only the expectations are restated. So the query sites and script orders are the tests' own.
- **The two graph-entry probes.** The case model has no graph-level observation. Each is filed as the session query of its root request, with the expected answer:
  - `bm4_…graph_entry`: control `Text` and subject `Integer`;
  - `aa_…graph_entry`: `direct` and `through` both `Integer`.
  - Their graph-level assertion (state complete, no diagnostics) stays in the probe source and is checked at step 5.4, as §3.4 and step 5.4 provide.
  - Both still fail at `c9255ad` as session queries (W1 `E_INTERNAL`; W2 `E_INTERNAL` in reverse order and alone), so the 10/26 count is unchanged.
- **Probe counting.** A probe test passes when every case of its `check` calls passes. Two tests have several calls: `bm4_control_…` has 3 and `f5_control_inline_…` has 2.
- **Rule ids before the rule index.** Step 1.5 builds the rule index. Until then:
  - each row file carries the design rule for its subject;
  - each probe carries the DR row the plan names for it (§4 Phase 0 exit: DR-7 and DR-13);
  - each derivation carries its D-number, DR row, contract sentence or design rule;
  - the §2.8 cases carry `plan §2.8 cycles` or `plan §2.8 limits`. These are not decided rules, so a disagreement there is a finding.
- **Review counterexamples covered.** Covered here: every program in the plan and its eight reviews that states an expected outcome. The pinned tests they cite are covered by the §2.7 and §2.8 rows.
  - Not filed: the in-source `zip_failures/tests.rs:335-348` (a unit test, not a program), and the effects tests `scheduler_components.rs:130-141` and `:227-256`. Their `E_SCHEDULER_UNSUPPORTED` code is DR-9's subject in step 1.4, so no rule states it yet. They remain captured cases.
  - Also not filed: the code-base review's deferred-review programs R1–R3 and D-29. They are cited in `Findings.md`, not in the plan or its reviews.
- **Scope of the §2.7 rows from parameterised tests.**
  - `pending_pack_…` has 36 sessions: 24 hard (`E_MEMBER` line 6) and 12 soft (`Text`).
  - `transparent_aliases_do_not_soften_…` has 24 sessions, all `E_PACK_LENGTH_MISMATCH`.
  - `failed_zip_index_…` is filed for receiver `1` only (2 sessions), the variant §2.7 states.

### Results against the oracle

The oracle is the rebuilt replay binary at `native/oracle/target/debug/garns_oracle_replay`.
- 165 cases: 162 `Independent` and 3 order-dependent. 145 pass and 20 fail.
- **Rows: 140 of 140 pass**, in all three orders, cold and warm.
- **Probes: 10 of 26 pass.** The 16 failures are the 6 `bm4_`, 4 `f5_` and 6 `aa_` tests of `test-capture-inventory.md` §7, with the outcomes of the review log: W1 `E_INTERNAL` "binder operand was not scheduled"; W3 `Text`; W2 `E_INTERNAL` "structural compatibility must be requested from the scheduler", in every order or only in reverse and alone.
- **Derivations:** every pinned row passes. The three revision-3 programs fail as §2.7 predicted by reading: `Closed[Good].Result`, `Holder[Missing].Result` and the mandatory-operand variant's `Probe` each give `Text`. The constructed `Outer[V, V].Broken[1]` gives hard `E_PACK_LENGTH_MISMATCH`, as expected.
- **Cycles and limits:** every pinned row passes. The constructed script fails; see the finding below.

**Ledger** (`native/conformance/ledger.json`): 19 `oracle_wrong` entries, all `proposed` and filed by the implementer. Reviewers close them at the gate.

| Entries | Cases | Rule |
|---|---|---|
| OW-01 to OW-06 | the 6 failing `bm4_` cases (W1) | DR-13 |
| OW-07 to OW-10 | the 4 failing `f5_` cases (W3) | DR-7 |
| OW-11 to OW-16 | the 6 failing `aa_` cases (W2) | DR-13 |
| OW-17 | `derivations/closed_member_probe` | D-25 |
| OW-18 | `derivations/inherited_binding_at_candidate_probe` | DR-12 |
| OW-19 | `derivations/mandatory_boolean_operand` | contract line 7 |

**Finding: an authoritative case where the oracle disagrees and no decided rule supports the expectation.** It is recorded under `findings` in the ledger file; it is not an entry.
- `cycles_limits/completed_outcome_is_free`. The plan's §2.8 constructed script runs `Shallow`, then `Deeper = Loop[112, true]`, at `max_depth` 64. The plan says `Loop[49]` sits at depth 63 and is answered free from the completed `Loop[48]`, so `Deeper` succeeds. Review round 2 said the same of `c9255ad`, by reading.
- The oracle gives `E_ALIAS_LIMIT` at 3:24.
- Measured with the replay: after `Shallow`, `Loop[107, true]` succeeds and `Loop[108, true]` fails. Alone, `Loop[100, true]` already fails.
- So completed outcomes are free at `c9255ad`, but the root query costs about four levels more than the plan's arithmetic allows.
- No decided rule fixes the root's charges: §2.8's cost table is design, and DR-3 covers only limit visibility.
- Step 1.2b or step 4.18 must decide whether the new engine reproduces `c9255ad`'s charges or the plan's derivation. The case is kept as the plan states it.

### Lines

Physical lines of `.rs` files, net of lines removed.

| Crate | Sources | Tests | Step 0.4 | Crate total | Crate target (§2.2) |
|---|---|---|---|---|---|
| `garns_cases` | +206 (`summary.rs` 169; `compare.rs` +31; `json.rs` +2; `lib.rs` +4) | +25 | +231 | 1,213 | 800 |
| `garns_conformance` | +339 (`authoring.rs` 138; `ledger.rs` 143; `author_cases.rs` 36; `lib.rs` +22) | +105 (`authoritative.rs` 114; `driver.rs` −9) | +444 | 889 | 2,000 |
| Step 0.4 | +545 | +130 | +675 | | step figure 300 |

- The step is 375 lines (125%) over its figure.
- `garns_cases` is now 413 lines (52%) over its crate target. That is within the stop rule (100% over).
- The largest parts:
  - the summary-view parser (169), which the plan did not foresee, because it assumed full renderings for authoritative cases;
  - the ledger checker (143);
  - the spec reader (138).
- Case data, reported separately:
  - 165 case files, 539,326 bytes;
  - four spec files, 56,911 bytes;
  - `ledger.json`, 12,610 bytes.
- `RENDERING.md` gained 24 lines of documentation.

### Commands and results

From `garns/native`:

| Command | Result |
|---|---|
| `cargo build --offline -p garns_conformance --bins --tests` | built, no warnings |
| `./target/debug/author_cases $PWD conformance/authoring conformance/cases/authoritative` | rows 10, probes 30, derivations 102, cycles_limits 23 cases |
| `cd oracle && cargo build --offline --locked --bin garns_oracle_replay` (and `--tests`) | built; `git status native/oracle` clean |
| `cargo test --offline -p garns_cases -p garns_conformance` | 18 passed, 0 failed (cases 8 + rendering 2; authoritative 3 + driver 5); the two oracle checks skip without their variables |
| `GARNS_ORACLE_REPLAY=$PWD/oracle/target/debug/garns_oracle_replay cargo test --offline -p garns_conformance --test authoritative -- --nocapture` | "165 cases, 20 failed; rows 140/140 pass; probes 10/26 pass"; 3 passed (the failing set equals the 19 entries plus the 1 finding) |
| `GARNS_ORACLE_REPLAY=… GARNS_CASE_DIR=$PWD/conformance/cases/captured cargo test --offline -p garns_conformance --test driver oracle_cases_reproduce -- --nocapture` | "986 cases (970 independent, 16 order-dependent), 0 failed": the captured corpus is unaffected by the `garns_cases` change |

`GARNS_CASE_DIR` pointed at `cases/authoritative` makes `oracle_cases_reproduce` report the 20 explained failures. That test expects agreement, so `authoritative_cases_against_the_oracle` is the check for this directory.

### Deviations and open issues

- **Deviation, case model.** `Rendered::Stated` and its comparison are additions to §3.3, as described above. Captured cases and the replay protocol are otherwise unchanged.
- **For the Phase 0 exit:**
  - the 19 proposed entries must be closed by a reviewer, under DR-7, DR-13, DR-12, D-25 and contract line 7;
  - the finding on the §2.8 constructed limit script needs a ruling, or a corrected derivation, before the exit counts "every case";
  - DR-12 and DR-13 are accepted (owner ruling 2026-11-15), as the exit requires.
- **For step 1.5:** each row file has one rule id. The 140 rows may need per-row ids once the rule index exists. The §2.8 cases cite `plan §2.8 …` until the rule index gives those rules ids.
- **For step 5.4:** the graph-level halves of the two graph-entry probes are checked there.
- **For step 0.5:** the new sources were written to the §3.10 rules. A manual grep found no banned word, no pointer key and no `unreachable!`. The only `.code` comparisons are in `compare.rs`.
- **For Phase 6:** when `native/oracle` and the captured cases are removed, the spec half of `authoritative_cases_match_their_specs_and_the_ledger_checks` loses its inputs (`fixture`, `from`). The committed case files remain the authority.
- **Commit shas.** This section does not name its own commit shas.

## Step 0.5: structure lint and size report

### What was built

- `native/conformance/tests/structure_lint.rs` (382 lines), the §3.10 lint as an integration test, standard library only.
  - `lint_file(crate, path-in-crate, text)` returns violations. Raw-text rules run first (banned words, `E_` literals compared with `==`, `!=` or `matches!`, `.contains("UNSUPPORTED")`). Then `blank` replaces comments, strings, raw strings and character literals with spaces, keeping offsets and newlines, and the remaining rules run: `.code`/`.message` compared with `==` or `!=`, `unreachable!(`, pointer keys (`as *const ... as usize` in one statement), shared mutable state in `garns_engine` outside `db.rs`, `use super::*` in `garns_engine`, file size, function size.
  - Exemptions are as the plan lists them: `cases/src/compare.rs` for the two comparison rules; kernel `packs.rs` (6 `unreachable!`, 1,030 lines) and `recipe_sets.rs` (1 `unreachable!`); engine `execution/tests.rs` (740 lines, and `fixture` at 126 lines).
  - Scope: every `.rs` file under `native/{kernel,engine,cases,conformance}`, skipping `target`. Absent crates are skipped. Case data (JSON) is not scanned.
  - Tests: `the_tree_passes_the_structure_lint` (21 files now) and one negative test per rule group on synthetic snippets (banned words in comments, names and paths; literal and field comparisons; `unreachable!` counts; pointer keys, shared state, glob imports; file and function sizes at and over each limit, with their exemptions; the blanker on raw strings, lifetimes and nested comments).
- `native/conformance/src/size.rs` (86) and `src/bin/size_report.rs` (10): the §3.9 report. `size_report <native dir>` prints lines per crate against the §2.2 targets, and lines added to `.rs` files per step against the §4 figures. Step lines are read from `git log --numstat` for commits whose subject begins `Phase 0 step <id>`, so the report re-runs unchanged at later phases. `the_size_report_prints` runs it as a test.

### Choices the plan left open

- **Vocabulary built from parts.** The banned words, the `E_` prefix and the message-search needle are concatenated at run time, so the lint's own source passes its own raw-text rules. The plan leaves the self-application open.
- **`v2` matches as a whole token** (neighbours not alphanumeric), because a substring match would hit hex and version text. The three longer words match as substrings and case-insensitively. The lint covers the path and the text.
- **`unreachable!` scope** is `garns_engine` and `garns_kernel` as the plan says. `garns_cases` and `garns_conformance` are not linted for it, though none uses it.
- **Function length** counts from the `fn` line to the matching closing brace of the blanked text. Nested functions and closures are counted inside their outer function as well as on their own. Trait declarations without a body are skipped.
- **Comparison rules** also flag a `matches!` on the same line as an `E_` literal, and a `.code` or `.message` operand on either side of `==` or `!=`. Match arms on `E_` strings are allowed.
- **Step lines from git** rather than a hand-kept table, so the report cannot drift from the commits. Step 0.5's own row reads "not committed" until the commit exists.

### Lines

| Part | Lines |
|---|---|
| `tests/structure_lint.rs` | 382 |
| `src/size.rs` | 86 |
| `src/bin/size_report.rs` | 10 |
| `src/lib.rs` | 2 (module line and doc) |
| Step 0.5 | about 480 against 350, about 37% over |

The record gains this section. No case data was added.

### Current size report (before the 0.5 commit, from `size_report`)

| Crate | Lines | Target | Over |
|---|---|---|---|
| `garns_decl` | absent | 3,224 | |
| `garns_kernel` | absent | 7,000 | |
| `garns_engine` | absent | 12,000 | |
| `garns_cases` | 1,213 | 800 | +51% |
| `garns_conformance` | 1,368 | 2,000 | -31% |

| Step | Lines added | Figure | Over |
|---|---|---|---|
| 0.2 | 1,263 | 450 | +180% |
| 0.2b | 1,000 | 300 | +233% |
| 0.3 | 168 | 150 | +12% |
| 0.4 | 694 | 300 | +131% |
| 0.5 | about 480 | 350 | about +37% |
| 0.7 | not started | 450 | |

`garns_cases` is 51% over its crate target. The stop rule (100% over) is not triggered. The 0.2b figure counts every `.rs` line the commit added: the oracle edits plus the capture-side conformance code (`classify_captured`, `oracle.rs` and friends); the plan's 300 covered the oracle side only.

### Commands and results

From `garns/native`:

| Command | Result |
|---|---|
| `cargo build --offline -p garns_conformance --bins --tests` | built, no warnings |
| `cargo test --offline -p garns_conformance --test structure_lint -- --nocapture` | 8 passed, 0 failed; "structure lint: 21 files" |
| `cargo test --offline -p garns_cases -p garns_conformance` | all pass (cases 8 + rendering 2; authoritative 3, driver 5, structure_lint 8) |
| `./target/debug/size_report $PWD` | the report above |

`native/Cargo.toml` was not changed, so the older crates were not rebuilt in this step.

### Deviations and open issues

- No deviation from §3.10. The size figure for the step is over (about 37%), reported as §3.9 requires.
- The lint is text-based: a function inside a macro body, or a `fn` token in unusual syntax, is measured by the same brace rule, with no syntax tree. Cases that need `syn` are out of scope by plan.
- The kernel and engine exemptions name files that do not exist yet. They apply by path suffix inside the crate (`src/packs.rs`, `src/recipe_sets.rs`, `src/execution/tests.rs`), so step 2.2 and later must place those files at exactly those crate-relative paths or update the lint.
- The per-step report depends on commit subjects beginning `Phase 0 step <id>`. Later phases should keep that form, or extend `STEPS` in `size.rs`.
- **Commit shas.** This section does not name its own commit shas.

## Step 0.6: baseline sheet

### What was built

No Rust code. Two files under `garns/dev-docs/ResolverEngine-Redesign-Phase0/`:

- `baseline.md`: every count of plan section 1.2 (S1 to S14) and the related counts of 1.3 and 1.4, re-measured at `c9255ad`, with the method per number, a column comparing each with the plan, and a short list of the figures a pattern cannot reproduce.
- `baseline_measure.py`: 403 lines of Python (standard library only) that print the measured rows (`id | measure | value`, 48 rows) for any directory that contains `src/`. It blanks comments and strings, then matches code patterns; no syntax tree.

### Choices the plan left open

- **Measure an export, not the oracle.** `native/oracle` has the capture edits of steps 0.2b and 0.3 (90 engine files, 32,619 lines), so the baseline is taken from `git archive c9255ad native/resolver`. Five rows differ between the two trees (engine size, S8 lines, S10 function bodies, S13 `retained` path lines, S14 share); the export agrees with the plan on all of them.
- **S10 query layer** is defined as functions whose signature names `TaskContext`, whole engine. That reproduces 63 functions and 7,873 lines; restricting to the `retained_selection` tree gives 62.
- **Counts of 1.3 and 1.4** were added (they are cheap and the plan's gates mention them), though the step named S1 to S14 only.

### Results

- One count differs from section 1.2: S11 pointer-cast keys, plan 57, measured 58. The extra match is `stack.rs:35`, a stack-address probe; excluding `stack.rs` gives 57. Every other S1 to S14 count, and the 1.3 and 1.4 counts, equal the plan.
- Not mechanical: S5 (15 hand-assembled sites, a cited list), the reachability behind S13's 890 lines, and S8's "one scalar walker unreachable". The sheet says so per row.

### Lines

| Item | Lines |
|---|---|
| `baseline_measure.py` | 403 |
| `baseline.md` | about 110 (prose and tables) |
| `.rs` lines | 0 (step has no Rust; no §4 figure) |

### Commands and results

From `garns`, with `/tmp/base` any empty directory:

| Command | Result |
|---|---|
| `git archive c9255ad native/resolver \| tar -x -C /tmp/base` | exported |
| `python3 -I dev-docs/ResolverEngine-Redesign-Phase0/baseline_measure.py /tmp/base/native/resolver /tmp/base/native/resolver/tests` | 48 rows; all equal section 1.2 except S11 (58 against 57) |
| the same against `native/oracle` | differs only in the five rows named above (capture edits) |

No cargo build or test was run: the step changes no crate.

### Deviations and open issues

- No deviation from the plan. The plan is not edited.
- The script's file lists and type names are those of `c9255ad`. When the new engine exists, a later phase must adapt the file sets, or compare through the structure lint and size report instead; the sheet states which figures have a lint rule.
- **Commit shas.** This section does not name its own commit shas.

## Step 0.7: growth generators

No change to `native/oracle`, `native/cases`, `native/Cargo.toml` or `native/Cargo.lock`. The replay binary was rebuilt from unchanged oracle sources (a no-op build). This section also corrects step 0.6's "four rows" to five.

### What was built

`garns_conformance`:
- `src/growth.rs`, the framework.
  - `Program` (document text and `(alias, stated outcome)` queries) and `Generator` (`name`, small size `n`, `max_depth`, and a builder from size to `Program`). `generators()` returns all 102 in data-file order.
  - `Generator::case(source, large)` builds the case at `n` or `4n`: one document `/p/main.garns`, one `Query` step per query with its site from `authoring::site` (now `pub(crate)`), stated expectations, and provenance from the data file (source test file, test name and captured session).
  - `parse_sources` reads the data file. `outcome(engine, case)` gives a generated case's mismatches in recorded order, cold.
  - The bound: `Metrics` (`BTreeMap` of `<group>.<field>` to count), the `Metered` trait (`measure(case)` runs the script once in one session and returns the observations and the session's metrics), `limit(metric)`, `excess(small, large)` and `check(engine, [case at n, case at 4n])`. `check` applies the bound only when both sizes give their stated outcomes; otherwise it reports the wrong outcomes.
- `src/growth/{scheduler,g6au,members,sources}.rs`: the ported generators, each citing its source function and line.
- `src/lib.rs`: `parallel(cases, engine, f)`, a parallel map over cases with one engine per thread. `check_parallel` now calls it, with the same behaviour.
- `tests/growth.rs`, five tests:
  - `every_growth_test_has_generators_or_a_drop`: the registry and the data file agree in order; every test of `growth-tests.txt` has generators or one drop; no session is used twice; every case builds.
  - `the_bound_and_its_exceptions`: limits and `excess` on hand-made metrics, at and just over each limit, including a metric that is zero at `n`.
  - `the_check_applies_the_bound_after_both_outcomes`: a synthetic `Metered` engine. Linear metrics pass, and so do pack node visits at 7x and ordered pairs at `n(n-1)/2`. The quadratic negative control (`n²`) fails with exactly that metric. A wrong outcome at both sizes fails without the bound being applied.
  - `generators_reproduce_their_captured_sessions` (needs `GARNS_GROWTH_CAPTURE`): each generated case equals its captured session in documents, session parameters and query sites, and its stated outcomes hold for the captured observations.
  - `generated_cases_have_their_outcomes_against_the_oracle` (needs `GARNS_ORACLE_REPLAY`): every case at both sizes, through the replay, in recorded order, cold.

Data (not Rust): `native/conformance/cases/growth-generators.txt`, 112 lines. It has one line per generator (name, source test file, test name, captured sessions at `n` and `4n`) and six drop lines with reasons.

| Source test file | Tests | Generators | Slice generators (Phase 3) |
|---|---|---|---|
| `scheduler_growth.rs` | 7 (2 dropped) | 13: `work` (4 shapes), `mixed_cycle`, `causal_work` (6 shapes), `causal_failure`, `family_forwarding` | `scheduler/work:peel`, `scheduler/work:forward`, `scheduler/causal_work:x14_projected` |
| `g6au_nested_supports_growth.rs` | 5 | 8 | `nested/chain:*` (all four variants) |
| `g6au_*` concept, requirement, supports, selection, packs | 10 | 23 | |
| argument and formal-member values, member values, pack expressions, structural paths, written constructors | 17 | 17 | |
| `selection_records.rs` | 1 | 1 | `selection_records/rejection_work` |
| `reproductions.rs`, `environments.rs` | 5 (1 dropped) | 21 | |
| `probe_sources.rs` | 8 | 15 | |
| `template_sources.rs` | 6 (2 dropped) | 4 | |
| `resolved_graph.rs` | 1 (dropped) | 0 | |
| Total | 60 (6 dropped) | 102, giving 204 cases | |

**Dropped, with reasons** (all six are in the data file):

| Test | Reason |
|---|---|
| `scheduler_growth.rs` `fixed_parameters_do_not_force_eager_tail_reporting`, `exact_proof_reporting_growth_gate` | The metric is the delta across `report_retained_proofs()`, which is not a query and is not in `Db::metrics()` (the plan's example) |
| `environments.rs` `f2_programs_keep_name_lookup_and_time_linear` | Declaration-scope name lookups (a `garns_decl` counter, `Core::counters`) and wall-clock time; neither is in `Db::metrics()`, and the plan asserts no clock |
| `template_sources.rs` `discovering_many_nested_specializations_has_linear_work_counts` | `specialization_nodes`, a `garns_decl` counter |
| `template_sources.rs` `many_defaults_referencing_the_first_formal_do_not_rescan_the_prefix_chain` | Declaration-scope name lookups, a `garns_decl` counter |
| `resolved_graph.rs` `field_publication_grows_with_the_input_without_copying_type_nodes` | Graph publication work (`ResolvedGraph::work`), audit sums and JSON length at the graph entry. None is in `Db::metrics()`, and the case model has no graph-level observation. |

### Choices the plan left open

- **Which generators are kept.** A generator is dropped only when what it measures is not session query work that `Db::metrics()` can report: a non-query operation, the graph layer, `garns_decl` counters or the clock.
  - Generators that read old-engine `Counters` fields (`validity_nodes`, `frames`, `selection_*` and so on) are kept. §3.7 says the bound applies to every metric of `Db::metrics()`, which replaces those fields, so the source test's own metric list is not carried.
- **Sizes.** `n` is the source test's small size, and every source pair is `n` and `4n` (64 and 256, 256 and 1,024, 128 and 512, and 4 and 16 for nested arithmetic).
  - A test that ran several size pairs or shapes has one generator per pair or shape, so each generator maps to exactly two captured sessions.
  - `exact_proof_reporting_growth_gate`'s printed-only middle size is dropped along with that test.
- **Stated outcomes are the source test's assertions**, in the stated forms of `RENDERING.md`:
  - an asserted code is `error CODE`, without line or column, which vary with the size;
  - equality with an expected alias is that alias's summary (`Integer`, `Text`, `true`, a number, `"none"`);
  - an asserted constant is its value;
  - `contains_dependent` is `dependent`;
  - a query the test only unwraps is `ok`.
  - Every stated outcome was checked against the captured observation and the replay.
- **Recorded order, cold, only.** The metrics a generator defines depend on its script: two passes, reversed names, warm repeats. So its cases are checked in recorded order, cold. They are not order-classified.
  - They are `OrderClass::Unclassified` and `CaseStatus::Captured`, with the provenance of the captured session they reproduce. They live in memory and are not written as case files.
- **Names come from a data file.** Many source file and test names contain words the §3.10 lint bans in sources, so the generator registry in Rust uses short names (`structural_paths/fanout:reject`), and `growth-generators.txt` maps them. This follows step 0.3's `growth-tests.txt`.
- **The metrics interface.** `Metered` is the trait the step 3.1 runner adapter implements over `Db::metrics()`. Metric names are `<group>.<field>`.
  - Exactly `pack.node_visits` gets 8x.
  - Exactly `work.ordering_pairs` gets the square of the linear bound, `(4.5)² = 20.25` (`81/4`). It is quadratic by definition, and `4n(4n-1)/(n(n-1))` stays within 20.25 for every `n ≥ 4`.
  - Every other metric gets 4.5x. Comparisons use integers (`b·den > max(a,1)·num`).
- **Fidelity check against the capture.** Step 0.3's staging capture holds every growth session the source tests created, so the generators are checked literally against it: text, depth, sites and outcomes. Two deliberate mutations were run and reverted: a whitespace change plus a wrong outcome in `work`, and a wrong code in `cyclic_fanout`. Each made exactly the mutated generators fail.

### Lines

Physical lines of `.rs` files.

| Part | Lines |
|---|---|
| `src/growth.rs` (framework and bound) | 194 |
| `src/growth/scheduler.rs` | 111 |
| `src/growth/g6au.rs` | 253 |
| `src/growth/members.rs` | 226 |
| `src/growth/sources.rs` | 205 |
| `tests/growth.rs` | 159 |
| `src/lib.rs` (`parallel`, module line) and `src/authoring.rs` (visibility) | +15, −3 |
| Step 0.7 | 1,163 added (1,160 net), against the step figure of 450 |

- The step is 713 lines (158%) over its figure.
- Most of the size is the program text of 102 generators across 54 tests (795 lines in the four generator files), which the plan's figure did not anticipate. The framework, the bound and its tests come to about 370 lines.
- `garns_conformance` is now 2,528 lines against its 2,000 target (+26%), inside the stop rule. `garns_cases` is unchanged at 1,213.
- Case data: `growth-generators.txt`, 112 lines and 13,959 bytes. No case files are written.

### Commands and results

From `garns/native`. `<scratch>` is the session scratchpad, which holds step 0.3's staging capture `<scratch>/capture-0.3` (not committed).

| Command | Result |
|---|---|
| `cargo build --offline -p garns_conformance --bins --tests` | built, no warnings |
| `cd oracle && cargo build --offline --locked --bin garns_oracle_replay` | up to date; `git status native/oracle` clean |
| `cargo test --offline -p garns_cases -p garns_conformance` | 31 passed, 0 failed (cases 8 + rendering 2; authoritative 3, driver 5, growth 5, structure_lint 8); the three external-input checks skip without their variables |
| `cargo test --offline -p garns_conformance --test structure_lint -- --nocapture` | 8 passed; "structure lint: 27 files" |
| `GARNS_GROWTH_CAPTURE=<scratch>/capture-0.3 cargo test --offline -p garns_conformance --test growth generators_reproduce_their_captured_sessions` | 1 passed: all 204 cases equal their captured sessions, and every stated outcome holds for the captured observation |
| `GARNS_ORACLE_REPLAY=$PWD/oracle/target/debug/garns_oracle_replay cargo test --offline -p garns_conformance --test growth generated_cases_have_their_outcomes_against_the_oracle -- --nocapture` | "204 generated cases against the oracle, 0 failed"; 1 passed, 39.5 s on 12 cores |
| the same variable, `--test authoritative -- --nocapture` | "165 cases, 20 failed; rows 140/140 pass; probes 10/26 pass"; 3 passed, as at step 0.4 (after the `check_parallel` refactor) |
| the same variable with `GARNS_CASE_DIR=$PWD/conformance/cases/captured`, `--test driver oracle_cases_reproduce -- --nocapture` | "986 cases (970 independent, 16 order-dependent), 0 failed"; 1 passed, as at step 0.3 |
| `./target/debug/size_report $PWD` | `conformance` 2,528 against 2,000 (+26%); `cases` 1,213 against 800 (+51%) |

`native/Cargo.toml` is unchanged, so the older crates were not rebuilt. To recreate the staging capture for the fidelity check, run step 0.3's capture command (`cd native/oracle && GARNS_CAPTURE_DIR=<dir> cargo test --offline --locked --no-fail-fast`) and point `GARNS_GROWTH_CAPTURE` at `<dir>`.

### Deviations and open issues

- **No deviation from scope.** The case model, the oracle and the replay protocol are unchanged.
- **For step 3.1 (the runner adapter):**
  - implement `growth::Metered` over `Db::metrics()`, with metric names `<group>.<field>`;
  - the two exceptions match the exact names `pack.node_visits` and `work.ordering_pairs`. If the engine reports several pack works (the old engine had value, semantic and causal), the names or `growth::limit` must be aligned.
  - The growth report for the Phase 3 gate is `growth::check` over the slice generators.
- **Stated forms cannot carry two assertions:**
  - `nested/ambient:success` asserts a concrete (non-dependent) result. Its stated outcome is the summary `F0[1]`, and no stated form says "not dependent".
  - `probe_sources/shared_constructor` asserts `A == B`. `A`'s raw rendering exceeds the 1 MiB limit (`Oversize`), so `A` is stated `ok` and the identity is not stated.
- **Source-test checks that are not growth bounds are not carried.** Examples: exact per-size counts (`supports == count`), "each metric nonzero" (`selection_records.rs`), warm repeats doing no work, exact formulas (`template_sources.rs` registration, `b == 4a`) and wall-clock limits. The plan's bound replaces the per-test bounds.
  - The source's 6.0x allowance for `composition_map_entries` and `composition_map_hits` (`scheduler_growth.rs` `family_forwarding`) is also not carried; the plan lists no such exception.
  - Step 1.2c or step 5.3a should decide whether any of these become explicit work assertions.
- **For the Phase 0 exit:** the generated cases are checked against the oracle for outcomes only. The bound itself is unmeasured until the engine adapter exists, as the plan says.
- **Size drift:** step 0.7 is 158% over its figure, and `garns_conformance` is 26% over its crate target. The stop rule is not triggered; this is reported for the Phase 0 exit size report.
- **Commit shas.** This section does not name its own commit shas.

## Phase 0 exit preparation (lane owner)

**The step 0.4 finding is resolved under the plan's §0 default.**
- The constructed limit script of §2.8 was: `Shallow`, then `Deeper = Loop[112, true]`, at `max_depth` 64. The oracle gives `E_ALIAS_LIMIT` for it.
- The plan's figure assumed one level per `Loop` step from the root. The oracle charges the root about four more levels. No decided rule fixes the root's charge, because DR-3 covers only limit visibility.
- So the case keeps the plan's purpose and takes its numbers from `c9255ad`, as §0 directs where the rules are silent:
  - After `Shallow`, `Edge = Loop[108, true]` exceeds the limit, and `Deeper = Loop[107, true]` succeeds.
  - A cold `Deep = Loop[96, true]` fails (the `contextual_depth` cases), so the success can only be the free answer from the completed `Loop[48]`.
- The rule-index gap "root depth charge" is carried to steps 1.5 and 4.18.
- The ledger's `findings` list is now empty. The plan text is unchanged.

**Fixed-sample classification check.** `driver.rs::a_fixed_sample_keeps_its_recorded_class`.
- The sample is every tenth captured case in path order, plus all 16 order-dependent cases: 113 cases.
- Each is replayed in three orders through the runner's adapter to the replay binary and classified again with `garns_cases::order::classify`.
- Result: 0 cases differ from the class recorded at step 0.3.

**Open item P3-21 (Safety-4), decided.** `garns_cases` is not frozen with the oracle, because Phase 3 may need to extend the case model. Instead, any change to `garns_cases` after this exit must, in the same commit:
1. rebuild the replay binary (`cd native/oracle && cargo build --offline --locked --bin garns_oracle_replay`);
2. rerun `oracle_cases_reproduce`, `a_fixed_sample_keeps_its_recorded_class`, `authoritative_cases_against_the_oracle` and `generated_cases_have_their_outcomes_against_the_oracle`;
3. record one ledger line.

**Oracle permitted edits, frozen from this exit.** Changed files relative to `c9255ad` `native/resolver`:

| Edit | Files |
|---|---|
| 1 | `Cargo.toml`, `Cargo.lock`, `.gitignore` |
| 2 | `src/templates/capture.rs`, `capture/render.rs`, `capture/replay.rs`, and `src/templates/mod.rs` (`pub mod capture;`) |
| 3 | `src/templates/retained_selection/source_task.rs` (the hooks in `resolve_scheduled` and `apply_scheduled`), `src/resolved_graph/build.rs` |
| 4 | `src/templates/model.rs` (`constraint_tokens`) |
| 5 | `tests/support/mod.rs`, `tests/template_sources.rs`, `tests/g6au_retained_concept_resources.rs` |
| 6 | `src/bin/garns_oracle_replay.rs`, and the `garns_cases` path dependency |

**Exit checks.** All run from `native/`, with `GARNS_ORACLE_REPLAY=$PWD/oracle/target/debug/garns_oracle_replay` and `GARNS_CASE_DIR=$PWD/conformance/cases/captured`.

| Criterion | Result |
|---|---|
| Oracle suite with capture on and off (steps 0.2b and 0.3) | 563 passed, 1 ignored, both ways. 0 incomplete sessions. `git status native/oracle` clean, so the goldens are unchanged. |
| Runner against the oracle | 986 of 986 captured cases reproduce: 970 `Independent` in three orders, cold and warm; 16 `OracleOrderDependent` in recorded order |
| Rows | 140 of 140 pass |
| Probes | 10 of 26 pass. 16 have oracle-wrong entries OW-01..16, under DR-13 and DR-7 |
| Other authoritative cases | 165 in all. 19 fail, and these are exactly the 19 ledger entries OW-01..19, state `proposed`. A reviewer closes them at this gate. |
| Coverage table | No unexplained zero (`ResolverEngine-Redesign-Phase0/coverage.md`) |
| Replay versus runner sample | 113 cases, identical |
| Generators | 204 generated cases have their expected outcomes against the oracle |
| Main workspace | `garns_resolver`, `garns_values` and `garns_syntax`: 576 passed, 1 ignored. Untouched. |
| Structure lint | Clean |

**Size report** (`cargo run -p garns_conformance --bin size_report -- $PWD`). These figures are reported only; no crate exceeds the 100%-over stop rule.

| Crate | Lines | Target | Over target |
|---|---|---|---|
| `garns_cases` | 1,213 | 800 | +51% |
| `garns_conformance` | 2,555 | 2,000 | +27% |

| Step | Lines | Figure | Over figure |
|---|---|---|---|
| 0.2 | 1,263 | 450 | +180% |
| 0.2b | 1,000 | 300 | +233% |
| 0.3 | 168 | 150 | +12% |
| 0.4 | 694 | 300 | +131% |
| 0.5 | 480 | 350 | +37% |
| 0.7 | 1,163 | 450 | +158% |

## Phase 0 exit remediation, round 1

Work list: `ResolverEngine-Redesign-Phase0-RemPlan.md`, against `ResolverEngine-Redesign-Phase0-ReviewCode.md` (NO-GO, 1 P2, 2 P3) and `ResolverEngine-Redesign-Phase0-ReviewSafety.md` (GO, 5 P3). One patch by one implementer, before the oracle's permitted edits freeze. The plan is unchanged.

**Scope.** Changed: `native/oracle/src/templates/capture/render.rs` (permitted edit 2, the renderer), `native/cases/**`, `native/conformance/**`, this record, and two new sections of `ResolverEngine-Redesign-DesignAndPlan-Verdict.md`. Reference-only and unchanged: `native/resolver`, `native/syntax`, `native/parser`, `native/values`, every other oracle file, the plan, the reviews, the evidence fact sheets and `coverage.md`. No new external crate; `native/Cargo.toml` and both lock files are unchanged.

### Dispositions

| Finding | What was done | Closure evidence |
|---|---|---|
| Code P2-1 | Option (a). The renderer renders a term's environment (`Bound`, `Family`, `FamilyView`, the three sited pending forms, `Instance.environment`) in the `Context` form: owner, instance, the layer's own bindings, parent, layer by layer. `E` and `EnvRef` are now one form. `RENDERING.md` row `E` and the `EnvRef` paragraph say so; the reference renderings use it. Recaptured, reclassified, `cases/captured` and `cases/authoritative` regenerated. | `cases/tests/corpus.rs` `equal_renderings_have_one_identity` over `cases/captured`: at cc14917's corpus it fails with 5 collisions, all in `application_graph/selected_application_matches_fixed_graph_json__0` (positions 9/13, 9/14, 10/13, 10/14, the reviewer's case, and 11/15); after, "986 captured cases, 0 rendering collisions". `cases/tests/rendering.rs` `environments_render_their_owner_and_instance`: three `Bound` terms differing only in owner or only in instance, written from the grammar, all different. |
| Code P3-1 | The comparison rules use one test, `compared`, on blanked text: an operand beside `==`/`!=` (after `.as_str()`, `.as_ref()`, `.as_deref()`, `.to_string()`, `.to_owned()`, `.clone()`), the receiver of `.eq(`/`.ne(`, or anywhere inside the delimited arguments of `assert_eq!`, `assert_ne!`, `debug_assert_eq!`, `debug_assert_ne!`, `matches!` (any delimiter, any spacing, any number of lines) or of `.eq(`/`.ne(`. A code literal bound by `const`, `static` or `let` is also caught where that name is compared. `unreachable!` is counted with any spacing and `(`, `{` or `[`. `.addr()`, `.expose_provenance()` and `as *mut … as usize` are pointer keys. `Atomic*` types are shared mutable state in `garns_engine`. The `compare.rs` exemption holds. | `comparisons_through_macros_methods_names_and_spans_fire` (every form of the review's table, and more, fires for both the literal and the `.code`/`.message` rules, and none fires in `cases/src/compare.rs`; a named code that is only emitted does not fire) and `unreachable_spacing_pointer_addresses_and_atomics_fire`. The tree passes: "structure lint: 30 files". |
| Code P3-2, Safety P3-4 (vacuous checks) | `garns_conformance::oracle::oracle_inputs` gates every oracle check: a missing variable skips with a notice, or fails under `GARNS_REQUIRE_ORACLE=1`. `oracle_cases_reproduce` and `a_fixed_sample_keeps_its_recorded_class` fail on an empty load and assert (986, 970, 16) when `GARNS_CASE_DIR` is the committed corpus. `authoritative_cases_against_the_oracle` asserts 166 cases and `generated_cases_have_their_outcomes_against_the_oracle` 204. Every command below sets `GARNS_REQUIRE_ORACLE=1`. | With `GARNS_REQUIRE_ORACLE=1` and no variables, the four oracle checks fail ("…: GARNS_REQUIRE_ORACLE=1, but GARNS_ORACLE_REPLAY and GARNS_CASE_DIR are not set"). With `GARNS_CASE_DIR` an empty directory, both driver checks fail ("no cases under …"). |
| Safety P3-4 (prose freezes) | **Freeze tripwire:** `ledger.json` gains `freeze` records `{subject, hash, change}`; `ledger::tree_hash` is FNV-1a 64 over every file of the tree except `target/` and `.DS_Store`, in path order (path, a zero byte, length, bytes). `tests/tripwires.rs` `frozen_trees_match_their_ledger_records` requires the latest record of `native/oracle` and of `native/cases/src` to equal the tree. **Probes tripwire:** `the_probe_spec_matches_the_probe_file` reads every `#[test]` of `gap_probable_defects.rs` and the last `&[...]` argument of each `check(...)` call; every test has spec cases and each test's set of query arrays equals its spec cases' queries; the two graph-entry probes, which have no `check(...)`, are named. **Rule check:** `ledger::decided` takes `contract line N` only for 1 ≤ N ≤ the contract file's 322 lines (`include_str!` of `RustResolver-CausalContract.md`), `contract T-…` only for a row of its table, DR-1..DR-13, D-9..D-29, and an owner ruling only on a calendar date. | Each tripwire fired on a one-byte temporary edit, then was reverted (tree hashes rechecked): `render.rs` comment `:` → `;` gave `fnv1a64:c73b9105b3b82caf` against the recorded `d341efa514146e22`; `order.rs` comment `warm` → `Warm` gave `0f302c915df287b4` against `5157a14aa4561914`; `probes.json` `Pair[Text, Integer]` → `Integet` failed on that test's arrays; `ledger.json` OW-01 `DR-13` → `DR-19` failed "an oracle-wrong entry needs a decided rule". `the_ledger_requires_the_evidence_of_each_class` now also rejects `contract line 323`, `9999` and `0`, `contract T-L999`, `DR-0`, `owner ruling 2026-13-01`. |
| Safety P3-3 (and Code §3 residual) | `OrderClass::OracleOrderDependent { agreeing: Passes }`: the (order, pass) pairs that agreed at classification (`order::Passes`, `order::agreement`; `classify` returns `Independent` exactly when all six agree). JSON `"agreeing": ["recorded:cold", …]`, required for an order-dependent case and required to hold `recorded:cold`. `check_case` checks every agreeing pair, and always recorded cold. Classification moved into `garns_conformance::classify::classify_case` (the binary calls it): it fails when recorded cold does not reproduce, lists every replay fault (`compare::replay_fault`), and fails on a fault that no line of `cases/replay-dispositions.txt` (`<file> <test> <session> <code> <reason>`) names with its code; the binary also fails on a disposition that matches no fault. The 10 application-graph sessions are its 10 lines, code `E_REPLAY_ENVIRONMENT`. | After regeneration the 10 application cases carry `recorded:warm` (6 also `reverse:warm`) and are checked on it; `structured_edge…` sessions 0 and 1 carry `recorded:warm`, `contextual_depth…` session 1 `recorded:warm, reverse:warm`, `signature_sites…` 6 and 7 `one_session_per_query` cold and warm; `contextual_depth…` session 0 stays recorded cold only. `driver.rs` `a_replay_fault_needs_a_disposition`: a fake engine that answers `E_REPLAY_SITE` in reverse is refused with no disposition and with one for another code, accepted with its own. The binary itself, on one application session: empty dispositions file, exit 1 ("replay fault E_REPLAY_ENVIRONMENT has no disposition"); the full file, exit 1 (9 dispositions match no fault); that case's line only, exit 0. |
| Safety P3-1 | Authored case `derivations/shared_constructor_small`: the `probe_sources/shared_constructor` program at n = 4, `max_depth` 32768, `A` and `B` stated `Integer`, rule `contract line 7`. The generator's doc comment, and this record, now call the generator's `ok` a lost outcome: `ok` also accepts `Text`, the wrong selection. | `authoritative.rs` `the_small_shared_constructor_case_rejects_the_candidate`: an observation of `Text` for `A` is a `Result(0)` mismatch, `Integer` none. Against the oracle the case passes (it is not among the 19 failing cases). |
| Safety P3-2 | Recorded. The Verdict has a new section "Erratum, 2026-11-15: plan §2.8, root depth charge", naming steps 1.3, 1.5 and 4.18, and a row in "Open items added at the Phase 0 exit". `cycles_limits.json` entry `completed_outcome_is_free` carries `"basis": "oracle (§0 default)"` (spec only, not written to the case). | `the_limit_case_is_marked_oracle_based`; the status line reads "166 cases (165 independent evidence, 1 oracle-based under §0), …". |
| Safety P3-5 | Recorded as an owner item: does `Db::metrics()` expose the declaration work that queries cause? It names `environments.rs` `f2_programs_keep_name_lookup_and_time_linear`, `template_sources.rs` `many_defaults_referencing_the_first_formal_do_not_rescan_the_prefix_chain` and `template_sources.rs` `discovering_many_nested_specializations_has_linear_work_counts`; due at step 1.3 or step 3.1. | This paragraph, and the Verdict section "Open items added at the Phase 0 exit". |
| Ledger OW-01..OW-19 | `state: closed`, `closed_by: "ResolverEngine-Redesign-Phase0-ReviewSafety.md §0.3"` on all 19. | The status line's "ledger gate: 0 open or proposed" (`ledger::blocking` over every entry); `ledger::check` reports no problem. |

### Correction to step 0.3

Corrected in remediation 1 (Safety P3-3): step 0.3's sentence "No order-dependent case is a capture or replay fault" is wrong for the 10 application-graph sessions. They are order-dependent only because the replay cannot place their environments outside recorded order (`E_REPLAY_ENVIRONMENT`), which is a harness limit, not oracle order dependence. The same holds for step 0.3's choice "No order-dependent case is a fault". They are now listed with that reason in `cases/replay-dispositions.txt`, and are checked on every pass that agrees, recorded warm included. `coverage.md` still says order-dependent cases are checked "in recorded order, cold"; this section supersedes that sentence (the remediation's scope did not include `coverage.md`).

### Choices the dispositions left open

- **`E` is the `Context` form.** Adding `owner=`/`instance=` to the flattened form would still have lost which layer binds what. With the `Context` form, every field the store interns an environment by (`instance`, `parent`, `owner`, bindings sorted and unique) is rendered, so the rendering is injective on environments whenever it is on symbols, instances and terms. The kept corpus grew from 4,665,868 to about 7.2 MB. No kept case renders `Oversize`; 12 excluded growth sessions do.
- **The agreeing set is per (order, pass), not per position**, as the RemPlan states. About 30 of the 75 application positions agree in reverse cold but are not checked there, because reverse cold as a whole does not agree.
- **Authored order-dependent entries name their passes.** `authoring` requires `agreeing` with `order: "oracle_order_dependent"`. `completed_outcome_is_free` states `["recorded:cold"]`: measured with all six pairs, it disagrees in recorded warm (position 1), reverse and one session per query. The two `from` cases copy their captured set.
- **Fault codes are matched in `compare.rs`** (`compare::undisposed`), the one file the lint exempts, so classification compares no code outside it.
- **The hash is FNV-1a 64**, standard library only. It is a tripwire against unrecorded change, not a defence against a deliberate collision. A Python re-implementation gave the same two values.
- **`GARNS_REQUIRE_ORACLE` covers the four oracle checks.** `generators_reproduce_their_captured_sessions` needs a capture directory, not the oracle, and still skips without `GARNS_GROWTH_CAPTURE`; the verification below sets it.
- **The P3-5 owner item is a new Verdict section** ("Open items added at the Phase 0 exit", which continues the open-items table), because this patch adds sections to the Verdict and rewrites none.
- **Known lint limits, recorded:** a code reaching a comparison through a function argument or a field of another name, or a comparison method other than `eq`/`ne` (for example `starts_with`), is not caught. The lint is still text-based.

### The P3-21 protocol, run for this change

`native/cases/src` changed (order classes, JSON `agreeing`, `replay_fault`, `undisposed`). In this patch: the replay binary was rebuilt; `oracle_cases_reproduce`, `a_fixed_sample_keeps_its_recorded_class`, `authoritative_cases_against_the_oracle` and `generated_cases_have_their_outcomes_against_the_oracle` were rerun with `GARNS_REQUIRE_ORACLE=1`; the ledger's `freeze` records name the change and the new hashes, `native/oracle` `fnv1a64:d341efa514146e22` and `native/cases/src` `fnv1a64:5157a14aa4561914`. From this record the oracle's permitted edits are frozen, and the freeze tripwire enforces it.

### Lines

Physical lines of `.rs` files changed, from `git diff --numstat` (added, removed):

| Crate | Sources | Tests | Net | Crate total (size report) | Target |
|---|---|---|---|---|---|
| `garns_cases` | +118, −20 | +142, −14 | +226 | 1,439 | 800 (+79%) |
| `garns_conformance` | +234, −67 | +473, −71 | +569 | 3,124 | 2,000 (+56%) |
| oracle (`capture/render.rs`, permitted edit 2) | +8, −23 | 0 | −15 | frozen, no target | — |
| Remediation 1 | +360, −110 | +615, −85 | +780 | | no §4 figure |

- Both crates stay inside the §3.9 stop rule (100% over). `garns_cases` grew by the order-class model and its JSON (about 100 source lines) and by the corpus and rendering tests; `garns_conformance` mostly by tests: the lint's negative cases (+142 net), the tripwires (130) and the driver's classification tests.
- Case data, reported separately: `cases/captured` 986 files, about 7.2 MB (536 files changed, renderings and `agreeing` only; 450 byte-identical); `cases/authoritative` 166 files (3 changed, `agreeing` only; 1 new); `cases/replay-dispositions.txt`, 10 lines; `ledger.json` (19 closures, 2 freeze records); spec edits in `cycles_limits.json` (`basis`, `agreeing`) and `derivations.json` (the new case).

### Commands and results

From `garns/native` unless stated. `R=$PWD/oracle/target/debug/garns_oracle_replay`; `<scratch>` is the session scratchpad (not committed).

| Command | Result |
|---|---|
| `cd oracle && cargo build --offline --locked --bin garns_oracle_replay` | built after the renderer edit, and rebuilt after the `garns_cases` change |
| `cd oracle && GARNS_CAPTURE_DIR=<scratch>/rem1/capture cargo test --offline --locked --no-fail-fast` | 563 passed, 0 failed, 1 ignored; 1,273 files, 0 incomplete, no `.tmp` left, 0 `garns capture:` lines; `git status native/oracle` shows `render.rs` only, so goldens and `tests/data` are unchanged |
| `GARNS_ORACLE_REPLAY=$R ./target/debug/classify_captured <scratch>/rem1/capture <scratch>/rem1/classified conformance/cases/growth-tests.txt conformance/cases/replay-dispositions.txt` | "independent 970, order-dependent 16, excluded 287, errors 0"; 155 `replay-fault` lines, all `E_REPLAY_ENVIRONMENT` in the 10 disposed application sessions (reverse cold 45, reverse warm 20, one session per query 45 cold and 45 warm); the same 986 paths as before. Copied to `conformance/cases/captured` |
| `./target/debug/author_cases $PWD conformance/authoring <scratch>/rem1/authored`, then a JSON diff against the committed cases | before the new case: 162 identical, 3 differ in `agreeing` only; expectations unchanged. Then regenerated in place with the new case: 166 |
| Verification, oracle suite: `cd oracle && GARNS_CAPTURE_DIR=<scratch>/rem1/capture2 cargo test --offline --locked --no-fail-fast`, then without the variable | capture on: 563 passed, 0 failed, 1 ignored; 1,273 files, 0 incomplete, 0 fault lines, every file byte-identical to the first capture. Capture off: 563 passed, 0 failed, 1 ignored |
| Verification, full conformance: `GARNS_REQUIRE_ORACLE=1 GARNS_ORACLE_REPLAY=$R GARNS_CASE_DIR=$PWD/conformance/cases/captured GARNS_GROWTH_CAPTURE=<scratch>/rem1/capture2 cargo test --offline -p garns_cases -p garns_conformance -- --nocapture` | exit 0, no check skipped; every test binary `ok` (cases 9, corpus 1, rendering 3; authoritative 5, driver 7, growth 5, structure_lint 10, tripwires 2) |
| Verification, main workspace: `cargo test --offline -p garns_resolver -p garns_values -p garns_syntax` | 576 passed, 0 failed, 1 ignored |
| Verification, size: `cargo run --offline -q -p garns_conformance --bin size_report -- $PWD` | `cases 1439 800 +79%`; `conformance 3124 2000 +56%`; step rows unchanged |

Summary lines of the full conformance run, quoted:
- `986 captured cases, 0 rendering collisions`
- `166 cases (165 independent evidence, 1 oracle-based under §0), 19 failed; rows 140/140 pass; probes 10/26 pass; ledger gate: 0 open or proposed`
- `sample of 113 cases, 0 classified differently`
- `986 cases (970 independent, 16 order-dependent), 0 failed`
- `102 generators, 204 cases, 6 tests dropped`
- `204 generated cases against the oracle, 0 failed`
- `structure lint: 30 files`
- `probe spec: 26 tests, 24 with check arrays`
- `native/oracle: fnv1a64:d341efa514146e22`
- `native/cases/src: fnv1a64:5157a14aa4561914`

The 19 failing authoritative cases are exactly OW-01..OW-19, now closed.

**Exit commands from now on.** Every oracle check is run with `GARNS_REQUIRE_ORACLE=1` and, for the driver, `GARNS_CASE_DIR=$PWD/conformance/cases/captured`; the full conformance command above is the exit command.

### Open issues

- **For the re-verdict:** the same two reviewers, with their context intact (RemPlan "Process").
- **`coverage.md`** still describes order-dependent checking as "recorded order, cold". It was outside this remediation's scope; the correction above supersedes it.
- **Lint text limits** remain as listed under "Choices".
- **`owner ruling` dates** are checked as calendar dates only; a future date such as 2099-01-01 still passes, because no register of rulings exists to check against.
- **The probes tripwire compares queries and outcomes, not program text**, because the probe file builds programs with `format!`, constants and a helper (`f5`). The programs were checked mechanically by the Safety review (§0.3); an edit to a program in `probes.json` is not caught by a test.
- **Generator fidelity** (`generators_reproduce_their_captured_sessions`) still needs a capture directory and skips without `GARNS_GROWTH_CAPTURE`; it passed in the run above.
- **Carried from the reviews, unchanged:** the raw alias-wrapped result versus a possible "representation only" normalisation (Code §3, by step 1.5); pack metrics beyond `node_visits` at the Phase 3 gate (Code §3); the graph-level halves of the two graph-entry probes (step 5.4); the new engine's adapter must resolve `Context` environments itself before the 10 application sessions can be checked outside recorded order.
- **Commit shas.** This section does not name its own commit shas.

## Phase 0 exit: accepted (lane owner)

Phase 0 is accepted at garns `85ef9c9`, root `7f83a99`. Both exit reviewers gave GO in round 2. The status, ledger and carried items are in `ResolverEngine-Redesign-DesignAndPlan-Verdict.md`, section "Phase 0 exit: accepted".

Known lint limits, added from Code-2 P3-1. The lint does not treat any of these as code comparisons:
- `match` on a `.code` or `.message` scrutinee with `E_` arms;
- `["E_…"].contains(&x.code…)`;
- `PartialEq::eq(&x.code, …)`.
