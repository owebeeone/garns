"""Whitelist constant evaluation shared by frontend binding adapters.

Lookup resolves names; this module never imports a resolver or executes host code.
"""
import json
import re
from . import (EvaluationError, EvaluationErrorCode, BooleanValue, IntegerValue, ListValue,
               StringValue, Value, ValueKind)


def element_identity(value):
    return ('list', value.element_type) if isinstance(value, ListValue) else value.kind


def combine_dependence(*values):
    return frozenset().union(*(value for value in values if isinstance(value, frozenset)))


def evaluate(node, lookup, *, expected_type=None, dependence=None, expected_dependent=frozenset(),
             can_defer=None, expected_pending=False, extension=None):
    """Evaluate a positioned syntax node; lookup(path) returns a Value.

    A lookup adapter uses DEPENDENT for a still-unbound parameter, RUNTIME for
    nonconstant data, and INVALID_VALUE for an invalid name. It owns resolution;
    callers own classification as SFINAE or hard failure. When provided,
    can_defer(causal_tokens) queries that scoped classification. Missing causal
    evidence is an empty token set, never permission to defer. A deferrable
    error triggers complete independent-subtree validation before it escapes.
    A pending expected type still validates independent syntax before returning
    DEPENDENT; it never suppresses a malformed closed expression.
    extension(node) may resolve adapter-owned syntax to a Value, returning
    NotImplemented to retain ordinary evaluation. Recursive calls retain it.
    """
    try:
        if expected_pending:
            _validate_independent_subtrees(node, lookup, dependence, can_defer, extension)
            raise EvaluationError(EvaluationErrorCode.DEPENDENT, 'unbound constant type')
        value = extension(node) if extension is not None else NotImplemented
        if value is None or value is NotImplemented:
            value = _evaluate(node, lookup, expected_type, dependence, expected_dependent, can_defer, extension)
        if not isinstance(value, Value):
            raise EvaluationError(EvaluationErrorCode.RUNTIME, 'extension does not denote a constant value')
        if expected_type is not None and element_identity(value) != expected_type:
            raise EvaluationError(EvaluationErrorCode.OPERAND_TYPE, 'constant has wrong result type',
                dependent=combine_dependence(expected_dependent, dependence(node) if dependence else None))
        return value
    except EvaluationError as error:
        if error.origin is None:
            error.origin = node.get('span')
        if error.dependent is None:
            error.dependent = dependence(node) if dependence else frozenset()
        if not expected_pending and can_defer is not None and (error.code is EvaluationErrorCode.DEPENDENT or
                error.code is not EvaluationErrorCode.UNSUPPORTED and can_defer(error.dependent)):
            _validate_independent_subtrees(node, lookup, dependence, can_defer, extension)
        raise


def _evaluate(node, lookup, expected, dependence, expected_dependent, can_defer, extension):
    kind = node['node']
    parts = [n for n in node.get('children', ()) if 'node' in n]
    texts = [n['text'] for n in node.get('children', ()) if 'token' in n]
    if kind in {'true', 'false'}:
        return BooleanValue(kind == 'true')
    if kind == 'not_expr' and len(parts) == 1:
        value = evaluate(parts[0], lookup, expected_type=ValueKind.BOOLEAN,
                         dependence=dependence, can_defer=can_defer, extension=extension)
        return BooleanValue(not value.value)
    if kind in {'plain_and', 'open_and', 'plain_or', 'open_or'} and parts:
        conjunction = kind in {'plain_and', 'open_and'}
        for part in parts:
            value = evaluate(part, lookup, expected_type=ValueKind.BOOLEAN,
                             dependence=dependence, can_defer=can_defer, extension=extension)
            if value.value != conjunction:
                return value
        return value
    if kind == 'comparison' and len(texts) == len(parts)-1 and parts:
        left = evaluate(parts[0], lookup, dependence=dependence, can_defer=can_defer, extension=extension)
        causal = dependence(parts[0]) if dependence else frozenset()
        if not isinstance(left, (IntegerValue, StringValue)):
            raise EvaluationError(EvaluationErrorCode.OPERAND_TYPE,
                                  'comparison requires integers or strings', dependent=causal)
        result = True
        for operator, part in zip(texts, parts[1:]):
            right = evaluate(part, lookup, dependence=dependence, can_defer=can_defer, extension=extension)
            causal = combine_dependence(causal, dependence(part) if dependence else None)
            if operator not in {'==', '!=', '<', '<=', '>', '>='}:
                raise EvaluationError(EvaluationErrorCode.UNSUPPORTED,
                                      'unsupported constant comparison '+operator)
            if type(left) is not type(right) or not isinstance(left, (IntegerValue, StringValue)):
                raise EvaluationError(EvaluationErrorCode.OPERAND_TYPE,
                                      'comparison requires matching integers or strings', dependent=causal)
            a, b = left.value, right.value
            matched = {'==': lambda: a == b, '!=': lambda: a != b,
                       '<': lambda: a < b, '<=': lambda: a <= b,
                       '>': lambda: a > b, '>=': lambda: a >= b}[operator]()
            result = result and matched
            left = right
        return BooleanValue(result)
    if kind == 'string':
        return StringValue(json.loads(texts[0]))
    if kind == 'number':
        if not re.fullmatch(r'[0-9]+', texts[0]):
            raise EvaluationError(EvaluationErrorCode.UNSUPPORTED, 'only exact integer constants are supported')
        # Each conversion stays below any finite host decimal-digit limit.
        # Accumulation is exact and does not change interpreter-wide settings.
        result = 0
        for offset in range(0, len(texts[0]), 9):
            chunk = texts[0][offset:offset+9]
            result = result * 10**len(chunk) + int(chunk)
        return IntegerValue(result)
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
                        expected_dependent=expected_dependent, can_defer=can_defer, extension=extension)
    if kind == 'list_literal':
        if expected is not None:
            if type(expected) is not tuple or len(expected) != 2 or expected[0] != 'list':
                raise EvaluationError(EvaluationErrorCode.OPERAND_TYPE, 'list requires list expected type',
                                      dependent=expected_dependent)
            element = expected[1]
        else:
            element = None
        values = []
        element_dependent = expected_dependent
        for part in parts:
            item = evaluate(part, lookup, expected_type=element, dependence=dependence,
                            expected_dependent=element_dependent, can_defer=can_defer, extension=extension)
            if element is None:
                element = element_identity(item)
                element_dependent = dependence(part) if dependence else frozenset()
            values.append(item)
        if element is None:
            raise EvaluationError(EvaluationErrorCode.INVALID_VALUE, 'empty list requires expected element type')
        return ListValue(element, tuple(values))
    if kind == 'negate' and len(parts) == 1:
        value = evaluate(parts[0], lookup, dependence=dependence, can_defer=can_defer, extension=extension)
        if not isinstance(value, IntegerValue):
            raise EvaluationError(EvaluationErrorCode.OPERAND_TYPE, 'negation requires an integer')
        return -value
    if kind in {'sum', 'product'} and len(texts) == len(parts)-1 and parts:
        value = evaluate(parts[0], lookup, dependence=dependence, can_defer=can_defer, extension=extension)
        value_dependent = dependence(parts[0]) if dependence else None
        for operator, part in zip(texts, parts[1:]):
            right = evaluate(part, lookup, dependence=dependence, can_defer=can_defer, extension=extension)
            value_dependent = combine_dependence(value_dependent, dependence(part) if dependence else None)
            try:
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
            except EvaluationError as error:
                if error.dependent is None:
                    error.dependent = value_dependent
                raise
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


def _validate_independent_subtrees(node, lookup, dependence, can_defer, extension):
    """Do not hide malformed constants behind a dependent list-shape failure.

    Complete the post-order pass before returning a candidate-local failure.
    The caller's substitution context owns permission to defer; nonempty causal
    evidence alone is insufficient (it may belong to an inactive candidate).
    Successful list siblings still undergo ordinary homogeneous-list validation.
    Empty-list inference remains contextual. This is traversal, not a second
    implementation of constant operations or name lookup.
    """
    kind = node.get('node')
    if extension is not None:
        value = extension(node)
        if isinstance(value, Value):
            return value
        if value is not None and value is not NotImplemented:
            raise EvaluationError(EvaluationErrorCode.RUNTIME, 'extension does not denote a constant value')
    reference = kind in {'identifier', 'path', 'callable_path', 'type_ref'}
    if not reference and kind not in {'string', 'number', 'true', 'false', 'not_expr', 'plain_and', 'open_and', 'plain_or', 'open_or', 'comparison', 'grouped', 'argument', 'list_literal', 'negate', 'sum', 'product'}:
        raise EvaluationError(EvaluationErrorCode.UNSUPPORTED, 'unsupported constant expression '+str(kind))
    if kind == 'comparison':
        for child in node.get('children', ()):
            if 'token' in child and child['text'] not in {'==', '!=', '<', '<=', '>', '>='}:
                raise EvaluationError(EvaluationErrorCode.UNSUPPORTED,
                                      'unsupported constant comparison '+child['text'])
    if kind in {'sum', 'product'}:
        for child in node.get('children', ()):
            if 'token' in child and child['text'] not in {'+', '-', '*'}:
                raise EvaluationError(EvaluationErrorCode.UNSUPPORTED,
                                      'unsupported constant operator '+child['text'])
    if kind in {'plain_and', 'open_and', 'plain_or', 'open_or'}:
        conjunction = kind in {'plain_and', 'open_and'}
        pending = None
        result = BooleanValue(conjunction)
        for child in node.get('children', ()):
            if 'node' not in child:
                continue
            try:
                result = _validate_independent_subtrees(child, lookup, dependence, can_defer, extension)
                if not isinstance(result, BooleanValue):
                    raise EvaluationError(EvaluationErrorCode.OPERAND_TYPE,
                                          'logical operand requires Boolean',
                                          dependent=dependence(child) if dependence else frozenset())
            except EvaluationError as error:
                if (error.code is EvaluationErrorCode.DEPENDENT or
                        error.code is not EvaluationErrorCode.UNSUPPORTED and
                        can_defer is not None and can_defer(error.dependent)):
                    pending = pending or error
                    continue
                raise
            if result.value != conjunction:
                break
        if pending is not None:
            raise pending
        return result
    evaluated = []
    deferred = []
    if not reference:
        for child in node.get('children', ()):
            if 'node' in child:
                try:
                    evaluated.append((child, _validate_independent_subtrees(
                        child, lookup, dependence, can_defer, extension)))
                except EvaluationError as error:
                    if (error.code is EvaluationErrorCode.DEPENDENT or
                            error.code is not EvaluationErrorCode.UNSUPPORTED and
                            can_defer is not None and can_defer(error.dependent)):
                        deferred.append(error)
                    else:
                        raise
    try:
        if kind == 'list_literal':
            # Failed elements are retained as failures, never fabricated values.
            # Check the remaining siblings together so an earlier dependent
            # failure cannot hide an independent type mismatch between them.
            independent = [(child, value) for child, value in evaluated
                           if not (can_defer and dependence and can_defer(dependence(child)))]
            for siblings in (independent, evaluated):
                checked = dict(node, children=[child for child, _ in siblings])
                for child, value in siblings:
                    if value is not None:
                        result = evaluate(checked, lookup, expected_type=('list', element_identity(value)),
                                          dependence=dependence,
                                          expected_dependent=dependence(child) if dependence else frozenset(), extension=extension)
                        break
                else:
                    continue
                if siblings is evaluated:
                    if deferred:
                        raise deferred[0]
                    return result
        if deferred:
            raise deferred[0]
        return evaluate(node, lookup, dependence=dependence, extension=extension)
    except EvaluationError as error:
        if not (kind in {'list_literal', 'grouped', 'argument'} and
                error.code is EvaluationErrorCode.INVALID_VALUE and
                error.message == 'empty list requires expected element type'):
            raise
