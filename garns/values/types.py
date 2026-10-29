"""Shared constant-type admission over frontend-provided type descriptions."""
from . import ValueKind, EvaluationError, EvaluationErrorCode


def constant_type_identity(typed, describe):
    """describe(type) returns (name, argument_types), or None if dependent."""
    shape = describe(typed)
    if shape is None:
        return None
    name, arguments = shape
    if not arguments and name in {'Text', 'Integer'}:
        return ValueKind.STRING if name == 'Text' else ValueKind.INTEGER
    if name == 'list' and len(arguments) == 1:
        element = constant_type_identity(arguments[0], describe)
        return ('list', element) if element is not None else None
    raise EvaluationError(EvaluationErrorCode.UNSUPPORTED, 'unsupported constant parameter type')
