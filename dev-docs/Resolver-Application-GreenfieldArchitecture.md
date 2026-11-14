# Greenfield architecture for the GARNS semantic frontend

Status: **architecture recommendation and preliminary distance analysis, not an accepted implementation design**. Prepared on 3 November 2026 from the discussion, requirements and saved implementation evidence already examined, before opening the newly completed external architecture review. No recommendation assumes reuse of the current Rust code. Writing this document authorizes no implementation, rewrite, removal or new review agents.

## 1. Problem and requirements

The task is a compiler frontend with a portable semantic product, rather than a template resolver followed by incidental output adapters. It must support declarations/scopes/imports, visibility, types, template packs and specialization, components and inheritance, constant evaluation, runtime-expression checking, resources/relations/queries, diagnostics and dependent results. Its outputs must serve checking, analysis, public graph inspection and database-schema consumers.

The original Rust requirements already named the graph API, reports and backend-facing expression syntax. The failure was not simply that those requirements were absent from every document: their semantic model, production and acceptance were not established as major work packages before phase three was described as final integration.

Preserve the language and external contracts, including explicit accepted corrections. The old Python implementation is behavioral evidence, not an infallible specification. Preserve the measured complexity, determinism and depth requirements. This proposal does not reopen the agreed recursion/stack policy or select a new dependency framework.

The architecture must distinguish semantic identity from source occurrence; physical declaration ownership from instance ownership and lookup exposure; module definitions from applications and component creations; contextual field role ownership from field type; and known absence from pending, failure, unobserved data and unsupported capability.

## 2. Recommended architecture

Choose a **query-driven compiler whose primary product is a typed, checked semantic program**. Publish immutable snapshots of that product and its source-use observations. APIs, reports, serialization and database-schema extraction consume those snapshots rather than independently reconstructing meaning.

```mermaid
flowchart TD
    A[Sources or supplied CST snapshots] --> B[Immutable syntax and source map]
    B --> C[Declarations, scopes and import linking]
    C --> D[Semantic services through one query engine]
    B --> E[Source-use and provenance records]
    D --> E
    D --> F[Typed semantic program]
    E --> G[Immutable published snapshot]
    F --> G
    G --> H[Rust and Python graph API]
    G --> I[Check, analyze and naming reports]
    G --> J[Taut serialization]
    J --> K[Validated import]
    K --> G
    G --> L[Database-schema projection]
    L --> M[Backend capability checks and lowering]
```

These are responsibility boundaries, not a mandate for a separate crate per box. The semantic model should not depend on PyO3, transport-generated records or report JSON. Transport depends on the published model. Imported and live snapshots should use the same read-only view implementation.

## 3. Semantic model independent of transport

Define distinct typed identities and relationships for:

| Concept | Responsibility |
| --- | --- |
| Declaration | Authored definition, lexical owner, visibility, syntax and origin |
| Application | Family, selected definition, semantic arguments and bindings |
| Component instance | Particular creation, actual parent and application |
| Resolved reference | Declaration interpreted in its binding/instance context |
| Namespace view | Interface observed through a definition, component, base or Surface |
| Type/value | Language-defined type or exact value, independent of its spelling |
| Source use | Particular occurrence, argument/default origins and binding provenance |

A physical declaration owner, instance parent, namespace provider and resource role owner must not be stored interchangeably merely because all can be called an owner. Anonymous structural/projected rows are explicit semantic types, with real fields and provenance; they should not require fabricated authored declarations. Identity-role constraints explicitly reference their constrained owner.

Type equality and interning must follow the language's nominal/structural rules. Retain source and owner distinctions separately where they do not change semantic equality. Do not assume every structurally similar declaration is interchangeable.

## 4. Meaning and source use are separate first-class products

Two uses of the same application can share semantic identity while exposing different argument origins. Model a canonical application and separate application-use records from the beginning. Binding returns a receipt containing actual supplied arguments, defaults, deductions, formal associations and nested uses. Do not recover it afterward from syntax matching, event-history scans or equivalent values.

For repeated `C[Box[1]]`, the semantic C application, Box application and integer value can be shared. The outer/inner use records retain which 1 token supplied each use. Equal-valued arguments in distinct formal slots remain distinguishable through explicit binding associations.

Public views combine a semantic reference with its use context. The preferred domain design does not clone a complete declaration merely to retain an occurrence's arguments and then prove the clone equivalent. The precise transport encoding follows the chosen domain model; no particular current `semantic_reference` encoding is assumed mandatory.

Authored `list[Integer]` and a computed list type can have the same semantic type but different binding observations. An authored-use receipt supplies its formal bindings; they must not be synthesized universally by zipping type arguments with formals.

For fields, keep canonical field metadata, the interpreted field reference and any selected resource/relation role owner distinct. For example, First.direct can have type `identity[Other]`, satisfy First.IdentityRole, and yield Other from IdentityRoleTarget. Role owner and identity-carrier target are independent relationships.

## 5. Semantic services and query execution

Specialist services own name lookup/visibility/namespaces; binding/specialization/instantiation; type checking and checked runtime expressions; constant evaluation; and composition/resources/relationships/collections. They share one typed model and query engine. A service may have specialized algorithms; one authoritative home per rule does not mean one giant function or universal representation.

Each query has explicit semantic inputs and a structured outcome: resolved, dependent with actual dependencies, failed with evidence, or unsupported capability. Query keys include context that changes meaning. Source occurrence and diagnostic permissions remain separate where they do not change meaning. Access checks occur in the correct scope before a shared result can grant access.

The scheduler coordinates dependency execution, memoization, cycles and limits. Semantic services implement rules. Candidate substitution uses controlled speculative state/effect handling. Failure evidence retains the properties needed to distinguish hard errors from legitimate dependent rejection; a cached formatted diagnostic or a single selected contradiction is insufficient.

Intern values and identities; share environments, packs and evidence. Keep projection paths and use records compact. Avoid copying complete contexts and expanding dependency chains per caller. Explicitly protect provenance-link invariants: dependency cycles and source-use relationships are different structures and require different legality rules.

## 6. Checked expressions, namespaces and demand policy

Checked runtime expressions and queries retain actual references, types, callees, arguments, locals and effects. Link authored syntax for public visitors and diagnostics without requiring a second owned syntax tree. Backend and report consumers use these checked results; they do not resolve helper bodies under a new caller-dependent meaning.

Distinguish raw literal observations from normalized semantic constants. Preserve exact integers and decimal representations. Null, no returned value, absent type observation and unsupported computation must not collapse to the same nullable value.

A checked namespace separates authored ownership, inherited/shared providers, aliases, contextual references and visibility/projection. It records known lookup outcomes and an explicitly dependent remainder. Surface is a view, not copied ownership. Unknown names in a dependent namespace are not ordinary missing names; known failures must not disappear behind pending fallback.

Define the demand/completion contract for checking a program, analyzing selected worlds and publishing inspectable results. These operations have different obligations. Uninstantiated generic definitions do not justify invented concrete results or indiscriminate eager evaluation. Internally distinguish known, semantically absent, dependent, failed, not requested and unavailable observations. Map these deliberately onto existing public API behavior; no wholesale API change is assumed.

The producer assembles the required closure before publication. A serializer must not choose that closure, resolve extra declarations, rebind arguments or evaluate properties to make output appear complete.

## 7. Immutable publication and consumer projections

The semantic session may maintain private mutable query state. A published snapshot has owned/stable lifetimes and a defined set of roots, facts, observations and diagnostics. Reading a snapshot must not change its meaning, identity or completion state.

- Rust/Python APIs expose read-only handles over the snapshot.
- Reports project outcomes, dependencies, diagnostics, usage and naming information.
- Database-schema extraction consumes checked resources, fields, identities, keys, constraints and relationships. Provider-specific admission and lowering remain backend responsibilities.
- Taut describes a portable encoding of this semantic product; it does not define language meaning.

Use one current graph format under the operator's latest decision. Internal arena IDs and portable IDs have different responsibilities. Portable identity and ordering must be deterministic, preserve sharing and exclude incidental allocation/traversal history and source coordinates.

Import validates discriminators, categories, references, ownership, namespace consistency, cycles and coverage claims. It does not redo name resolution, specialization, binding or evaluation. State the compiler-fact trust boundary honestly: structural validation is not proof that a compiler-produced semantic claim matches the original source.

## 8. Significant work packages and acceptance

Plan the following as substantial deliverables, with interfaces designed together:

1. Semantic model, query execution, binding/use receipts and evidence.
2. Complete language checking and typed results.
3. Publication, transport, public APIs and application consumers.

Do not build a resolver in isolation and assume the third package is a small finishing layer. Exercise representative end-to-end programs early, including difficult binding, ownership, pending and observation cases, before broad parallel implementation.

Acceptance combines requirement-derived examples and independent assertions, full source-to-consumer tests, fixed expected snapshots, malformed-input tests, identity/order checks and original growth counters/limits. Golden regeneration alone is not acceptance. A round trip can preserve an incomplete or incorrect graph exactly.

This is an architectural recommendation, not a detailed implementation schedule. Exact result schemas, public observation mappings, query keys and coverage obligations still require a coherent detailed design before implementation approval.

## 9. Preliminary distance from the saved implementation

This comparison uses previously examined code and handoffs, not the newly completed external review. It is not a complete independent code audit. No percentage, time estimate or reuse commitment is justified by it.

| Greenfield requirement | Saved implementation | Preliminary distance |
| --- | --- | --- |
| Query engine, interned identities and shared storage | Present, with substantial focused and original-bound growth testing | Closest to the recommendation; still subject to architectural review |
| Authoritative semantic services | Many exist; results span scheduler state, report-owned facts and retention hooks | Responsibilities and result contracts require consolidation/verification |
| Meaning versus source-use model | Native receipts/provenance exist; graph occurrence publication remains incomplete | Significant modeling and implementation gap |
| Typed checked-program product | Typed facts cover expressions, fields, types, resources and queries; a complete bounded product contract is not established | More than a rename; completeness, ownership and pending-state contracts remain unresolved |
| Immutable graph and transport | Owned graph, Taut codecs and strict import machinery exist; encodings and combined gates remain incomplete | Substantial integration and validation |
| Consumer projections | Adapters/tests are prepared; production consumers remain Python-semantic | Unfinished cutover and acceptance |

An inspected example is `CheckedFacts` in `native/resolver/src/application_report.rs`: it exposes typed maps for many semantic categories, but also retains report-shaped dependent obligations as JSON. The module name alone does not prove a defect. The important question is whether the actual service ownership and result contract can become a complete semantic product without duplicating or inventing meaning.

Reported unresolved areas include:

- `occurrences.rs` accepts only empty argument/binding cases; nonempty occurrence publication is an explicit placeholder.
- ConceptApplication publication and scalar actual declaration views are incomplete.
- IdentityRole has a real native owner but no settled graph encoding; reusing a physical-owner field for a different semantic relationship needs justification.
- Universal formal/actual zipping misrepresents computed builtin bindings.
- Pending/Surface filtering disagrees with an importer negative case.
- Latest context/Surface and semantic-versus-wire ID changes are not fully gated.
- Current Python list/raw-string getter integration and combined query/attachment/namespace cases remain incomplete.
- None of the 22 graph goldens has migrated. The installed wheel is stale; the synthetic schema acceptance test has not passed on the current source. Production cutover has not occurred.

The latest reported intermediate evidence was: graph units 41 passing; Rust codec 10; Python codec/CBOR 9; checked source views 13 passing and 7 failing; components 40; composition 15; namespace 1; original-bound growth 10 in 13.38 seconds; resources 54 and five focused fact tests; callables 30, Concepts 6, source events 7 and four provenance proofs. These counts cover different snapshots and scopes. They are not a claim that the saved combined tree passes. Some final saves are untested.

A newly introduced provenance self edge caused two growth tests to hang; the fix restored the original ten-test gate. That is useful regression evidence, not a general proof that the new provenance model is sound.

## 10. Judgement and comparison questions

The recommendation shares important mechanisms with the current system. The largest gap is how semantic results, source uses and published views form one coherent product. This points to substantive architectural consolidation and completion. It does not yet establish that repair is cheap, that a new engine is necessary, or that any particular module must be retained.

Evaluate the current code against the preferred architecture, then decide reuse. In particular:

- Can existing checked facts become the authoritative program product, or do they encode consumer-specific assumptions?
- Are source-use receipts part of semantic operation results, or fragile observations collected through incomplete hooks?
- Can types, roles and ownership be represented directly without invented declarations or incompatible field meanings?
- Can publication and every consumer remain projections, with explicit demand/completion policies?
- Which current mechanisms satisfy these boundaries, and which require structural replacement rather than local repair?

Existing code and tests are evidence and potential assets, not reasons to choose an architecture. Conversely, substantial churn is not proof that the foundations are wrong. The newly completed review can now be compared against this recommendation; it was not used to write it.
