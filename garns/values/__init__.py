"""Immutable constant values shared by GARNS evaluators and template binders."""
from abc import ABC, abstractmethod
from dataclasses import dataclass
from enum import Enum
import unicodedata


class ValueKind(Enum):
    STRING = 'string'
    INTEGER = 'integer'
    BOOLEAN = 'boolean'
    LIST = 'list'


class EvaluationErrorCode(Enum):
    INVALID_VALUE = 'invalid_value'
    OPERAND_TYPE = 'operand_type'
    UNSUPPORTED = 'unsupported'
    DEPENDENT = 'dependent'
    RUNTIME = 'runtime'


class EvaluationError(Exception):
    def __init__(self, code, message, origin=None, *, dependent=None):
        super().__init__(message)
        self.code, self.message, self.origin = code, message, origin
        self.dependent = dependent


class Value(ABC):
    @property
    @abstractmethod
    def canonical_key(self):
        pass


def require_kind(value, cls):
    if type(value) is not cls:
        raise EvaluationError(EvaluationErrorCode.OPERAND_TYPE,
                              'expected ' + cls.__name__)


@dataclass(frozen=True, slots=True)
class StringValue(Value):
    value: str
    kind = ValueKind.STRING

    def __post_init__(self):
        if type(self.value) is not str:
            raise EvaluationError(EvaluationErrorCode.INVALID_VALUE, 'expected Unicode string')
        if any(ord(c) in {0xfeff, 0xfffe} or 0xd800 <= ord(c) <= 0xdfff for c in self.value):
            raise EvaluationError(EvaluationErrorCode.INVALID_VALUE, 'prohibited Unicode character')
        object.__setattr__(self, 'value', unicodedata.normalize('NFC', self.value))

    @property
    def canonical_key(self):
        return (self.kind.value, self.value)

    def __add__(self, other):
        require_kind(other, StringValue)
        return StringValue(self.value + other.value)


@dataclass(frozen=True, slots=True)
class IntegerValue(Value):
    value: int
    kind = ValueKind.INTEGER

    def __post_init__(self):
        if type(self.value) is not int:
            raise EvaluationError(EvaluationErrorCode.INVALID_VALUE, 'expected exact integer, excluding Boolean')

    @property
    def canonical_key(self):
        return (self.kind.value, self.value)

    def __add__(self, other):
        require_kind(other, IntegerValue)
        return IntegerValue(self.value + other.value)

    def __sub__(self, other):
        require_kind(other, IntegerValue)
        return IntegerValue(self.value - other.value)

    def __mul__(self, other):
        require_kind(other, IntegerValue)
        return IntegerValue(self.value * other.value)

    def __neg__(self):
        return IntegerValue(-self.value)


@dataclass(frozen=True, slots=True)
class BooleanValue(Value):
    value: bool
    kind = ValueKind.BOOLEAN

    def __post_init__(self):
        if type(self.value) is not bool:
            raise EvaluationError(EvaluationErrorCode.INVALID_VALUE, 'expected Boolean, excluding integer')

    @property
    def canonical_key(self):
        return (self.kind.value, self.value)


@dataclass(frozen=True, slots=True)
class ListValue(Value):
    element_type: object
    items: tuple
    kind = ValueKind.LIST

    def __post_init__(self):
        # Primitive kind identities or recursive ('list', element_type) identities.
        def valid_type(t):
            return t in (ValueKind.STRING, ValueKind.INTEGER, ValueKind.BOOLEAN) if isinstance(t, ValueKind) else (
                type(t) is tuple and len(t) == 2 and t[0] == 'list' and valid_type(t[1]))
        if not valid_type(self.element_type):
            raise EvaluationError(EvaluationErrorCode.INVALID_VALUE, 'unsupported list element type identity')
        if type(self.items) is not tuple:
            raise EvaluationError(EvaluationErrorCode.INVALID_VALUE, 'list payload must be an immutable tuple')
        for item in self.items:
            actual = ('list', item.element_type) if isinstance(item, ListValue) else getattr(item, 'kind', None)
            if not isinstance(item, Value) or actual != self.element_type:
                raise EvaluationError(EvaluationErrorCode.OPERAND_TYPE, 'list element has wrong type')

    @property
    def canonical_key(self):
        return (self.kind.value, self.element_type, tuple(v.canonical_key for v in self.items))
