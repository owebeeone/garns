"""Same synthetic model using YIDL Dataclass directly, without scopeclass."""

from uuid import uuid4
from yidl_dataclass import dataclass, const, field, initvar

from scope_class import Role, ScopeKey, frozen_hash, validated_freeze
from example import (
    Visibility,
    declaration_valid,
    freeze_link,
    freeze_members,
    qualified_name,
    visibility_valid,
)


@dataclass(freezable=True, eq=False, kw_only=True)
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

    def scope_key(self):
        return ScopeKey(
            type(self), Role.DECLARATION, (self.qualified_name, self.revision)
        )

    def __eq__(self, other):
        if type(self) is not type(other):
            return NotImplemented
        return self.scope_key() == other.scope_key()

    __hash__ = frozen_hash


# Direct Dataclass needs the scope-level invariant wiring explicitly.
Declaration = validated_freeze(Declaration, declaration_valid)


@dataclass(freezable=True, eq=False, kw_only=True)
class BoundScope:
    declaration_key: object = const()
    declaration: Declaration = const()
    arguments: tuple = const(default=())
    captured_key: object = const(default=None)
    enclosing: object = const(default=None, freeze=freeze_link)

    def scope_key(self):
        return ScopeKey(
            type(self),
            Role.BOUND,
            (self.declaration_key, self.arguments, self.captured_key),
        )

    def __eq__(self, other):
        if type(self) is not type(other):
            return NotImplemented
        return self.scope_key() == other.scope_key()

    __hash__ = frozen_hash


@dataclass(freezable=True, eq=False, kw_only=True)
class Component:
    bound: BoundScope = const()
    identity: object = const(default_factory=uuid4)
    owner: object = field(default=None, freeze=freeze_link)
    children: object = field(default_factory=dict, freeze=freeze_members)
    references: object = field(default_factory=dict, freeze=freeze_members)
    origin: tuple = const(default=("explicit synthetic creation",))

    def scope_key(self):
        return ScopeKey(type(self), Role.COMPONENT, (self.identity,))

    def __eq__(self, other):
        if type(self) is not type(other):
            return NotImplemented
        return self.scope_key() == other.scope_key()

    __hash__ = frozen_hash
