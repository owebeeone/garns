"""Thin Ref/Symbol adapters for shared concept conditions and guard clauses."""
from dataclasses import replace

from .model import Ref, Symbol, children, first, tokens
from .conditions import check_clauses, condition_body
from .creation_arguments import SubstitutionFailure
from ..values import EvaluationError, EvaluationErrorCode, Value, ValueKind
from ..values.evaluator import expression_dependence, combine_dependence


def pending(r, scope, node, env):
    return Ref(Symbol('<pending condition>', 'dependent', node, r.scope_file(scope), scope), env)


def operand_type(r, node, scope, env):
    """Describe validity without computing primitive expression values."""
    from .expression_probe import ExpressionType, probe_expression
    from .semantics import expression, value
    from .templates import canonical
    from .specialization import dependent
    from ..values.evaluator import element_identity

    def describe(syntax):
        ref = (r.resolve_type(syntax, scope, env, 'argument')
               if syntax['node'] == 'type_ref' else expression(r, syntax, scope, env))
        if ref is None:
            raise EvaluationError(EvaluationErrorCode.UNSUPPORTED,
                                  'unresolved validity operand', syntax.get('span'))
        ref = r.dereference(ref, scope, syntax)
        if ref.symbol.constant is not None:
            return ExpressionType(element_identity(ref.symbol.constant), ref.substituted)
        if dependent(ref):
            return ExpressionType(None, ref.substituted, True)
        # A type entity is resolvable but is not a value of that type. Calls
        # return a type description, whereas bare names retain entity category.
        value_reference = ref.symbol.kind in {'field', 'local', 'member', 'host',
                                               'derived', 'value'}
        call_result = syntax['node'] == 'postfix' and any(
            tokens(part)[:1] in (['('], ['[']) for part in children(syntax)[1:])
        if not value_reference and not call_result:
            return ExpressionType(('entity', ref.identity()), ref.substituted)
        typed = value(r, ref, scope, syntax)
        typed = canonical(r, typed)
        causal = ref.substituted | typed.substituted
        if dependent(typed):
            return ExpressionType(None, causal, True)
        primitives = {'Integer': ValueKind.INTEGER, 'Text': ValueKind.STRING,
                      'Boolean': ValueKind.BOOLEAN}
        return ExpressionType(primitives.get(typed.symbol.name,
                              ('entity', typed.identity())), causal)
    def resolve(syntax):
        # Keep permitted lookup rejection in the checker's typed channel until
        # it has validated independent siblings, just as constant validation does.
        return r.substitution.constant_lookup(lambda unused: describe(syntax), ())
    return probe_expression(node, resolve)


def evaluate(r, node, scope, env):
    from .conditions import evaluate_condition
    from .constant_values import resolve_constant
    from .semantics import expression
    from .specialization import dependent
    references = {}

    def constant(ref, syntax):
        ref = r.dereference(ref, scope, syntax)
        if ref.symbol.kind == 'concept':
            ref = application_value(r, ref, scope, syntax)
        if ref.symbol.constant is not None:
            return ref.symbol.constant
        if dependent(ref):
            raise EvaluationError(EvaluationErrorCode.DEPENDENT, 'unbound condition argument',
                                  dependent=ref.substituted)
        raise EvaluationError(EvaluationErrorCode.RUNTIME, 'condition argument is not a constant',
                              dependent=ref.substituted)

    def lookup(path):
        def resolve(unused):
            ref = r.resolve_path(path, scope, env, node)
            references[path] = ref.substituted
            return constant(ref, node)
        return r.substitution.constant_lookup(resolve, path)

    def application(syntax):
        if syntax.get('node') == 'postfix':
            parts = children(syntax)
            if any(part['node'] != 'postfix_part' or tokens(part)[:1] != ['.']
                   for part in parts[1:]):
                return NotImplemented
            ref = expression(r, syntax, scope, env)
        else:
            ref = r.resolve_type(syntax, scope, env, 'argument')
        path = tuple(name for name in tokens(syntax) if name != '.')
        references[path] = ref.substituted
        if syntax.get('node') == 'postfix' and path:
            references[path[:1]] = ref.substituted
        return constant(ref, syntax)

    def supports(operand):
        rollback = r.substitution.begin_effects(r,
            ('applications', 'resolutions', 'obligations', 'selection_trace', 'candidate_rejections'),
            ('references', 'graph_observer'))
        token = r.substitution.current_token
        probe_env = {key: replace(value, substituted=value.substituted | {token})
                     for key, value in env.items()}
        previous = r.supports_probe
        r.supports_probe = True
        try:
            with r.substitution.interface(dependent=True):
                try:
                    result = operand_type(r, operand, scope, probe_env)
                    return None if result.pending else True
                except EvaluationError as error:
                    if error.code is EvaluationErrorCode.DEPENDENT:
                        return None
                    r.error('E_CONSTANT_'+error.code.value.upper(), error.message,
                            operand, scope, dependent=error.dependent)
        except SubstitutionFailure:
            return False
        finally:
            r.supports_probe = previous
            rollback()

    try:
        return evaluate_condition(node, lookup=lookup, supports=supports,
            application=application,
            dependence=lambda part: expression_dependence(part, references),
            can_defer=r.substitution.can_reject)
    except EvaluationError as error:
        if isinstance(error.__cause__, SubstitutionFailure) and r.substitution.can_reject(error.dependent):
            raise error.__cause__
        if error.code is EvaluationErrorCode.DEPENDENT:
            return None
        r.error('E_CONSTANT_'+error.code.value.upper(), error.message,
                node, scope, dependent=error.dependent)


def clauses(r, ref, scope, node, *, family=False):
    from .conditions import FAMILY, LOCAL
    if not children(ref.symbol.node, FAMILY if family else LOCAL):
        return True
    rollback = r.substitution.begin_effects(r,
        ('applications', 'resolutions', 'obligations', 'selection_trace', 'candidate_rejections'),
        ('references', 'graph_observer'))
    token = r.substitution.current_token
    environment = {key: replace(value, substituted=value.substituted | {token})
                   for key, value in ref.env.items()}
    try:
        with r.substitution.interface(dependent=True):
            result = check_clauses(ref.symbol.node, family=family,
                evaluate=lambda syntax: evaluate(r, syntax, ref.symbol.members, environment),
                error=lambda message, syntax: r.error('E_TEMPLATE_REQUIREMENT', message, syntax, scope))
    except SubstitutionFailure:
        result = False
    finally:
        rollback()
    if result is None:
        obligation = dict(file=str(r.scope_file(scope)), line=node.get('span', {}).get('line', 1),
                          reason='pending template requirement', declaration=ref.symbol.uid,
                          family=family)
        if obligation not in r.obligations:
            r.obligations.append(obligation)
    return result


def application_value(r, ref, scope, node):
    """Named concept expansion is transparent within the current interface."""
    from .constant_values import constant_ref
    key = ('concept', ref.identity())
    with r.concept_expansion.enter(key,
            lambda: r.error('E_CONCEPT_CYCLE', 'cyclic concept '+ref.symbol.name, node, scope, [ref]),
            lambda: r.error('E_CONCEPT_LIMIT', 'concept expansion exceeds supported depth', node, scope, [ref])):
        result = evaluate(r, condition_body(ref.symbol.node), ref.symbol.members, ref.env)
        if result is None:
            return pending(r, scope, node, ref.env)
        return constant_ref(r, result, scope, node, substituted=ref.substituted)
