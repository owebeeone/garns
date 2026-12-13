# Complete resolved graph output batch

Date: 2 November 2026. Status: implementation started.

The operator requested complete resolved graph output as one delivery batch,
rather than stopping at one expression family per handoff. Deliver the graph
producer, read-only Rust/Python views, all agreed flat-record families, JSON
export/import and source-based golden coverage together. A serializer must never
silently omit reachable semantic information or invoke a second evaluator.

Editable components: native resolver graph publication and existing scheduler
interfaces when required to obtain graph data; native graph bindings; Python
views and generated-record projection; schema and generated artifacts if the
existing contract demonstrably cannot represent required data; focused synthetic
tests and graph documentation. Parser behavior, grammar, Taut implementation and
external dependency sources are reference-only. No commit or push is requested
for this new batch. Keep the existing finite-hash collision policy.

First inspect which semantic results already exist in the Rust resolver, which
are lost by publication, and which require missing production semantics. Treat
these as different gaps: full transport support is not proof of a full producer.
Acceptance uses parsed source -> strict scheduler -> published graph -> JSON ->
imported graph -> Python views, preserving identities, syntax, bindings, exact
values, diagnostics and pending state. No old evaluator fallback is acceptance
coverage. Focused tests and growth checks are sufficient; the operator waived
routine broad regression for the preceding hash change, not semantic evidence.

## Schema-side rule-generation probe

The operator next requested a bounded feasibility probe before continuing full
publication. The authored `.taut.py` now has a `GRAPH_RULES_PROBE` companion
constant. This is GARNS-specific metadata, not a new Taut option, IR extension or
wire field. Existing Taut generation works unchanged; both generated transport
outputs and their drift check are unchanged. Taut's current option registry is
closed, so no undocumented custom field option was invented.

`tools/probes/resolved_graph_rules.py` validates the referenced records, fields,
nullability, target enum values and tagged-payload coverage against the real
SCHEMA. It generates macro invocations in
`native/resolver/tests/data/resolved_graph/rules_probe.rs`. The macros and small
host checker in `tests/resolved_graph_rules_probe.rs` compile these into actual
reference-category and tagged-payload validation. They are isolated to this
probe; no second production validator or evaluator was installed.

Evidence: four Rust integration tests pass. The positive graph comes from the
strict scheduler source entry, with no legacy transitions. Negative cases cover
wrong type targets, parameter/actual identity, dangling nullable links and
missing/extra/mismatched payloads. Four generator tests pass: repeatability,
misspelled/nonreference fields, invalid predicates and uncovered new union arms.
Both the probe drift check and existing Taut transport drift check pass. No
broad regression, dependency change or upstream Taut edit was needed.

This demonstrates generated graph-integrity semantics. It does not derive
language evaluation from the output schema, implement production publication,
or complete full graph coverage. Name resolution, specialization and evaluation
still require existing resolver operations and explicit language rules. A
production adoption should generate/reuse one set of checks rather than keep
parallel handwritten and generated validators. No commit or push requested for
this probe.

## Field/message-local Taut property comparison

The operator authorized cloning Taut into this workspace through GWZ, then
explicitly limited the work to a probe for choosing the design. Taut is now a
registered sibling member at `../taut`; parser, grammar and production Taut
compiler remain unchanged. Its isolated `probes/application_properties` helper
supports wrapping original F/Msg definitions or using convenience F/Msg helpers
with namespaced `app(...)` properties. No production API has been adopted.

`tools/probes/field_local_graph_rules.py` applies these properties to the actual
graph schema as a separate comparison input, round-trips the metadata through
an explicitly marked probe envelope, and derives the original rule table. The
Rust macro output is identical for both inputs (functions are emitted in sorted
name order). The authoritative schema/table remains the baseline during this
comparison, not a second production rule implementation.

Evidence: 9 Taut API/IR/codegen/wire probe checks, 5 GARNS generator checks and
4 compiled Rust graph-rule checks pass. Standard Rust/Python generated files and
wire bytes are unchanged by properties; existing GARNS transport drift also
passes with the sibling Taut clone. No broad regression was run. See the sibling
Taut note `dev-docs/ApplicationProperties-Probe.md` for API alternatives and
remaining production-design decisions. This remains separate from the still
incomplete complete-graph publication batch. Nothing is committed or pushed.

## Explicit-contract follow-on probe

The operator identified that the first probe's handwritten Rust host supplied
lookup/payload knowledge not present in its annotations. At their instruction,
the new `tools/probes/explicit_graph_contract.py` comparison declares the graph
index and reference key, explicit outer/nested payload maps, target-case path,
checking entry and null/error policies. The sibling Taut isolated compiler emits
actual typed Rust lookups and checks in `tests/data/resolved_graph/direct_rules_probe.rs`.
No handwritten graph-aware host or macro is supplied in the corresponding
`tests/resolved_graph_direct_rules_probe.rs` integration test.

Four Rust checks pass on strict-scheduler source output and malformed copies.
Seven Taut compiler checks pass, including compiling and executing generated Rust
against a different graph vocabulary with different map/key/payload names.
The direct generated-output drift check passes. This establishes one fully
specified generated reference-validation case, not a full semantic validator or
producer. The original table/host probe remains clearly labelled historical
comparison input; neither validator is installed in production. Normal Taut
source/IR/codecs, GARNS production publication/import, parser and grammar are
unchanged by this follow-on. No commit or push requested.

## Native Taut oneof transport integration — 2 November 2026

The GARNS schema now uses native OneOf/Case rules for all seven tagged record
families. Regeneration uses the sibling source compiler, with an explicit
checkout override and no installed-compiler fallback. Rust and Python records,
descriptors, validators and their runtime closure are checked into the source
layout; normal builds and isolated Python fixture writers need no Taut install.

Record I/O explicitly rejects invalid or incomplete generated validation reports.
25 focused Rust integration tests and seven Python record tests pass, including
the unchanged source/JSON golden and Python fixture interoperability. No broad
regression or independent review was requested for this integration. Changes are
uncommitted. Full publication remains open: the existing producer supports plain
records and scalar types, not every node family declared in the transport schema.
Parser, grammar and Taut implementation were unchanged by this GARNS batch.
