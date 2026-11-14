# Greenfield architecture proposal versus the reviewed implementation

Status: comparison note, 2026-11-03. Companion to `Resolver-Application-ArchitectureReview.md` (the consolidated review of the saved working tree at GARNS `c9255ad5e2ee0a01e610a49c9dee29b932d5c471`) and `Resolver-Application-GreenfieldArchitecture.md` (the proposal, written without that review). This note recommends decisions; it authorizes no implementation, rewrite, schema change or review dispatch.

## 1. Judgement

The greenfield document does not describe a different architecture. Every responsibility boundary in its section 2 exists in the saved tree at the place the proposal puts it. What it adds are three model corrections. Two of them are better than what the accepted contract and the saved tree do, and both can be adopted inside the current tree at low cost because the code they would replace is the part that is not written yet. A rewrite would not satisfy the problem better: it would re-derive the one component both documents agree is right (the query engine, about 36k source lines under `native/resolver/src/templates`) and then face the same three corrections, without the lessons that produced the tree's actual blocking defects.

Recommendation: treat the proposal as three targeted amendments to the accepted contract, decide them now, then finish the current tree along section 5 of the review.

## 2. What is already the same

| Proposal element (section) | Saved tree |
| --- | --- |
| Query engine with interning, memoization, cycles, limits; retained recursion/stack policy (5) | `templates::Session`; growth gate 10/10 in the review run. The proposal's own distance table calls this "closest to the recommendation". |
| Immutable published snapshot with owned lifetimes; reading does not change meaning (7) | `resolved_graph::Data` behind `Arc`; only a `OnceLock` lookup index is built lazily (`components.rs:17`). |
| Same read-only views for live and imported snapshots (2, 7) | One `Declaration`/`Expression` implementation over `Data` for both routes (`mod.rs`, `expression.rs`). |
| Internal arena IDs distinct from deterministic, sharing-preserving, coordinate-free portable IDs (7) | `text.rs:575-674`; verified by `checked_constant_occurrences_are_distinct_and_ignore_source_coordinate_shifts`. |
| Import validates categories, references, ownership, namespaces, cycles and coverage without resolving (7) | `import.rs`, `import_v2.rs`, `components/*`, `references/*`; 41 metadata unit tests, 22 of 24 import corruption tests pass. |
| One current graph format (7) | Version 2 only (`json_profile.rs:752-757`, `import.rs:16-21`). |
| Taut describes encoding, not meaning (7) | `resolved_graph.taut.py` plus generated records; no semantics in codecs. |
| Namespace with authored ownership, providers, aliases, contextual references, visibility, projection, known outcomes and dependent remainder (6) | Component views, edges, lexical snapshots, contextual pairs, Surface projections, `member_lookup_status`, lookup rows with `absent`/`unavailable(pending)` (`components.rs`, `application_v2.rs`). |
| Raw literal observations distinct from normalized constants; null, no value, absent type and unsupported kept distinct (6) | `RuntimeLiteral` versus `Constant`, nullable `result_type`, `Kind::Null`, explicit unsupported errors (`build/expressions.rs:460-496`, `literals.rs`). |
| Identity-role constraints reference their owner (3) | `Term::IdentityRole { owner }` in the scheduler; graph encoding still missing (review F10). |
| Role owner distinct from identity-carrier target (4) | `source_roles.rs:404-458`; contextual pairs keep referent and role owner separate. |

The process finding in proposal section 8 also holds: the third package was never a finishing layer. The roughly 38k untracked lines are the owner-aware member terms, composition lookup, namespace status, occurrence frames and metadata layer that the accepted design required. That argues for finishing with a corrected model, not for starting over.

## 3. Where the proposal is better

### 3.1 Binding receipts as returned results, not a side table (proposal 4 and 5)

The receipt data exists: `SourceApplication` carries ordered arguments, own-formal bindings and both binding environments (`templates/report_events.rs:41-61`). It is retrieved by the methods the proposal forbids:

- selecting a child frame scans every recorded event and requires a unique match (`report_events.rs:300-322`);
- rebasing a use scans every guard-proof seed per hop (`report_events.rs:374-382`);
- the binder's result carries no receipt (`Binding::Bound { arguments, environment }`, `templates/binding.rs:101-107`).

Review finding F8 (use-provenance links guarded only against self edges) is a symptom of the same design. The correction is incremental: one path already threads the event id through the operation result (`PreparedSupport.source_frame`, `templates/retained_support.rs`); extending `Binding::Bound` and the apply results to carry the receipt id removes the scans without touching the task model.

### 3.2 Use views as a (semantic reference, use) pair, not occurrence-declaration clones (proposal 4)

This is the one point where the proposal conflicts with the accepted contract, and the proposal is right. The accepted design clones a full declaration record per use and proves the clone equivalent at import; the consumer side of that proof is about 450 lines (`references.rs`, `references/comparison.rs`, `references/declaration_facets.rs`, `references/expressions.rs`) that exist only to re-establish what a direct reference would state. A use record that points at the canonical declaration and carries only its origin and child uses is smaller, needs no equivalence proof, and the Rust view can present it as a `Declaration` so the public Python API does not change.

Timing decides the cost. The producer for occurrence declarations does not exist (review F4: no `ExpressionDetails::ConceptApplication` producer, no `semantic_reference` ever set, `build/occurrences.rs` uncalled). Switching the encoding now costs a schema amendment, an importer change and the removal of the equivalence proof; switching after F4 is built costs that plus a throwaway producer. This needs an operator decision before anyone implements F4.

### 3.3 Typed query outcomes (proposal 5)

Today a query answers with a term or a diagnostic (`Answer<T> = Result<T, Diagnostic>`, `templates/resolve.rs:14`); "dependent" is encoded as special terms and "unsupported" as a code string. That is why the publisher maps lookup outcomes by matching diagnostic strings and infers the pending reason from the context view (review F5, `build/application_v2.rs:1097-1175`), and why the checker detects failure and deferral through epoch counters instead of a result (`application_report/checking.rs:17-19, 60-67`). Converting the engine's result type everywhere is a large refactor. Adopting the proposal's taxonomy (resolved, dependent with dependencies, failed with evidence, unsupported capability) at the two boundaries that matter, the publication lookup and the per-declaration checked result, is the F5 fix and is bounded.

### 3.4 Smaller point that also holds

`Context.identity_owner` serves as both identity dependency and physical owner, and the publisher rewrites it after the fact for creations declared in base bodies (`build/application_v2.rs:464-471`). Import validates the result (`components/validation.rs:210-217`), so it is not a defect today, but it is the "stored interchangeably" pattern proposal section 3 warns about.

## 4. Where the proposal is weaker or silent

- It would not have prevented the defects that block the tree. Review F1 (checker driven without selection context), F3 (library roots without field owners) and F6 (quadratic resync in the publisher) are implementation mistakes any implementation can make; the proposal does not encode the lessons.
- Its preference for anonymous rows outside the declaration core (section 3) contradicts the accepted contract's "actual canonical synthetic declaration" only in where the row lives. Allocating a synthetic symbol in `Core` (`declarations/synthetic_rows.rs`) keeps every namespace mechanism uniform; the cost is that `Core` is no longer frozen after linking. Judgment call, not a defect.
- Its own section 8 says result schemas, query keys and coverage obligations still need a detailed design. Choosing it as a replacement restarts the four-run review cycle on a contract that today has none, while the current contract has GO verdicts and a working importer.
- It offers no acceptance evidence of its own, by its own admission.

## 5. Answers to the proposal's section 10 questions

| Question | Answer from the reviewed tree |
| --- | --- |
| Can existing checked facts become the authoritative product? | Mostly yes. `CheckedFacts` (`application_report.rs:412-441`) is typed for callables, fields, types, relations, resources, concepts, requirements, attachments and query rows. Two consumer-shaped fields should be split out: `RelationFact.evidence: Json` and `dependent_obligations: Vec<Json>`. That is a refactor inside `application_report`, not a replacement. |
| Are source-use receipts results or fragile hooks? | Hooks, with the data already captured (section 3.1). Make them results. |
| Can types, roles and ownership be represented without invented declarations or incompatible field meanings? | Roles: yes once IdentityRole has its encoding (review F10). Ownership: yes, with the `identity_owner` dual use noted in 3.4. Rows: the contract chose synthetic declarations deliberately. |
| Can publication and consumers remain projections with explicit demand policies? | The publisher is a projection except that lookup publication drives the scheduler eagerly over every exposed domain (`application_v2.rs:1057-1191`). Three demand policies exist implicitly: check (`application_report.rs:154-169`), analyze (`application_report.rs:110-153`), publish (`check_for_publication`). Writing them down is cheap. |
| Which mechanisms need structural replacement rather than local repair? | Receipt retrieval (3.1) and, if the operator agrees, the occurrence encoding (3.2). Everything else is repair or completion per the review's disposition table. |

## 6. Recommended decisions

1. Decide the use-view encoding (3.2) before review finding F4 is implemented. Either keep the accepted occurrence-declaration clones or amend the contract to a use record; do not build the producer first.
2. Make binding receipts part of operation results and delete the event scans (3.1). This is a scheduler change inside the existing task model.
3. Adopt typed outcomes at the publication-lookup and checked-result boundaries (3.3), which also closes review F5.
4. Then proceed with the review's section 5 evidence list. No rewrite.

## 7. Basis

This note relies on the files, test runs and line references recorded in `Resolver-Application-ArchitectureReview.md` section 6, plus one measurement taken for this comparison: `native/resolver/src/templates` is 36,169 source lines excluding tests, and `native/resolver/src` is 77,792. No test was rerun and nothing else was changed.
