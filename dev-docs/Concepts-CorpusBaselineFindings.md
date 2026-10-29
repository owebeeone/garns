# Concepts corpus compatibility: baseline findings

Status: evidence/disposition record, not a claim that the strict corpus is green.
No public schema, manifest, recorded artifact digest or deadline was relaxed.

## Windows manifest-path comparison

The original corpus harness compared native `str(relative_path)` values against
POSIX paths recorded in coverage.json. On Windows the first application fails
before syntax checking. The same comparison exists at accepted pre-concepts
and Gate A revisions. Three comparisons/lookups now use `.as_posix()`; all strict
schema, source-hash, inventory and semantic assertions remain unchanged.

After that correction, all 201 GARNS schemas across 13 applications passed the
inventory, source-byte hash and syntax-admission method. Source bytes and manifest
digests were not changed.

## Existing TacticalRMM evidence-script digests

The strict comprehensive accounting method stops on two evidence-script digests.
The script bytes and expected manifest digests are identical at pre-concepts
`bf9ed9e38095b09e8f1bfe5212999525c95f14ae` and Gate A revision `4490904b`.

| Artifact | Recorded digest | Actual/HEAD digest |
|---|---|---|
| tacticalrmm/mesh_provider_inventory.py | 616d73faeb7fb608268fec8b57c0528eb502e72efc5d8f200321be5da1588693 | d85fa221a208102da9a2763914ee9643e68032f752d9ce90ead4dcb38bf861f7 |
| tacticalrmm/select_inventory.py | baa2c54d0a8d055222c35ec2bd8246e64057159e58c0ee149247594275651c2e | 9fba484c45d00eb6dfd6e3676d1ca8cc2ce7afe47a5051603ac990ff82aaf0af |

Disposition: retain the failing evidence assertion. Artifact curation is outside
the concepts feature; regenerating digests without separately reviewing the
underlying evidence would not establish compatibility. Additional functional
tests/audits are labeled separately and do not replace this strict test.

## Existing TenantMind runtime-value forwarding

TenantMind persistence.garns forwards a `requires value ...:Text` host requirement
into a `value ...:Text` template argument. The value contract requires a compile-
time value. The application reports E_CONSTANT_RUNTIME at persistence.garns:208.

A 176-character synthetic reproduction was executed against the complete
pre-concepts Python package loaded read-only from Git at `bf9ed9e38095b09e8f1bfe5212999525c95f14ae`,
using its exact grammar, and against current source. No historical checkout or
workspace mutation was made. Both report only E_CONSTANT_RUNTIME, the same
message, line 2/column 62 and related declarations. Baseline took 4.498 seconds;
current took 3.260 seconds.

```garns
module Store<value Name:Text> {}
module Routing {requires value name:Text public create Store<name> as Tenant}
world W {public create Routing as Data}
export create W as Source
```

Disposition: record the existing corpus/value-contract mismatch, without making
runtime host values silently compile-time or editing the public application.

## Strict functional run and budget checks

Four existing corpus methods were run together with their original policies:
supported compiler checks, default analysis, provider captures and source-audit
members. They traversed all 13 applications. Initial outcomes: compiler checks
10 pass/3 fail (TenantMind, TacticalRMM timeout, OSF timeout); default analysis
11 pass/2 nonpasses (TenantMind and OSF after parser failure); both focused
provider/source-audit methods pass. No test was skipped.

The worker's 30-second policy was retained. All sources are syntactically valid;
TacticalRMM passed later analysis through the same cache. Initial runs overlapped
heavy parsing, so no intrinsic baseline/regression conclusion is drawn from
their timing alone. Serial exact-policy retries and remaining accounting
diagnostics are pending; final results must be recorded before acceptance.
