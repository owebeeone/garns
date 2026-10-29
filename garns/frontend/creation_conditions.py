"""Candidate-model adapters for the shared condition evaluator."""
from .model import children, first, tokens
from .module_structures import ArgumentBinding, BindingEnvironment, TemplateArgument
from .creation_arguments import SubstitutionFailure, SubstitutionFailureKind
from .instantiation_context import DiagnosticCode
from ..values import Value, EvaluationError, EvaluationErrorCode
from ..values.evaluator import expression_dependence
from ..cst import reference_spine, scalar, static_names


class CreationConditions:
    def __init__(self, binder):
        self.binder = binder

    def validate_probe_body(self, bound, origin, frame):
        """Validate selected schema declarations without allocating or executing."""
        from .module_kinds import MemberKind
        from .module_structures import BoundModule, Member, TemplateFamily, Module
        if not isinstance(bound, BoundModule):
            return
        environment = bound.environment
        while environment is not None:
            if any(self.binder.argument_dependent(binding.argument) for binding in environment.bindings.values()):
                return  # Selection is still pending; no body has been selected yet.
            environment = environment.enclosing
        key = ('probe-schema', bound.key)
        if key in self.binder.alias_expansion.active:
            return  # Recursive schema references do not recursively instantiate bodies.
        with self.binder.alias_expansion.enter(key,
                lambda: self.binder.fail('circular probe body', origin, DiagnosticCode.CYCLE),
                lambda: self.binder.fail('probe schema closure exceeds supported depth', origin, DiagnosticCode.LIMIT)):
            with self.binder.probes.definition_body():
                def validate(declaration):
                    for member in declaration.members:
                        if isinstance(member, (Module, TemplateFamily)) or getattr(member, 'parameters', ()):
                            continue  # Unselected nested definitions remain latent.
                        if not isinstance(member, Member) or member.declaration_kind is MemberKind.CREATE:
                            continue
                        if member.declared_type_syntax is not None:
                            resolved = self.binder.resolve(member.declared_type_syntax,
                                member.parameter_scope, bound.environment, origin, frame)
                            if not self.binder.is_type_argument(resolved):
                                self.binder.fail('a schema declaration requires a type', origin)
                        validate(member)
                validate(bound.selected_body)

    def dependent_environment(self, environment, dependent=None):
        dependent = (frozenset({self.binder.probes.context.current_token})
                     if dependent is None else dependent)
        return BindingEnvironment({key: ArgumentBinding(binding.formal,
            TemplateArgument(binding.argument.key, binding.argument.value,
                             substituted=binding.argument.substituted | dependent), binding.origin)
            for key, binding in environment.bindings.items()},
            self.dependent_environment(environment.enclosing, dependent) if environment.enclosing else None)

    def evaluate(self, node, scope, environment, origin, frame=None):
        from .conditions import evaluate_condition
        binder = self.binder
        references = {}
        active_environment = [environment]
        def resolve(syntax):
            argument = binder.resolve(syntax, scope, active_environment[0], origin, frame)
            view = reference_spine(syntax)
            path = ((view.name, *(step.name for step in view.steps if step.kind == 'member'))
                    if view is not None and view.name else ())
            references[path] = argument.substituted
            if path:
                references[path[:1]] = argument.substituted
            return argument
        def constant(argument):
            if isinstance(argument.value, Value):
                return argument.value
            if binder.argument_dependent(argument):
                raise EvaluationError(EvaluationErrorCode.DEPENDENT, 'unbound condition argument')
            raise EvaluationError(EvaluationErrorCode.RUNTIME, 'condition argument is not a constant',
                                  dependent=argument.substituted)
        def lookup(path):
            def resolve_names(unused):
                argument = binder.resolve_names(path, scope, active_environment[0], origin, frame)
                references[tuple(path)] = argument.substituted
                if path:
                    references[tuple(path[:1])] = argument.substituted
                return constant(argument)
            return binder.probes.context.constant_lookup(resolve_names, path)
        def application(syntax):
            view = reference_spine(syntax)
            if view is None or not any(step.kind == 'application' for step in view.steps):
                return NotImplemented
            return constant(resolve(syntax))
        def supports(operand):
            # A nested candidate gives supports its own immediate-substitution
            # boundary; only typed, causally dependent failures become false.
            with binder.probes.effects(binder, ('rejections', 'argument_causes')), binder.probes.candidate() as probe:
                previous = active_environment[0]
                active_environment[0] = self.dependent_environment(previous)
                try:
                    with probe.substitution():
                        from .expression_probe import ExpressionType, probe_expression
                        from ..values import ListValue, ValueKind
                        from .module_structures import BoundModule
                        def describe_type(argument):
                            from .creation_arguments import TypeValue
                            value = argument.value
                            if binder.argument_dependent(argument):
                                return ExpressionType(None, argument.substituted, True)
                            if isinstance(value, TypeValue):
                                primitive = {'Integer': ValueKind.INTEGER, 'Text': ValueKind.STRING,
                                             'Boolean': ValueKind.BOOLEAN}.get(value.constructor)
                                if primitive is not None:
                                    return ExpressionType(primitive, argument.substituted)
                                if value.constructor == 'list' and len(value.arguments) == 1:
                                    element = describe_type(value.arguments[0])
                                    return ExpressionType(('list', element.kind),
                                        argument.substituted | element.dependent, element.pending)
                            return ExpressionType(('value_type', argument.key), argument.substituted)
                        def resolve_probe(syntax):
                            try:
                                return resolve(syntax)
                            except SubstitutionFailure as failure:
                                if not binder.probes.context.can_reject(failure.dependent):
                                    raise
                                raise EvaluationError(EvaluationErrorCode.INVALID_VALUE, str(failure),
                                    dependent=failure.dependent) from failure
                        def probe_call(part):
                            from .module_kinds import MemberKind
                            from .template_core import bind_call_arguments, bind_formals
                            view = reference_spine(part)
                            if view is None or not view.steps or view.steps[-1].kind != 'call':
                                return NotImplemented
                            supplied = view.steps[-1].arguments
                            actuals, errors = {}, []
                            for actual in supplied:
                                try:
                                    actuals[id(actual)] = probe_expression(children(actual)[-1], probe_reference)
                                except EvaluationError as error:
                                    errors.append(error)
                            try:
                                try:
                                    callee = binder.resolve_reference(view, scope, active_environment[0],
                                        origin, frame, limit=len(view.steps)-1)
                                except SubstitutionFailure as failure:
                                    if not binder.probes.context.can_reject(failure.dependent):
                                        raise
                                    raise EvaluationError(EvaluationErrorCode.INVALID_VALUE, str(failure),
                                        dependent=failure.dependent) from failure
                            except EvaluationError as error:
                                errors.append(error)
                                callee = None
                            if errors:
                                hard = next((error for error in errors
                                    if error.code is EvaluationErrorCode.UNSUPPORTED or
                                    (error.code is not EvaluationErrorCode.DEPENDENT and not error.dependent)), None)
                                if hard is not None or callee is None:
                                    raise hard or errors[0]
                            if binder.argument_dependent(callee):
                                if errors:
                                    raise errors[0]
                                return ExpressionType(None, callee.substituted, True)
                            value = callee.value
                            member = value.selected_body if isinstance(value, BoundModule) else value
                            if getattr(member, 'declaration_kind', None) not in {
                                    MemberKind.PREDICATE, MemberKind.POLICY,
                                    MemberKind.HOST_REQUIREMENT, MemberKind.SIGNATURE_MEMBER}:
                                raise EvaluationError(EvaluationErrorCode.INVALID_VALUE,
                                    'validity call requires a declared callable signature', dependent=callee.substituted)
                            signature = member.syntax
                            formals = children(first(signature, 'parameters') or {}, 'parameter')
                            callee_environment = value.environment if isinstance(value, BoundModule) else active_environment[0]
                            callee_environment = self.dependent_environment(callee_environment, callee.substituted)
                            signature_types = [next(node for node in children(formal)
                                if node['node'] not in {'name', 'field_block'}) for formal in formals]
                            predicate = member.declaration_kind in {MemberKind.PREDICATE, MemberKind.POLICY}
                            if not predicate:
                                if member.declared_type_syntax is None:
                                    raise EvaluationError(EvaluationErrorCode.UNSUPPORTED,
                                        'validity call requires a declared return type')
                                signature_types.append(member.declared_type_syntax)
                            def signature_type(index, syntax, supplied, unused):
                                argument = binder.resolve(syntax, member.parameter_scope,
                                    callee_environment, origin, frame)
                                if not binder.is_type_argument(argument):
                                    binder.substitution_failure(SubstitutionFailureKind.WRONG_CATEGORY,
                                        'callable signature requires a supported type', origin,
                                        dependent=argument.substituted)
                                return describe_type(argument)
                            def recover_signature(failure, formal, syntax, supplied, index):
                                if not binder.probes.context.can_reject(failure.dependent):
                                    raise failure
                                return ExpressionType(None, failure.dependent, True)
                            def malformed_signature(*unused):
                                binder.fail('malformed callable signature', origin)
                            # All needed signature types belong to the interface,
                            # even if an earlier supplied argument will not match.
                            # The shared scheduler retains dependent type failures
                            # while checking independent later parameter/return types.
                            typed_signature = binder.probes.context.constant_lookup(lambda unused:
                                bind_formals(tuple(range(len(signature_types))), signature_types,
                                    lambda formal: None, signature_type, malformed_signature, malformed_signature,
                                    failure_types=(SubstitutionFailure,), recover=recover_signature), ())
                            if errors:
                                raise errors[0]
                            def call_error(message, actual):
                                raise EvaluationError(EvaluationErrorCode.INVALID_VALUE, message,
                                    dependent=callee.substituted)
                            bindings = bind_call_arguments(formals, supplied,
                                lambda formal: tokens(first(formal, 'name'))[0],
                                lambda actual: tokens(first(actual, 'name'))[0] if first(actual, 'name') else None,
                                call_error)
                            expected_types = {id(formal): expected for formal, expected in zip(formals, typed_signature)}
                            causal = callee.substituted
                            pending_call = any(typed.pending for typed in typed_signature)
                            for actual, formal in bindings:
                                expected = expected_types[id(formal)]
                                actual_type = actuals[id(actual)]
                                causal |= actual_type.dependent | expected.dependent
                                pending_call |= actual_type.pending
                                if not actual_type.pending and not expected.pending and actual_type.kind != expected.kind:
                                    raise EvaluationError(EvaluationErrorCode.OPERAND_TYPE,
                                        'call argument has incompatible type for '+member.name,
                                        dependent=callee.substituted | actual_type.dependent | expected.dependent)
                            if predicate:
                                return ExpressionType(ValueKind.BOOLEAN, causal, pending_call)
                            result = typed_signature[-1]
                            return ExpressionType(result.kind, causal | result.dependent, pending_call)
                        def probe_reference(part):
                            view = reference_spine(part)
                            if view is None:
                                return NotImplemented
                            if view.steps and view.steps[-1].kind == 'call':
                                return probe_call(part)
                            argument = resolve_probe(part)
                            value = argument.value
                            self.validate_probe_body(value, origin, frame)
                            if isinstance(value, Value):
                                kind = ('list', value.element_type) if isinstance(value, ListValue) else value.kind
                                return ExpressionType(kind, argument.substituted)
                            member = value.selected_body if isinstance(value, BoundModule) else value
                            declared_type = getattr(member, 'declared_type_syntax', None)
                            from .module_kinds import MemberKind
                            if declared_type is not None and getattr(member, 'declaration_kind', None) in {
                                    MemberKind.FIELD, MemberKind.MEMBER, MemberKind.DERIVED,
                                    MemberKind.HOST_REQUIREMENT}:
                                typed = binder.resolve(declared_type, member.parameter_scope,
                                    value.environment if isinstance(value, BoundModule) else active_environment[0],
                                    origin, frame)
                                described = describe_type(typed)
                                return ExpressionType(described.kind, argument.substituted | described.dependent,
                                    described.pending)
                            pending = binder.argument_dependent(argument)
                            return ExpressionType(None if pending else ('entity', argument.key),
                                argument.substituted, pending)
                        try:
                            checked = probe_expression(operand, probe_reference)
                        except EvaluationError as error:
                            if error.code is EvaluationErrorCode.DEPENDENT:
                                return None
                            if error.code is EvaluationErrorCode.UNSUPPORTED:
                                raise
                            binder.substitution_failure(SubstitutionFailureKind.INVALID_TYPE,
                                error.message, origin, dependent=error.dependent)
                        return None if checked.pending else True
                except SubstitutionFailure:
                    return False
                finally:
                    active_environment[0] = previous
        try:
            return evaluate_condition(node, lookup=lookup, supports=supports,
                application=application,
                dependence=lambda part: expression_dependence(part, references),
                can_defer=binder.probes.context.can_reject)
        except EvaluationError as error:
            if isinstance(error.__cause__, SubstitutionFailure) and binder.probes.context.can_reject(error.dependent):
                raise error.__cause__
            if error.code is EvaluationErrorCode.DEPENDENT:
                return None
            if error.code is EvaluationErrorCode.UNSUPPORTED:
                binder.fail(error.message, origin, DiagnosticCode.UNSUPPORTED)
            binder.substitution_failure(SubstitutionFailureKind.INVALID_TYPE, error.message, origin,
                                         dependent=error.dependent)

    def clauses(self, declaration, environment, origin, frame=None, *, family=False):
        from .conditions import check_clauses
        with self.binder.probes.effects(self.binder, ('rejections', 'argument_causes')), self.binder.probes.candidate() as probe:
            guarded = self.dependent_environment(environment)
            try:
                with probe.substitution():
                    result = check_clauses(declaration.syntax or {}, family=family,
                        evaluate=lambda node: self.evaluate(node, declaration.parameter_scope, guarded, origin, frame),
                        error=lambda message, node: self.binder.fail(message, declaration.origin))
            except SubstitutionFailure:
                result = False
        if result is True:
            self.binder.probes.commit(probe)
        return result
