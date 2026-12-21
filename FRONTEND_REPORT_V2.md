# GARNS frontend report v2

**Breaking change.** Install the Python package and native extension together.
Use `python -m garns check PATH --json` or `python -m garns analyze ENTRY --json`.
Check `schema == "garns.frontend.v2"` and the expected mode before consuming data.
There is no v1 compatibility mode. Diagnostic JSONL, CST and graph formats have
separate versions. Snapshot methods return the same objects before optional
file writing. An input failure can return 2 without a report.

## Reading a result

Every report is an object. Listed keys are required unless qualified below.
Arrays preserve producer order. Match declarations by integer ID within a report,
selections by reference ID, and sites by file string and one-based line and column
integers. File paths and local IDs can differ across runs on different inputs.
Treat integer literals as arbitrary precision. Preserve string-encoded decimals.

| Field | Type and meaning |
| --- | --- |
| schema, mode | Strings. The mode is `library` for check or `analysis` for analyze. |
| files, declarations | Integer file count and array of checked declarations. Each has a site, integer id, string name and kind, and Boolean applied. Kind-specific facts include resolved types and exact values. Multiple contexts may visit one declaration. |
| diagnostics | Array of code and message strings in objects, with site and ordered related declaration notes where available. An unsupported input feature can lack a site. |
| dependent_obligations | Array of site, declaration ID, role and reason strings, expression token strings, parameter and member (nullable strings), and parameters with sites, IDs, names and owners. |
| passed, complete, exit_code | Two Booleans and an integer. Semantic errors fail both. Pending alone passes but prevents completion. Coverage is separate. |
| template_applications | Array of successful choices. See below. |
| relation_references | Object keyed by reference ID. Every selection links to its row. |
| read_dependencies | Array of read selections and dependency results. See below. |
| external_bindings | Array of checked external selectors with kind, name, site and, where specified, capability strings. No backend is contacted. |
| relation_checks | Array of relation selections and keys (arrays of token strings). Library rows include a row_type selection. Analysis rows include data_contracts with fields (name, value_type object and selection) and row_type where available. |
| coverage | Library only. Object with mode library and integer declarations and pending counts. |

A selection embeds its table row. Each row has string reference_id, declaration,
name and kind, string arrays instance and arguments, Boolean surface, bindings
mapping formal IDs to reference IDs, nullable role_owner reference ID and
provenance array. Arguments are reference IDs. Use instance paths to distinguish
creations. A local term identity inside a value description is for this report only.

Each application records its site, integer owner, string role, family and selected
declaration objects (id, kind, name, site) and result selection. A creation is
anchored at the creation declaration, including implicit applications. Nested
argument summaries use that enclosing site. Receiver applications can survive
even when the final member is a scalar. Compare family and selected IDs to
detect specialization. The primary_bindings array describes actuals after
defaults. The bindings array describes the winner's own formals. Each entry
contains integer formal, string name, a value description object and selection.
A fully specialized winner can have no local formals. Identical observations
shared across consumer walks are coalesced. Rejected choices supply no winners.

Each read has a read selection, direct_dependencies, asserted_dependencies and
dependency_closure arrays of selections, plus Boolean fully_instantiated. Closure
includes direct inputs followed by reachable view inputs in breadth-first order.
Assertions alone grant no access. Open generic read contexts and unresolved
reads can have false even if another creation of the same read is concrete.

## Analysis only

* entry_file string and input_files string array identify the input set.
* analysis_targets lists mainBuild then mainDeployment when present. Each has
  name and kind strings and a worlds array. Resolved targets also include
  selection, components and configuration. A failed target can omit those.
* relationships lists field and target selections and properties objects.
  naming_attachments lists role, owner_path, module, arguments and origin.
  renamer_proposals lists proposed outputs including destination, text and
  Boolean writable. Explicit writing can add written_renamer_proposals (path
  strings), or a diagnostic and exit 1 on failure.
* coverage_status is checked or blocked_by_incomplete_analysis. Only interpret
  coverage_complete (Boolean), reference_inventory, reference_edges and
  reference_groups arrays as findings after successful completion. Inventory
  preserves consumer targets and accessed_targets per selection. Edges carry
  origin, target, earliest location, bindings and nullable signature. Groups
  carry diagnostic and occurrences. Warnings alone allow exit 0.

For example, checking `module M[type T] {type A=T.Missing}` gives passed true,
complete false and exit 0 (3 with --require-complete). Analyzing with pending
obligations also returns 3. A missing name in a selected query returns 1 and
blocks coverage. Unused required resources can return 1 with complete true
and coverage_complete false.

## Migrating comparisons

Keep status, diagnostics, related notes, obligations, selection outcomes,
external selectors, checked relations, reads, naming and coverage. Replace the
old declaration count with the declaration array and library coverage counts.
Read specialization from template_applications instead of selection_trace.
Use relation_references and executable edges instead of counting navigation
hops. Use analysis for selected naming proposals. Drop resolutions,
candidate_rejections and representation_checks. Failures remain diagnostics.
There is no trace option. The report harness compares all v2 fields in order
on identical paths. Historical fingerprints are separate evidence.

V2 describes what the native checker can establish. Unsupported language
constructs still block acceptance. In particular a representation catalogue
can yield E_NATIVE_REPORT_UNSUPPORTED instead of a precise range diagnostic.
