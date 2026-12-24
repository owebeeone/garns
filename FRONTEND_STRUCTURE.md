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
`export create Module[Arguments] as selected`. This is equivalent to
`create Module[Arguments] as selected` followed by `export selected`.
Importing or re-exporting that name preserves its selected instance identity and
template bindings; it does not instantiate the module again or expose private members.
The export modifier applies to the file boundary, not to nested module members.

## Template application

The Rust resolver checks argument counts, defaults, kinds and declared
constraints. It binds arguments to the identities of their formal parameters.
A nested declaration can capture a parameter from an enclosing module. When
a nearer declaration introduces the same name, its parameter takes precedence.
Graph import checks the selected provider against the declaring creation.

Family-wide guards are checked before local eligibility and pattern ordering.
A rejected candidate can leave another eligible candidate. Errors in the
selected body remain errors. The compiler also supplies contextual element
types for empty-list specialization patterns.

The declaration inventory, uniform full/partial headers, value and alias rules,
visitor accessors and explicit entry-point limits are described in
[template values](TEMPLATES.md). Selection evidence identifies the chosen
definition; a matching binding does not certify arbitrary runtime body semantics.

A generic definition may legitimately mention a member whose concrete module argument is not supplied yet. The frontend records a dependent obligation rather than inventing a member. Instantiation with a concrete argument must resolve the relevant obligation or emit a diagnostic. `passed` and `complete` are separate report fields: no diagnostics does not prove that all generic obligations have been discharged.

## Inherited template modules

The checked-in example imports `Base[T]`, defines `Child<U> inherits Base[list[U]]`, then `Grand<V> inherits Child[V]`. Instantiating `Grand[Text]` and `Grand[Integer]` gives inherited `Item` types `list[Text]` and `list[Integer]` respectively. An integration test inspects both resolved results, not just acceptance.

[Named inheritance](dev-docs/history/2026-11-03-pre-gyld/NamedInheritancePaths.md) exposes bound bases through
ordinary aliases. The resolver validates name collisions and requires names
for storage-contributing bases at concrete instantiation. Names do not allocate a
second component; same-bound diamonds retain one origin. Naming inventory walks
explicit base edges rather than merging their member tables.

The resolver checks base expressions using the derived reference's actual environment. Member lookup traverses those bound bases while preserving selected instance context and declaration provenance. Inherited members retain visibility rules; a private implementation can remain usable by its defining base without becoming directly accessible in a child. Protected members are available only through the admitted inheritance/access rules.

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

See `tests/test_native_relationship_instances.py` for synthetic regressions, including
two creations of the same template, inherited and optional relationships,
generic consumers, visibility boundaries and cross-instance rejection.

## Source ownership

| Component | Responsibility |
| --- | --- |
| [Grammar](garns/grammar.lark) and [syntax](native/syntax/) | Syntax rules, positioned tokens and concrete syntax trees |
| [Native resolver](native/resolver/) | Library checks, selected application analysis and graph publication and import |
| [Resolution engine](native/engine/) and [values](native/values/) | Template binding, member resolution and constant evaluation |
| [Python bindings](native/parser/) | Native entry points used by the Python package |
| [Python package](garns/) | Files, command-line options, reports, diagnostics and graph views |

## Run and inspect

From the implementation repository root with [GARNS installed](docs/guide/native.md), run

```sh
python -m garns check tests/frontend_fixtures --json --require-complete
python -m garns parse tests/frontend_fixtures --dump-tree
python tools/check_guide.py --native
```

For programmatic checks, read the [versioned report](FRONTEND_REPORT_V2.md)
as shown in [automation](docs/guide/10-automation.md). Use
[`resolve_garns`](docs/guide/08-worlds.md) for an application graph.
The former Python `garns.frontend.Resolver` is retired.
