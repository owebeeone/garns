# Component creation and declaration effects

This reference describes the revised language and bounded frontend behavior.
Use [the quick reference](GRAMMAR_QUICK_REFERENCE.md) for spelling and
[the revision](FRONTEND_REVISION.md) for tests and limitations.

A module is a reusable declaration. `create A::<arguments> as a` selects a component
with bound arguments and an owner identity. It does not construct record values.
Inside another module, that declaration is latent: every fresh parent has its own
owned child. Two parents each declaring two children therefore select four children,
even when their arguments are identical. Sharing an existing component preserves it.

| Member | Effect of selecting its enclosing module |
| --- | --- |
| Record, enum, type or intent | Retains its kind and resolves bound parameters. It does not become a record value. Types capturing selected resources retain that identity context. |
| Resource/relation | Acquires the selected owner context. Separate creations distinguish logical collections with the same shape. Backend realization is separate. |
| Predicate/function/query | Retains its declaration and bound references. Selection does not evaluate it. |
| Source/view | Retains its read-only role and selected dependencies; an alias cannot turn it into a writable resource. |
| Required host capability | Remains an implementation obligation. Declaring a signature does not implement a clock, factory or validator. |
| Nested module definition | Captures the lexical parameter/owner context but creates no child merely by being declared. |
| Owned child creation | Creates a fresh child per selected parent, with that parent's bound arguments. |
| Supplied component parameter | References the same external component; it does not transfer ownership or duplicate its collections. |
| Shared inherited member | Preserves the selected origin and contributes accessible unqualified names. |

A relationship crossing components needs a selected component target. A generic
component parameter can describe that target symbolically and be forwarded through
many layers; final closure must resolve it to the particular owner. Within one
component, an internal relation reference uses that enclosing owner implicitly.

A module parameter and a component parameter serve different purposes. Projection
of a component into a module parameter retains its applied definition and arguments,
but does not expose private members or promise to share its owned resources. Creating
from the projected definition introduces fresh owned resources. Explicit external
component dependencies remain shared. Public formals expose arguments without a
second type/module alias declaration.

Logical duplication is separate from replication. Two fresh components denote two
logical populations. Replicas are physical copies of one logical population; their
configuration and synchronization are runtime work, not additional module creations.

The compiler provides bounded tests for these cases. Generic obligations, finite
mutual-reference resolution, runtime host implementation and physical realization
must not be inferred from parser acceptance or a green inventory audit.
