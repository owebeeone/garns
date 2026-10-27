# Native declarations, host contracts and remaining source facts

This matrix distinguishes dimensions that compiler acceptance and inventory
accounting cannot collapse. Exact per-application counts and artifact fingerprints
are recorded in `coverage.json`. Per-field
source evidence remains in each inventory and mapping; those files are audit
evidence, not an alternative authoritative input for backend lowering.

| Category | What is represented | Remaining responsibility |
| --- | --- | --- |
| Native logical schema | Records, value shapes, identities, typed references, defaults, admitted uniqueness/checks and selected module families | Compiler checks its admitted static rules; source equivalence still needs review. |
| Declared host contract | Typed invoked codecs, allocators, clocks, ORM lifecycle policies, dynamic validation/provider boundaries | Host implementation must satisfy the documented source postconditions. A function signature alone does not prove execution or a disconnected field binding. |
| Native store policy gap | Physical indexes/access methods, provider collation/layout, unsupported referential timing/update rules | These facts cannot be silently inferred from inventory JSON by a future backend. They require an explicit language/lowering amendment or a separately declared provider boundary. |
| Source behavior or defect | Application prechecks, writer/reader mismatch, advisory validation and omitted runtime behavior | Preserve the observed source locus. Do not strengthen these into database invariants or describe them all as grammar deficiencies. |
| Profile provenance | Abstract/inactive contributions, historical migrations, alternative providers | Keep their source facts and selections distinct; do not combine incompatible physical schemas into a fictitious deployment. |
| Unfinished authoring | Known fields, constraints or persisted payload builders not yet mapped | Blocks comprehensive source-accounting acceptance; it cannot be relabeled as a language limitation. |

## Confirmed amendment candidates

The current language has no general native physical-index declaration. Source
indexes can include field order, expressions, predicates, access methods,
collations, operator classes, included columns, TTL and provider-specific options.
Admitted logical uniqueness is retained where applicable, with physical creation
facts separately accounted. An index fact present only in JSON is not a GARNS
index guarantee. Source inventories distinguish these policies from ordinary
logical identity and uniqueness, so a future amendment need not reconstruct
upstream behavior from third-party code.

Several applications also retain exact backend policies beyond current native
relationship clauses: SQL ON UPDATE actions, DO_NOTHING/NO ACTION timing and
special provider layouts. An ORM collector cascade is different from a physical
foreign-key action. Source-specific findings state the actual database action
and any independent ORM lifecycle contract; correct source restrictions must not
be strengthened merely to obtain a compiler pass.

Contextual JSON Schema applicators and some decoded ordered-list uniqueness
policies retain explicit limits where the admitted native declaration does not
capture the source rule. Raw persisted JSON remains its full recursive value
domain. A stricter decoder or source validation contract does not silently narrow
that raw storage domain.

## Per-application residuals

The following are categories, not a claim that every annotated fact requires a
grammar change. The exact owning field/constraint, source locus and target or
reason remain in each mapping. Host contracts are declarations requiring an
implementation, not missing persisted fields.

| Application | Native expression or physical policy limits | Separate host/source responsibilities |
| --- | --- | --- |
| KoBoToolbox | Physical indexes, alternate-unique-key reference endpoints, numeric storage rounding, contextual JSON Schema applicators | Open object flattening, exact codecs and validation-locus contracts; current and legacy profiles stay distinct. |
| Tactical RMM | Physical indexes, provider SQL comparison/padding/coercion and storage options | Mesh provider alternatives and dynamic document protocols; SQLite does not acquire declared VARCHAR bounds. |
| KubeRiva OMS | SQL/Mongo index realization and native TTL | ORM lifecycle callbacks and separate SQL/Mongo/object/cache/search providers. |
| CAPEv2 | Physical indexes and vendor storage options | Distinct core/web/distributed SQL authorities, report processing contracts and open external evidence. |
| OMS Jira adapter | Physical temporal/key codecs and configurable flat dictionary keys | Pydantic parsing, Redis/Jira provider lifecycle, and an evidenced timestamp source defect. |
| B2B outreach | Physical indexes and SQL NO ACTION timing | Legacy/current migration profiles, encrypted payload codecs and excluded framework-only state. |
| TenantMind AI | Qdrant realization is not native provider lowering | Tenant database namespace and BSON presence codecs are explicit; prechecks, observed strings, MIME behavior and a writer/reader mismatch remain source facts. |
| Open edX | Physical indexes and key-column collations | MySQL-profile field contracts, XBlock/BSON codecs and locally installed forum persistence; legacy forum Mongo is migration input. |
| OSF | Physical indexes and ORM layout/management options | Typed-model discriminators share their actual tables; explicit selected-component sharing retains their actual resource identities. |
| Veo312 | Physical indexes | Abstract inheritance accounting and query ordering are not missing table constraints. |
| Plane | Physical indexes and DO_NOTHING referential timing | Literal/fresh defaults and array storage domains are declared; invented behavioral examples are removed; source workflow implementations remain separate. |
| Documenso | Physical indexes, ON UPDATE actions and ordered decoded-list uniqueness | Typed decoder/coercion and SQL NULL/JSON null codecs have explicit host postconditions; source nullable insert omission remains SQL NULL. |
| T2 | Physical allocator/JDBC/BSON/Jackson codec and ORM lifecycle/fetch policies | Fresh invoked clocks, constructor contracts and cross-store workflow boundaries; no cross-store atomicity claim. |

## Resolved approach limitations

Recursive JSON, literal Boolean/list/object defaults, structural resource keys,
fresh invoked allocation/clock contracts and transparent presence codecs have
supported routes. Missing runtime implementations alone are not logical-schema
gaps. The corpus uses source-appropriate declarations rather than weakening them
to Text or recording premature language-impossibility claims.

Selected resource families are checked using actual resolver identities, including
alias types, inherited resources and separately selected optional worlds. OSF's
nested-assembly relative-instance limitation has a documented direct-assembly
workaround. The OMS qualified-intent callback issue has an admitted named-predicate
workaround. These are scoped frontend findings, not reasons to import historical
code or modify the frontend during this corpus task.

A complete source census plus zero compiler diagnostics does not establish all
native physical semantics or an executable application. Final reporting must
separate source accounting, modeled native rules, external provider obligations
and the remaining amendment candidates above.
