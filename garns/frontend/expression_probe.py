"""Noncomputing expression validity shared by representation probe adapters.

This service checks operand types only. Resolution, signatures, visibility and
substitution permission belong to the supplied reference adapter.
"""
from dataclasses import dataclass
import re
from ..cst import boolean_chain, scalar, CSTError

from ..values import EvaluationError, EvaluationErrorCode, ValueKind
from .model import children


@dataclass(frozen=True)
class ExpressionType:
    kind: object
    dependent: frozenset = frozenset()
    pending: bool = False


_REFERENCES = {'identifier', 'path', 'callable_path', 'type_ref', 'applied_reference', 'postfix'}
_INTEGERS = {'+', '-', '*', '/', '%'}
_COMPARISONS = {'==', '!=', '<', '<=', '>', '>='}


def probe_expression(node, resolve):
    """Return static type without invoking operations or constructing values.

    resolve(node) supplies ExpressionType for references/calls, or NotImplemented.
    An unknown pending type uses kind=None. Causal tokens describe only operands
    participating in a failed operation; adapters decide whether rejection is
    permitted. Independent malformed siblings are checked before dependent errors
    escape, and unsupported constructs are never disguised as dependent failures.
    """
    def fail(code, message, dependent=frozenset()):
        raise EvaluationError(code, message, node.get('span'), dependent=dependent)

    kind = node.get('node')
    try:
        chain = boolean_chain(node)
        if chain is not None and not chain[1]:
            return probe_expression(chain[0][0], resolve)
        if kind == 'argument' and scalar(node) is not node:
            return probe_expression(scalar(node), resolve)
    except CSTError as error:
        raise EvaluationError(EvaluationErrorCode.UNSUPPORTED, str(error), error.syntax.get('span')) from error
    if kind in _REFERENCES:
        try:
            result = resolve(node)
        except EvaluationError as error:
            if error.origin is None:
                error.origin = node.get('span')
            raise
        if isinstance(result, ExpressionType):
            return result
        if result is not NotImplemented:
            fail(EvaluationErrorCode.INVALID_VALUE, 'probe resolver must return ExpressionType')
        fail(EvaluationErrorCode.UNSUPPORTED, 'unsupported validity reference '+str(kind))
    if kind in {'true', 'false'}:
        return ExpressionType(ValueKind.BOOLEAN)
    if kind == 'string':
        return ExpressionType(ValueKind.STRING)
    if kind == 'number':
        text = ''.join(child['text'] for child in node.get('children', ()) if 'token' in child)
        if not re.fullmatch(r'[0-9]+', text):
            fail(EvaluationErrorCode.UNSUPPORTED, 'unsupported numeric validity type')
        return ExpressionType(ValueKind.INTEGER)
    admitted = {'grouped', 'argument', 'not_expr', 'negate', 'plain_and', 'plain_or',
                'open_and', 'open_or', 'comparison', 'sum', 'product', 'list_literal', 'boolean_sequence', 'argument_boolean'}
    if kind not in admitted:
        fail(EvaluationErrorCode.UNSUPPORTED, 'unsupported validity expression '+str(kind))
    operators = [child['text'] for child in node.get('children', ()) if 'token' in child]
    if kind == 'comparison' and any(operator not in _COMPARISONS for operator in operators):
        fail(EvaluationErrorCode.UNSUPPORTED, 'unsupported validity comparison')
    if kind in {'sum', 'product'} and any(operator not in _INTEGERS for operator in operators):
        fail(EvaluationErrorCode.UNSUPPORTED, 'unsupported validity operator')
    parts = chain[0] if chain is not None else children(node)
    types, errors = [], []
    for part in parts:
        try:
            types.append(probe_expression(part, resolve))
        except EvaluationError as error:
            errors.append(error)
            types.append(ExpressionType(None, error.dependent or frozenset(), True))
    if errors:
        hard = next((error for error in errors if error.code is EvaluationErrorCode.UNSUPPORTED or
                     (error.code is not EvaluationErrorCode.DEPENDENT and not error.dependent)), None)
        if hard is not None:
            raise hard
    causal = frozenset().union(*(value.dependent for value in types))
    pending = any(value.pending for value in types)
    def finish(value):
        if errors:
            # Parent admission can reveal an independent error after a child or
            # earlier operand failed dependently. Complete admission first.
            hard = next((error for error in errors if error.code is EvaluationErrorCode.UNSUPPORTED or
                         (error.code is not EvaluationErrorCode.DEPENDENT and not error.dependent)), None)
            raise hard or errors[0]
        return value
    def result(identity):
        return finish(ExpressionType(identity, causal, pending))
    def require(value, accepted, message):
        if value.kind not in accepted and not (value.pending and value.kind is None):
            errors.append(EvaluationError(EvaluationErrorCode.OPERAND_TYPE, message,
                                          node.get('span'), dependent=value.dependent))
    if kind in {'grouped', 'argument'} and len(types) == 1:
        return finish(types[0])
    if kind in {'not_expr', 'negate'} and len(types) == 1:
        expected = ValueKind.BOOLEAN if kind == 'not_expr' else ValueKind.INTEGER
        require(types[0], (expected,), 'invalid '+kind+' operand type')
        return result(expected)
    if kind in {'plain_and', 'plain_or', 'open_and', 'open_or', 'boolean_sequence', 'argument_boolean'} and types:
        for value in types:
            require(value, (ValueKind.BOOLEAN,), 'logical operand requires Boolean')
        return result(ValueKind.BOOLEAN)
    operators = [child['text'] for child in node.get('children', ()) if 'token' in child]
    if kind in {'sum', 'product', 'comparison'} and len(operators) == len(types)-1 and types:
        left = types[0]
        for operator, right in zip(operators, types[1:]):
            operands = left.dependent | right.dependent
            if kind == 'comparison':
                if operator not in _COMPARISONS:
                    fail(EvaluationErrorCode.UNSUPPORTED, 'unsupported validity comparison '+operator)
                accepted = (ValueKind.INTEGER, ValueKind.STRING)
            else:
                if operator not in _INTEGERS:
                    fail(EvaluationErrorCode.UNSUPPORTED, 'unsupported validity operator '+operator)
                accepted = (ValueKind.INTEGER, ValueKind.STRING) if operator == '+' else (ValueKind.INTEGER,)
            for value in (left, right):
                if value.kind not in accepted and not (value.pending and value.kind is None):
                    errors.append(EvaluationError(EvaluationErrorCode.OPERAND_TYPE,
                                  'invalid operand type for '+operator, node.get('span'), dependent=value.dependent))
            if left.kind is not None and right.kind is not None and left.kind != right.kind:
                errors.append(EvaluationError(EvaluationErrorCode.OPERAND_TYPE,
                              'matching operand types required for '+operator, node.get('span'), dependent=operands))
            if kind == 'comparison':
                left = right
            else:
                left = ExpressionType(left.kind if left.kind is not None else right.kind, operands,
                                      left.pending or right.pending)
        return result(ValueKind.BOOLEAN) if kind == 'comparison' else finish(left)
    if kind == 'list_literal':
        known = [value for value in types if value.kind is not None]
        independent = [value for value in known if not value.dependent]
        incompatible = object()
        def refine(left, right):
            # None is an unknown element identity even below a known list shape.
            if left is None:
                return right
            if right is None:
                return left
            if (isinstance(left, tuple) and len(left) == 2 and left[0] == 'list' and
                    isinstance(right, tuple) and len(right) == 2 and right[0] == 'list'):
                element = refine(left[1], right[1])
                return incompatible if element is incompatible else ('list', element)
            return left if left == right else incompatible
        def merge(candidates):
            identity, evidence = None, frozenset()
            for value in candidates:
                combined = refine(identity, value.kind)
                if combined is incompatible:
                    errors.append(EvaluationError(EvaluationErrorCode.OPERAND_TYPE,
                                  'list elements require matching types', node.get('span'),
                                  dependent=evidence | value.dependent))
                else:
                    identity = combined
                    evidence |= value.dependent
            return identity
        # First validate independent known siblings against each other. Partial
        # shapes refine rather than establish a mismatch; concrete conflicts stay
        # hard even when an earlier sibling contains a dependent unknown.
        independent_kind = merge(independent)
        element_kind = merge(known)
        # Independent evidence fixes the result only if it establishes the whole
        # refined shape. A partial independent shape must not erase dependence on
        # the operand supplying its otherwise unknown element identity.
        type_causal = frozenset() if independent and independent_kind == element_kind else causal
        # An empty list is valid; contextual element admission belongs to adapters.
        return finish(ExpressionType(('list', element_kind), type_causal, pending))
    fail(EvaluationErrorCode.UNSUPPORTED, 'malformed validity expression '+str(kind))
