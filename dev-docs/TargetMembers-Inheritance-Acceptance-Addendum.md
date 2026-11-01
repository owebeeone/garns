# TargetMembers inheritance acceptance addendum

Date: 1 November 2026. Status: **acceptance clarification awaiting integration
at the next implementation handoff**. This document does not change the active
increment, its ordering, or any acceptance-row status.

## Scope and authority

The user requested that the intended library-defined metadata pattern become a
concrete test scaffold for inheritance in the single Rust resolver migration.
This edit adds this document only. Resolver code, grammar, parser, dependencies,
example sources, the migration backlog and the active continuation log are
reference-only for this edit. It neither implements inheritance nor commissions
an additional evaluator, language feature or concurrent implementation task.

The [migration backlog](RustResolver-MigrationBacklog.md) remains the migration
plan. It already includes inheritance in G4. This addendum specifies a test
destination for that work; it does not assert that G4's entire dependency chain
is necessary for an initial inherited-member lookup increment. Placement must be
justified from the actual dependencies when the implementer integrates it.

## Baseline and proposed fixture

Keep [TargetMembers.garns](examples/target-metadata/TargetMembers.garns) unchanged
as the passing control. Its selectors recognize options through concepts and
named members, and its final fields are declared locally. It therefore exercises
the metadata contract without demonstrating inheritance support. The
[example guide](examples/target-metadata/README.md) records the verified behavior
and the historical minimal inherited-member lookup failure. That probe is
evidence of a gap at the time tested, not a fresh result for the current tree.

When the relevant inheritance increment starts, add a separate synthetic fixture
beside that control, provisionally `TargetMembersInherited.garns`. It should
compose option contributions through parameterized inheritance, including a
recursive pack composition where supported by the language contract, and expose
the resulting metadata fields directly, without a `.Result` hop or a duplicate
local declaration of each inherited field. Keep the metadata vocabulary and
validation in library code, with no schema-, naming- or migration-specific
compiler rules.

The fixture must retain the baseline's observable field contract: `Schema`,
`Prefix`, `Postfix`, `Name`, `RenameFrom` and `IsMigration`, with the existing
illustrative defaults. Do not introduce Missing, typed nulls or static assertions
as prerequisites. Their separate drafts do not authorize implementation here.

## Acceptance evidence

| Area | Required evidence |
|---|---|
| Basic lookup | A public member declared on a base is readable on a derived module; cover a multi-level base chain. |
| Parameterized bases | Instantiated bases retain the correct bindings; different instantiations do not share the wrong values or failures. |
| Metadata composition | A subset of options, all six fields and a multi-field bundle resolve through inherited members. Public field values agree with the control for equivalent inputs. |
| Defaults and presence | Omitted options receive the control's defaults. Explicit empty text and `false` remain supplied values. Defaults must not mask a supplied inherited value. |
| Reordering | Equivalent valid option permutations yield equal public values. Do not require identical application identity for different argument orders. |
| Duplicates | Duplicate contributions, including equal values and a bundle overlapping a separate option, fail with a diagnostic identifying the field. Detection must retain contribution provenance rather than silently losing a duplicate during member merging. |
| Invalid input | Wrong payload types and a module with no recognized member fail. Preserve the structural control's documented tolerance of unrelated extra members. |
| Failure context | Missing inherited members, invalid bases and failures in a base carry the proper requesting site and instantiation context; shared failures must not retain the first caller's location. |
| Scheduling | Base selection, inherited lookup and their nested semantic demands join the existing scheduler graph and use its canonical context, outcomes and causes. No new inheritance evaluator, explanation replay or hidden legacy restart. |
| Sharing and growth | Test deep base chains and fan-out through shared bases, including repeated warm reads and failure reuse. Count base discovery, preflight, member lookup, proof composition, projection/reporting and storage, not only scheduler tasks. |

Metadata duplicate validation and general inheritance lookup ambiguity are
related but distinct obligations. Reuse the established inheritance rules for
local-member precedence, multiple bases, shared/diamond bases, visibility and
cycles. At integration, cite those rules and identify focused cases. If a rule is
unspecified or contradictory, record that exact semantic question before choosing
behavior; this addendum does not invent overriding or ambiguity rules.

Use the lane's existing deterministic work counters and growth gate (currently
at most 4.5x counted work for a 4x workload increase) on workloads intended to have
linear sharing. Include both deep and shared-base shapes so a per-request scan of
the same inherited proof cannot pass merely because each base evaluates once.
Account for unavoidable output size separately. Passing a subset is evidence for
that subset, not a universal linearity claim or closure of other open findings.

The fixture is an integration scaffold, not a replacement for focused resolver
tests. Before application integration, the native source-entry tests can establish
bounded progress while every remaining legacy transition stays explicit. Final
acceptance must also run parsed sources through the production single Rust
scheduler to the Rust-owned resolved graph, without Python semantic fallback.

## Integration at the next handoff

1. Incorporate the scaffold and acceptance obligations into the relevant
   inheritance section of the migration backlog, linking the example guide and
   the unchanged control.
2. Identify a bounded inherited-member increment and justify its dependencies
   from the existing member nodes, binding and base-resolution machinery. Keep
   the current implementation increment unchanged until its normal handoff.
3. Create and verify the proposed fixture as part of that authorized increment.
   Record exact coverage and remaining limitations; do not mark the fixture or
   an acceptance row complete from this document alone.
4. After integration, reduce this addendum to a pointer to the authoritative
   section and fixture, so there is one maintained plan.

No commit or push is included in this documentation-only task.
