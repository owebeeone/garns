# KoBoToolbox persistence corpus

This is an independently authored GARNS model of the pinned public KoBoToolbox persistence
profile. Only this example directory changes. KPI, framework dependencies, legacy KoboCAT,
compose, the GARNS frontend, grammar and runtime remain reference-only. No upstream application
was imported, installed or executed; no submissions, fixtures or private schemas are included.

The current authority is KPI commit `32537fe5b9891d2418574d81b2b9107b4012603f`, including integrated
OpenRosa. `inventory.json` records 19 public repository pins, license-file digests, consulted
source-file digests, 488 migration files and the installed-app profile. Archived standalone
KoboCAT is historical context. Compose describes developer service roles, not deployment support.

The inventory contains 737 model, enum and document/value entries, 4,232 fields, 4,260 constraints
and 694 direct-site persistence contracts. Counts include abstract/proxy declarations and schema
fragments; they are not counts of physical tables. `mapping.json` accounts for every inventoried
field and constraint. Constraint limitations remain explicit even where their logical fields
have precise types. `audit.json` records validation and accounting evidence.

The selected core world in `worlds.garns` owns one shared scalar/identity module, canonical
relational resources, Mongo/document shapes, public contracts, validation domains and a read-only
report source. The optional billing world injects its selected core owner into Stripe resources. Each world
creates its own distinct core resource family.
Cross-domain relationships therefore use the same selected resource identity family.

| File | Responsibility |
| --- | --- |
| `relational.garns` | Current SQL tables, framework inheritance and association rows |
| `billing.garns` | Conditional djstripe tables and core references |
| `reports.garns` | Current unmanaged PostgreSQL materialized view |
| `values.garns` | Nominal IDs, scalar carriers, JSON and OGC geometry values |
| `documents.garns` | Mongo envelope/attachments and named persisted document values |
| `structured_values.garns` | Typed dictionaries, worker options and SQL JSON constructions |
| `public_documents.garns` | Public document contracts and finite qualitative variants |
| `schema_documents.garns` | JSON Schema object fragments and scalar/list validation values |
| `choice_domains.garns` | Explicit Django choices validation, preserving its enforcement locus |
| `enums.garns` | Source enumeration members and separately inventoried wire values |
| `worlds.garns` | Coherent core/billing selections and natural shared query specialization |

M2M, tagging and generic-object managers are read-only projections over their authoritative
through rows or content-type/object-ID pair. They are not additional mutable owner fields.
Supported foreign keys retain inverses and cascade/detach/restrict policies. Source ORM collector
behavior and backend referential realization remain distinguished. Alternate Stripe string keys
are preserved independently from numeric primary keys; unsupported alternate-key reference
endpoint semantics are recorded precisely.

Literal defaults remain literal. Callable defaults invoke typed host factory methods per omitted
insert field. Save-time timestamps and UID/slug callbacks use operation events, including the
source update-fields condition. Host adapters must supply those methods and events faithfully;
the declarations do not freeze a clock or UID into a module-wide value.

Raw JSONField domains use the recursive JSON union. Known writer structures, TypedDict contracts,
SQL JSON object constructions and public schema definitions are separately named. Public OpenAPI
schemas do not silently strengthen the admission of raw WritableJSON fields. Configured survey
question paths, action-dependent schema applicators, encrypted MFA/provider codecs, physical
indexes and backend numeric/storage details retain explicit per-fact limitations.

`evidence.json` retains source references for the earlier bounded survey, collection and export
example. Its duplicate supplied-ID schema was removed; the canonical relational schema and
selected-world reads now carry the corresponding data. Import/export scheduling, deployment
status updates and other source contracts remain host obligations, not executable guarantees.

From the `garns` member root, validate the supported frontend and accounting separately:

```sh
python -m garns check examples/public-applications/kobo --json --require-complete
python tools/check_public_inventory.py examples/public-applications/kobo --json --check-selections
```

Strict admission, when successful, establishes frontend declaration/type/selection consistency. The accounting
check verifies feature bijections and target existence. Neither proves runtime backend execution,
source behavioral equivalence, authorization, OpenRosa protocol handling, XML validation, export
formats, cross-store atomicity, Celery scheduling or provider payload validation. No frontend,
backend or infrastructure change was needed. `FINDINGS.md` records separate source observations.

The selected worlds `KoboCoreExample` and `KoboBillingExample` each create a
core bundle; the billing component receives its own world's selected store. The
strict check passed with zero diagnostics and zero dependent obligations. The
selected-world accounting check passed for 737 entries, 4,232 fields and 4,260
constraints, with 1,050 constraint annotations and 193 canonical identity
references checked. These results do not execute upstream behavior.
