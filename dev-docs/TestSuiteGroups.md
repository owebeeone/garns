# Explicit test groups for quick CI and database integration

Status: implemented test organization, 28 October 2026.

The operator requested separating tests that open real databases, including
embedded SQLite, to keep quick CI independent of databases and their execution
time. Earlier broad-suite evidence showed the public application corpus also
dominates runtime (a previous full run took 923 seconds). It is therefore a
separate explicit group as well. This change affects test locations, shared test
fixtures, a runner and current documentation only. Runtime code, grammar, database
adapters, dependencies and existing server configuration are reference-only.
No CI service provisioning, workflow, commit or push is implied.

## Commands and boundaries

Run from the member root in the existing test environment:

```sh
python tools/run_tests.py                         # default: unit/frontend
python tools/run_tests.py unit --pattern test_migrations.py
python tools/run_tests.py sqlite
python tools/run_tests.py corpus
GARNS_TEST_POSTGRES_DSN='dbname=postgres' python tools/run_tests.py postgresql
GARNS_TEST_MONGO_URI='mongodb://127.0.0.1:27119/?replicaSet=garns_test_rs' python tools/run_tests.py mongodb
```

| Group | Location | Execution |
| --- | --- | --- |
| unit | tests/ | Database-free model, grammar, frontend, CLI and small inventory tests; may use files/subprocesses |
| corpus | corpus_tests/ | Slow validation/accounting of the full public application corpus; no database servers |
| sqlite | db_tests/sqlite/ | Real temporary SQLite files/connections and crash/fault cases; no separate server |
| postgresql | db_tests/postgresql/ | Real owned ephemeral PostgreSQL databases; explicit admin DSN |
| mongodb | db_tests/mongodb/ | Real owned ephemeral MongoDB databases; explicit replica-set URI |

`python -m unittest discover -s tests -v` also selects only unit/frontend tests.
Database tests are physically outside that directory, rather than hidden behind
environment-dependent skips. Even with both server variables set, the default
command cannot select those groups. SQLite is not included by default either.
The name-ownership safety test remains a pure unit test. Physical model tests no
longer share a module with SQLite integration tests. Shared fixtures and contract
mixins live in non-test helper modules under tests/; they open no database at import.

List without execution using `python tools/run_tests.py --list` or
`python tools/run_tests.py postgresql --list`. Listing needs no live connection.
Combine explicit groups, e.g. `python tools/run_tests.py unit sqlite`; repetitions
are deduplicated. `all` selects all five groups and consequently requires both
live configurations/drivers. Use --pattern to select filenames and -v for verbose
output. An empty filename selection is a configuration error, not an empty success.

The runner uses the existing Python environment; it does not install dependencies
or launch services. Base/parser and optional module-model dependencies are the same
as before. Optional live drivers are declared in requirements-migrations.txt and
are required only for the corresponding explicit group. Missing endpoint or driver
causes an explicit live selection to exit 2 before tests; there is no silent skip
of a deliberately selected backend. Only genuine unavailable-version tests (such
as Python 3.12's autocommit argument on Python 3.11) retain their focused skip.

For direct unittest invocation of a moved group, use:

```sh
PYTHONPATH=.:tests python -m unittest discover -s db_tests/sqlite -v
PYTHONPATH=.:tests python -m unittest discover -s corpus_tests -v
```

Direct live discovery also requires its environment and drivers. Prefer the runner
for its explicit preflight diagnostics. Historical review reports retain their old
commands as exact evidence; those are not current test instructions or forwarding
test modules. No obsolete test-file wrappers are kept in default discovery.

## Coverage retained

Existing test bodies were moved without changing runtime assertions. The old
mixed migration module now holds only five pure model tests; 24 SQLite cases live
in its database group. PostgreSQL has 15 cases, MongoDB 13, and the slow corpus
group has six broad cases. Five new selection tests enforce discovery boundaries,
explicit live configuration, server-free listing and deduplication.

Default discovery runs no actual database tests. The database-free guarantee does
not mean no SQLite library import or no filesystem/subprocess activity: existing
API imports and parser/CLI tests retain their supported behavior. This separation
is about execution and test selection, not a runtime package refactor.

Validation:

These counts describe the separation checkpoint; later grammar regressions add
cases without changing the selection boundaries. Use --list for current counts.

- Default unit group: 376 passed in 144.028 seconds. This includes the five new
  selection checks and excludes every real-database and broad-corpus case.
- Explicit SQLite/PostgreSQL/MongoDB groups together: 52 passed in 4.989 seconds
  with both server endpoints configured (24 SQLite, 15 PostgreSQL, 13 MongoDB).
- Corpus listing discovers six cases. Its existing 201-artifact syntax gate passed
  before this relocation; the unchanged full corpus was not rerun merely for a
  file move. The moved nested-provider corpus smoke passed in 1.260 seconds.
- Across all groups there are 434 cases: 429 retained cases plus five new selection
  tests. Historical run counts cover different earlier revisions and are not added.

The default group includes CLI/subprocess and filesystem work, so its duration is
not a claim that every test is microsecond-scale. Use --pattern for narrow edits.
The prior 923-second broad run and this default run are different test revisions,
not a controlled performance benchmark. No runtime or dependency files were changed
by this organization step; no new CI infrastructure or services were introduced.
