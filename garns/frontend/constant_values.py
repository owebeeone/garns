"""Adapters between shared constant values and the semantic reference model."""
from ..values import (EvaluationError, EvaluationErrorCode, ValueKind, ListValue)
from ..values.evaluator import evaluate, expression_dependence, combine_dependence
from .model import Ref, Symbol


def type_ref(r, identity):
    if identity == ValueKind.STRING:
        return r.builtins.names['Text']
    if identity == ValueKind.INTEGER:
        return r.builtins.names['Integer']
    if identity == ValueKind.BOOLEAN:
        return r.builtins.names['Boolean']
    return Ref(r.builtins.names['list'].symbol, args=(type_ref(r, identity[1]),))


def constant_ref(r, value, scope, node, *, substituted=frozenset()):
    identity = ('list', value.element_type) if isinstance(value, ListValue) else value.kind
    symbol = Symbol('<constant>', 'value', node, r.scope_file(scope), scope,
                    alias=type_ref(r, identity), constant=value)
    return Ref(symbol, substituted=substituted)


def value_type_identity(r, ref):
    from .templates import canonical
    from ..values.types import constant_type_identity
    def describe(value):
        value = canonical(r, value)
        if value.symbol.kind in {'parameter', 'dependent'}:
            return None
        return value.symbol.name, value.args
    return constant_type_identity(ref, describe)


def resolve_constant(r, node, scope, env, expected=None, expected_pending=False, expected_dependent=frozenset()):
    if node.get('node') == 'type_ref':
        from .model import children, first
        if any(first(segment, 'type_arguments') for segment in children(node, 'type_segment')):
            resolved = r.dereference(r.resolve_type(node, scope, env, 'argument'), scope, node)
            if resolved.symbol.constant is not None:
                if expected_pending:
                    return Ref(Symbol('<pending constant>', 'dependent', node, r.scope_file(scope), scope), env)
                if expected is not None and value_type_identity(r, r.value_type(resolved, scope, node)) != expected:
                    r.error('E_CONSTANT_OPERAND_TYPE', 'constant has wrong result type', node, scope,
                            dependent=combine_dependence(expected_dependent, resolved.substituted))
                return resolved
            if resolved.symbol.kind in {'parameter', 'dependent'}:
                return resolved
            r.error('E_CONSTANT_RUNTIME', 'argument is not a compile-time value', node, scope)
    references = {}
    def lookup(path, syntax=None):
        syntax = syntax or node
        ref = r.resolve_path(path, scope, env, syntax)
        if getattr(r, 'condition_observer', None) is not None:
            from .concepts import emit
            emit(r, 'condition_reference', syntax, ref, scope, env)
        ref = r.dereference(ref, scope, syntax)
        references[path] = ref.substituted
        if ref.symbol.kind == 'concept':
            from .concepts import application_value
            ref = application_value(r, ref, scope, syntax)
        if ref.symbol.constant is not None:
            return ref.symbol.constant
        if ref.symbol.kind in {'parameter', 'dependent'}:
            raise EvaluationError(EvaluationErrorCode.DEPENDENT, 'unbound constant parameter')
        raise EvaluationError(EvaluationErrorCode.RUNTIME, 'argument is not a compile-time value')
    def extension(syntax):
        from .model import children, first
        if syntax.get('node') in {'supports_expr', 'evaluate_expr'}:
            from .concepts import evaluate as evaluate_condition
            result = evaluate_condition(r, syntax, scope, env)
            if result is None:
                raise EvaluationError(EvaluationErrorCode.DEPENDENT, 'unbound condition')
            return result
        if syntax.get('node') == 'type_ref' and any(
                first(segment, 'type_arguments') for segment in children(syntax, 'type_segment')):
            ref = r.resolve_type(syntax, scope, env, 'argument')
            if ref.symbol.constant is not None:
                return ref.symbol.constant
            if ref.symbol.kind in {'parameter', 'dependent'}:
                raise EvaluationError(EvaluationErrorCode.DEPENDENT, 'unbound applied constant')
            raise EvaluationError(EvaluationErrorCode.RUNTIME, 'application is not a compile-time value',
                                  dependent=ref.substituted)
        if syntax.get('node') in {'identifier', 'path', 'callable_path', 'type_ref'}:
            from .model import tokens
            path = tuple(name for name in tokens(syntax) if name != '.')
            return r.substitution.constant_lookup(lambda unused: lookup(path, syntax), path)
        return NotImplemented
    try:
        evaluated = evaluate(node, lambda path: r.substitution.constant_lookup(lookup, path), expected_type=expected,
                             dependence=lambda part: expression_dependence(part, references),
                             expected_dependent=expected_dependent, can_defer=r.substitution.can_reject,
                             expected_pending=expected_pending, extension=extension)
        return constant_ref(r, evaluated, scope, node,
                            substituted=combine_dependence(expected_dependent, *references.values()))
    except EvaluationError as error:
        from .creation_arguments import SubstitutionFailure
        if (isinstance(error.__cause__, SubstitutionFailure) and
                r.substitution.can_reject(error.dependent)):
            raise error.__cause__
        if error.code is EvaluationErrorCode.DEPENDENT:
            return Ref(Symbol('<pending constant>', 'dependent', node, r.scope_file(scope), scope), env)
        r.error('E_CONSTANT_' + error.code.value.upper(), error.message, node, scope,
                dependent=error.dependent)
