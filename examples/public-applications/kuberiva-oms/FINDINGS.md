# Separate findings and execution limits

These observations concern the pinned public source or the reference-only frontend. They do not
authorize changes outside this corpus directory. No source services or provider operations were run.
Evidence paths below are relative to public OMS revision
`953f243f3e7a096262710481fa82fd12f1e47936`.

## Confirmed documentation discrepancy: queue count

`app/workers/celery_app.py:1` describes five queues; the `task_queues` map at lines 33-63 contains
seven named entries. This can mislead deployment reading. Deriving the prose from the map, or simply
correcting the count, is a separate upstream improvement. It does not block schema representation.
The inventory preserves actual job declarations and routing evidence independently of the header.

## Source/provider mismatch: sourcing TTL value type

`app/workers/sourcing.py:205` stores `sourced_at` as an ISO string. The collection setup at
`app/database/mongodb.py:103-105` requests a TTL index on that field. MongoDB documents that
TTL expiration needs a date value or an array containing dates; a field of another type does not
expire under the TTL index. See
[MongoDB TTL behavior](https://www.mongodb.com/docs/manual/core/index-ttl/).

The source mismatch is confirmed statically; a live collection was not inspected and no production
retention failure is claimed. The shown writer cannot receive the intended expiry solely from this
TTL policy. A separate change could store BSON dates and migrate existing strings after reviewing
retention needs. The corpus preserves the actual string writer and the requested native index as a
precise backend-policy gap. This does not block the logical model.

## Source cardinality assumption: scalar refund navigation

`app/models/postgres/return_models.py:90` requests a scalar inverse refund navigation, while
`Refund.return_id` at line 128 has no SQL unique constraint. This establishes an ORM expectation,
not persisted one-refund-per-return uniqueness. Multiple rows can satisfy the declared SQL key
constraints; no such data was observed. The source may warn or choose a row if this expectation is
violated. The corpus keeps the FK and scalar projection without inventing database uniqueness.
A separate design decision should choose collection semantics or an explicit unique constraint.
This is a source modeling limitation, not a GARNS expressibility blocker.

## Source evolution: additive DDL differs from current ORM

`inventory.json.discovery.migration_nullability_differences` enumerates 17 exact current-ORM versus
additive-DDL nullability differences, with both source locations. The inventory also retains field
storage/default/FK variants from 135 DDL occurrences in database initialization and environment
registration. Existing tables are not transformed by a fresh `CREATE TABLE IF NOT EXISTS` clause.
Consequently, source statements alone cannot establish the schema of an already deployed database.
No deployed database or historical migration state was inspected. Canonical definitions explicitly
use the current ORM/fresh-schema profile. Reconciling migration authority is a separate upstream
review; it does not require weakening or silently merging the schema represented here.

## Optional dependency: object storage

`app/services/storage.py:48-52` imports boto3 conditionally and reports how to add it when absent;
`requirements.txt` does not pin or include boto3. This limits executing the optional storage feature
with only the listed dependencies. It does not establish whether a deployment supplies the package
elsewhere. The inventory records the optional, unpinned dependency and object protocol. Installing
or changing dependencies is outside scope and is not needed for static schema admission.

## Confirmed frontend finding with equivalent supported expression

A selected read-only source whose record uses the following qualified intent produced `E_NAME:
unresolved identifier value` at the intent's call argument on 2026-10-26:

```garns
module Domains {
    requires pure function native(value: Text) returns Boolean
    public intent Timestamp: Text requires native(value)
}
module Docs { public record Row { id: Text; at: Domains.Timestamp } }
module Search { public source Rows of Docs.Row { key(id) } }
assembly Live { instance provider = Search }
world W { assembly Live; writers governed; publication local_atomic }
```

The small synthetic reproduction was checked with the supported strict frontend command. It needs
no upstream code or dependencies beyond the existing compiler environment. An equivalent named
predicate is accepted with `passed: true`, `complete: true` and zero diagnostics:

```garns
public predicate NativeTimestamp(value: Text) = native(value)
public intent Timestamp: Text requires NativeTimestamp
```

The corpus uses that supported form for native timestamp/date/decimal128 predicates, preserving the
same declared validator contract. Suggested frontend follow-up: retain the intent's implicit value
scope while inspecting a selected source's field domain. This is a confirmed compiler admission
finding, not evidence that native validation cannot be represented. No frontend change is included;
the supported expression removes its impact on this corpus.

## Precise native policy gaps

The mapping has 151 native-only constraint gaps plus 18 physical-index subgaps attached to modeled
logical uniqueness constraints: SQL index access paths, Mongo ordered/text/TTL/multikey behavior,
and Redis key expiration. They retain source arguments,
options and evidence. They are categorized as native-language expression gaps, with backend
lowering/provider realization required before execution. They do not stand for omitted logical
models, missing defaults, BSON support or unfinished schema authoring. Pure codecs and effectful
factory/lifecycle contracts are declared independently of an executable ORM implementation.
