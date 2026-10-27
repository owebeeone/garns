# Live migrations remediation round 1

Initial tuple: member 91275401e8e7ccb0f3557caa02a1472d4bd4bc76,
workspace 3b545a3de5594c2466f5e8e99d442e63fee056ba. Both axes returned NO-GO.
Rewrite-rule omission was independently reproduced by both axes.

| Finding | Disposition | Closure test |
| --- | --- | --- |
| Code P2-1 | Refuse required-nullable PostgreSQL snapshots before writes and when loading prior state; document representation capability limit | Real same-model comparison: PostgreSQL refuses before objects/marker; MongoDB accepts explicit null and refuses omission |
| Code P2-2, State P2-2 | Reject all managed relation rewrite rules, including metadata | Real rule on table/metadata; check, session entry and migration refuse; removing rule restores positive control |
| State P2-1 | Verify constraint deferrability, initial timing, validation status and primary-index immediacy/validity/readiness | Existing upsert positive; initially immediate/deferred key replacements on application/metadata rejected by all three entry points |

One merged source/test/doc patch; no general migration operations or dependency
changes. SQLite's adjacent nullable-presence limitation is recorded separately and
not silently fixed outside scope. Mongo additive process-kill evidence is recorded
without an eventual-recovery claim.

The nullable refusal changes an admission/compatibility rule. Under review-loop
Step 5.5 use a fresh replacement Code/State pair on the revised checkpoint. Each
inherits all prior findings on its axis and must retrace original counterexamples;
they replace the original pair rather than adding reviewers to a revision. All
three roots were classified bounded by the reviewers. No blocking finding is
self-closed. At most two remediation rounds remain the hard loop boundary.
