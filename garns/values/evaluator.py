"""Whitelist constant evaluation shared by frontend binding adapters.

Lookup resolves names; this module never imports a resolver or executes host code.
"""
import json
import re
from . import (EvaluationError, EvaluationErrorCode, IntegerValue, ListValue,
               StringValue, Value, ValueKind)


def element_identity(value):
    return ('list', value.element_type) if isinstance(value, ListValue) else value.kind


def combine_dependence(*values):
    return frozenset().union(*(value for value in values if isinstance(value, frozenset)))


def evaluate(node, lookup, *, expected_type=None, dependence=None, expected_dependent=frozenset()):
    """Evaluate a positioned syntax node; lookup(path) returns a Value.

    A lookup adapter uses DEPENDENT for a still-unbound parameter, RUNTIME for
    nonconstant data, and INVALID_VALUE for an invalid name. It owns resolution;
    callers own classification as SFINAE or hard failure.
    """
    try:
        value = _evaluate(node, lookup, expected_type, dependence, expected_dependent)
        if expected_type is not None and element_identity(value) != expected_type:
            raise EvaluationError(EvaluationErrorCode.OPERAND_TYPE, 'constant has wrong result type',
                dependent=combine_dependence(expected_dependent, dependence(node) if dependence else None))
        return value
    except EvaluationError as error:
        if error.origin is None:
            error.origin = node.get('span')
        if error.dependent is None and dependence is not None:
            error.dependent = dependence(node)
        raise


def _evaluate(node, lookup, expected, dependence, expected_dependent):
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
        return evaluate(parts[0], lookup, expected_type=expected, dependence=dependence,
                        expected_dependent=expected_dependent)
    if kind == 'list_literal':
        if expected is not None:
            if type(expected) is not tuple or len(expected) != 2 or expected[0] != 'list':
                if expected_dependent:
                    _validate_independent_subtrees(node, lookup, dependence)
                raise EvaluationError(EvaluationErrorCode.OPERAND_TYPE, 'list requires list expected type',
                                      dependent=expected_dependent)
            element = expected[1]
        else:
            element = None
        values = []
        element_dependent = expected_dependent
        for part in parts:
            item = evaluate(part, lookup, expected_type=element, dependence=dependence,
                            expected_dependent=element_dependent)
            if element is None:
                element = element_identity(item)
                element_dependent = dependence(part) if dependence else frozenset()
            values.append(item)
        if element is None:
            raise EvaluationError(EvaluationErrorCode.INVALID_VALUE, 'empty list requires expected element type')
        return ListValue(element, tuple(values))
    if kind == 'negate' and len(parts) == 1:
        value = evaluate(parts[0], lookup, dependence=dependence)
        if not isinstance(value, IntegerValue):
            raise EvaluationError(EvaluationErrorCode.OPERAND_TYPE, 'negation requires an integer')
        return -value
    if kind in {'sum', 'product'} and len(texts) == len(parts)-1 and parts:
        value = evaluate(parts[0], lookup, dependence=dependence)
        for operator, part in zip(texts, parts[1:]):
            right = evaluate(part, lookup, dependence=dependence)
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


def expression_dependence(node, references):
    """Inspect the failed operation, using dependence of resolved references.

    This never treats an unrelated name elsewhere in an enclosing expression as
    evidence for the operation that actually failed.
    """
    if node.get('node') in {'identifier', 'path', 'callable_path', 'type_ref'}:
        def names(item):
            if 'token' in item:
                return [item['text']] if item['token'] in {'NAME', 'TYPE_NAME', 'VALUE_NAME'} else []
            return [name for child in item.get('children', ()) for name in names(child)]
        return references.get(tuple(names(node)), frozenset())
    return combine_dependence(*(expression_dependence(child, references)
        for child in node.get('children', ()) if 'node' in child))


def _validate_independent_subtrees(node, lookup, dependence):
    """Do not hide malformed constants behind a dependent list-shape failure.

    Resolve references through the ordinary lookup/evidence callbacks. A name
    alone is not evidence of dependence. Reuse the same evaluator to check list
    formation; defer only empty-list inference that requires contextual typing,
    while continuing to check siblings. No host execution is introduced.
    """
    kind = node.get('node')
    reference = kind in {'identifier', 'path', 'callable_path', 'type_ref'}
    if not reference and kind not in {'string', 'number', 'grouped', 'argument', 'list_literal', 'negate', 'sum', 'product'}:
        raise EvaluationError(EvaluationErrorCode.UNSUPPORTED, 'unsupported constant expression '+str(kind))
    evaluated = []
    if not reference:
        for child in node.get('children', ()):
            if 'node' in child:
                evaluated.append((child, _validate_independent_subtrees(child, lookup, dependence)))
    try:
        if kind == 'list_literal':
            for child, value in evaluated:
                if value is not None:
                    return evaluate(node, lookup, expected_type=('list', element_identity(value)),
                                    dependence=dependence,
                                    expected_dependent=dependence(child) if dependence else frozenset())
        return evaluate(node, lookup, dependence=dependence)
    except EvaluationError as error:
        if not (kind in {'list_literal', 'grouped', 'argument'} and
                error.code is EvaluationErrorCode.INVALID_VALUE and
                error.message == 'empty list requires expected element type'):
            raise
