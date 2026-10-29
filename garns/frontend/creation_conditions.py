"""Candidate-model adapters for the shared condition evaluator."""
from .model import children, first, tokens
from .module_structures import ArgumentBinding, BindingEnvironment, TemplateArgument
from .creation_arguments import SubstitutionFailure, SubstitutionFailureKind
from .instantiation_context import DiagnosticCode
from ..values import Value, EvaluationError, EvaluationErrorCode
from ..values.evaluator import expression_dependence


class CreationConditions:
    def __init__(self, binder):
        self.binder = binder

    @staticmethod
    def reference_syntax(node):
        if node.get('node') != 'postfix':
            return node
        parts = children(node)
        if not parts or parts[0].get('node') != 'identifier':
            return node
        names = [tokens(parts[0])[0]]
        for part in parts[1:]:
            if part.get('node') != 'postfix_part' or not first(part, 'name') or tokens(part)[:1] != ['.']:
                return node
            names.append(tokens(first(part, 'name'))[0])
        return dict(node, node='type_ref', children=[
            {'node': 'type_segment', 'children': [{'token': 'NAME', 'text': name}]}
            for name in names])

    def dependent_environment(self, environment):
        token = self.binder.probes.context.current_token
        return BindingEnvironment({key: ArgumentBinding(binding.formal,
            TemplateArgument(binding.argument.key, binding.argument.value,
                             substituted=binding.argument.substituted | {token}), binding.origin)
            for key, binding in environment.bindings.items()},
            self.dependent_environment(environment.enclosing) if environment.enclosing else None)

    def evaluate(self, node, scope, environment, origin, frame=None):
        from .conditions import evaluate_condition
        binder = self.binder
        references = {}
        active_environment = [environment]
        def resolve(syntax):
            argument = binder.resolve(syntax, scope, active_environment[0], origin, frame)
            path = tuple(t for t in tokens(syntax) if t != '.')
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
            syntax = {'node': 'type_ref', 'children': [
                {'node': 'type_segment', 'children': [{'token': 'NAME', 'text': name}]}
                for name in path]}
            return binder.probes.context.constant_lookup(lambda unused: constant(resolve(syntax)), path)
        def application(syntax):
            was_postfix = syntax.get('node') == 'postfix'
            syntax = self.reference_syntax(syntax)
            if syntax.get('node') != 'type_ref' or not was_postfix and not any(
                    first(segment, 'type_arguments') for segment in children(syntax, 'type_segment')):
                return NotImplemented
            return constant(resolve(syntax))
        def supports(operand):
            operand = self.reference_syntax(operand)
            # A nested candidate gives supports its own immediate-substitution
            # boundary; only typed, causally dependent failures become false.
            with binder.probes.candidate() as probe:
                previous = active_environment[0]
                active_environment[0] = self.dependent_environment(previous)
                try:
                    with probe.substitution():
                        if operand.get('node') in {'identifier', 'type_ref', 'path', 'callable_path'}:
                            syntax = operand
                            if operand.get('node') in {'path', 'callable_path'}:
                                syntax = {'node': 'type_ref', 'children': [
                                    {'node': 'type_segment', 'children': [{'token': 'NAME', 'text': name}]}
                                    for name in tokens(operand) if name != '.']}
                            result = resolve(syntax)
                            return None if binder.argument_dependent(result) else True
                        # Constant operations use the single shared evaluator.
                        binder.resolve_constant(operand, scope, environment, origin, frame)
                        return True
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
        return check_clauses(declaration.syntax or {}, family=family,
            evaluate=lambda node: self.evaluate(node, declaration.parameter_scope, environment, origin, frame),
            error=lambda message, node: self.binder.fail(message, declaration.origin))
