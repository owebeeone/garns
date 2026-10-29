"""Shared concept/guard syntax and evaluation; adapters own semantic lookup.

The value evaluator remains the only recursive expression interpreter. This
module supplies explicit-mode dispatch and clause scheduling to both models.
"""
from .model import children
from ..cst import boolean_chain, reference_spine, scalar, CSTError
from ..values import BooleanValue, EvaluationError, EvaluationErrorCode, ValueKind
from ..values.evaluator import evaluate as evaluate_value

LOCAL = 'template_requires_clause'
FAMILY = 'template_requires_all_clause'
GUARDS = {LOCAL, FAMILY}


def condition_body(syntax):
    return next((node for node in reversed(children(syntax))
                 if node['node'] not in GUARDS | {'name', 'template_parameters'}), None)


def validate_clauses(syntax, *, specialization, error):
    for kind in (LOCAL, FAMILY):
        clauses = children(syntax, kind)
        if len(clauses) > 1:
            error('a declaration may have only one '+('requires all' if kind == FAMILY else 'requires')+' clause', clauses[1])
        if specialization and kind == FAMILY and clauses:
            error('requires all is permitted only on a primary declaration', clauses[0])


def check_clauses(syntax, *, family, evaluate, error):
    """Evaluate one role's guard; None preserves a pending condition."""
    clauses = children(syntax, FAMILY if family else LOCAL)
    if len(clauses) > 1:
        error('duplicate template requirement clause', clauses[1])
    if not clauses:
        return True
    expression = next(iter(children(clauses[0])), None)
    result = evaluate(expression)
    if result is None:
        return None
    if not isinstance(result, BooleanValue):
        error('template requirement must evaluate to Boolean', expression)
    return result.value


def _validate_modes(node):
    if node is None:
        raise EvaluationError(EvaluationErrorCode.INVALID_VALUE, 'missing concept condition')
    kind = node['node']
    try:
        chain = boolean_chain(node)
    except CSTError as error:
        raise EvaluationError(EvaluationErrorCode.UNSUPPORTED, str(error), error.syntax.get('span')) from error
    if chain is not None:
        for operand in chain[0]:
            _validate_modes(operand)
        return
    if kind in {'supports_expr', 'evaluate_expr'}:
        return
    if kind in {'plain_and', 'plain_or', 'open_and', 'open_or', 'not_expr', 'grouped'}:
        for part in children(node):
            _validate_modes(part)
        return
    raise EvaluationError(EvaluationErrorCode.INVALID_VALUE,
                          'condition checks require explicit supports(...) or evaluate(...)', node.get('span'))


def evaluate_condition(node, *, lookup, supports, application, dependence=None, can_defer=None,
                       reference=None):
    _validate_modes(node)
    def extension(part):
        kind = part['node']
        if kind == 'supports_expr':
            result = supports(children(part)[0])
            if result is None:
                raise EvaluationError(EvaluationErrorCode.DEPENDENT, 'unbound support requirement')
            if isinstance(result, BooleanValue):
                return result
            if type(result) is not bool:
                raise EvaluationError(EvaluationErrorCode.OPERAND_TYPE, 'support probe must return Boolean')
            return BooleanValue(result)
        if kind == 'evaluate_expr':
            return evaluate_value(children(part)[0], lookup, expected_type=ValueKind.BOOLEAN,
                                  dependence=dependence, can_defer=can_defer, extension=extension)
        if kind == 'path':
            try:
                spine = reference_spine(part)
            except CSTError as error:
                raise EvaluationError(EvaluationErrorCode.UNSUPPORTED, str(error), error.syntax.get('span')) from error
            if spine is not None and spine.steps and (reference is None or any(step.kind != 'member' for step in spine.steps)):
                return application(part)
        if kind in {'identifier', 'path', 'callable_path'} and reference is not None:
            return reference(part)
        if kind in {'type_ref', 'applied_reference', 'postfix'}:
            return application(part)
        return NotImplemented
    return evaluate_value(scalar(node), lookup, expected_type=ValueKind.BOOLEAN,
                          dependence=dependence, can_defer=can_defer, extension=extension)
