# Resolved GARNS graph API

Status: partial ABC API, real graph adapter and disposable PostgreSQL probe implemented locally. This note records the
explorer/visitor boundary agreed on 28 October 2026. Scope is this design note;
the parser, resolver, backends and external dependencies are unchanged.

## Purpose

The resolved GARNS graph API exposes the existing resolved creation directly.
Consumers start from GARNS source. There is no separate resolved IR model or
mandatory JSON round trip for live access. A proposed versioned text observation of
this same production graph/result API is described in
[ResolvedGraphText-DRAFT.md](ResolvedGraphText-DRAFT.md). JSON v1 is recommended
there, with alternatives and API reconciliation explicitly marked as draft;
the complete format remains draft. The bounded native slice below now implements
graph JSON writing/import for plain records. The
operator-requested serializer/deserializer step is recorded in its section 13:
the reader reconstructs a Rust-owned graph behind this same read-only interface,
preserving shared identities and cycles without rerunning resolution. The
operator-requested [Taut flat-record contract](../native/resolver/src/resolved_graph/resolved_graph.taut.py)
and [projection/validation note](schemas/ResolvedGraphTaut-DRAFT.md) define the
transport records; generated transport types do not replace graph-view bindings.
The selected Taut-based Python record reader/writer can also create synthetic
JSON fixtures without constructing a Python semantic graph. Production graph
import/reconstruction stays in Rust, with the same read-only views in Python.
Backend
golden tests compare GARNS input with the backend's produced output. The planned
resolver acceptance path also observes the production graph directly.

The API preserves original names and case, structured name components,
declaration identity, created-instance identity, template bindings, expression
structure and source locations. It does not infer physical types, flatten
records, inline predicates, simplify expressions or choose SQL names. Those
decisions belong to the backend. Introducing such decisions here would require
every backend to understand additional semantics and could discard information.

## Explorer access

### Native first slice

`native/resolver/src/resolved_graph` now publishes owned read-only plain-record
graphs through `resolve_program`/`resolve_documents`. Field type links are strict
scheduler results; two fields of one builtin type share identity. The graph and
its declaration views survive parser/session destruction. `to_json`/`from_json`
and generated Taut records support the bounded complete-record transport slice.
Python `garns.resolved_graph.records` reads/writes those flat records; it is not
the existing semantic adapter or a new Python graph copy. The native extension
now exposes frozen graph/root/type/field handles for this subset through the
existing Python ABCs. `resolve_sources` resolves live source pairs in Rust;
`from_graph_json` and `read_graph_json` return the same Rust-owned view classes
after import. Library roots use `graph.roots()`; no world is fabricated.
See [binding scope and checks](ResolvedGraph-PythonViews.md).

See [scope, layout and limits](ResolvedGraph-FirstSlice.md). The broader accessor
design below remains the target contract; this slice does not implement it all.

### Target accessor design

Proposed accessors, not current callable Python APIs:

- `graph.world(name)` selects a resolved world.
- `world.resources()` enumerates created resources, including nested components,
  once per created identity. Aliases remain separately discoverable.
- `world.callables()` enumerates callable declarations in their resolved context.
- `world.find(path_components)` looks up a structured logical path.
- `resource.fields()` exposes members of the resource's row record.
- `resource.identity_fields` exposes the declared identity field references when
  that identity form applies; it does not invent a database primary key.
- `resource.constraints()` exposes resource constraints without relocating or
  rewriting constraints attached to types or fields.
- `field.declared_type` points to its resolved declared type. A record-valued
  field remains a record-valued field; physical column flattening is a backend
  decision.
- `type.requires` exposes the expression ASTs of its requires clauses.
- `predicate.parameters` exposes its declared parameters.
- `predicate.body` exposes its body AST with the selected binding context.

A named predicate declaration and a requires expression are distinct: a requires
expression may call a predicate or state a condition directly.

## Expression access

Do not use a generic `expression.target` for unrelated expression roles.

| Expression kind | Proposed accessors | Meaning |
| --- | --- | --- |
| Direct callable invocation | `callee`, `arguments` | Resolved callable reference and ordered argument expressions, preserving argument labels |
| Name reference | `referenced_declaration` | Resolved reference to the declaration used by that occurrence |
| Member access | `receiver`, `member` | Receiver expression and resolved member reference |
| Validation input | `validation_owner` | Declaration whose input the authored `$` denotes |
| Literal | `literal_kind`, `value` | Authored literal kind and exact value |

All expression views expose `syntax_kind`, ordered `children`, `result_type`
when determined by the frontend, and `origin`. Preserve existing operator,
grouping and operand structure; a convenience accessor is not permission to
rewrite the tree. Expression forms not covered by this table require explicit
accessor contracts before implementation, not a generic fallback target.

A resolved reference retains its declaration, selected owner/instance and
template bindings. Declaration identity alone is insufficient when two calls
select the same authored predicate under different bindings.

For a named predicate call, `call.callee.declaration` identifies that predicate,
and its body is accessible through the callee in the callee's binding context.
The call retains its argument ASTs. It is not replaced with an inlined body.
A visitor walks expression children; following a callee into its body is an
explicit operation, so recursive calls do not cause automatic infinite traversal.

## Supplied functions and execution placement

A callee may be a GARNS declaration with a body, a builtin, or a declared
requirement fulfilled by a library/host binding. Expose the declaration and any
resolved provider binding explicitly. A missing GARNS body is not proof of an
unresolved name; an external implementation need not have a GARNS body.

The backend decides whether it has an equivalent database implementation or
must execute a supplied function in the application query runtime. A query plan
may therefore contain database work and application work. The graph API does
not silently move a predicate between them. Planning must preserve dependencies
and query semantics, including filtering relative to ordering, limits and
aggregation. If an equivalent execution plan is unavailable, report that
limitation rather than dropping the call or changing its meaning.

## Current implementation evidence and remaining work

The analysis frontend resolves call heads using its expression/name resolver
and dereferences callable references when checking arguments and return types.
Its references carry a symbol, environment and instance context. It does not
yet publish the proposed expression view with a persistent `callee` accessor.
The API implementation must expose the resolved link, not require backends to
repeat name lookup from text.

Read-only access is the intended consumer contract. Enforcement is a separate
known gap: the analysis resolver still uses mutable records, unlike the frozen
YIDL module structures. This discussion deferred that implementation issue; it
does not establish that the current graph is already immutable.

Definition ordering belongs to the backend. For PostgreSQL, a plugin can emit
tables and their keys before adding foreign keys, allowing mutually referencing
tables without cyclic statement prerequisites. Other definition dependencies
must also be respected, or diagnosed when unsupported.


## Implemented probe and validation

Public ABCs live in `garns/resolved_graph/api.py`; `resolve_garns` and
`from_documents` select the real adapter. Test doubles subclass the same ABCs
without importing the parser. The initial resource smoke fixtures intentionally
omit real type details; they are not a second GARNS implementation.

The real adapter exposes resources, logical fields, declared types, identity
paths, callable bodies, requires expressions, name references and callee links.
Expression access currently reuses the semantic resolver lazily in its selected
binding context and observes results into view-local lookup tables. It preserves
original syntax nodes; it does not rewrite the expression tree. A call suffix in
a postfix expression is visited as a CallExpression, with a callee and arguments.
Structural traversal does not enter that callee's body.

World discovery follows each selected worldÃ¢â‚¬â„¢s owned, inherited and shared component
closure. Shared providers retain their original identity across worlds.

Current explicit limits: resource constraints beyond
identity, and some compound callable bodies are refused. Inherited field discovery
and the full expression/member-access surface need further work. Read-only syntax
is returned to consumers, but the underlying resolver is still mutable.

`garns/backends/postgresql/probe/ddl.py` is deliberately disposable. It consumes the
ABC world plus explicit physical table/column/type/nullability/key mappings. It
emits schemas, tables with primary keys, explicitly mapped indexes, then foreign
keys. Type mapping is an explicit probe input, not proof that a GARNS domain is
faithfully represented. It does not lower expressions, defaults, nested records,
unique clauses, runtime/library calls, migrations or application operations.
These must not be treated as production-admitted functionality.

The primary golden is `tests/data/postgresql_probe/main.garns` paired with
`expected.sql`, exercised by `tests/test_postgresql_probe.py`. Ordinary tests only
compare the expected output; they do not regenerate it. Static smoke tests cover
resource discovery, cyclic foreign keys, explicit indexes and quoting. A real
predicate test checks that a call links to its declaration without inlining.
No live PostgreSQL execution has been performed for this probe.


### Expression probe increment

`garns/backends/postgresql/probe/expressions.py` consumes the expression visitor API.
It admits exact numeric, Boolean and escaped text literals, mapped name references,
validation input, grouping, unary minus/not, addition/subtraction/multiplication,
single comparisons and Boolean and/or. Division, modulo, chained comparisons,
member/index/chained postfix calls and unknown syntax refuse.

Text `length` lowers to `char_length`; other builtin calls refuse. Named GARNS
predicates are expanded by the backend in their resolved parameter context, with
recursion detection. This expansion is a backend choice and does not modify the
graph. External/library calls and named arguments refuse until there is an
explicit execution/SQL mapping. SQL names remain explicit mappings.

An explicit `Check` mapping can attach a supported predicate to a selected column.
`tests/data/postgresql_expressions` pairs actual GARNS source with a full expected
PostgreSQL script including its CHECK constraint. This is a narrow SQL generation
probe, not certified cross-engine semantic equivalence or live execution evidence.
Complete renamer-proposal integration remains outstanding, including explicit
primary-key constraint names; these artifacts are not ready for deployment.
