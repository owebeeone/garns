"""Adapters between shared constant values and the semantic reference model."""
from ..values import (EvaluationError, EvaluationErrorCode, ValueKind, ListValue)
from ..values.evaluator import evaluate
from .model import Ref, Symbol


def type_ref(r, identity):
    if identity == ValueKind.STRING:
        return r.builtins.names['Text']
    if identity == ValueKind.INTEGER:
        return r.builtins.names['Integer']
    return Ref(r.builtins.names['list'].symbol, args=(type_ref(r, identity[1]),))


def constant_ref(r, value, scope, node):
    identity = ('list', value.element_type) if isinstance(value, ListValue) else value.kind
    symbol = Symbol('<constant>', 'value', node, r.scope_file(scope), scope,
                    alias=type_ref(r, identity), constant=value)
    return Ref(symbol)


def resolve_constant(r, node, scope, env):
    def lookup(path):
        ref = r.dereference(r.resolve_path(path, scope, env, node), scope, node)
        if ref.symbol.constant is not None:
            return ref.symbol.constant
        if ref.symbol.kind in {'parameter', 'dependent'}:
            raise EvaluationError(EvaluationErrorCode.DEPENDENT, 'unbound constant parameter')
        raise EvaluationError(EvaluationErrorCode.RUNTIME, 'argument is not a compile-time value')
    try:
        return constant_ref(r, evaluate(node, lookup), scope, node)
    except EvaluationError as error:
        if error.code is EvaluationErrorCode.DEPENDENT:
            return Ref(Symbol('<pending constant>', 'dependent', node, r.scope_file(scope), scope), env)
        r.error('E_CONSTANT_' + error.code.value.upper(), error.message, node, scope)
