"""Permanent-freeze scope model: declarations, captured bindings, components."""

from enum import Enum
from types import MappingProxyType
from uuid import uuid4

from yidl_dataclass import const, field, initvar, replace

from scope_class import Role, scopeclass


class Visibility(Enum):
    PUBLIC = "public"
    PRIVATE = "private"


def visibility_valid(value):
    return isinstance(value, Visibility)


def qualified_name(name, enclosing_name):
    return f"{enclosing_name}.{name}" if enclosing_name else name


def freeze_members(value):
    for member in value.values():
        member.freeze()
    return MappingProxyType(dict(value))


def freeze_link(value):
    if value is not None:
        value.freeze()
    return value


def declaration_valid(value):
    if any(name != child.name for name, child in value.members.items()):
        raise ValueError("member lookup keys must match declaration names")


@scopeclass(
    role=Role.DECLARATION,
    key=("qualified_name", "revision"),
    validate=declaration_valid,
)
class Declaration:
    name: str = const()
    revision: int = const(default=1)
    enclosing_name: str = initvar(default="")
    qualified_name: str = const(default_factory=qualified_name)
    visibility: Visibility = field(
        default=Visibility.PUBLIC, validator=visibility_valid
    )
    origin: tuple = const(default=("synthetic example",))
    members: object = field(default_factory=dict, freeze=freeze_members)
    enclosing: object = field(default=None, freeze=freeze_link)


@scopeclass(role=Role.BOUND, key=("declaration_key", "arguments", "captured_key"))
class BoundScope:
    declaration_key: object = const()
    declaration: Declaration = const()  # Metadata infers the child's freeze hook.
    arguments: tuple = const(default=())
    captured_key: object = const(default=None)
    enclosing: object = const(default=None, freeze=freeze_link)


@scopeclass(role=Role.COMPONENT, key=("identity",))
class Component:
    bound: BoundScope = const()  # Inferred, no hand-written child adapter.
    identity: object = const(default_factory=uuid4)
    owner: object = field(default=None, freeze=freeze_link)
    children: object = field(default_factory=dict, freeze=freeze_members)
    references: object = field(default_factory=dict, freeze=freeze_members)
    origin: tuple = const(default=("explicit synthetic creation",))


def nested_example(
    declaration_type=Declaration, bound_type=BoundScope, component_type=Component
):
    b = declaration_type(name="B")
    c = declaration_type(name="C", enclosing_name=b.qualified_name, enclosing=b)
    a = declaration_type(name="A", enclosing_name=c.qualified_name, enclosing=c)
    b.members["C"] = c
    c.members["A"] = a
    bound_b = bound_type(
        declaration_key=b.scope_key(), declaration=b, arguments=(("ID", "text"),)
    )
    bound_c = bound_type(
        declaration_key=c.scope_key(),
        declaration=c,
        captured_key=bound_b.scope_key(),
        enclosing=bound_b,
    )
    bound_a = bound_type(
        declaration_key=a.scope_key(),
        declaration=a,
        captured_key=bound_c.scope_key(),
        enclosing=bound_c,
    )
    root = component_type(bound=bound_b)
    child_c = component_type(bound=bound_c, owner=root)
    child_a = component_type(bound=bound_a, owner=child_c)
    root.children["C"] = child_c
    child_c.children["A"] = child_a
    child_a.references["B"] = root
    return root


def revised(declaration, **changes):
    """New mutable revision; unchanged child declarations remain shared and frozen."""
    return replace(
        declaration,
        enclosing_name=declaration.qualified_name.rpartition(".")[0],
        revision=declaration.revision + 1,
        members=dict(declaration.members),
        origin=("revision of", declaration.scope_key(), declaration.origin),
        **changes,
    )


if __name__ == "__main__":
    root = nested_example()
    root.freeze()
    print("Permanently froze B -> C -> A, preserving captures and shared references")
