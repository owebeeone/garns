# GARNS frontend structure

The supported frontend includes syntax, names/scopes, template instantiation and inherited-module checks. They are distinct stages of one validation path, not independent definitions of the language. The canonical grammar is `garns/grammar.lark`.

See the [composition revision](FRONTEND_REVISION.md) for accepted `create` syntax,
nested definitions, component parameters, aliases, public formals and world bodies.
The legacy instance/assembly spellings have been removed; internal selected-owner terminology remains an implementation detail.

```mermaid
flowchart TD
    Files[Authored files] --> Parser[Syntax parser and positioned CST]
    Parser --> Loader[Import closure and source documents]
    Loader --> Collect[Declarations and lexical scopes]
    Collect --> Link[Import/export linking and specialization registration]
    Link --> Resolve[Resolve selected instances and template bindings]
    Resolve --> Inherit[Substitute inherited bases and resolve members]
    Inherit --> Check[Type, surface, override and collection contract checks]
    Check --> Report[Diagnostics, template applications and dependent obligations]
```

Some operations recur during lookup: inheritance can require resolving a template, and a member constraint can require looking up another declaration. The arrows describe responsibilities, not a claim that each stage runs only once.

## Three different objects

- `Scope` owns a name table, lexical parent and declaration owner. It determines where a name may be found.
- `Symbol` represents an authored declaration and its origin, members, template formals, visibility and modifiers. Two instances can refer to the same declaration without being the same instance.
- `Ref` combines a symbol with its substitution environment, selected instance identity, actual arguments and provenance. Inherited lookup carries this context; it does not resolve a base as an unparameterized global definition.

Diagnostic symbol IDs use source paths/positions. They are not stable migration or wire identities.

A top-level instance can be exported at its declaration:
`export create Module::<Arguments> as selected`. This is equivalent to
`create Module::<Arguments> as selected` followed by `export selected`.
Importing or re-exporting that name preserves its selected instance identity and
template bindings; it does not instantiate the module again or expose private members.
The export modifier applies to the file boundary, not to nested module members.

## Template application

`templates.apply` resolves an applied declaration, checks required/defaulted
argument count, argument kinds and declared constraints, and binds actuals to
formal identities. The shared `template_core` owns scheduling, kind admission,
pattern matching, ordering and tree substitution across both frontend adapters.
`values.evaluator` owns compile-time value operations; `substitution_context`
owns candidate permission, effect rollback and body barriers. `conditions.py`
owns explicit mode dispatch and local/family guard roles; `expression_probe.py`
owns noncomputing operand validation. `concepts.py` and `creation_conditions.py`
supply representation-specific lookup, applied-definition and callable-signature
descriptions. Concepts use ordinary template selection, with family admission
before local eligibility filtering and existing pattern ordering afterwards. `specialization.py` and the
standalone candidate selector adapt representation-specific lookup and reporting
to those shared algorithms. Formal-aware formation also supplies contextual
element types to empty-list specialization patterns.

The declaration inventory, uniform full/partial headers, value and alias rules,
visitor accessors and explicit entry-point limits are described in
[template values](TEMPLATES.md). Selection evidence identifies the chosen
definition; a matching binding does not certify arbitrary runtime body semantics.

A generic definition may legitimately mention a member whose concrete module argument is not supplied yet. The frontend records a dependent obligation rather than inventing a member. Instantiation with a concrete argument must resolve the relevant obligation or emit a diagnostic. `passed` and `complete` are separate report fields: no diagnostics does not prove that all generic obligations have been discharged.

## Inherited template modules

The checked-in example imports `Base::<T>`, defines `Child<U> inherits Base::<list::<U>>`, then `Grand<V> inherits Child::<V>`. Instantiating `Grand::<Text>` and `Grand::<Integer>` gives inherited `Item` types `list::<Text>` and `list::<Integer>` respectively. An integration test inspects both resolved results, not just acceptance.

[Named inheritance](dev-docs/NamedInheritancePaths.md) exposes bound bases through
ordinary aliases. `inheritance.py` validates name collisions and requires names
for storage-contributing bases at concrete instantiation. Names do not allocate a
second component; same-bound diamonds retain one origin. Naming inventory walks
explicit base edges rather than merging their member tables.

`Resolver.bases` resolves base expressions using the derived reference's actual environment. Member lookup traverses those bound bases while preserving selected instance context and declaration provenance. Inherited members retain visibility rules; a private implementation can remain usable by its defining base without becoming directly accessible in a child. Protected members are available only through the admitted inheritance/access rules.

Inheritance validation rejects cycles, unresolved/non-module bases, missing arguments and ambiguous inherited members. Replacing an inherited member needs the explicit allowed override contract; final or non-replaceable members cannot be silently replaced. Template-module arguments, surfaces, forwarding and selected resource identities remain distinct from copying or allocating runtime data.

## Relationship ownership and aliases

Inverse navigation follows the caller's visible component selections, including
imports, aliases, component contracts, owned children and inherited modules. It
does not search every component previously checked by the resolver. A child
resource contributes an inverse only when its relationship endpoint matches the
exact selected parent resource. Re-export aliases are deduplicated; two distinct
matching relationships produce `E_INVERSE_AMBIGUOUS`. Reading an inverse records
the selected child resource as a dependency. Discovery does not depend on the
order in which children or queries are declared.

Use `component` template parameters when two paths must preserve the same selected
module. The earlier joined-query alias reproduction used the removed instance
syntax and `module` parameters. Under current composition rules, `module`
parameters project a selected component to its definition; they do not promise
selected identity. The equivalent example using component parameters already
passes the current frontend. Regression tests cover the joined query, direct and
forwarded scalar aliases, rejection of a different component's nominal type,
and rejection of a different nominal intent within the same component. No type
erasure or relaxation of module/component distinctions is needed.

See `tests/test_relationship_instances.py` for synthetic regressions, including
two creations of the same template, inherited and optional relationships,
generic consumers, visibility boundaries and cross-instance rejection.

## Source ownership

| Component | Responsibility |
| --- | --- |
| `parser.py`, `grammar.lark` | Syntax, unambiguous CST, tokens and source locations |
| `frontend/loader.py` | Import closure, parser invocation and content-addressed CST cache |
| `frontend/model.py` | Scopes, symbols, references and diagnostics |
| `frontend/resolver.py` | Collection, imports/exports, lookup, visibility, bound bases and report |
| `frontend/composition.py` | Selected owner registry, applied-definition projection, lexical owner capture, shared members, aliases and world dependency boundaries |
| `frontend/templates.py`, `frontend/creation_binding.py` | Representation adapters for argument binding, defaults, substitution and kinds |
| `frontend/template_core.py` | Shared formal/call scheduling, kind admission, deduction, ordering and syntax identity |
| `frontend/conditions.py`, `frontend/expression_probe.py`, `values/evaluator.py` | Guard roles and mode dispatch, noncomputing validity, and the sole constant evaluator |
| `frontend/concepts.py`, `frontend/creation_conditions.py` | Concept/guard lookup and static signature adapters for both representations |
| `frontend/substitution_context.py` | Causal rejection permission, selected-body barriers, effect journals and expansion bounds |
| `frontend/specialization.py` | Owner-scoped families, pattern selection and ambiguity |
| `frontend/semantics.py` | Expressions, declarations, inheritance and override contracts |
| `frontend/associations.py` | Scoped inverse discovery, exact relationship endpoints, alias deduplication and inverse read dependencies |
| `frontend/analysis.py`, `frontend/references.py` | Default consumer selection, selected component inventory, executable usage graph and grouped coverage diagnostics |
| `backends/` | Separate, pure version/configuration capability admission for PostgreSQL, MongoDB and SQLite; frontend wiring and physical lowering remain deferred |
| Other frontend modules | Supporting static collection, relation, representation and protocol checks called by those stages |
| `validator.py` | Supported check command and report/exit semantics |

These semantic modules are interconnected. Removing collection/type support from the promoted resolver would change the checks it performs; they are included as static frontend support, not runtime/database implementations.

## Run and inspect

From the implementation repository root:

```sh
python -m garns check tests/frontend_fixtures --json --require-complete
python -m garns parse tests/frontend_fixtures --dump-tree
python -m unittest discover -s tests -v
```

Library callers can load documents with `garns.frontend.load`, construct `garns.frontend.Resolver(documents)`, call `run()` and inspect the report plus selected references. No archived parser or filesystem layout is required. See [promotion evidence and limits](FRONTEND_PROMOTION.md).
