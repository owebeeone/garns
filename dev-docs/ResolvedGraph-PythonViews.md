# Python views over the native resolved graph

Date: 2 November 2026. Status: implemented; focused checks passed. Broader regression waived by the operator.

The operator authorized continuing from the graph/transport checkpoint to Python
views of live and imported Rust graphs. Deliver frozen native graph, root, type
and field handles, hashable graph-local identities, read-only source locations,
and Python source/import/file conveniences using the same native implementation.
The existing consumer ABCs remain the interface; library roots are exposed
explicitly without inventing a world.

Editable: `native/parser` binding glue and registration, Python resolved-graph
package/ABCs, focused integration tests and documentation. Parser behavior,
grammar, resolver semantics, Taut and external dependency sources/versions are
reference-only. No JSON reload is used to expose a live graph, no Python graph
copy is built and unsupported native coverage cannot fall back to an older
resolver. The supported graph subset remains the first plain-record slice.

Acceptance uses the real extension: parsed sources -> scheduler -> native graph
-> Python type/field views, plus JSON -> the same Rust importer -> the same
views. Check sharing, graph-local identity/hash behavior, read-only data, handle
lifetimes after graph/root wrappers are dropped, diagnostics and missing/stale
extension failures. Observation must not add scheduler/legacy work. Building the
existing extension is test setup, not a new parser or dependency requirement.

The preceding checkpoint's review waiver applies to that checkpoint only. No
broader graph/ARCH acceptance or normal application-entry switchover is claimed.

While this work was in progress, the operator authorized replacing text-ID
SHA-256 with XXH3-64, producing 16 hex characters. That adds the scoped hash
dependency/identity-profile/golden update alongside these bindings; the original
scope's dependency freeze is superseded only for that explicit hash amendment.
No benchmark was required after the operator selected the algorithm. Parser
fingerprints still use their existing hash; dependency source is read-only.


## Implemented boundary

`native/parser/src/resolved_graph.rs` exposes frozen native graph, root,
declaration, type, field and identity classes. Every handle retains the Rust
arena. Python object identity (`is`) is not the graph identity: compare/hash the
`.identity` value. That identity is graph-local, so independently resolved graphs
have distinct identities even when their exported semantic IDs match.

`garns.resolved_graph.resolve_sources` takes logical source pairs and explicit
(file, selector-components) roots. `from_graph_json` and `read_graph_json` import
through Rust and return the same handle classes. The live path does not serialize
and reload its graph. `roots()` exposes complete library roots; `worlds()` is
empty for this supported subset. Unsupported input is rejected explicitly.

Native classes register with the existing graph/declaration/type/field ABCs.
The graph binding compatibility version is independent of the unchanged parser
ABI. Missing/stale graph bindings raise `NativeGraphUnavailable`; native semantic
or import failures are errors, never fallback requests. Errors carry code,
read-only origin and diagnostic records. Observation does not resolve anything.

The real-wheel integration tests cover shared identity and hash behavior,
read-only handles/locations, lifetime after owner wrapper collection, identical
live/imported access, structured failures, file I/O and absence of fallback.
The application-facing older adapter remains unchanged; switching that entry
and expanding graph coverage are later work.

## Development setup and checked artifacts

Use the existing maturin build route in `native/parser/README.md` to rebuild and
install the extension for the chosen interpreter. Normal builds use checked-in
Taut-generated records and do not invoke Taut. The schema and generated records
are unchanged by this binding slice and hash amendment.

The user-selected XXH3-64 writer uses identity profile 2 and sixteen lower-case
hex digits. The importer accepts older sixty-four-digit IDs as opaque identities;
it does not retain the earlier hash implementation. Collision comparison and
numbered suffixes are unchanged. The fixed JSON golden shrank from 5,843 to
4,163 bytes; no local hash speedup is claimed.


## Verification and stopping boundary

Twelve Rust resolved-graph tests passed, including short-ID emission, opaque
older-ID import and collision handling. Seven tests using the built/installed
native Python extension and four generated-record tests passed. The existing
nine native-parser compatibility tests also passed; generated-code drift check
passed. The operator then explicitly requested stopping broader regression and
moving on with the focused change. The full resolver run was interrupted and
is not claimed as passing. No additional compatibility work is a prerequisite.
Current changes remain uncommitted; no new push was requested.
