# Value/template implementation integration map

Accepted implementation, 29 October 2026, at
`0e2bdeb1b82407ecfbbed12c66fd544855777e46`. See the accepted design, plan and
ExpressionValues-Acceptance-Verdict.md for scope, dual review and full-suite proof.

| Supported route | Current ownership | Required integration |
| --- | --- | --- |
| `python -m garns parse` | parser.py and grammar.lark | General argument expression syntax; uniform declaration/specialization syntax |
| `python -m garns check` | validator.py, frontend Resolver.run, templates.py, specialization.py | Constant values in Ref bindings, generic alias application and shared selection adapters |
| `python -m garns analyze` and graph API | analysis.py, same Resolver/check_symbol and references | Same canonical arguments; no copied graph model or backend folding |
| Candidate module creation | module_collector.py, creation_binding.py, creation_selection.py, creation_probe.py | YIDL TemplateArgument value keys, common evaluator, explicit candidate/body contexts |

The analysis path and standalone YIDL candidate path coexist. Binding adapters
must share value evaluation and canonical identity; updating one alone is not
completion. Generic selection currently has module-specific body publication
and must be adapted rather than blindly duplicated for new declaration kinds.

Initial library implementation uses standard frozen dataclasses for closed scalar
payloads and explicit operation methods; it has no new dependency. Existing YIDL
structures remain reference points for binder integration. Numeric and string
semantics stay in `garns/values/`, with AST evaluation a separate service.

Current inventory: module/world/build/deployment, type, intent, record, trait,
value, recipe (read and mutate), profile and general alias all admit parameters
and full/partial specialization headers. `test_template_acceptance` verifies
primary/full/partial selected bodies through both representations and instruments
the shared binding/matching/ordering owners. General aliases have declaration-first
parameters and retain the old simple path spelling. No scope/migrator changes
are part of this implementation. The original inventory motivated Gate 1;
the final accepted inventory is verified by Gate 3.

## Required shared-service ownership

The operator requires shared binding, evaluation/canonical identity, substitution
contexts/error classification/candidate isolation, alias expansion/recursion/
provenance, and applied-definition identity/reuse in addition to shared selection.
The two existing frontend paths are adapters/consumers of these services, not
permission to maintain parallel algorithms. Record actual owning modules and
call sites as integration proceeds. Distinct creation identities remain distinct.

## Gate 1 corrected ownership

| Shared behavior | Owner | Reference consumer | Candidate consumer |
| --- | --- | --- | --- |
| Arity/default scheduling | template_core.bind_formals | templates.apply adapter | CreationBinder.bind adapter |
| Parameter-kind admission | template_core.accepts_kind | templates.matches_kind | CreationBinder.check_kind |
| Pattern traversal/capture consistency | template_core.match_pattern | specialization.unify adapter | SpecializationSelector.match adapter |
| Specificity ordering | template_core.most_specific | specialization.select | SpecializationSelector.select |
| Value-type identity/admission | values.types.constant_type_identity | constant_values.value_type_identity | CreationBinder.constant_parameter_type |
| Constant evaluation/values | values.evaluator.evaluate | constant_values.resolve_constant | CreationBinder.resolve_constant |

Representation adapters resolve nominal declarations, package visibility, captures,
provenance and diagnostic publication. Type compatibility and publication of bodies
remain existing frontend-specific integration, with complete all-kind/context
consolidation still required in later stages. Core tests instrument the shared
scheduling/kind/matching/ordering owners across both entry points and exercise
captured/default values. This checkpoint does not claim all-family completion.

## Accepted Gate 3 integration

| Behavior | Shared owner / adapter boundary | Evidence |
| --- | --- | --- |
| All-family primary/full/partial selection | `template_core.bind_formals`, `match_pattern`, `most_specific`; existing Ref and candidate adapters | `test_template_acceptance`, all twelve kinds and both recipe modes, selected body assertions on both routes |
| Contextual value patterns | Existing `templates.formal_argument` and `CreationBinder.resolve_formal_argument`, both using shared scheduling/evaluator/type identity | Exact normalized strings, ordered lists, empty/nested/grouped lists and full/partial ordering in both declaration orders |
| Substitution permissions and body/alias boundaries | `substitution_context.SubstitutionContext` and `ExpansionGuard` | Accepted Gate 2 counterexamples and generic/SFINAE/reference regression groups |
| Evaluated values and applied arguments in graph API | `Declaration.constant_value`, `arguments`, existing immutable Value implementations | Real selected-world visitor fixture, including NFC and typed nested bindings |
| Alias targets without allocation or AST replacement | `Declaration.alias_target`, ordinary resolver alias machinery | Authored alias enumeration, followed lookup, open alias-template default, preserved requires AST/name references |
| Documentation compatibility | `TEMPLATES.md`, README and frontend structure | Public GARNS snippets parsed and checked together |

The visitor directly views the Ref/Symbol graph and its actual formal symbols;
it does not copy the graph into an IR. New accessors have defaults for existing
parser-free ABC smoke implementations. Standalone candidate creation still
explicitly excludes imports, general inheritance/bodies and structural resource
semantics; supported template selection does not establish those capabilities.

Final proof: both Code and State re-review reports returned GO at the tuple
above, each passed the 208-test focused gate, and the complete default suite
passed 517 tests with zero failures and one skip. All three final-gate local
findings were independently closed; no new architectural root was established.
