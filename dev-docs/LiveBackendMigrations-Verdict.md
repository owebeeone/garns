# Live backend migrations: merged verdict and validation

Status: **accepted at member eb9daac1217996d8aaab0694a53e69e63757e1ca,
workspace b60a5f8dcb1e32367a7298691db68911735d2769**, after replacement Code and
State reviewers independently returned GO. One merged remediation round. Three
bounded roots were closed: nullable PostgreSQL presence admission, rewrite rules
(blind convergence), and deferred/invalid primary-key enforcement. No open review
findings remain. Reports are filed verbatim and accepted content hashes recorded.

Accepted scope: optional PostgreSQL/MongoDB physical migration adapters, explicit
Snapshot/Token inputs, bootstrap/null/additive initialization, guarded cooperating
operations, ownership-checked ephemeral live tests and related documentation.
General source/IR lowering, renamer imports, arbitrary ALTER/DROP/transforms and
production integration are not implemented or accepted by this gate.

## Evidence

The final parent gate passed **66 tests in 6.727 seconds** with both endpoints
enabled: 29 existing SQLite/model tests, 15 real PostgreSQL cases, 13 real MongoDB
cases, one test-name/cleanup check, and eight backend capability cases. Each fresh
reviewer independently passed the same gate and reran inherited counterexamples.
Runs overlap; do not sum them into additional test coverage.

Versions: PostgreSQL 18.1, MongoDB 8.0.34, Python 3.12.12, psycopg 3.3.6,
PyMongo 4.19.0. Live evidence does not certify all admitted engine versions or
topologies. Optional drivers were installed only in the existing temporary test
environment, with separate project optional requirements. Ordinary GARNS/SQLite
imports were verified not to import those drivers. The earlier Python 3.11
default regression check passed with live cases and the unavailable autocommit
keyword case skipped; no live-driver Python 3.11 execution is claimed.

The existing full-repository 380-test run belongs to the prior SQLite increment.
It was not repeated or misrepresented as coverage of these new live adapters.

## Resource disposition and limits

Every test/probe database used a random `garns_test_` name and ownership-checked
cleanup. Final read-only prefix queries after both reviews found **zero** test
databases remaining on either server. No prefix-wide automatic deletion occurred.
The pre-existing PostgreSQL server was not stopped or reconfigured. The task-owned
MongoDB container `garns_test_mongo_27119` remains running on loopback for reuse;
ownership-checked container cleanup details are in the local setup metadata at
`/tmp/garns-mongo-live-setup.json`. No existing application databases were mutated.

PostgreSQL rejects required-nullable physical fields in this adapter rather than
silently equate omitted values and explicit null. MongoDB enforces this distinction
with validators. Existing SQLite's adjacent raw-SQL limitation is recorded in the
findings document; no out-of-scope SQLite implementation fix was introduced.

Normal abort/rollback paths passed. Independent kill probes verified PostgreSQL
bootstrap/additive and MongoDB bootstrap recovery. The MongoDB additive kill
probe saw no new collection but an initial transient conflict; eventual successful
readiness was not observed. That limitation is explicit, not closed by passing
normal-abort tests. No immediate recovery/cleanup guarantee is claimed.

All implementation/review checkpoints are local. No push, tag or merge. The
pre-existing module_policies.py edit remains excluded. RenamerModuleDesign.md is a
separate proposed design checkpoint, not a reviewed parser implementation.
