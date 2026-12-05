# Concepts integration baseline

29 October 2026. Step-zero baseline note under the accepted concepts
implementation plan. Documentation only; no concepts code is introduced here.

## Accepted starting state

Observed workspace revision: `306bd71fbcd8893df6ed2437c47a00a1d54f9d7a`.
Observed GARNS member revision: `bf9ed9e38095b09e8f1bfe5212999525c95f14ae`.
Both were on main, clean and synchronized with their tracked remotes before
writing this note. This records a historical starting tuple, not a moving HEAD.

| Contract | Accepted revision / evidence |
|---|---|
| Values/templates/aliases and visitor integration | `0e2bdeb1b82407ecfbbed12c66fd544855777e46`; ExpressionValues-Acceptance-Verdict.md; all three implementation gates accepted |
| Target naming frontend attachments | `1bce298083425992356af06d6d47d9bb5ba8ff25`; TargetNaming-Verdict.md; frontend binding/explorer only |
| Concepts design | `63c6a593ec402100a7772e65fa6c76c58a41e4a7`; Concepts-Verdict.md; dual GO, no findings |
| Concepts implementation plan | `e63bb1dd3119d4e3d0319d9d313092b6ada4087b`; Concepts-Plan-Verdict.md; dual GO, no findings |

Latest recorded complete unit evidence: 526 tests, zero failures/errors, one skip
at the corrected target-naming checkpoint. Independent orientation check in this
chat: 55 tests passed in target naming, template acceptance, references and the
PostgreSQL probe. These results establish baseline evidence, not concepts support.

## Entry paths and representation boundaries

| Entry | Path / role | Concepts seam |
|---|---|---|
| parse | parser.py and grammar.lark produce positioned CST | Concept declarations, distinct local/family guards, explicit supports/evaluate nodes; preserve existing predicate and host-requirement syntax |
| check | validator.py loads documents then Resolver.run | Collection/linking, argument formation, family admission, candidate eligibility, ordinary diagnostics and pending obligations |
| analyze | frontend.analysis uses the same Resolver and reference observer | Same guard semantics while preserving selected world closure and method receiver-use tracking |
| graph API | resolved_graph.adapter.from_documents/analyze_resolved and direct Ref views | Expose resolved concept/binding/guard information without replacing authored ASTs or allocating an IR |
| standalone candidate API | collect_modules then create_components, CreationBinder and SpecializationSelector | Thin model adapters to the same core, explicit result/error publication and speculative-effect handling |

The standalone API does not load imports or implement general inheritance,
arbitrary runtime bodies or complete resource semantics. Those documented limits
remain explicit. Template/guard tests must distinguish resolution/binding coverage
from runtime/body certification; unsupported promised coverage is an acceptance gap.

## Shared-owner integration matrix

| Behavior | Existing owner | Reference adapter | Candidate adapter / required hook |
|---|---|---|---|
| Collection and formal declarations | Existing collection/model services | Resolver collection and model.py | module_collector.py / module_structures.py; add concept kind and guard slots without per-kind algorithms |
| Arity/defaults/captures | template_core.bind_formals | templates.apply / formal_argument | CreationBinder.bind / resolve_formal_argument |
| Kind/value-type admission | template_core.accepts_kind; values.types.constant_type_identity | templates.matches_kind; constant_values.value_type_identity | CreationBinder.check_kind / constant_parameter_type |
| Value AST traversal | values.evaluator.evaluate | constant_values.resolve_constant | CreationBinder.resolve_constant; extend this one traversal with Boolean/mode support |
| Pattern deduction/substitution | template_core.match_pattern / substitute_tree | specialization.unify / pattern_arguments | SpecializationSelector.match and formal-aware replay |
| Eligibility ordering | template_core.most_specific | specialization.select | SpecializationSelector.select; call one shared eligibility integration before existing ordering |
| Failure permissions | substitution_context.SubstitutionContext | Resolver's substitution frames and candidate tokens | creation_probe integration; preserve selected-body barriers and causal evidence |
| Cycle/budget handling | substitution_context.ExpansionGuard | Existing alias/application adapters | Existing candidate expansion contexts; reuse for concepts |
| Speculative effects | SubstitutionContext effect journal plus representation publication adapters | Candidate reference/report journals | Probe references, rejections and completed-definition publication; no false/pending success caches |
| Applied identity | Existing Ref identity / candidate DefinitionKey and binding keys | Preserve environment and selected owner | Preserve declaration/body/actual identities; never merge component allocations |
| Graph publication | resolved_graph.api and adapter declaration/expression views | Direct values, arguments, bindings, alias_target and AST references | Candidate result maps remain its adapter surface; no copied IR |

Target attachments now use these shared binding/alias/specialization services.
Keep target_scope/target_name behavior as a compatibility consumer, not a new
backend concern to implement during concepts. They expose module views, owner
paths and clause origins. Prefix/postfix/schema interpretation and physical
collision handling remain the backend's deferred responsibility.

## Declaration inventory and first increment

The accepted template inventory covers module, world, build, deployment, type,
intent, record, trait, value, recipe read/mutate, profile and general alias.
Add concepts to that same inventory and its coverage tests. Functions, predicates
and field-use declarations do not gain template parameter clauses implicitly.

BooleanValue and concepts syntax/evaluation/guards are not implemented at this
baseline. First code increment, when authorized: BooleanValue and shared Boolean
literal/comparison/logical evaluation, with typed admission/default/list tests.
Then add concept/guard/mode syntax and the remaining accepted plan stages/gates.
Keep supports operands unevaluated until the resolver probe handles them.

Carry forward every minimum test in the accepted plan; additional relevant tests
are permitted. This baseline note resolves the prior dependency question without
reopening language decisions or accepting future implementation changes.
