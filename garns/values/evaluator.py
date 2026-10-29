"""Whitelist constant evaluation shared by frontend binding adapters.

Lookup resolves names; this module never imports a resolver or executes host code.
"""
import json
import re
from . import (EvaluationError, EvaluationErrorCode, IntegerValue, ListValue,
               StringValue, Value, ValueKind)


def element_identity(value):
    return ('list', value.element_type) if isinstance(value, ListValue) else value.kind


def evaluate(node, lookup, *, expected_type=None):
    """Evaluate a positioned syntax node; lookup(path) returns a Value.

    A lookup adapter uses DEPENDENT for a still-unbound parameter, RUNTIME for
    nonconstant data, and INVALID_VALUE for an invalid name. It owns resolution;
    callers own classification as SFINAE or hard failure.
    """
    try:
        value = _evaluate(node, lookup, expected_type)
        if expected_type is not None and element_identity(value) != expected_type:
            raise EvaluationError(EvaluationErrorCode.OPERAND_TYPE, 'constant has wrong result type')
        return value
    except EvaluationError as error:
        if error.origin is None:
            error.origin = node.get('span')
        raise


def _evaluate(node, lookup, expected):
    kind = node['node']
    parts = [n for n in node.get('children', ()) if 'node' in n]
    texts = [n['text'] for n in node.get('children', ()) if 'token' in n]
    if kind == 'string':
        return StringValue(json.loads(texts[0]))
    if kind == 'number':
        if not re.fullmatch(r'[0-9]+', texts[0]):
            raise EvaluationError(EvaluationErrorCode.UNSUPPORTED, 'only exact integer constants are supported')
        return IntegerValue(int(texts[0]))
    if kind in {'identifier', 'path', 'callable_path', 'type_ref'}:
        def names(n):
            if 'token' in n:
                return [n['text']] if n['token'] in {'NAME', 'TYPE_NAME', 'VALUE_NAME'} else []
            if n.get('node') == 'type_arguments':
                raise EvaluationError(EvaluationErrorCode.UNSUPPORTED, 'nested application needs binder resolution')
            return [name for child in n.get('children', ()) for name in names(child)]
        value = lookup(tuple(names(node)))
        if not isinstance(value, Value):
            raise EvaluationError(EvaluationErrorCode.RUNTIME, 'name does not denote a constant value')
        return value
    if kind in {'grouped', 'argument'} and len(parts) == 1:
        return evaluate(parts[0], lookup, expected_type=expected)
    if kind == 'list_literal':
        if expected is not None:
            if type(expected) is not tuple or len(expected) != 2 or expected[0] != 'list':
                raise EvaluationError(EvaluationErrorCode.OPERAND_TYPE, 'list requires list expected type')
            element = expected[1]
        else:
            element = None
        values = []
        for part in parts:
            item = evaluate(part, lookup, expected_type=element)
            if element is None:
                element = element_identity(item)
            values.append(item)
        if element is None:
            raise EvaluationError(EvaluationErrorCode.INVALID_VALUE, 'empty list requires expected element type')
        return ListValue(element, tuple(values))
    if kind == 'negate' and len(parts) == 1:
        value = evaluate(parts[0], lookup)
        if not isinstance(value, IntegerValue):
            raise EvaluationError(EvaluationErrorCode.OPERAND_TYPE, 'negation requires an integer')
        return -value
    if kind in {'sum', 'product'} and len(texts) == len(parts)-1 and parts:
        value = evaluate(parts[0], lookup)
        for operator, part in zip(texts, parts[1:]):
            right = evaluate(part, lookup)
            if operator == '+':
                if not isinstance(value, (StringValue, IntegerValue)):
                    raise EvaluationError(EvaluationErrorCode.OPERAND_TYPE, 'addition requires strings or integers')
                value = value + right
            elif operator == '-' and isinstance(value, IntegerValue):
                value = value - right
            elif operator == '*' and isinstance(value, IntegerValue):
                value = value * right
            else:
                raise EvaluationError(EvaluationErrorCode.UNSUPPORTED, 'unsupported constant operator '+operator)
        return value
    raise EvaluationError(EvaluationErrorCode.UNSUPPORTED, 'unsupported constant expression '+kind)
