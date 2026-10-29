# Composition syntax and visibility revision

This revision implements the accepted creation, sharing, nested definition and
visibility changes from the GYLD specification. Changes are confined to the GARNS
grammar, frontend, synthetic tests, inventory reader and implementation notes.
GYLD and Lark remain reference-only dependencies. The subsequent public-corpus migration
includes all thirteen application directories, shared inventory tooling and current
conformance documentation. Runtime backends and physical configuration remain out of scope.

## Implemented forms and checks

| Accepted rule | Implementation and regression coverage |
| --- | --- |
| RULE-MOD-003 and RULE-MOD-004 | `create Definition::<arguments> as name`, `export create`, nested module definitions, lexical type capture and captured outer resource owners. Two parents with two owned children each produce four distinct children. A nested definition alone creates no population. |
| RULE-PAR and ownership rules | `component` formals require a selected provider; `module` formals project a supplied component to its applied definition. Projection retains bound arguments, captured outer owners and explicitly supplied components. Recreating that definition supplies fresh owned children. |
| Public parameters | `public` formals expose their bound arguments. Unmarked formals remain internal. Private members cannot satisfy a public component contract. |
| Inheritance and aliases | Direct `shared inherit selected [as name]` contributes accessible unqualified members with their original identities. Identical bound origins deduplicate. Distinct origins remain ambiguous on use. `alias L.Items as Items` explicitly chooses the local binding while qualified paths remain available. Shared members cannot be overridden. |
| Callable declarations | Signature members accept `function f(value: T): U throws E`; pure host requirements accept a colon result annotation. Component contract matching checks callable arguments, results and declared exceptions. |
| World boundaries | Worlds have parameterized composition bodies, module inheritance and specialization. Only builds and deployments consume worlds. Creation, type references, aliases and qualified expressions are checked against this boundary. Multiple named world selections remain distinct; build and deployment can reference the same selected world. |
| Concrete identity checks | Checked `identity::<Resource>` targets need selected owners during world closure. Existing supplied components are rechecked in that context; prior generic acceptance cannot conceal a missing selected owner. |

The complete synthetic example is
[`tests/composition_fixtures/application.garns`](tests/composition_fixtures/application.garns),
with reusable declarations in
[`model.garns`](tests/composition_fixtures/model.garns). It selects PostgreSQL and
MongoDB specializations through settings modules, creates two owned address books
per world, shares one with a reporting component, and gives a build and deployment
the same named world selections.

From this repository root, with the pinned dependencies available:

```sh
python -m garns check tests/composition_fixtures/application.garns --json
python -m unittest discover -s tests -p test_composition_revision.py -v
```

The example passes the supported check command. Its report retains seven obligations
from reusable generic definitions, so `complete` is false. Successful selected
root checking does not erase those per-definition report entries. This is not a
claim of complete-world or backend conformance.

## Strict syntax migration (27 October 2026)

The compatibility forms `instance`, `assembly`, signature `method ... returns`,
pure-host `returns`, `shared inherit Definition ... using selected` and selector-only
world bodies are removed from the canonical grammar. Operation `returns` sections
and unrelated `using` forms remain. Tests in `test_syntax_migration.py` reject the
superseded forms and preserve the operation result construct.

All thirteen public applications are migrated to `create`, selected-component
parameters, explicit public formals, direct shared inheritance and selected worlds.
Source-backed profiles stay separate; synthetic teaching models are removed from
application coverage. The corpus index records current checks and explicit gaps.
These results supersede the earlier unchanged-Kobo visibility failure.

Mutation target admission now follows aliases before and after collection type
resolution. Direct and chained aliases of sources and views reject mutation with
`E_COLLECTION_READ_ONLY`; this is bounded frontend evidence, not runtime enforcement.

Inventory accounting validates modeled field-provider file/module/create targets.
Missing Open edX provider definitions are explicit gaps rather than fabricated
profiles. This guard checks declaration existence, not codec implementation or
native/stored type compatibility.

## Remaining implementation limits

The frontend rejects recursive owned expansion that repeats an applied definition.
It permits recursion that terminates through specialization. Expansion beyond
12 selected owner levels produces `E_CREATION_LIMIT`; this is a checker resource
limit, not a language prohibition on deeper finite compositions. Growing argument
environments made identity comparison expensive before the former 32-level guard
could run. The lower bound keeps that case diagnostic; a more compact identity
representation and configurable checking budget are follow-up work. The regression
tests include both terminating specialization and growing argument expansion.

Forward acyclic component references work because names are collected before
resolution. Finite mutual component argument binding remains unsupported by the
current resolver. The specification has not selected a prohibition or a staged
binding mechanism; this revision does not make that decision implicitly.

The tests cover the admitted owner-sensitive paths and unresolved specialization
diagnostics. They do not establish all backend/store compatibility rules, a general
termination proof, arbitrary behavioral subtyping, offline reconciliation, or
cross-store snapshot consistency. Physical realization remains runtime work.

## Verification and traceability

The focused suite in [`test_composition_revision.py`](tests/test_composition_revision.py)
contains 39 positive and negative tests. Assertions inspect selected identities and
captured bindings as well as acceptance and rejection. The CLI integration test
checks the two-file example through `python -m garns check`.

The regression command covers every test module except the large public-application
corpus suite:

```sh
PYTHONPATH=.:tests python -m unittest \
  test_composition_revision test_frontend test_bundles test_specialization \
  test_export_instances test_collections test_protocols test_representations \
  test_public_inventory test_parser test_validation_cli -q
```

On 27 October 2026 that command passed all 201 tests. The final selector-world
compatibility tightening also passed the 61-test composition, representation and
inventory subset. Python source syntax and workspace diff whitespace checks passed.

The full public-application discovery run was interrupted during corpus syntax
parsing and is not a completed validation. The refreshed
[GYLD conformance collection](../docs/language/specification/generated/conformance.md)
links these new tests and pins this compiler. Archived ownership evidence remains
unchanged; a separate current replay assessment records the two sharing cases
affected by module-parameter projection. The older hashes do not certify this revision.

The requested review of the two external critiques is saved in
[`composition-gap-review.md`](../docs/language/specification/reviews/composition-gap-review.md).
It distinguishes confirmed gaps, clarifications and deferred runtime requirements,
and identifies which proposed remedies still need a language decision.
