# Context method reference transport — evidence and bounded proposal

Status: completed identity investigation and bounded decision, 2026-11-03. No contextual-reference schema, generated records, runtime overlay or public API changes are implemented or authorized by this document. The accepted component v2 design and its in-flight implementation remain separate. Numeric/null transport is another separate design. Taut/compiler, dependencies and grammar remain reference-only.

## Reproduction and actual public behavior

Use this entirely synthetic source:

```garns
world App {
    signature Hooks {function allowed(x:Integer):Boolean}
    requires context first:Hooks
    requires context second:Hooks
    predicate p()=first.allowed(1) and second.allowed(2)
}
create App as app
build mainBuild {world app}
```

The supplied concern was that the old public graph's two `CallExpression.callee.identity` values differ through `Ref.role_owner`. **The actual reference graph does not establish that claim.** Running `adapter.from_documents` on the source above, with `make_parser`, `parse_text` and `tree_document`, yields these asserted observations:

| Observation | Actual reference result |
| --- | --- |
| Number of CallExpression nodes in p.body | 2 |
| Public call.callee names/kinds | allowed / method for both |
| Underlying callee Symbol object | Same object |
| Captured callee environment and instance | Equal |
| Public callee identities | Equal |
| Public callee Ref.role_owner | None for both |
| Public callee.bindings | Empty tuples for both |
| Public callee.parameters | One declaration (x, kind local) for each; parameter identities equal |
| Raw receiver child syntax | first in the first call; second in the second call |
| Report reference inventory method refs | Two distinct Ref identities with role_owner names first and second |

Receiver spelling remains in the raw children: each complete path call has children `name`, member `postfix_part`, and call `postfix_part`. The first child's token identifies first/second. For this fixture the old graph does not expose those raw receiver names as specialized NameExpression references. That absence is not a license for a new importer to infer a receiver from token text.

A minimal assertion script is:

```python
from pathlib import Path
from garns.parser import make_parser, parse_text, tree_document
from garns.resolved_graph.adapter import from_documents
from garns.resolved_graph.api import CallExpression

# source is the synthetic source above; no temporary file needs to be written.
path = Path('/tmp/garns-context-reference-transport.garns')
document = tree_document(parse_text(source, make_parser()), source, str(path))
graph = from_documents({path: document}, path)

def walk(expression):
    yield expression
    for child in expression.children:
        yield from walk(child)

calls = [node for node in walk(graph.world('App').find(('p',)).body)
         if isinstance(node, CallExpression)]
callees = [call.callee for call in calls]
assert len(calls) == 2
assert callees[0]._ref.symbol is callees[1]._ref.symbol
assert callees[0]._ref.env == callees[1]._ref.env
assert callees[0]._ref.instance == callees[1]._ref.instance
assert callees[0].identity == callees[1].identity
assert [callee._ref.role_owner for callee in callees] == [None, None]
assert [callee.bindings for callee in callees] == [(), ()]
parameters = [callee.parameters for callee in callees]
assert [[(p.name, p.kind) for p in group] for group in parameters] == [
    [('x', 'local')], [('x', 'local')]]
assert parameters[0][0].identity == parameters[1][0].identity
assert [call.children[0].syntax['children'][0]['text'] for call in calls] == [
    'first', 'second']
contextual = [ref for ref, targets in graph._resolver.references.inventory.values()
              if ref.symbol.kind == 'method' and ref.symbol.name == 'allowed'
              and ref.role_owner is not None]
assert {ref.role_owner.symbol.name for ref in contextual} == {'first', 'second'}
assert len({ref.identity() for ref in contextual}) == 2
```

This was executed successfully using `/tmp/garns-graph-bindings-venv/bin/python` and the current source reference adapter. Private `_ref` and `_resolver` inspection is deliberate diagnostic evidence here, not a proposed public API dependency or a native fallback.

## Why the two observations differ

`garns/resolved_graph/adapter.py` implements `_Declaration.identity` as `_ref.identity()`. `garns/frontend/model.py::Ref.identity` does include role_owner when it is present. That generic identity capability alone does not mean every semantic method Ref carries a role owner.

`garns/frontend/resolver.py::member` calls `References.receiver(result, ref)` for a method selected through a host/context receiver. `garns/frontend/references.py::References.receiver` explicitly keeps the receiver outside semantic Ref identity/type compatibility, in a side table keyed by that reference. `References.called` constructs a separate contextual requirement Ref with role_owner=slot, and `context_methods` inventories methods per required context slot. These report/usage references correctly distinguish the two requirements even though both public callees denote the same underlying method declaration.

The raw callable parameter views are declarations of that shared method, not new parameters owned by each context slot. Their identity sharing is observed above and should not be changed accidentally by a receiver-overlay implementation.

A separate reference-adapter limitation was observed while inspecting this fixture: the signature method's implementation_kind getter reports garns, and reading its body raises NotImplementedError because the signature has no body. That is not evidence for a receiver schema field, and repairing it is outside this document-only task. The native signature/body policy is governed by its separately authorized callable work.

## Confirmed transport need and scope distinction

A complete portable observation of the checked context usage graph must be able to distinguish the requirement through first from the requirement through second while retaining their shared method definition and parameters. Collapsing report/usage contextual identity to only `(method, bindings, created instance)` loses that distinction. A context-slot link cannot be reconstructed reliably from receiver tokens after import: lexical aliases, captured bindings and nested receiver paths may select a different actual slot than spelling suggests.

This is a demonstrated **contextual reference/report identity** requirement. Returning distinct public callee identities would be an additional public API decision; it cannot honestly be described as restoring the observed old Call.callee behavior for this fixture. The accepted component v2 ownership/membership fields also do not substitute for the missing relationship: the signature owns the method, while the required context slot selects a role through which it is invoked. Reparenting the method to the slot or making a fake created component changes the wrong relationship.

## Bounded proposal considered and decision

A two-reference contextual facade (actual method plus actual context slot) was considered as a way to expose report/usage identity independently of the actual method definition. Such an overlay would share the actual method's bindings, parameters and body; it would not be a new component, declaration owner or template environment. Returning it directly from CallExpression.callee would intentionally change the equal public callee identities observed above. An additive context-reference API would also be a new public capability, not restoration of existing callee behavior.

The parent decision for the current task is therefore **preserve the canonical public callee and do not introduce a contextual-reference schema overlay**. Existing report/usage facts may continue to distinguish actual required context slots through their own already authorized reference model. Where native expression children expose a checked receiver declaration, they should preserve that direct slot link without changing the underlying method declaration identity. Import must never recover such a link by resolving token spelling.

No role-owner schema field, new node tag, owner reassignment, fake component or fake binding is authorized by this investigation. The accepted component v2 schema work and separately reviewed literal transport work can continue without making this optional contextual facade a prerequisite. Any future public context-reference API requires its own demonstrated consumer requirement and scope decision.

## Acceptance consequences

The current public parity assertions are the successful repro above: two calls, one canonical method declaration identity, shared actual parameter identity, unchanged actual template bindings, and distinct raw receiver syntax. Source and imported native graph consumers must preserve those relationships. Native report/reference tests separately require two slot-specific usage identities; public graph callee equality must not be used to collapse those report facts.

If native receiver name links are published, test that first/second name occurrences select the already checked slot declarations and preserve their identity before/after import. That is a direct semantic link, not a new owner of the method. Reference/import validation checks declared categories and explicit links; it does not re-run signature compatibility or infer a context slot from tokens. The current host declaration kind alone does not distinguish every requires-context slot from every other host requirement, so a stronger proof must not be claimed without separate explicit metadata.

The observed signature-method implementation_kind/body getter limitation remains a separate reference-adapter finding; it does not justify this schema extension. No source fix is made here, and no full native coverage claim follows from these bounded public-identity assertions.
