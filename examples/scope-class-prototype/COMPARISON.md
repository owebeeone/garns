# The same model, two declarative layers

[Direct YIDL Dataclass](direct_dataclass.py) and
[Scope Class](example.py) implement the same declaration, bound-scope and component
example. Both use actual YIDL Dataclass. This comparison is **not** between Python's
standard decorator and YIDL, nor is it a full replacement of the existing compiler
model in `garns/frontend/module_structures.py`.

## Identity policy

With direct YIDL Dataclass the declaration explicitly supplies its key, equality,
hash operation and scope-invariant wrapper:

```python
@dataclass(freezable=True, eq=False, kw_only=True)
class Declaration:
    # Same fields, const markers, factories and validators in both versions.
    ...

    def scope_key(self):
        return ScopeKey(type(self), Role.DECLARATION,
                        (self.qualified_name, self.revision))

    def __eq__(self, other):
        if type(self) is not type(other):
            return NotImplemented
        return self.scope_key() == other.scope_key()

    __hash__ = frozen_hash

Declaration = validated_freeze(Declaration, declaration_valid)
```

Scope Class declares that policy once at the class boundary:

```python
@scopeclass(role=Role.DECLARATION,
            key=("qualified_name", "revision"),
            validate=declaration_valid)
class Declaration:
    # The same field declarations.
    ...
```

The other two classes select their own identity rules through that same decorator:

```python
@scopeclass(role=Role.BOUND,
            key=("declaration_key", "arguments", "captured_key"))
class BoundScope:
    ...

@scopeclass(role=Role.COMPONENT, key=("identity",))
class Component:
    ...
```

## What each layer supplies

| Concern | YIDL Dataclass directly | Scope Class wrapper |
| --- | --- | --- |
| Constants, named factories, hidden constructor inputs | Already provided | Reused unchanged |
| Enum validation and field conversion | Already provided | Reused unchanged |
| Permanent freeze, cycles and repeated calls | Already provided | Reused unchanged |
| Automatic typed-child freeze | Already provided through metadata | Reused unchanged |
| Container representation on freeze | Explicit field policy | The same explicit field policy |
| Identity, equality and frozen-only hashing | Explicit model methods/helpers | Selected by decorator configuration |
| Complete-scope invariants | Explicit validation wrapper | Selected by decorator configuration |
| Source and revision provenance | Explicit fields and revision operation | Same; not magically reconstructed |
| GARNS lookup and specialisation | Outside the example | Outside the example |

The benefit is consistent declaration of scope policy. Most construction and
freezing capability already belongs to Dataclass; Scope Class should not copy it.
The tests verify identical generated field code for all three paired classes.
The direct example deliberately shares policy helper functions with the decorated
example so this comparison does not confuse reusable helpers with decorator gains.

The candidate module structures have now been migrated using that same decorator,
with object equality preserved for compiler symbols. Their immutable value records
still use YIDL Dataclass directly. See `MODULE_STRUCTURES.md` at the member root
for the migration boundary and checks; the promoted resolver remains separate.
