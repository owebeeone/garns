# Live PostgreSQL and MongoDB migration increment

Status: implementation brief, 28 October 2026.

The operator requested executing the initial migration contract against disposable
PostgreSQL databases on the MacBook and a task-owned MongoDB server. They explicitly
authorized an agent to download/start MongoDB and required conspicuous test names.
Changes may cover GARNS migration adapters, shared physical contract only where
necessary, optional driver declarations, integration tests/test provisioning and
documentation. Existing databases, unrelated frontend edits, public application
schemas, grammar and general IR/lowering remain reference-only. No push or changes
to existing server configuration. Previous migration-task commit authorization
continues for review checkpoints; no tags or other Git operations are implied.

PostgreSQL feasibility: local psql connects to PostgreSQL 18.1 as current user on
port 5432. MongoDB setup reuses the already-running Docker daemon, with official
MongoDB 8.0.34 ARM64, loopback port 27119 and a single-node replica set. Container
`garns_test_mongo_27119` is task-owned. Setup metadata/ownership-checked cleanup are
outside the repo; tests never target existing application databases.

All integration databases use `garns_test_` followed by a random run token and a
bounded case suffix. Tests create/drop only names they allocated and verify exact
ownership plus prefix at cleanup. No enumerate-and-drop-prefix operation exists.
A crash may leave recognizable databases; operator cleanup is explicit. Driver
dependencies are optional and installed only into the temporary test environment.
Existing optional Python environment has no pip; use the existing uv supported
route rather than alter global Python or project dependencies.

Implement distinct adapters behind the same explicit physical Snapshot/Token
contract. PostgreSQL can use transactional DDL with transaction-scoped advisory
coordination. MongoDB must be probed for its actual DDL/catalog/transaction limits;
do not claim SQLite semantics by analogy or weaken missing/null/type/key rules.
Both engines must retain mapping names, bootstrap/null/additive initial state,
expected-baseline refusal and guarded cooperating operations. Unsupported engine
profiles or transitions fail explicitly. Document backend-specific guarantees.

Use real live tests for schema/data/metadata rollback, wrong/stale expected hashes,
seed non-replay, drift, new-name collisions and concurrency, plus unique resource
names and cleanup on failure. Reuse SQLite/model regressions. A durable-state
implementation checkpoint receives independent Code/State review via review-loop.
General transforms, lowering/CLI integration and production deployment stay out
of this increment. Infrastructure or dependency shortcomings found outside this
boundary are recorded with evidence and blocking status rather than silently fixed.
