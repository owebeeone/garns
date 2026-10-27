# Adjacent discoveries outside the live-adapter increment

## SQLite physical API does not enforce explicit presence on nullable app writes

Confirmed limitation, not a newly implemented logical lowering behavior. A synthetic
SQLite snapshot with required id and nullable name bootstraps. Raw SQL inside the
existing guarded session can INSERT only id; SQLite stores name as NULL. The parent
reproduced this against a temporary on-disk database after the live Code review
found the same issue in the new PostgreSQL adapter. Seed rows are still validated
for complete presence; the limitation concerns arbitrary application SQL.

Impact: a future logical lowerer must not interpret this physical nullable carrier
as proof that logical Missing and explicit null remain distinguishable. Suggested
follow-up: add explicit presence encoding or an admitted typed write boundary, or
refuse the required-nullable logical contract. The new PostgreSQL adapter uses
the bounded refusal route. MongoDB enforces required nullable fields with validators.

Existing SQLite implementation and its admission contract are reference-only for
this increment. No SQLite source change was made. This does not block delivering
the two new adapters with honest capability refusal, but demonstrably blocks
claiming a full required-nullable logical lowering guarantee for SQLite today.

## MongoDB additive process-kill retry evidence is incomplete

The State review killed a client after marker mutation and before commit. The new
collection was absent; the first readiness retry hit the documented transient
write conflict. Ownership cleanup eventually completed. The probe did not observe
eventual successful readiness. This is evidence of fail-closed behavior plus a
coverage limitation, not proof of corruption or proof of eventual recovery.

Impact: do not claim immediate crash recovery or bounded cleanup latency. A future
focused recovery test should retry under a documented deadline and verify old/new
tokens and initialized data. Existing normal-abort tests pass; this extra recovery
coverage is not a prerequisite for the admitted exception/transaction route.
