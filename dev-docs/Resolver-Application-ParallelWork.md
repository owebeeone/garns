# Phase-three parallel implementation

Status: active implementation; not accepted, not a production cutover.

Operator authority: continue phase three to completion, explicitly in parallel. The required outcome remains Python check/analyze/graph consumers backed by the Rust scheduler, retaining the existing language and consumer contracts. The graph publication checkpoint at c340bfc remains accepted independently; new work below is not covered by that verdict.

Editable components: GARNS native semantic services, retained scheduler/composition required by application resolution, native graph publication/transport, PyO3 service and graph adapters, Python consumers and synthetic tests/evidence. Upstream Taut/compiler implementation, parser/grammar behavior, dependency manifests and external applications remain reference-only. Discovery alone does not authorize infrastructure changes. Any necessary GARNS graph-schema change requires a concrete supported-route failure and explicit scope accounting before implementation; no such change is assumed here.

## Independent file ownership

- Module projection/composition: templates and focused scheduler tests. Concrete components project to definitions at module formals, while component formals retain selected identity. Inherited/shared lookup remains in the existing scheduler with explicit semantic dependencies, not a second resolver.
- Native reports: application_report root/checking/observations modules and integration tests. This owner coordinates new callable, resource and usage child modules and their contracts.
- Runtime expressions/callables: expressions/callable_checks child modules and focused tests. Runtime locals carry interned types; authored reference dependencies use the scheduler. Checked facts are reusable by graph publication in the same Session.
- Resource/relation checks: resource_checks child modules and focused tests; reuse the runtime checker for conditions rather than inventing another evaluator.
- Usage coverage: usage child modules, per-target component membership, actual type/reference/call edges and focused tests. Missing observer facts must not become a fabricated successful empty report.
- Graph runtime views: native resolved_graph modules, existing-schema callable/expression/syntax transport, native graph bindings and focused graph tests. Consume checked semantic facts rather than repeating resolution/typechecking.
- Python adapters: native_services, lazy consumer import seams and focused CLI tests. Production defaults remain unchanged until complete native parity is demonstrated.
- Lane owner: native report CST binding, cross-track interfaces, builds/integration, evidence and final review.

## Snapshot and reporting boundary

Native report bindings expose NATIVE_REPORT_API_VERSION=1 and explicit check_documents/analyze_documents functions. Inputs are loaded garns.cst.v3 document snapshots, not source filenames to reread. The binding validates symbol/type/span/depth structure and maps symbols through the existing grammar table. JSON decoding uses Python's decoder, then an iterative native CST conversion, so valid tree depths are not accidentally rejected by serde's JSON nesting limit. Original source coordinates are retained.

Reports use the existing garns.frontend.v1 field shape (including relation_references as an object), flat structured diagnostics and truthful passed/complete/coverage outcomes. Retained canonical scheduler application/decision snapshots are distinguished from per-source histories: a canonical shared application is not an invented source occurrence. Unsupported semantics and unobserved coverage remain explicit until implemented. No Python semantic fallback is introduced.

## Integration evidence so far

The first rebuilt ABI3 service wheel passes all 16 native-services tests with zero skips. This includes real CLI calls through injected native services with Python semantic modules blocked, unchanged loaded snapshots/no source reread, malformed spans and grammar symbols, duplicate normalized paths, and a genuine parsed depth-101 CST beyond serde's default JSON nesting limit. Projection changes pass 77 focused native tests, including existing growth/causal/pending checks. Native report tests include a 1005-field record without misapplying the component-only analysis closure limit to fields.

These results establish the first integration boundary only. Runtime/resource/usage/composition and graph extensions are still in flight; their completed source and final installed wheel require the relevant focused gates and review before acceptance. Production validator/analyzer/graph consumers are still Python-backed.

## Fourth installed integration snapshot

The intermediate fourth ABI3 wheel passes 20 native service tests, four bounded native/reference consumer parity tests, 11 unchanged analysis tests under injected native analysis, and five expression graph tests, with no skips. The expression checks cover fixed golden/visitor behavior, raw Python literal values, parameter/callee identity, no-value operation bodies and blocked Python semantic imports. Logs are `/tmp/garns-runtime-integration-wheel4.log`, `/tmp/garns-native-expression-wheel4.log` and the consumer owner's fourth-wheel logs. This binary is an intermediate snapshot, not the moving source tree's acceptance artifact.

The diagnostic whole-frontend report harness now passes 13 methods and fails 20, versus five passes and 28 failures on the preceding snapshot. Each method stops at its first assertion, so these counts do not certify exhaustive parity. Exact synthetic inputs and reports are recorded in `/tmp/garns-native-frontend-outcomes.json` and routed to native report, runtime, resource and scheduler owners. The explicit remaining unsupported routes are unfinished migration work, not accepted behavior waivers.

Component transport design is accepted at the exact tuple in Resolver-Application-ComponentTransport-ReviewVerdict.md after two peer-blind GO verdicts. Its GARNS v2 implementation is now active under separate schema/profile, metadata validation, importer and publisher ownership. Existing v1 producer/reader behavior remains explicitly tested, without silent lossy downgrade. Runtime numeric/null transport is separately under design investigation; upstream Taut remains unchanged. Naming uses native semantic inventory plus pure application policy, with existing physical anchors and portable provenance/fingerprint parity being verified.

Production defaults remain Python-backed pending the complete native consumer migration and its settled-source acceptance review. None of this WIP source has been accepted by the component design review.


## Approved exact JSON number exception

The user explicitly approved “Enable the existing feature” for the concrete portable report failure documented in [Resolver-Application-ExactJsonNumbers-PROPOSAL.md](Resolver-Application-ExactJsonNumbers-PROPOSAL.md). The resource owner may change only the existing serde_json dependency configuration in `native/resolver/Cargo.toml` to enable `arbitrary_precision`, and the checked-expression serializer/tests that consume it. No new crate/version, upstream implementation, graph constant category or general numeric evaluator is authorized by this exception. A live reference View accepts the exact 40-digit Integer `1234567890123456789012345678901234567890`; the scratch offline default serde_json route rounded it, while its existing feature preserved it exactly. Shared parser/JSON/CBOR consumers require compatibility verification because Cargo unifies features.
