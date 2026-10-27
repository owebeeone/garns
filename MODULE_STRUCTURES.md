# Candidate module structures with Scope Class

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
  test_module_structures test_module_collector test_module_freezing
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
