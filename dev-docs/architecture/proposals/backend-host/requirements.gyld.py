"""Backend Host API | Runtime responsibilities and acceptance scenarios"""
from gyld import Component, model


@model
class BackendHostRequirements(Component):
    mandate = """Owner request, 23 December 2026. Define the Backend Host API
for runtime expressions and functions, database access, asynchronous Python
calls, connection pooling, sequencing and orderly shutdown on failure.
Python is the first host. Keep the contract independent of the database,
starting with PostgreSQL and SQLite. SDAX-like coordination is requested.
Draft for requirements review. Runtime work is on hold during Phase 6.
No package, driver, public signatures or implementation approved here.
The following numbered requirements are proposed for design review."""

    evidence = """Read alongside ../../current/capture/products/consumers.gyld.py
and ../formatter/default-length.gyld.py. The synthetic Tiny example retains
the intent predicate in the checked graph. The PostgreSQL probe can lower
it to char_length on the destination, but the graph did not carry the
default x + "ABC". See garns/backends/README.md for the admission boundary
and garns/backends/postgresql/probe/ddl.py for explicit checks. This
demonstrates a missing execution input, not a failed live write.
SDAX README, Cleanup Guarantees and Resource Management, supplies a
reference lifecycle. No dependency or execution guarantee follows."""

    ownership = """BH01. The compiler owns resolution, types, constant folding
and specialization. The host consumes a versioned executable description
for a selected instance. Require typed expressions, evaluation order,
default dependencies, validation predicates, callable identities, effects,
resource and deployment bindings and source locations. Reject incomplete
or incompatible execution inputs before side effects. Never reparse source
or guess missing defaults. Unrelated open declarations need no execution.

BH02. The application supplies providers, credentials, tenant selection,
pool ownership, deadlines and shutdown policy. The host coordinates each
invocation. An adapter owns driver calls, parameter binding, storage
conversions, dialect differences and capability reporting. Keep driver
objects and Python-specific scheduling out of the portable contract.
Pure configuration evaluation must work without a database or pool."""

    evaluation = """BH03. Evaluate resolved expressions with GARNS semantics
for type identity, numbers, normalized text, missing values, explicit null,
false, zero, collections and short-circuit control flow. Use bound constants
as supplied. Evaluate only the selected branch. Never substitute Python
truthiness or database coercions. Reject cycles in default dependencies.

BH04. Bind declared functions, context providers and callbacks by resolved
identity and signature. Validate arguments and results, await asynchronous
providers, preserve transaction and tenant context, and report missing
bindings before execution. Respect purity and effect restrictions. Do not
repeat effectful calls during retries or speculative evaluation.

BH05. Distinguish omitted input from an explicit value. Apply a default
only when called for, evaluate it once per applicable row in dependency
order, then validate the resulting field and completed record before
accepting a write. Apply equivalent checks on updates. Preserve independent
byte, length and nullability rules. Report field, rule and source on failure.
For concurrency-sensitive guarantees such as uniqueness, require equivalent
atomic enforcement. Reject a mapping that cannot provide it."""

    storage = """BH06. Negotiate capabilities against actual deployment
settings before serving requests. Declare where each expression and
constraint runs. Permit database evaluation only with equivalent semantics.
Use host validation where sufficient and reject unsupported guarantees
explicitly. Do not assume the PostgreSQL and SQLite capabilities match.

BH07. Route queries and mutations through typed, parameterized operations.
Validate result shapes, ordering where specified, nulls and affected counts.
Close cursors and streams on early exit. Preserve duplicate keyless rows
and the application's explicit filter for updates and deletes. Never
infer a single affected row from a predicate.

BH08. Scope each unit of work to its declared transaction and connection.
Commit only after required work and validation succeed. Roll back failures
before releasing a lease when rollback is possible. Distinguish committed,
rolled back and unknown outcomes. Never retry an ambiguous commit blindly.
Run after-commit actions only on confirmed success. Report their failures
separately. Never imply atomicity across independent databases."""

    lifecycle = """BH09. Support managed pools and borrowed connections.
Partition leases by deployment, tenant and credentials. Bound concurrency,
queueing and acquisition time. Reset healthy leases before reuse, discard
unsafe ones and return each lease exactly once. Close only owned resources.
Allow a single-connection adapter when pooling would change semantics.

BH10. Model dependencies between actions. Run dependent steps in order
and independent steps concurrently only when allowed by effects, driver
and transaction rules. Await completion without blocking the Python event
loop. Propagate deadlines and cancellation through child tasks and driver
calls. Keep each invocation's state isolated.

BH11. Track cleanup from the start of acquisition, including partial
startup. On failure stop dispatching dependent work, cancel and await
affected siblings, and settle in-flight driver calls before reusing a
connection. Unwind acquired resources in reverse dependency order.
Attempt every eligible cleanup even if another fails. Preserve the primary
error and attach cleanup errors. Bound cleanup time and quarantine any
connection whose final state cannot be established.

BH12. On shutdown stop admission, drain in-flight work to a deadline,
cancel remaining work and unwind it, then close owned pools and adapters.
Repeated shutdown must be safe. Expose outstanding work and shutdown
failures. Keep per-request failure separate from service shutdown.

BH13. Provide structured errors for binding, evaluation, validation,
capability, pool exhaustion, cancellation, timeout, driver, commit and
cleanup failures. Include operation, source, adapter, transaction outcome
and retry eligibility. Correlate traces and metrics for waits, active
leases, validation failures and cleanup without exposing secrets or values."""

    verification = """Proposed shared conformance suite. Run synthetic cases
against a deterministic fake adapter with injected failures and against
each supported real adapter using disposable databases only.

A. Evaluate configuration without a database. An unselected branch must
never call its provider. Reject a wrong callback result before any write.
B. With length <= 6 and default x + "ABC", accept x = "foo" and reject
x = "food". Verify stored state, Unicode normalization, explicit null and
omission. Reject an execution input missing the default before acquiring
a lease. A descriptor must distinguish no default from a missing default.
Compare host and database results wherever pushdown is claimed.
C. Insert duplicate links, filter across both and verify affected counts.
Race two writers on a unique value and require at most one commit.
D. Exercise a saturated pool, tenant switching and a borrowed connection.
Cancel during acquisition, query, stream, commit and shutdown. Assert
no leaked tasks or reusable dirty leases and no closure of borrowed pools.
E. Fail one parallel branch during startup, then fail a cleanup action.
Assert reverse cleanup order, no dependent work, one release per lease
and preservation of both errors. Repeat shutdown. Simulate loss of commit
acknowledgement and verify no replay or premature after-commit action."""

    open_design = """Decide how the compiler publishes executable defaults
and how adapters declare equivalent enforcement. Then choose a Python
lifecycle implementation by testing SDAX against BH09 through BH12,
including driver cancellation and partial acquisition. Decide whether a
synchronous facade is needed, which drivers to support initially and what
is guaranteed for nested transactions, retries and durable after-commit
delivery. These questions remain open."""
