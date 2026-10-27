# Scope Class versus direct YIDL Dataclass

Start with [the comparison](COMPARISON.md). Both implementations now use the
**permanent runtime freeze** in the experimental YIDL Dataclass implementation.
The earlier detached-snapshot experiment has been replaced.

- `example.py`: three classes using one configurable Scope Class decorator.
- `direct_dataclass.py`: the same synthetic classes using YIDL Dataclass directly.
- `scope_class.py`: a facade over `garns/frontend/scope_class.py`, the same
  ordinary-Python decorator used by the migrated module structures.
- `test_example.py`: matched behaviour checks for both implementations.

## Common behaviour

A declaration holds definitions; a bound scope carries arguments and enclosing
bindings; a component carries a fresh creation identity. `nested_example()` makes
B → C → A, with enclosing declaration and binding links, and a reference from A
back to B. Creation is explicit in the example, not performed by a resolver.

Freezing the root cascades through all nine connected objects. Dataclass owns the
mutable/freezing/frozen transition, cycle handling and field write protection.
Scope Class adds declaration invariants, identity selection, equality and hashing
only after freezing. Both implementations use the same named factories, field
validators, constants and freeze policies to keep the comparison focused.

`BoundScope.declaration` and `Component.bound` have actual freezable YIDL types, so
Dataclass infers their child hooks from metadata. Dictionaries and optional links
use explicit policies. The dict policy copies into a read-only mapping so a
retained mutable dict cannot change the frozen object's contents.

Revision is an explicit `revised()` operation. It creates a mutable new version
with predecessor provenance and a fresh member dictionary. Existing child
objects remain shared and frozen. This is not automatic tracking of every edit,
recursive graph cloning or rebinding children to a new lexical owner.

## Boundaries and remaining work

This remains a synthetic comparison; the candidate module collector now uses the
same decorator. The promoted resolver, grammar, CLI and conformance records are
not migrated. No standalone Scope Class repository
or distributable package has been created. Lifecycle is unchanged.

The candidate and example use the pinned optional Dataclass dependency described
in `MODULE_STRUCTURES.md`; the promoted CLI retains its existing dependencies.
The frozen-phase check uses a private
Dataclass state flag. A supported package should agree a public phase-inspection
API rather than publish that coupling as stable.

Declaration keys use qualified name plus revision for illustration. Production
GARNS keys still need package/compilation ownership and distinctions between
specialisation alternatives. Canonical argument/capture keys are supplied manually;
there is no specialisation solver, automatic ownership expansion, interning,
duplicate-name insertion API or complete-world certification here. Frozen scope
hashes select identity fields and exclude contents/provenance; they are Python
process-local hashes, not persistent content fingerprints.

Freezing is optimistic. Failed validation leaves the current object mutable;
failures during a cascade can leave completed children frozen. There is no rollback,
thaw, concurrency guarantee or change to that agreed Dataclass contract.

## Running

Use CPython 3.12–3.14 with the experimental `yidl_dataclass` source plus its existing
YIDL and Astichi SDK dependencies available:

```sh
PYTHONPATH=. python -m unittest discover -s examples/scope-class-prototype -v
PYTHONPATH=. python examples/scope-class-prototype/example.py
```

Run these from the GARNS member root, after the optional setup described in
`MODULE_STRUCTURES.md`. Eleven test methods exercise both models where applicable, including retained aliases,
transitive captures, reference cycles, fresh identities, immutable keys, constant
fields, named factories, revision provenance and validation failures. A source
comparison checks that all three models emit identical field machinery through
both approaches on each tested Python version.
