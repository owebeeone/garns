# Value/template implementation integration map

Implementation checkpoint, 29 October 2026. See the accepted design and its plan.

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

Inventory: module/world/build/deployment, intent, record, trait, value, recipe and
profile already admit parameter clauses. Plain type aliases need them added;
general aliases need declaration-first parameters and RHS application support.
All these template families need the same full/partial selection rules and
preservation tests. No scope/migrator changes are part of this implementation.

## Required shared-service ownership

The operator requires shared binding, evaluation/canonical identity, substitution
contexts/error classification/candidate isolation, alias expansion/recursion/
provenance, and applied-definition identity/reuse in addition to shared selection.
The two existing frontend paths are adapters/consumers of these services, not
permission to maintain parallel algorithms. Record actual owning modules and
call sites as integration proceeds. Distinct creation identities remain distinct.
