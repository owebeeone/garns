"""Canonical argument values and typed failures for candidate creation."""

from enum import Enum
from yidl_dataclass import dataclass
from .module_structures import TemplateArgument


class ArgumentTag(Enum):
    DEPENDENT = "dependent"
    TYPE = "type"
    DECLARATION = "declaration"
    MODULE = "module"
    PATTERN = "pattern"
    VALUE = "value"


@dataclass(frozen=True)
class TypeValue:
    constructor: str | tuple[ArgumentTag, str]
    arguments: tuple[TemplateArgument, ...] = ()
    pattern_kind: object = None


@dataclass(frozen=True)
class DependentMember:
    formal_id: str
    path: tuple[str, ...]


@dataclass(frozen=True)
class DependentExpression:
    syntax: object
    scope: object
    environment: object
    expected_type: object = None


class SubstitutionFailureKind(Enum):
    MISSING_MEMBER = "missing_member"
    INACCESSIBLE_MEMBER = "inaccessible_member"
    WRONG_CATEGORY = "wrong_category"
    INVALID_TYPE = "invalid_type"


class SubstitutionFailure(ValueError):
    """Only an immediate, dependent substitution may produce this failure."""

    def __init__(self, kind, message, origin, related=()):
        super().__init__(message)
        self.kind, self.origin, self.related = kind, origin, tuple(related)
        self.dependent = None  # Filled by the shared rejection context.


class CreationFailure(ValueError):
    def __init__(self, code, message, origin, related=()):
        super().__init__(message)
        self.code, self.origin, self.related = code, origin, tuple(related)
