# Schema identity and snapshots: review brief

Status: draft-stage review package; checkpoint and bounded revision commits authorized.

## Operator requirements

The operator requested a design for persistent relation identity and returned
physical-name mappings, readable generated GARNS snapshots, source navigation,
and explicitly reviewed continuity repairs after template/schema changes.
Subsequent directions merge build/deploy ownership into one target, select a
versioned mapping module within that target, and guard execution and migrations
with database-recorded expected state. Initial migration scope grew from null
hash transitions to bootstrap, additive resources and declared initial data.
The operator then requested review and explicitly authorized committing and
implementing a suitable initial low-level migration increment. Review this design
before implementation. That later increment may change GARNS migration/backend
code, tests and documentation; external dependencies and unrelated frontend work
remain reference-only. It does not authorize pushing or general data transforms.

## Object and boundary

Review `SchemaIdentityAndSnapshots.md` as a discussion design, not implemented
behavior or an amendment already accepted into the backend contract. Editable
components are that document and its review evidence in GARNS dev-docs. Existing
backend/IR contracts, migration architecture, compiler and external dependencies
are reference-only. Any implementation or broader contract amendment needs its
own authorized scope. No push, tag, merge or dependency changes are authorized.

The pre-existing edit to `garns/frontend/module_policies.py` is unrelated and
excluded from the checkpoint and review. No workspace CurrentProgramCheckpoint
or AgentProcessRules document exists at the standard paths checked for this
package; use the applicable repository rules and review-loop skill.

## Review gate

Two independent peer-blind axes: Consistency (including user-facing shape) and
Safety. Both independently examine requirement provenance, necessity and scope.
Review the committed document at the recorded exact member/workspace tuple;
record the tuple after authorized checkpoint commits. At most two remediation
rounds, with blocking findings closed by the originating or replacement same-axis
reviewer. Review does not require executable syntax or implemented migration code.

Consistency checks include exact supersession of earlier proposals, unified target
ownership, identity versus names and digests, mapping completeness, baseline and
revision selection, plus a bootstrap-to-upgrade walkthrough. Safety checks include
wrong/missing maps, partial initialization, concurrent migrations/live applications,
backend atomicity differences, retries and unsupported changes. Require concrete
counterexamples, not optional feature wish lists. Full history chains, new
infrastructure and broad migration support must not become unproven prerequisites.

## Deliverables

Filed independent reports, merged verdict and bounded document-only remediation
where required. Acceptance covers the stated design only. Commit authorization
is separate under the standing Git rule; nothing may be pushed without a request.
