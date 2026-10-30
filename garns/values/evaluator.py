"""Whitelist constant evaluation shared by frontend binding adapters.

Lookup resolves names; this module never imports a resolver or executes host code.
"""
import json
import re
from ..cst import boolean_chain, scalar, reference_spine, CSTError
from . import (EvaluationError, EvaluationErrorCode, BooleanValue, IntegerValue, ListValue,
               StringValue, Value, ValueKind)


def element_identity(value):
    return ('list', value.element_type) if isinstance(value, ListValue) else value.kind


def combine_dependence(*values):
    return frozenset().union(*(value for value in values if isinstance(value, frozenset)))



def _chain(node):
    try:
        return boolean_chain(node)
    except CSTError as error:
        raise EvaluationError(EvaluationErrorCode.UNSUPPORTED, str(error), error.syntax.get('span')) from error


def _scalar(node):
    try:
        return scalar(node)
    except CSTError as error:
        raise EvaluationError(EvaluationErrorCode.UNSUPPORTED, str(error), error.syntax.get('span')) from error


def _native_reference(node):
    """Read a neutral reference spine, without flattening calls/applications."""
    try:
        target = scalar(node)
        parts = [part for part in target.get('children', ()) if 'node' in part]
        if target.get('node') == 'path' and parts and parts[0]['node'] == 'name' and all(
                part['node'] == 'postfix_part' for part in parts[1:]):
            return reference_spine(target)
    except CSTError as error:
        raise EvaluationError(EvaluationErrorCode.UNSUPPORTED, str(error), error.syntax.get('span')) from error
    return None


def _boolean_value(node, operands, operators, visit, *, deferred=None, dependence=None):
    """Execute native operand ranges with AND > OR > right-associative IMPLIES.

    No replacement syntax tree is constructed. The validation pass uses the same
    schedule, retaining typed deferred errors while checking reachable siblings.
    """
    if not operands or len(operators) != len(operands)-1 or any(
            operator not in {'and', 'or', 'implies'} for operator in operators):
        raise EvaluationError(EvaluationErrorCode.UNSUPPORTED, 'malformed Boolean expression', node.get('span'))
    pending = []
    def operand(index):
        syntax = operands[index]
        try:
            value = visit(syntax)
            if not isinstance(value, BooleanValue):
                raise EvaluationError(EvaluationErrorCode.OPERAND_TYPE, 'logical operand requires Boolean',
                    syntax.get('span'), dependent=dependence(syntax) if dependence else frozenset())
            return value.value
        except EvaluationError as error:
            if deferred is None or not deferred(error):
                raise
            pending.append(error)
            return None
    def conjunction(start, stop):
        unknown = False
        for index in range(start, stop):
            value = operand(index)
            if value is False:
                return False
            unknown |= value is None
        return None if unknown else True
    def disjunction(start, stop):
        unknown, current = False, start
        for index in range(start, stop):
            if index != stop-1 and operators[index] != 'or':
                continue
            value = conjunction(current, index+1)
            if value is True:
                return True
            unknown |= value is None
            current = index+1
        return None if unknown else False
    # Right-associated A=>B=>C is evaluated left-to-right: a false antecedent
    # settles the remaining implication without visiting its consequent.
    start, unknown = 0, False
    for split, operator in enumerate(operators):
        if operator != 'implies':
            continue
        value = disjunction(start, split+1)
        if value is False:
            result = True
            break
        unknown |= value is None
        start = split+1
    else:
        result = disjunction(start, len(operands))
        if unknown and result is not True:
            result = None
    if pending:
        raise pending[0]
    return BooleanValue(result)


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
    chain = _chain(node)
    if chain is not None:
        operands, operators = chain
        if not operators:
            return evaluate(operands[0], lookup, expected_type=expected, dependence=dependence,
                            expected_dependent=expected_dependent, can_defer=can_defer, extension=extension)
        return _boolean_value(node, operands, operators, lambda part: evaluate(part, lookup,
            expected_type=ValueKind.BOOLEAN, dependence=dependence, can_defer=can_defer, extension=extension))
    if kind == 'argument':
        value = _scalar(node)
        if value is not node:
            return evaluate(value, lookup, expected_type=expected, dependence=dependence,
                            expected_dependent=expected_dependent, can_defer=can_defer, extension=extension)
    native = _native_reference(node)
    if native is not None:
        if native.name is None or any(step.kind != 'member' for step in native.steps):
            raise EvaluationError(EvaluationErrorCode.UNSUPPORTED, 'reference application needs binder resolution')
        value = lookup((native.name, *(step.name for step in native.steps)))
        if not isinstance(value, Value):
            raise EvaluationError(EvaluationErrorCode.RUNTIME, 'name does not denote a constant value')
        return value
    if kind in {'true', 'false'}:
        return BooleanValue(kind == 'true')
    if kind == 'not_expr' and len(parts) == 1:
        value = evaluate(parts[0], lookup, expected_type=ValueKind.BOOLEAN,
                         dependence=dependence, can_defer=can_defer, extension=extension)
        return BooleanValue(not value.value)
    if kind in {'plain_and', 'open_and', 'plain_or', 'open_or'} and parts:
        operator = 'and' if kind in {'plain_and', 'open_and'} else 'or'
        return _boolean_value(node, parts, (operator,)*(len(parts)-1), lambda part: evaluate(part, lookup,
            expected_type=ValueKind.BOOLEAN, dependence=dependence, can_defer=can_defer, extension=extension))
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
                return [n['text']] if n['token'] in {'NAME', 'TYPE_NAME', 'VALUE_NAME', 'KW_FROM'} else []
            if n.get('node') == 'bracket_arguments':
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
    chain = _chain(node)
    if chain is not None:
        return combine_dependence(*(expression_dependence(operand, references) for operand in chain[0]))
    native = _native_reference(node)
    if native is not None:
        names = (native.name, *(step.name for step in native.steps if step.kind == 'member'))
        own = references.get(names, references.get(names[:1], frozenset()))
        nested = [expression_dependence(argument, references) for step in native.steps for argument in step.arguments]
        nested.extend(expression_dependence(step.expression, references) for step in native.steps if step.expression is not None)
        return combine_dependence(own, *nested)
    if node.get('node') in {'identifier', 'path', 'callable_path', 'type_ref'}:
        def names(item):
            if 'token' in item:
                return [item['text']] if item['token'] in {'NAME', 'TYPE_NAME', 'VALUE_NAME', 'KW_FROM'} else []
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
    if not reference and kind not in {'string', 'number', 'true', 'false', 'not_expr', 'plain_and', 'open_and', 'plain_or', 'open_or', 'comparison', 'grouped', 'argument', 'list_literal', 'negate', 'sum', 'product', 'boolean_sequence', 'argument_boolean'}:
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
    chain = _chain(node)
    if chain is not None and not chain[1]:
        return _validate_independent_subtrees(chain[0][0], lookup, dependence, can_defer, extension)
    if chain is not None or kind in {'plain_and', 'open_and', 'plain_or', 'open_or'}:
        operands, operators = chain if chain is not None else (
            [child for child in node.get('children', ()) if 'node' in child],
            ('and' if kind in {'plain_and', 'open_and'} else 'or',)*(
                len([child for child in node.get('children', ()) if 'node' in child])-1))
        return _boolean_value(node, operands, operators,
            lambda child: _validate_independent_subtrees(child, lookup, dependence, can_defer, extension),
            deferred=lambda error: error.code is EvaluationErrorCode.DEPENDENT or
                error.code is not EvaluationErrorCode.UNSUPPORTED and can_defer is not None and can_defer(error.dependent),
            dependence=dependence)
    if kind == 'argument' and _scalar(node) is not node:
        return _validate_independent_subtrees(_scalar(node), lookup, dependence, can_defer, extension)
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
