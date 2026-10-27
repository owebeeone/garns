"""Scope identity and invariants atop YIDL Dataclass's own freezing machinery.

Candidate-model support only. The phase flag is a private, version-pinned seam;
a separately published Scope Class package should agree a public inspection API.
"""

from collections.abc import Callable, Hashable
from dataclasses import dataclass as record
from enum import Enum
from functools import wraps

from yidl_dataclass import FrozenInstanceError, dataclass, fields


@record(frozen=True)
class ScopeClassSpec:
    role: Enum
    key: tuple[str, ...] | Callable[[object], Hashable]


def is_frozen(value):
    return getattr(value, "_y_dc_frozen", False)


def require_collecting(value):
    if is_frozen(value):
        raise FrozenInstanceError("cannot modify a frozen scope structure")


def freeze_scope(value):
    """Follow explicit graph edges only for objects carrying our capability."""
    if isinstance(getattr(type(value), "__scope_class__", None), ScopeClassSpec):
        value.freeze()
    return value


def scopeclass(*, role: Enum, key, kw_only=False, eq=False, validate=None):
    """Select identity policy without reimplementing fields or freeze transitions.

    Object equality is preserved by default. Key-based equality is opt-in; frozen
    hashing may still use a declaration key when equality remains object identity.
    """
    if not isinstance(role, Enum):
        raise TypeError("scope role must be an enum")
    spec = ScopeClassSpec(role, key)

    def decorate(cls):
        def scope_key(self):
            value = (
                key(self)
                if callable(key)
                else tuple(getattr(self, name) for name in key)
            )
            hash(value)
            return ScopeKey(type(self), role, value)

        def frozen_hash(self):
            if not is_frozen(self):
                raise TypeError("a collecting scope cannot be hashed")
            return hash(self.scope_key())

        cls.scope_key = scope_key
        cls.__hash__ = frozen_hash
        cls.is_frozen = property(is_frozen)
        if eq:

            def equal(self, other):
                if type(self) is not type(other):
                    return NotImplemented
                return self.scope_key() == other.scope_key()

            cls.__eq__ = equal
        model = dataclass(cls, freezable=True, eq=False, kw_only=kw_only)
        if not callable(key) and not set(key) <= {item.name for item in fields(model)}:
            raise TypeError("identity fields must be stored dataclass fields")
        model.__scope_class__ = spec
        return validated_freeze(model, validate)

    return decorate


@record(frozen=True)
class ScopeKey:
    model: type
    role: Enum
    parts: Hashable


def validated_freeze(model, validate):
    """Also usable by the direct-Dataclass side of the comparison example."""
    generated_freeze = model.freeze

    @wraps(generated_freeze)
    def freeze(self):
        if is_frozen(self) or getattr(self, "_y_dc_freezing", False):
            return
        self.scope_key()
        if validate is not None:
            validate(self)
        generated_freeze(self)

    model.freeze = freeze
    return model
