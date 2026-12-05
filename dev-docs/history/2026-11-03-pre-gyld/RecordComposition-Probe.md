# Record composition feasibility probe

30 October 2026. Exploratory evidence only. No composition keyword, computed
identifier, compiler or graph change has been implemented by this probe.

## Question

Can reusable field groups produce a complete record that functions can validate
and the backend can enumerate consistently? Use current traits as a feasibility
route and compare against the equivalent explicit flat record.

## Small example

See [traits.garns](examples/record-composition/traits.garns): Bounds contributes
lower/upper, Label contributes label, and Row adds active. Valid(x:Row) refers to
x.lower and x.upper. Rows uses lower as its supplied identity. Two separate Host
creations test instance isolation.

[flat-control.garns](examples/record-composition/flat-control.garns) spells those
four fields directly. [missing-field.garns](examples/record-composition/missing-field.garns)
changes the predicate to reference a nonexistent field.

## Reproduction

From the member root, using the workspace Python environment:

```powershell
../.venv/Scripts/python.exe -B tools/probes/record_composition.py
```

The script uses actual Python/native parsing, Resolver validation, resolved-graph
views and the existing PostgreSQL DDL probe. SQL type/name choices are explicit
probe mappings, not inferred backend lowering. No database is contacted, no
source syntax is regenerated at runtime, and authored syntax is checked unchanged.

## Observed results

Both installed parser engines produce the same outcomes:

| Case | Observation |
|---|---|
| Two trait chunks plus local field | Complete semantic validation with no diagnostics, including the predicate's trait-field accesses. Graph fields contain only active. DDL mapping rejects the missing lower primary-key column. |
| Equivalent flat control | Complete semantic validation; graph fields lower, upper, label, active. Two resources have distinct resource/field identities. DDL emits both four-column tables with lower as primary key. |
| Nonexistent predicate field | Positioned E_MEMBER, no host/internal exception. |
| Repeated identical trait conformance | Accepted by current semantics. This is evidence of present behavior, not a chosen composition deduplication policy. |
| Two trait contributions named lower | Rejected with E_AMBIGUOUS when referenced. |
| Local lower:Text over trait lower:Integer | Accepted by current semantics. This contradicts the proposed strict composition policy of rejecting competing contributions. |

## Conclusion and limits

A completed explicit flat record already supports the intended validation and
probe-lowering path. Existing trait lookup supplies useful machinery but is not
yet a complete structural-assembly contract: graph enumeration omits trait
fields, and local precedence can conceal a contribution collision.

An implementation needs one authoritative effective-member inventory shared by
lookup, validation and graph views, plus explicit composition collision rules.
The new record should have distinct contributed-field identities with source
provenance; do not rename or mutate shared template declarations in place.

This is a proof of the pipeline target and a counterexample to treating current
conformance as finished composition. It does not prove arbitrary composition,
constraint rebinding, computed-name generation, migration-hint preservation,
self-reference, recursive assembly, diamond deduplication or performance. Those
remain design/implementation obligations. The bounds predicate is type-validated
here; it is not automatically installed as a database CHECK constraint.

No production correction is made to the discovered graph/conformance behavior.
Its impact on this proposal is recorded rather than expanding the proof into a
compiler implementation.
