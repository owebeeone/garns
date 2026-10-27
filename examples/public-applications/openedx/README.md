# Open edX persistence corpus

This corpus inventories the pinned platform's shipped persistence schema and the public framework
contributions needed to resolve it. The original `learning.garns` templates, operations and queries
remain intact. The expanded schema has 766 entries, 6,453 field facts, 5,121
constraint facts and 1,374 recovered persistence-facing contracts. Entries include abstract,
wire and value shapes; this is not a count of SQL tables.

The platform source is openedx/edx-platform at
`87cd3811a4257f000a93448d72e178bcacd54aee`. `inventory.json` records exact dependency releases,
public archive hashes, reference revisions, license hashes and individual source evidence.
The inspected closure includes the LMS/CMS installed-app union and plugin entrypoints, framework
models, generated history/role/tree fields, implicit joins and source XBlock descriptors. The
openedx-forum 0.5.0 LMS plugin contributes twelve local SQL tables and one abstract base; platform
comment_client classes are lazy in-process API attribute views, not Django tables.

Only this application's corpus files are authored. Compiler, grammar, runtime and dependency
sources remain reference-only. Inspection used static parsing and source reconstruction; no
upstream imports, Django setup, registry startup, installs, builds or application execution ran.
No private schema/data, fixtures, course exports, snapshots or repository history was imported.

`inventory.json` separates source model/field/constraint facts from query, mutation, job and
provider contracts. `mapping.json` accounts for every inventoried field and constraint. Original
GARNS files group declarations by source ownership. `catalogue.garns` selects all 614 canonical
resources in coherent SQL and Mongo worlds; cross-module foreign keys use the selected canonical
instances. Abstract, proxy, XBlock and external migration projections are explicitly identified.

The schema retains supported keys, logical uniqueness, checks, native stored VARCHAR bounds,
relation inverses and deletion policies. Validation-only choices/full_clean domains remain
separate from stored row admission. Literal defaults are direct; volatile factories are invoked
lifecycle methods with per-call scope. Field provider signatures preserve source encode/decode,
validation, save and rejection boundaries. They declare host obligations rather than implementing
an ORM or database adapter. Django deletion policies describe the ORM Collector locus.

`documents.garns` models split Mongo active_versions/structures/definitions, legacy module envelopes
and GridFS files/chunks. Fixed document shapes, ordered identities, positional path pairs,
XBlock scores and scoped extensible payloads have distinct definitions and codec contracts.
`forum-shapes.garns` adds the legacy forum migration input projections and lazy API views; external
legacy Mongo users/contents/subscriptions remain migration/cleanup inputs, not default forum tables.

The remaining 1,558 explicit language gaps are physical index declarations (1,385 accounting
entries, some containing composite index lists) and physical vendor collation declarations (173).
Their owning models and fields remain modeled. There are no pending authoring gaps or field gaps.
The selected MySQL profile binds 882 fixed-width integer field domains. No backend execution,
deployment configuration or cross-store transaction guarantee is asserted.

The static migration reconciliation covers 1,342 files in 136 selected apps, including 606 platform
migrations. It reports no unmatched current models, field-name mismatches, dependency cycles or
unhandled operations. Historical SQL/data operations retain evidence and are not executed.

Run the supported semantic frontend from the `garns` member root:

```sh
python -m garns check examples/public-applications/openedx --json --require-complete
```

`AUDIT.md` records the final checks, discovery boundary, exact gaps and source behavior findings.
The earlier `evidence.json` documents the retained learning slice, not the expanded corpus check.
