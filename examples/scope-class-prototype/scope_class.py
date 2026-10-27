"""Comparison facade over the same decorator used by the module structures."""

from enum import Enum
from garns.frontend.scope_class import (
    ScopeKey,
    is_frozen,
    scopeclass as model_scopeclass,
    validated_freeze,
)


class Role(Enum):
    DECLARATION = "declaration"
    BOUND = "bound"
    COMPONENT = "component"


def frozen_hash(value):
    if not is_frozen(value):
        raise TypeError("a collecting scope cannot be hashed")
    return hash(value.scope_key())


def scopeclass(*, role: Role, key, validate=None):
    return model_scopeclass(
        role=role, key=key, validate=validate, kw_only=True, eq=True
    )
