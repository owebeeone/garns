# Candidate module structures with Scope Class

> **Historical prototype.** The paths and commands below refer to the retired Python implementation at GARNS revision `962f6b7107088f2a5409b58935e17792b15949cb`. For current usage see [component creation](MODULE_INSTANTIATION_REFERENCE.md) and the [user guide](docs/guide/README.md).

The standalone declaration collector now builds Scope Class-backed module
structures. This is not a replacement of the promoted resolver, specialization
solver or runtime expansion pipeline.

## Read the implementation

- `garns/frontend/module_structures.py`: declarations, lexical scopes, bindings,
  bound definitions, selected components and immutable value records.
- `garns/frontend/scope_class.py`: ordinary Python identity/invariant policies
  over YIDL Dataclass's construction and permanent-freeze implementation.
- `garns/frontend/module_policies.py`: named factories, enum normalization and
  field-specific freezing policies.
- `garns/frontend/module_collector.py`: declaration collection and final sealing.
- `garns/frontend/instantiation_context.py`: candidate occurrence inventory,
  structured creation paths, explicit uses/required attachments and diagnostics.
- `garns/frontend/creation_binding.py`: canonical arguments, lexical binding,
  argument kinds and dependent member resolution.
- `garns/frontend/creation_selection.py`: source pattern deduction, candidate
  substitution and partial ordering.
- `garns/frontend/creation_probe.py`: isolated speculative reference effects.
- `garns/frontend/creation_arguments.py`: canonical argument values and typed
  hard/substitution failures.
- `garns/frontend/module_creation.py`: automatic owned-child expansion,
  provenance, type-use discovery and bounded cycle checks.

## Instantiation accounting foundation

`InstantiationContext.create` accepts an already selected `BoundModule`, allocates
a fresh component and inventories its selected member declarations, including
nested record fields. Nested module definitions remain latent. The context keeps
an ordered occurrence list; structured paths retain creation names, declaration
identity, selected body identity and canonical arguments including captures.
Definition source provenance remains on the declaration, and creation provenance
remains on the component. These are compilation objects, not runtime data or
stable database migration identifiers.

`use` records references, queries, writes, relationships, exports or attachments.
Creating an occurrence does not itself count as using it. The initial policy
reports every occurrence without a recorded use, including public members and
fields, as a warning. Unselected specializations are not inventoried. A normal
reference does not satisfy an explicit `require_binding`; only `attach` does.
Unresolved declared arguments, a missing selected body and unattached required
bindings are errors. A failed creation is not added to the inventory.

`finish` derives diagnostics and permanently freezes the result, its occurrences
and linked component/definition graph. Repeated finishing is a no-op. Statistics
are available only on that finished snapshot. Results containing errors remain
inspectable; this is not permission to lower or deploy them.

`create_components(collection)` now drives this context from collected create
syntax. It selects exact and simple constructor-pattern partial specializations
without changing frozen source-family tables. Pattern subsumption establishes
ordering; ties are errors with competing source origins. Type/module/component
arguments, preceding-formal defaults, enclosing captures and aliases resolve
lexically. Component-to-module projection preserves applied arguments; creating
from that definition still produces fresh component identity.

Every owned creation is expanded, including unused children. Source declarations
remain latent until created. Equivalent active bound definitions in the owned
expansion chain report a cycle; argument-changing expansion has explicit depth
and component limits, reported as limits rather than proof of a cycle. A selected
specialization can terminate otherwise recursive expansion. Finite references
between already grounded components are allowed. Circular argument dependencies
that prevent establishing component identities produce an error.

Qualified type references through created components preserve ownership and check
visibility. Resolved field types are stored by occurrence identity. Type uses and
exported creates populate usage records automatically. Creation origins connect
the enclosing creation, selected definition and binding origins; references and
forwarded parameter arguments also retain their contributing origins. The
inventory itself contains no database objects, storage handles or runtime state.

### Candidate substitution (bounded SFINAE)

Source partial specializations can deduce type/module/component formals from
ordinary pattern positions, then substitute dependent member paths in non-deduced
positions. For example, a header `Choose[X, X.Item]` deduces `X` from the first
argument and checks `X.Item` against the second. Missing or inaccessible members,
access through a value without member scope and wrong member categories reject
that candidate. The same failures outside immediate candidate substitution remain
hard errors. Public parameters are directly accessible through components and
bound definitions, including primary parameters retained by a selected partial
specialization; no body alias is needed.

Each attempt owns a transient probe. Its references and binding-provenance
accumulation are discarded on rejection, ambiguity or loss in partial ordering.
Only the winner publishes reference effects. A probe may read already created
components and build temporary binding records, but never allocate components,
seal the live graph or modify frozen definitions. No rollback framework or YIDL
Lifecycle change is needed for this boundary. A candidate requesting a named
component that has not yet been created reports an explicit unsupported error.

Non-dependent name errors, unsupported implementation features and failures
inside separately resolved alias definitions remain hard errors. Once a body is
selected, errors inside that body do not trigger fallback. This is a GARNS member-
substitution subset, not C++ function overload resolution, general expression
SFINAE, member-template application or constraint satisfaction.

The frozen result retains `candidate_rejections`: request/candidate origins,
pattern mismatch versus undeduced parameters versus substitution failure, the
specific substitution category, failure reason and related origins. Rejections
are explanatory evidence, not global error diagnostics when a fallback succeeds.
If no candidate is viable and the primary has no body, a hard error links the
rejected candidates. `result.format_diagnostics()` renders a human report with
candidate signatures, locations, reasons and creation/binding provenance.
Passing `DiagnosticFormat.JSONL` produces the same shared
`garns.diagnostic.v1` records as the compiler CLI. Each machine record owns its
complete provenance graph, including shared causes, so it can be read independently.
Failed selections also retain the supplied binding origins even when no component
could be allocated. This remains an API for the standalone candidate pass; the
new CLI reporting option does not change which resolver `check` runs.

## Explicit candidate-pass gaps

- The API accepts collected create declarations, not a promoted CLI entry point.
  Imported documents are rejected; no application migration or backend runs are
  claimed. The existing resolver is unchanged.
- Qualified creation/specialization targets, qualified generic applications,
  inheritance, general structural constraints, most parameter kinds and complex
  type expressions remain unsupported. Encountered forms report errors. Module
  family compatibility currently checks exact parameter-kind sequences; broader
  compatibility needs the structural contract solver.
- Expression-scoped reference discovery, query/write binding and policy
  attachment/signature checking remain open. Expression paths/calls and unsupported
  declaration semantics report explicit unsupported diagnostics. An ordinary call
  never implicitly satisfies a lifecycle requirement. Attachment recording remains
  an explicit context API; there is no new language syntax here.
- Uses currently mean recorded type/declaration references and exports, not
  proven semantic reachability. Unused warnings intentionally remain broad,
  including fields/public members. Diagnostics can accompany a partially expanded
  frozen result; error-free supported cases are not a general language-conformance
  certificate.
- Bound definitions are not interned during expansion: freezing component-valued
  arguments early would seal an unfinished graph. A completed-cache integration
  must preserve fresh component identities and freeze only at the result boundary.

All post-initialization hooks have been removed from the candidate structures.
Named factories build the module's parameter/member scopes. An initialization-only
provider attaches a member scope's owner without adding a public model field.
Enum fields reject raw strings through the field pipeline. Bound environments
validate their formal-ID keys and snapshot the supplied mapping at construction.

After collecting every document, `collect_modules` freezes file scopes and all
module bodies, including separately staged specializations. Names remain available
for forward lookup. Owned lists become tuples; mappings and syntax trees become
read-only copies. Retained mutable input containers cannot alter those frozen
definitions. Collection results/diagnostics remain collector bookkeeping, not
frozen language declarations.

Symbols retain object equality. Their frozen hash selects immutable declaration
identity; it does not imply definition interning. Scope identities are fresh,
bound-module keys retain arguments/captures, and every component creation retains
its fresh identity. The definition cache freezes completed bound records before
insertion; it still does not certify generic closure, select specializations or
prove finite creation. A binder must supply those semantic checks.

Explicit freeze policies handle compiler forward annotations and graph edges;
automatic YIDL inference applies only to resolved freezable types. Caller-supplied
binder strategies such as `PartialSelector` remain external references, rather
than having their arbitrary internal state frozen. Source family tables can be
populated before sealing. The future binder must keep canonical, environment-
dependent selection indexes outside the sealed declaration graph.

## Optional runtime and checks

The candidate model requires CPython 3.12–3.14 and the pinned experimental YIDL
Dataclass commit in `requirements-module-model.txt`. The promoted parser and
resolver continue to use `requirements.txt`; they do not import this candidate.

```sh
python3.14 -m venv .venv-module-model
.venv-module-model/bin/python -m pip install -r requirements-module-model.txt
PYTHONPATH=.:tests .venv-module-model/bin/python -m unittest \
  test_module_structures test_module_collector test_module_freezing \
  test_instantiation_context test_module_creation test_creation_sfinae
```

The pin points to the pushed Dataclass implementation, not a claimed PyPI release.
The candidate was also exercised against a freshly built Dataclass wheel with the
existing SDK runtime. No dependency source was copied into GARNS and no SDK
changes were required for this migration.

## Remaining boundaries

- Scope Class currently reads Dataclass's private phase flag. The immutable
  dependency pin bounds this prototype seam; a public phase-inspection API is
  needed before publishing Scope Class as an independent supported package.
- Freezing is optimistic and irreversible. Failures can leave completed children
  frozen; there is no rollback, thaw or concurrency guarantee.
- No binder, full creation pass, backend lowering or new language conformance
  evidence is promoted here. Historical GYLD evidence pins predate these candidate
  source changes and must be reassessed before claiming updated conformance.
- The earlier direct-versus-Scope-Class example remains in
  `examples/scope-class-prototype` for a small side-by-side presentation.
