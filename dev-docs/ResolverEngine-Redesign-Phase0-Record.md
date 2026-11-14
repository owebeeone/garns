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
