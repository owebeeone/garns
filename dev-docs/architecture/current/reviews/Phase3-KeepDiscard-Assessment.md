# Phase-three necessity and reduction assessment

Status: recommendation from a bounded source/requirement inspection, 3 November 2026.
No implementation, deletion, schema change, golden rewrite or cutover performed.
This is the requested keep/discard assessment, not another whole-engine redesign.

## Decision

Keep the scheduler foundation and the required language capabilities. Use the Python
frontend's reference-and-view design as the structural baseline. Simplify the Rust
publication boundary around canonical semantic objects plus explicit use/context
references. Do not complete the occurrence-declaration cloning producer.

This recommendation changes the occurrence encoding if adopted; the previously
accepted transport contract must be amended explicitly before implementing it.
A recommendation here does not silently supersede that contract.

Do not merge the accumulated lane as one accepted implementation. The file ledgers
identify every new Rust/Python file and every modified tracked file, with source
hashes and a family-level disposition. Those classifications are not assertions that
all functions in a retained family are necessary or correct.

## What the Python comparison actually establishes

`garns/frontend/model.py:110-132` has one Ref carrying symbol, environment, instance,
arguments, Surface, role owner and provenance. `resolved_graph/adapter.py:34-110`
provides thin Declaration views; `:244-276` retains the resolver and wraps references.
This is the baseline to preserve conceptually, not a reason to replicate its mutable
implementation or source-coordinate identities.

Python also calls the live resolver from graph getters: alias_target dereferences,
World.find resolves, fields asks for members, and Concept.constant_value evaluates.
An immutable self-contained imported graph must retain results that Python can obtain
on demand. That is a genuine additional obligation, separate from variadics. It does
not require duplicate full declarations or a second semantic interpretation layer.

The new checker/report code is not merely graph serialization: it ports behavior
used by check/analyze. Python analysis includes reference coverage, read dependencies,
representation checks and renamer processing. Deleting those categories solely to
shrink the patch would narrow the existing consumer contract. Individual algorithms
and helper layers still need justification; feature necessity is not code approval.

## Concrete dispositions

| Material | Recommendation | Evidence and reason |
| --- | --- | --- |
| Existing scheduler/interner/task model | KEEP | Previously accepted foundation; independent review reproduced original growth gate. A replacement would repeat work without addressing the publication problem. |
| Owner-aware terms, composition/namespace facts, argument receipts | KEEP DATA AND AUTHORITY | Python Ref already carries these distinctions. Variadics/sharing need compact native equivalents; publication must not invent missing facts. |
| Canonical nodes, direct context/use references and thin views | KEEP AS TARGET | Meets public identity/lookup/origin requirements with fewer independent representations. |
| Native checker/report families | KEEP CAPABILITIES; DO NOT BLANKET-ACCEPT CODE | Needed for Rust-only check/analyze; sampled inspection does not certify every helper. Separate report JSON projection from typed checked facts. |
| Source-to-consumer, malformed-import and original-bound growth tests | KEEP EVIDENCE | They establish different obligations. Update representation expectations only after the model decision; retain independent semantic assertions. |
| Generated records/runtime | REGENERATE, DO NOT HAND-REDEVELOP | Required serialization output. Their line count is not handwritten semantic logic. |
| Occurrence publication scaffold | DISCARD CURRENT STUB | `build/occurrences.rs:16-49` has no call sites and rejects nonempty packs. Its Builder field and unused state maps do not deliver a capability. Keep provenance tests and actual receipt data. |
| Occurrence-declaration clones and full clone-equivalence proof | REPLACE IF USE-REFERENCE AMENDMENT ADOPTED | No real producer exists. Direct references avoid copying metadata and then proving copies equivalent. Do not delete contextual referent/role-owner checks sharing the references modules. |
| Event/proof scans to retrieve receipts | REPLACE RETRIEVAL, KEEP RECEIPTS | Comparison documents `report_events.rs` event/proof scans; operation-returned handles avoid searching history. No new scheduler framework required. |
| Whole-arena `v2_sync` after insertions | REPLACE, NOT OPTIMIZE AROUND | `application_v2.rs:148-187` clears/rescans growing arrays and walks owners; many call sites. Initialize metadata once or incrementally, and measure publication work. |
| Fresh checker State for each published declaration | CONSOLIDATE | `application_report.rs:443-475` loses selection state and repeats work. Use the authoritative selected checking result; do not add more producer-specific exception paths. |
| Diagnostic-string lookup classification | REPLACE AT BOUNDARY | Preserve actual typed lookup outcomes rather than reconstruct pending/absent/unsupported from strings and view status. |
| `usage_callback` | DISCARD UNUSED METHOD AFTER BUILD CHECK | `application_report/usage.rs:282` has no source call sites. Keep other usage/report functionality. |
| JSON-shaped fields inside checked facts | ISOLATE REPORT PROJECTION | Preserve the facts; avoid requiring the semantic product to be report JSON. This is not permission to rewrite all checkers. |
| Pending records, namespace closure and library roots | KEEP REQUIRED CAPABILITY | Required by current contracts; unfinished implementation does not make these optional. No old-format compatibility path is required. |
| Requirement/identity token-comparison checks | KEEP PARITY PENDING CONTRACT ADJUDICATION | Important correction to review F9: Python `frontend/templates.py:598-611` performs both comparisons. They are not simply invented Rust widening. Any semantic defect is a separate contract/reference issue, not grounds for automatic migration-only deletion. |
| Synthetic-row storage in Core | HOLD STORAGE REFACTOR | Real row fields/types required; moving their storage is a choice, not a demonstrated necessity. |
| Python/PyO3 bridge | KEEP THIN ADAPTER | Loaded-CST decoding, error/report adaptation and read-only views are needed. Do not create a parallel semantic resolver here. |
| Historical proposals/reviews | PRESERVE AS EVIDENCE | Not runtime bloat and not a reason to preserve superseded implementation choices. |

## Smallest coherent architecture to carry forward

1. One scheduler/semantic authority, with binding and ownership contexts represented directly.
2. One typed checked-result product, with explicit check/analyze/publish demand policies.
3. Canonical declaration/type/value identities plus compact context/use records for origins.
4. One immutable published snapshot, one thin public view layer, one transport projection.
5. Structural import validation of references/categories/coverage, without re-resolution
   or full semantic-equivalence checking of copied declarations.
6. Report adapters and the existing public Python entry points consuming that product.

This is a reduction of duplicate responsibilities, not a proposal to rebuild the engine.
No new plugin/reflection framework, generic intermediate-language layer or dependency is
needed merely to express these boundaries.

## What to exclude from the next implementation slice

Do not build the missing clone producer, add special-case metadata to make each producer
pass its own validator, or regenerate goldens to bless current output. Do not port more
checking branches simply because they exist in Python without mapping them to the
required check/analyze/public graph surface. Do not delete an existing language category
under the label of simplification. Keep current source intact while selecting the slice.

The first reduced slice should prove a representative schema through the authoritative
checker, canonical/use snapshot, actual public Python consumer and JSON import. Add
nested repeated arguments, an inherited/private member and a pending generic control.
These expose the boundaries that drove the extra machinery; a plain-record smoke test
would not justify accepting the accumulated tree.

## Extent and confidence

Current inventory: 62 modified tracked files; 142 new Rust/Python files. New-file groups
are checker/reports 50 files, graph transport 32, scheduler 21, tests 36, bridge/adapters
2 and declaration helper 1. This separates tests from implementation and graph from
checking, without pretending file splitting itself is unnecessary.

High confidence: dead scaffold/callback call-site evidence, repeated synchronization,
per-request checker state, Python Ref/view structure and Python token-check parity.
Moderate confidence: proposed simplification boundaries and required capability families,
using the independent architecture review and comparison as supporting evidence.
Not established: that every retained function is minimal, a safe percentage/line-count
reduction, a complete current-source pass, or that all uninspected helpers are needed.

Inspection used the saved dirty resolver lane at HEAD c9255ad5e2ee0a01e610a49c9dee29b932d5c471.
Per-file hashes in the two ledgers identify working-tree contents, not just the commit.
No broad test/build matrix or new agents were used. Before applying deletion candidates,
use their relevant build/tests and verify call sites under all supported branches.
