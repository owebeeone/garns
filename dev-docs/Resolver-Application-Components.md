# Native selected-component construction

Status: constructor checkpoint accepted at the tuple below; no production consumer switch or phase-three completion claimed.

Authority: the operator authorized completing native application semantics, switching Python consumers, and end-to-end verification. This work remains in GARNS resolver/model/source scheduler, native publication/bindings where required, synthetic tests and evidence. Taut, grammar, dependency manifests and public graph schema are reference-only.

Observed gap: source symbol resolution currently represents a `create` as a nominal instance declaration without selecting its target. The existing interned InstanceKey/CreationId services are otherwise unused by production resolution. Application consumers need selected target environments and owned identities, not declaration-kind relabeling.

Construction contract:

- Definitions and selected components remain distinct terms. A component retains its selected definition and interned instance key. Alias transparency preserves component identity rather than turning it back into its definition.
- A creation path is the parent creation plus authored create site. Instance identity additionally includes selected definition and immutable semantic bindings. Repeated requests join a canonical creation producer; two authored sites and two parent components stay distinct.
- Member evaluation uses a component-owned immutable environment layer. Its enclosing definition captures remain in the parent layers; lexical lookup must not confuse an unselected nested definition with an existing selected child.
- Target resolution/default binding and specialization are dependencies in the existing source scheduler. No nested synchronous resolver, Python fallback, or independently recursive evaluator is introduced.
- The producer selects and checks a target before interning a completed component. Pending inputs remain pending; speculative checks cannot allocate a new component. Existing selected components may be observed without allocating another.
- Visibility remains checked at each authored reference, separately from producer sharing. Existing hard-versus-dependent evidence rules and resource limits remain authoritative.

The first tests exercise source scheduler creation selection, identity reuse/distinction, selected member bindings, invalid creation targets, cycles, pending inputs, and healthy recovery. Publication and application reports follow only after this construction path passes. Full requirements/inheritance/resources/reporting remain necessary before production switching. Unsupported cases must remain explicit during development.

## Implemented construction checkpoint (acceptance pending)

The source scheduler now has a canonical Creation task keyed by declaration and its lexical immutable environment. The selected component term preserves the existing InstanceKey (selected declaration, definition environment, creation path, surface/owner). Component member environments carry their owning instance without flattening or copying enclosing bindings. The initial checkpoint used scoped ordinary-application permission tokens; remediation 1 replaces them with an explicit effect mode carried by scheduler keys and source memo identities. Signatures, registration, canonical aliases and probes are read-only, and the creation request enforces that boundary before producer lookup. Ordinary source application arguments/defaults retain ordinary permission.

Current coverage is intentionally narrower than the construction contract above: direct authored creation references in canonical alias/probe evaluation return E_SCHEDULER_UNSUPPORTED consistently, including when another query has already selected the creation. Pending creation inputs also return explicit unsupported coverage. Effect-obligation transport through canonical producers is still required to finish these cases. This is a development limitation, not a new language rule or a phase-three acceptance waiver. Bound component arguments already support candidate member observation using existing causal/visibility rules. Direct private access stays hard; dependent accessibility failure can reject a candidate as specified by the existing B1 contract and tests.

This checkpoint does not publish component/world views, check selected bodies or produce application reports. It does not switch production Python consumers. Those remain required follow-on work within phase three, along with the unsupported construction paths above. No partial successful application result is exposed.

Evidence: final eleven construction tests pass (`/tmp/garns-components-final.log`). Five library-entry, eighteen existing graph, six alias, ten scheduler-growth and twelve scheduler-review regressions pass (`/tmp/garns-components-focused3.log`); its ten earlier construction tests also passed before adding the final distinct-parent test. This is sixty-two unique focused tests, not a full matrix. Eight changed/new Rust files pass the disabled-branch conditional-boundary scanner; whitespace check passes. Initial compile/test corrections are retained in the earlier component logs and are not passing evidence.

Review tier: dual Code/State, because the native semantic term/interface and scheduler effect boundary change. Review scope is this preparatory constructor only, with explicit unfinished coverage; neither approval nor tests can substitute for completing application migration. The reviewers must assess scope provenance and correctness of the admitted paths, caller-specific permissions, immutable identity, ordinary effects versus speculative observation, cycle retirement and growth implications.

## Remediation 1: effect provenance and closure

Initial review is NO-GO: Code and State independently found the signature-default effect bypass. Code additionally found selected-component structural admission rejection; State found incomplete lexical capture closedness. See the filed reports and RemPlan-1. All three dispositions form one correction.

The corrected effect mode is part of the source dependency key/memo. Actual creation still has one canonical permitted producer; forbidden modes fail before requesting it. Pure signature and canonical alias producers remain shared. Component defaults retain authored pending-reference metadata until the binder demands them; ordinary default formation is permitted, while guards/canonical evaluation cannot allocate through defaults or constraints. Unused defaults are not evaluated. Public surface admission uses selected component context, including public type formals bound to concrete types. Creation closedness examines missing/dependent lexical formal bindings before interning an instance; an already symbolic forwarded member may remain pending without allocation.

Seventeen construction tests pass on the corrected source. The complete focused run in `/tmp/garns-components-remfinal.log` passes 68 unique tests: 17 construction, 5 library entry, 18 graph, 6 alias, 10 growth and 12 scheduler-review tests (the nested subprocess is not counted twice). Fifteen changed/new Rust files pass the disabled-branch conditional-boundary scanner. The shared scheduler key change requires a fresh replacement review pair under the review-loop skill; original findings remain open until that pair verifies closure. This is still a native construction checkpoint, with publication/application migration and explicit unsupported paths unfinished.

## Remediation 2: transitive capture closure and component surfaces

The fresh remediation-1 pair closed the initial effect/admission cases but retained State P2-2 for supplied captured definitions and raised Code P2-3 for component-receiver Surface projection. Both reports classify the remaining changes as bounded integration, not a new architectural root. See the filed `ReviewCode-1`/`ReviewState-1` reports and RemPlan-2.

The closedness walk now visits interned terms and captured contexts transitively, including packs, aliases, application environments and nested family captures. Identity sets prevent repeated traversal of the same term/context; environments are not flattened or copied. A first-class family's own formal interface remains open by design while its lexical captures must be bound. The walk counts work through the existing frame counter. Component Surface recognition follows the selected definition but retains the component receiver in the projected term, preserving its selected bindings and public-only admission.

The full focused run `/tmp/garns-components-rem2final.log` passes 73 unique tests: 22 constructor, 5 library-entry, 18 graph, 6 alias, 10 existing scheduler-growth and 12 scheduler-review tests. The nested subprocess is counted once. This is not a full resolver matrix or evidence for deep new component ancestry growth. Disabled-branch syntax and source whitespace checks pass. This is the second merged remediation round; the same replacement reviewers must verify the original transitive-capture and Surface counterexamples and prior closures before acceptance. Full phase three remains unfinished.

## Accepted constructor checkpoint

Status: **accepted at workspace `283ab667aa8ae3fcac7871ccaf4032b180a874d8`, GARNS `7ca95a054e947b9a2893cb8d0a53f79376805d7f`, Taut `5b5280ec472e891b34b10029647c6cb0fb90a40a`, after `Resolver-Application-Components-ReviewCode-2.md` and `Resolver-Application-Components-ReviewState-2.md` reported GO. This accepts native selected-component construction only.**

Two merged remediation rounds closed the concrete effect, captured-input and structural projection/admission findings. No review-loop architectural stop was established; zero blocking findings remain for this checkpoint. See the closure tables and `Resolver-Application-Components-ReviewVerdict.md`. These are local source checkpoints, not a push/release claim. Remaining application publication, selected-body semantics, reports, consumer switching, pending/canonical creation support and new deep component-tree growth verification remain required within phase three.
