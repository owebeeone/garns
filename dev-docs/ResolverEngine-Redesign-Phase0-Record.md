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
