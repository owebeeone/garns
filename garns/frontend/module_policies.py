"""Named construction, validation and field-freeze policies for module structures."""

from collections.abc import Mapping
from types import MappingProxyType

from .scope_class import freeze_scope


def require_enum(category):
    def checked(value):
        if not isinstance(value, category):
            raise TypeError(f"value must be a {category.__name__} enum")
        return value

    return checked


def modifier_values(value):
    from .module_kinds import DeclarationModifier

    result = frozenset(value)
    if not all(isinstance(item, DeclarationModifier) for item in result):
        raise TypeError("modifiers must contain DeclarationModifier enums")
    return result


def freeze_sequence(value):
    return tuple(freeze_scope(item) for item in value)


def freeze_mapping(value):
    return MappingProxyType({key: freeze_scope(item) for key, item in value.items()})


def freeze_syntax(value):
    if isinstance(value, Mapping):
        return MappingProxyType(
            {key: freeze_syntax(item) for key, item in value.items()}
        )
    if isinstance(value, (list, tuple)):
        return tuple(freeze_syntax(item) for item in value)
    return value


def parameter_scope(declaration_scope, parameters, self):
    from .module_structures import Scope

    scope = Scope(declaration_scope, self)
    for parameter in parameters:
        parameter.declaration_scope = scope
        scope.declare(parameter)
    return scope


def member_scope(parameter_scope, self):
    from .module_structures import Scope

    return Scope(parameter_scope, self)


def attach_member_owner(member_scope, self):
    if member_scope is not None:
        member_scope.owner = self


def binding_snapshot(value):
    return MappingProxyType(dict(value))


def binding_keys_valid(value):
    return all(key == binding.formal.symbol_id for key, binding in value.items())


def freeze_environment(value):
    if value is not None:
        freeze_environment(value.enclosing)
        for binding in value.bindings.values():
            freeze_scope(binding.formal)
            freeze_scope(binding.argument.value)
    return value


def freeze_partials(value):
    from .module_structures import ParameterPattern

    def freeze_pattern(pattern):
        if isinstance(pattern, ParameterPattern):
            freeze_scope(pattern.formal)
        else:
            for argument in pattern.arguments:
                freeze_pattern(argument)

    for partial in value:
        freeze_scope(partial.body)
        for pattern in partial.patterns:
            freeze_pattern(pattern)
    return tuple(value)
