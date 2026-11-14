# Phase three: Rust-backed application consumers

Status: implementation in progress after acceptance of the consolidated single-format graph design; production consumers have not switched and no phase-three completion is claimed.

## Authority and boundary

After phase-two acceptance, the operator authorized: “commit and push everything we have” and “start the final step.” That acceptance checkpoint and workspace root were pushed without forcing the old Taut branch over newer commits. The subsequent explicitly authorized release switch now uses installed `taut-proto==0.11.1`; the clean source checkout was detached through GWZ and moved outside the workspace. Normal builds continue to consume checked-in generated files.

Deliverables: make Python check, analyze and resolved-graph consumers obtain declarations, semantic resolution and diagnostics from the Rust scheduler; preserve supported CLI/report/view contracts; isolate the Python resolver as a test oracle; verify real-extension end-to-end fixtures, imports, errors, pending completion, identity and growth.

Editable components: GARNS Python application entry/consumer and loader adapters, native Rust application/graph publication and existing language-semantic services demonstrated necessary for those consumers, PyO3 bindings, focused synthetic tests and migration evidence. Taut implementation, parser/grammar behavior, dependency manifests and downstream application-specific schemas remain reference-only. No release, grammar redesign or Taut feature work is authorized by this phase. Language choices remain controlled by the existing contract; an ambiguous new decision goes to the operator.

Explicit later exceptions are limited to the released development compiler pin/tool selection and the operator-approved existing `serde_json` `arbitrary_precision` feature, with no new crate or version. See `Resolver-Application-TautReleaseSwitch.md` and `Resolver-Application-ExactJsonNumbers-PROPOSAL.md`. These do not authorize upstream or unrelated manifest changes.

## Current governing amendments and implementation gate

The consolidated graph contract is accepted at root `4aa776bf8db15140e4a9045f9a79a19af6a95d92`, GARNS `e6415e8fc540c9c89b5e7652bab558d186023d0b`, after both single-format reviewers returned GO with zero open findings. See `Resolver-Application-NamespaceReferenceTransport-DRAFT.md`, its OperatorDecision and ReviewVerdict. This accepts design only. The operator explicitly authorized implementation after that gate, so implementation is proceeding without another permission request.

The operator rejected second compatibility paths. There is one current graph format: remove old readers/producers/profiles and downgrade branches, reject unsupported versions, and migrate all 22 existing graph JSON snapshots while preserving their source programs, semantic outcomes, identity/sharing assertions and stable ordering. Earlier retained-v1 clauses and compatibility evidence in this historical progress document are superseded by that explicit decision, not silently retained as a second implementation.

The implementation includes actual retained owner/provenance facts, canonical versus occurrence declaration references, relation/contextual-field namespaces, Surface projection and pending namespace states. Producer gaps must be repaired before publication; JSON cannot reconstruct missing semantics from report text or guessed source positions. These are GARNS internal implementation responsibilities within the accepted contract, not authority for new language syntax or parser behavior.

The practical acceptance path is a synthetic schema program through loaded CST snapshots, Rust check/analyze, current-format graph JSON/import and the actual production Python entry points. `tests/test_native_schema_acceptance.py` is prepared; execution awaits a coherent rebuilt extension. It does not introduce a SQL backend. Native execution, final source review, production cutover and migration completion remain outstanding.

The operator subsequently directed preserving and finishing all in-flight implementation work, then reassessing future parallelism. Do not launch reviews for separately completed pieces; consolidate the implementation review into one larger review later. The four completed design-review runs remain evidence and are not repeated. Model assignments must be reported explicitly before future reviewer dispatch. No implementation model reassignment or work cancellation follows merely from a request to explain quota use.

## Initial evidence and supported route

- Check calls `garns.frontend.Resolver.run`; analyze constructs the same Python resolver and checks conventional mainBuild/mainDeployment roots; the public resolved-graph adapter calls that analysis path. These are production Python semantic paths, not just serialization adapters.
- The native graph source entry exists and runs the strict scheduler. Its current publisher explicitly admits selected plain records and supported scalar/type/application aliases; world/build roots, requirements/inheritance and other analysis views remain incomplete. Rust's declaration core recognizes those declaration kinds, which is not evidence that complete application checking already exists.
- A locally installed old graph-binding environment reports an incompatible graph API. It is not suitable for feasibility or acceptance claims. Use a newly built extension from this source and retain ABI3; do not infer a native capability failure from a stale wheel.
- The existing loader returns positioned CST documents with a source digest, not a retained Rust session. Prefer adapting the supported parsed-document boundary over introducing a second semantic resolver, and measure any source reparsing before changing loading infrastructure.

## Work order

1. Exercise the existing source/parsed-document path with minimal check and analysis programs. Inventory the precise native report/graph gaps against existing fixtures. Establish the application entry contract, including complete versus passed and structured diagnostics.
2. Complete native publication and application checks required for worlds, creations, selected build/deployment targets and resource views. Carry requirements, inheritance/composition/collections and pending dependencies as their consumers require; never replace absent results with fabricated empty success.
3. Switch Python check/analyze/graph consumers to the native entry and read-only views while preserving their documented output and exit behavior. A missing native capability fails explicitly; it must not invoke the Python semantic implementation as a production fallback.
4. Isolate Python semantic evaluation as a test oracle, run source-to-application end-to-end and graph goldens with actual rebuilt bindings, and review the resulting implementation. Keep the tests scoped to changed surfaces; preserve existing growth limits and established diagnostics.

The work order describes implementation responsibilities, not a claim that these features already exist. Optional discoveries outside this boundary are recorded separately before any broader work. Phase-two reviewed source and acceptance history remain intact.

## First checkpoint: native library-root discovery

The initial executable slice adds `resolve_library_program` in Rust and `resolve_library_sources` in the Python graph API. Rust inventories authored declarations from the same linked Core used by its scheduler session; Python supplies sources, without running its semantic resolver to enumerate roots. Import package bindings are not independent authored roots. Plain module containers, supported records and aliases become explicit roots in document/declaration order. Unused alias failures remain failed outcomes alongside healthy roots.

The selected-root API keeps its existing coverage and empty-request behavior. Auto-discovered plain module roots use the existing declaration representation; JSON import now admits those module library roots only for the base declaration view with empty transported arguments and bindings, preserving authored selector/path checking. No Taut source/generated records or JSON fields change.

This is a library consumer-building API, not a replacement whole-language checker. Unsupported roots, generic containers and declaration-free inputs raise explicit unsupported-coverage errors. No fabricated successful application report or production Python fallback is introduced. Production check/analyze and the analysis graph adapter remain unchanged until the native world/creation/reporting path supports their existing contract.

Verified with a rebuilt ABI3 wheel from this source: 4 native entry tests and 18 existing Rust graph tests pass (`/tmp/garns-phase3-library-entry2.log`); 5 new real-extension Python tests and 13 existing native graph tests pass (`/tmp/garns-phase3-python-entry.log`, `/tmp/garns-phase3-python-graph2.log`). A subprocess blocks every import under `garns.frontend` while native discovery succeeds. The existing working-directory subprocess check needs the source checkout on PYTHONPATH; the initial environment-only failure is retained in `/tmp/garns-phase3-python-graph.log`, followed by the correctly configured passing run without a test change. Six changed Rust files pass the disabled-branch conditional-boundary scan; whitespace and Python syntax checks pass.

Review object for this checkpoint: this additive native-root discovery slice only, not completion of phase three. The public API addition and module-root transport acceptance receive dual Code/State review under the review-loop skill; Code includes a cold API/compatibility check. Editable components remain within the phase-three boundary stated above. No schema/compiler/dependency change is a prerequisite. Remaining native coverage is unfinished work, not silently deferred language behavior or a fallback authorization.

## First checkpoint remediation 1

Initial Code/State reviews report NO-GO, converging on module-root admission. Code additionally found cached record aliases escaping the supported category gate. See the filed reports and `Resolver-Application-Entry-RemPlan-1.md`.

The correction checks transported arguments/bindings instead of an unrepresented contextual role, and checks nominal coverage before identity-cache reuse. Record aliases remain explicitly unsupported in either declaration order; this checkpoint does not expand their representation. Plain module round trips and existing contextual alias targets remain supported.

Focused evidence: 5 library-entry Rust tests plus 18 existing graph tests pass (`/tmp/garns-phase3-rem1-rust.log`); the rebuilt ABI3 extension passes 7 entry and 13 existing Python graph tests (`/tmp/garns-phase3-rem1-python-entry.log`, `/tmp/garns-phase3-rem1-python-graph.log`). Original counterexamples now have executable regression coverage. Originating reviewer closure remains required; this entry is not acceptance. Production consumers remain unchanged.

## Accepted first checkpoint

Status: **accepted at workspace `f7199827aca858591493f68b787ecb7d4c350d18`, GARNS `130593ee78abc7be2283df0c1fc1e3f66ff4e9fc`, Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`, after `Resolver-Application-Entry-ReviewCode-1.md` and `Resolver-Application-Entry-ReviewState-1.md` reported GO. This accepts native library-root discovery only.**

One merged remediation round closed two distinct P2 defects (the module-root defect was independently found on both axes). Zero blocking findings remain for this checkpoint. Evidence and bounds are recorded above; no whole-language application acceptance is claimed. Review reports retain their exact original text, including Markdown hard-break spaces.

Next stage: publish and check the world/creation/build/deployment semantics needed by the existing application contracts before replacing their Python consumers. Production consumers still use the Python semantic implementation; they have not silently switched or acquired a native-failure fallback. Taut remains pinned and unchanged. The accepted native-entry source is locally committed; no phase-three push or release is claimed.

## Native constructor progress

The selected-component constructor is now accepted at GARNS `7ca95a054e947b9a2893cb8d0a53f79376805d7f` after dual GO verdicts, with 73 focused tests passing. See `Resolver-Application-Components.md` and its review verdict for the exact tuple, resolved findings and explicit coverage limits. Production Python check/analyze/graph consumers remain unchanged. Native application-root selection and world publication are next; this is not completion of phase three.

## Accepted native application publication checkpoint

Native target/world selection and owned record/field/resource publication are accepted at GARNS c340bfc7f0d11026401b8ac0f0e48559b99a5f5d after dual Code/State GO verdicts. See Resolver-Application-WorldPublication-ReviewVerdict.md. Three distinct import/coverage defects were corrected in one merged remediation; 78 focused tests pass. This remains a preparatory graph entry, with explicit unsupported coverage and no production-consumer switch.

Remaining phase-three deliverables:

1. Finish required native selected-body semantics and graph coverage. A confirmed gap is module-formal projection of a selected component to its applied definition, preserving selected identity for component formals. Runtime expressions/callables, richer type/constraint forms, inherited/shared/canonical component paths and pending construction still require coverage against the existing language contract.
2. Produce the existing check/analyze reports from native results: diagnostics and incomplete obligations, target/selection data, reference usage and coverage, external bindings, relations, read dependencies and renamer inputs/proposals. Do not synthesize successful or empty reports for missing coverage.
3. Switch production validator, analyzer and graph adapter to the native services. No silent Python semantic fallback; retain the old semantic implementation only as a test oracle where appropriate.
4. Verify representative complete programs, errors/pending results, existing graph goldens, live/imported Python views and the actual command-line consumers. Perform the final review and record acceptance before declaring the migration complete. No Taut/compiler, parser/grammar or dependency changes are implied.

The native publication source checkpoint and its evidence are local commits; no phase-three push or release is claimed.
