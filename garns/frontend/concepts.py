"""Thin Ref/Symbol adapters for shared concept conditions and guard clauses."""
from dataclasses import replace

from .model import Ref, Symbol, children, tokens
from .conditions import check_clauses, condition_body
from .creation_arguments import SubstitutionFailure
from ..values import EvaluationError, EvaluationErrorCode, ValueKind
from ..values.evaluator import expression_dependence, combine_dependence


def emit(r, event, node, ref, scope, env):
    observer = r.condition_observer
    if observer is None and not r.substitution.speculating:
        observer = getattr(r, 'graph_observer', None)
    if observer is not None:
        observer(event, node, ref, scope, env)


def probe_effects(r):
    return r.substitution.begin_effects(r,
        ('applications', 'resolutions', 'obligations', 'selection_trace', 'candidate_rejections',
         'symbols', 'external_bindings', 'representation_checks', 'relation_checks',
         'renamer_proposals', 'read_dependencies'),
        ('references', 'graph_observer'), collections=(
            'checked', 'checking', 'collection_cache', 'collection_active', 'components',
            'target_scopes', 'target_names', 'owner_contexts', 'inherited_components',
            'relation_references', 'renamer_requests'))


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
        emit(r, 'condition_reference', syntax, ref, scope, env)
        authored = ref
        ref = r.dereference(ref, scope, syntax)
        if authored.symbol.kind == 'name_alias':
            emit(r, 'condition_reference', syntax, ref, scope, env)
        if ref.symbol.kind not in {'concept', 'parameter', 'dependent', 'builtin_type', 'value'} and (
                ref.symbol.formals and all(formal.uid in ref.env for formal in ref.symbol.formals)):
            from .semantics import check_symbol
            with r.substitution.body():
                check_symbol(r, ref)
        if ref.symbol.kind == 'concept':
            emit(r, 'concept_application', syntax, ref, scope, env)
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
    from .semantics import expression
    from .specialization import dependent
    references = {}

    def constant(ref, syntax):
        emit(r, 'condition_reference', syntax, ref, scope, env)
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
        if syntax.get('node') in {'identifier', 'path', 'callable_path'}:
            ref = r.resolve_path(tuple(name for name in tokens(syntax) if name != '.'),
                                 scope, env, syntax)
        elif syntax.get('node') == 'postfix':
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
        rollback = probe_effects(r)
        token = r.substitution.current_token
        probe_env = {key: replace(value, substituted=value.substituted | {token})
                     for key, value in env.items()}
        previous = r.supports_probe
        previous_observer = r.condition_observer
        events = []
        r.condition_observer = lambda *event: events.append(event)
        supported = False
        r.supports_probe = True
        try:
            with r.substitution.interface(dependent=True):
                try:
                    result = operand_type(r, operand, scope, probe_env)
                    supported = not result.pending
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
            r.condition_observer = previous_observer
            rollback()
            if supported and previous_observer is not None:
                for event in events:
                    previous_observer(*event)

    try:
        result = evaluate_condition(node, lookup=lookup, supports=supports,
            application=application, reference=application,
            dependence=lambda part: expression_dependence(part, references),
            can_defer=r.substitution.can_reject)
        from .constant_values import constant_ref
        emit(r, 'condition', node, constant_ref(r, result, scope, node,
             substituted=combine_dependence(*references.values())), scope, env)
        return result
    except EvaluationError as error:
        if isinstance(error.__cause__, SubstitutionFailure) and r.substitution.can_reject(error.dependent):
            raise error.__cause__
        if error.code is EvaluationErrorCode.DEPENDENT:
            return None
        r.error('E_CONSTANT_'+error.code.value.upper(), error.message,
                node, scope, dependent=error.dependent)


def clauses(r, ref, scope, node, *, family=False, publish=False):
    from .conditions import FAMILY, LOCAL
    if not children(ref.symbol.node, FAMILY if family else LOCAL):
        return True
    previous_observer = r.condition_observer
    events = []
    r.condition_observer = lambda *event: events.append(event)
    rollback = probe_effects(r)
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
        r.condition_observer = previous_observer
        rollback()
    if result is True and publish:
        observer = previous_observer or getattr(r, 'graph_observer', None)
        if observer is not None:
            for event in events:
                observer(*event)
    if result is None:
        obligation = dict(file=str(r.scope_file(scope)), line=node.get('span', {}).get('line', 1),
                          parameter=ref.symbol.name, member='requires all' if family else 'requires',
                          reason='pending template requirement', declaration=ref.symbol.uid,
                          family=family)
        if obligation not in r.obligations:
            r.obligations.append(obligation)
    return result


def application_value(r, ref, scope, node, *, bind_defaults=True):
    """Named concept expansion is transparent within the current interface."""
    from .constant_values import constant_ref
    from .specialization import dependent
    if bind_defaults and (not ref.symbol.formals or any(formal.uid not in ref.env for formal in ref.symbol.formals)):
        from .templates import apply
        return apply(r, ref, [], node, scope, ref.env)
    if r.concept_expansion.active and any(dependent(argument) for argument in ref.env.values()):
        return pending(r, scope, node, ref.env)
    key = ('concept', ref.identity())
    with r.concept_expansion.enter(key,
            lambda: r.error('E_CONCEPT_CYCLE', 'cyclic concept '+ref.symbol.name, node, scope, [ref]),
            lambda: r.error('E_CONCEPT_LIMIT', 'concept expansion exceeds supported depth', node, scope, [ref])):
        result = evaluate(r, condition_body(ref.symbol.node), ref.symbol.members, ref.env)
        if result is None:
            return pending(r, scope, node, ref.env)
        emit(r, 'concept_application', node, ref, scope, ref.env)
        return constant_ref(r, result, scope, node, substituted=ref.substituted)
