"""Canonical binding for the standalone candidate creation pass.

Unsupported syntax and constraints fail explicitly. No expression execution or
mutation of frozen source specialization tables occurs here.
"""

from .instantiation_context import DiagnosticCode
from .creation_arguments import (
    ArgumentTag,
    TypeValue,
    CreationFailure,
    DependentMember,
    DependentExpression,
    SubstitutionFailureKind,
    SubstitutionFailure,
)
from .creation_probe import ProbeSupport
from .creation_selection import SpecializationSelector
from .model import children, first, tokens
from .module_kinds import MemberKind, ParameterKind, ProvenanceKind, Visibility
from .module_structures import (
    ArgumentBinding,
    BindingEnvironment,
    BoundModule,
    Component,
    Member,
    Module,
    Parameter,
    Provenance,
    TemplateArgument,
    TemplateFamily,
)
from ..values.evaluator import combine_dependence
from ..cst import reference_spine, scalar

BUILTINS = {
    name: 0
    for name in (
        "Integer",
        "Boolean",
        "Float64",
        "ExactNumber",
        "Text",
        "Bytes",
        "Unit",
    )
}
BUILTINS.update(
    {"list": 1, "set": 1, "object": 2, "optional": 1, "Patch": 1, "identity": 1}
)


class CreationBinder:
    def resolve_constant(self, node, scope, environment, origin, frame=None, expected=None,
                         expected_dependent=frozenset(), expected_pending=False):
        from ..values import Value, EvaluationError, EvaluationErrorCode
        from ..values.evaluator import evaluate, expression_dependence
        references = {}
        def lookup(path):
            argument = self.resolve_names(path, scope, environment, origin, frame, syntax=node)
            references[path] = argument.substituted
            if isinstance(argument.value, Value):
                return argument.value
            if (isinstance(argument.value, (DependentMember, DependentExpression)) or
                    argument.key[0] in {ArgumentTag.DEPENDENT, ArgumentTag.PATTERN}):
                raise EvaluationError(EvaluationErrorCode.DEPENDENT, 'unbound value argument')
            raise EvaluationError(EvaluationErrorCode.RUNTIME, 'argument is not a constant')
        try:
            value = evaluate(node, lambda path: self.probes.context.constant_lookup(lookup, path), expected_type=expected,
                dependence=lambda part: expression_dependence(part, references),
                expected_dependent=expected_dependent, can_defer=self.probes.context.can_reject,
                expected_pending=expected_pending,
                extension=lambda part: self.constant_application(part, scope, environment, origin, frame, references))
            return TemplateArgument((ArgumentTag.VALUE, value.canonical_key), value,
                                    substituted=combine_dependence(expected_dependent, *references.values()))
        except EvaluationError as error:
            from .creation_arguments import SubstitutionFailure
            if (isinstance(error.__cause__, SubstitutionFailure) and
                    self.probes.context.can_reject(error.dependent)):
                raise error.__cause__
            if error.code is EvaluationErrorCode.DEPENDENT:
                return self.pending_constant(node, scope, environment, origin, expected)
            if error.code is EvaluationErrorCode.UNSUPPORTED:
                self.fail(error.message, origin, DiagnosticCode.UNSUPPORTED)
            self.substitution_failure(SubstitutionFailureKind.INVALID_TYPE, error.message, origin,
                                      dependent=error.dependent)

    def constant_application(self, node, scope, environment, origin, frame, references=None):
        from ..values import Value, EvaluationError, EvaluationErrorCode
        view = reference_spine(node)
        if view is None:
            return NotImplemented
        if any(step.kind in {'call', 'index', 'without'} for step in view.steps):
            raise EvaluationError(EvaluationErrorCode.UNSUPPORTED,
                                  'unsupported constant reference operation')
        if not any(step.kind == 'application' for step in view.steps):
            return NotImplemented
        argument = self.resolve_reference(view, scope, environment, origin, frame)
        if references is not None:
            path = (view.name, *(step.name for step in view.steps if step.kind == 'member'))
            references[path] = argument.substituted
            references[path[:1]] = argument.substituted
        if isinstance(argument.value, Value):
            return argument.value
        if self.argument_dependent(argument):
            raise EvaluationError(EvaluationErrorCode.DEPENDENT, 'unbound value application')
        raise EvaluationError(EvaluationErrorCode.RUNTIME, 'application is not a constant', dependent=argument.substituted)

    def recovery_argument(self, formal, syntax, scope, environment, origin, dependent):
        """A failed formal remains pending while the shared scheduler checks siblings."""
        if formal is None or formal.parameter_kind is ParameterKind.VALUE:
            pending = self.pending_constant(syntax or (formal.syntax if formal else None),
                scope, environment, origin)
            return TemplateArgument(pending.key, pending.value, substituted=dependent)
        return TemplateArgument((ArgumentTag.PATTERN, formal.symbol_id),
            TypeValue((ArgumentTag.PATTERN, formal.symbol_id), pattern_kind=formal.parameter_kind),
            substituted=dependent)

    @staticmethod
    def pending_constant(node, scope, environment, origin, expected=None):
        pending = DependentExpression(node, scope, environment, expected)
        return TemplateArgument((ArgumentTag.DEPENDENT,
            origin.site, repr(node.get('span')), environment.semantic_key()), pending)

    def __init__(
        self,
        collection,
        lookup_creation,
        frame_for_component,
        record_reference,
        rejections,
    ):
        self.collection = collection
        self.lookup_creation = lookup_creation
        self.frame_for_component = frame_for_component
        self.probes = ProbeSupport(record_reference)
        self.record_reference = self.probes.record_reference
        self.rejections = rejections
        from .substitution_context import ExpansionGuard
        self.alias_expansion = ExpansionGuard()
        self.argument_causes = []
        from .creation_conditions import CreationConditions
        self.conditions = CreationConditions(self)

    def fail(self, message, origin, code=DiagnosticCode.RESOLUTION, related=()):
        raise CreationFailure(code, message, origin, related)

    def substitution_failure(self, kind, message, origin, related=(), *, dependent=None):
        self.probes.fail(kind, message, origin, related, dependent=dependent)
        self.fail(message, origin, related=related)

    def resolve(self, node, scope, environment, origin, frame=None, *, argument_context=None,
                _record_root=True, definition_dependent=frozenset()):
        if node is None:
            self.fail('missing argument syntax', origin, DiagnosticCode.UNSUPPORTED)
        node = scalar(node)
        if node.get('node') in {'optional_generic', 'prefix_optional'}:
            operand = children(node)[0]
            argument = self.resolve(operand, scope, environment, origin, frame)
            if not self.is_type_argument(argument):
                self.substitution_failure(SubstitutionFailureKind.WRONG_CATEGORY,
                    'optional requires a type argument', origin, dependent=argument.substituted)
            return TemplateArgument((ArgumentTag.TYPE, 'optional', (argument.key,)),
                                    TypeValue('optional', (argument,)), substituted=argument.substituted)
        view = reference_spine(node)
        if view is None:
            return self.resolve_constant(node, scope, environment, origin, frame)
        return self.resolve_reference(view, scope, environment, origin, frame,
            argument_context=argument_context, _record_root=_record_root,
            definition_dependent=definition_dependent)

    def resolve_names(self, names, scope, environment, origin, frame=None, *, syntax=None, _record_root=True):
        """Resolve an already-described lexical name path without manufacturing CST."""
        if not names:
            self.fail('empty reference name path', origin)
        node = syntax or {'node': 'reference_lookup', 'span': {}}
        result = self._resolve_named(names[0], (), node, scope, environment, origin, frame,
                                     _record_root=_record_root)
        for name in names[1:]:
            result = self._resolve_member(result, name, (), node, scope, environment, origin, frame)
        return result

    def resolve_reference(self, view, scope, environment, origin, frame=None, *, limit=None,
                          argument_context=None, _record_root=True, definition_dependent=frozenset()):
        actual = argument_context or (scope, environment, frame)
        steps = view.steps if limit is None else view.steps[:limit]
        index = 0
        if view.name is None:
            root = scalar(view.root)
            if root.get('node') == 'grouped':
                root = children(root)[0]
            result = self.resolve(root, scope, environment, origin, frame)
        else:
            arguments = ()
            if steps and steps[0].kind == 'application':
                arguments, index = steps[0].arguments, 1
            result = self._resolve_named(view.name, arguments, view.syntax, scope, environment,
                origin, frame, argument_context=actual, _record_root=_record_root,
                definition_dependent=definition_dependent)
        while index < len(steps):
            step = steps[index]
            if step.kind != 'member':
                self.fail('unsupported reference operation: '+step.kind, origin, DiagnosticCode.UNSUPPORTED)
            index += 1
            arguments = ()
            if index < len(steps) and steps[index].kind == 'application':
                arguments = steps[index].arguments
                index += 1
            result = self._resolve_member(result, step.name, arguments, view.syntax,
                scope, environment, origin, frame, argument_context=actual)
        return result

    def _resolve_member(self, prefix, name, argument_nodes, node, scope, environment, origin,
                        frame=None, *, argument_context=None):
        actual_scope, actual_environment, actual_frame = argument_context or (scope, environment, frame)
        caller_scope, caller_environment, caller_frame = scope, environment, frame
        value = prefix.value
        if isinstance(value, (Module, TemplateFamily)):
            value = self.bind(value, (), actual_scope, actual_environment, origin, actual_frame)
        prefix_dependent = combine_dependence(prefix.substituted,
            value.environment.substituted if isinstance(value, BoundModule) else None)
        if (isinstance(value, TypeValue) and isinstance(value.constructor, tuple) and
                value.constructor[0] is ArgumentTag.PATTERN):
            return TemplateArgument((ArgumentTag.DEPENDENT, value.constructor[1], (name,)),
                DependentMember(value.constructor[1], (name,)), substituted=prefix_dependent)
        if isinstance(value, DependentMember):
            path = value.path + (name,)
            return TemplateArgument((ArgumentTag.DEPENDENT, value.formal_id, path),
                DependentMember(value.formal_id, path), substituted=prefix_dependent)
        if isinstance(value, (Component, BoundModule)):
            definition = value.definition if isinstance(value, Component) else value
            if any(self.argument_dependent(binding.argument)
                   for binding in definition.environment.bindings.values()):
                return TemplateArgument((ArgumentTag.DEPENDENT, definition.key, tuple(tokens(node))),
                    DependentExpression(node, caller_scope, caller_environment), substituted=prefix_dependent)
            frame = (self.frame_for_component(value) if isinstance(value, Component) else
                     self.frame_for_component(prefix.key[2]) if len(prefix.key) > 2 and prefix.key[2] is not None else None)
            scope = definition.selected_body.member_scope or definition.selected_body.parameter_scope
            environment = definition.environment
            if name not in scope.names:
                for candidate in (definition.selected_body.parameter_scope, definition.declaration.parameter_scope):
                    if name in candidate.names:
                        scope = candidate
                        break
        elif isinstance(value, Member) and value.member_scope is not None:
            scope = value.member_scope
        else:
            self.substitution_failure(SubstitutionFailureKind.WRONG_CATEGORY,
                'qualified access requires a created component or member scope', origin,
                dependent=prefix_dependent)
        if name not in scope.names:
            self.substitution_failure(SubstitutionFailureKind.MISSING_MEMBER,
                'unknown qualified member: '+name, origin, dependent=prefix_dependent)
        symbol = scope.lookup_local(name)
        if symbol.visibility is not Visibility.PUBLIC:
            while caller_frame is not None and caller_frame is not frame:
                caller_frame = caller_frame.enclosing
            if caller_frame is None:
                self.substitution_failure(SubstitutionFailureKind.INACCESSIBLE_MEMBER,
                    'qualified member is not public: '+name, origin, (symbol.origin,),
                    dependent=prefix_dependent)
        result = self._resolve_named(name, argument_nodes, node, scope, environment, origin, frame,
            argument_context=(actual_scope, actual_environment, actual_frame),
            definition_dependent=prefix_dependent)
        return TemplateArgument(result.key, result.value,
                                substituted=combine_dependence(result.substituted, prefix_dependent))

    def _resolve_named(self, name, argument_nodes, node, scope, environment, origin, frame=None, *,
                       argument_context=None, _record_root=True, definition_dependent=frozenset()):
        actual_scope, actual_environment, actual_frame = argument_context or (scope, environment, frame)
        try:
            symbol = scope.lookup(name)
        except KeyError:
            if name not in BUILTINS:
                self.fail(f"unknown name: {name}", origin)
            from .template_core import bind_formals
            def builtin_argument(formal, syntax, supplied, index):
                argument = self.resolve(syntax, scope, environment, origin, frame)
                resource = (isinstance(argument.value, Member) and
                            argument.value.declaration_kind is MemberKind.RESOURCE)
                if name == 'identity':
                    if not resource or argument.key[-1] is None:
                        self.substitution_failure(SubstitutionFailureKind.WRONG_CATEGORY,
                            'identity requires a created resource target', origin,
                            dependent=argument.substituted)
                elif not self.is_type_argument(argument) or resource:
                    self.substitution_failure(SubstitutionFailureKind.WRONG_CATEGORY,
                        f'{name} requires type arguments', origin, dependent=argument.substituted)
                return argument
            def arity(*unused):
                self.substitution_failure(SubstitutionFailureKind.INVALID_TYPE,
                    f'wrong argument count for {name}', origin, dependent=definition_dependent)
            def recover_builtin(failure, formal, syntax, supplied, index):
                if not self.probes.context.can_reject(failure.dependent):
                    raise failure
                pending = self.pending_constant(syntax, scope, environment, origin)
                return TemplateArgument(pending.key, pending.value, substituted=failure.dependent)
            arguments = bind_formals(tuple(range(BUILTINS[name])), argument_nodes, lambda formal: None,
                builtin_argument, arity, arity, failure_types=(SubstitutionFailure,), recover=recover_builtin,
                inspect_extra=lambda syntax, index: self.resolve(syntax, scope, environment, origin, frame))
            key = (ArgumentTag.TYPE, name, tuple(a.key for a in arguments))
            return TemplateArgument(key, TypeValue(name, arguments),
                                    substituted=combine_dependence(*(a.substituted for a in arguments)))
        owner_frame = self.declaring_frame(symbol, frame)
        if _record_root:
            self.record_reference(symbol, owner_frame, origin)
        if isinstance(symbol, Parameter):
            if argument_nodes:
                self.fail(
                    "applying a module-family parameter is not yet supported",
                    origin,
                    DiagnosticCode.UNSUPPORTED,
                )
            try:
                binding = environment.lookup(symbol)
                self.argument_causes.append(binding.origin)
                return binding.argument
            except KeyError:
                self.fail(
                    f"unresolved enclosing argument: {name}",
                    origin,
                    related=(symbol.origin,),
                )
        if isinstance(symbol, Member) and symbol.declaration_kind is MemberKind.CREATE:
            if argument_nodes:
                self.fail("a component reference cannot take arguments", origin)
            component = self.lookup_creation(
                symbol, frame, existing_only=bool(self.probes.stack)
            )
            self.record_reference(symbol, self.frame_for_component(component), origin)
            return TemplateArgument.component(component)
        declaration = symbol.primary if isinstance(symbol, TemplateFamily) else symbol
        if isinstance(declaration, Member) and declaration.declaration_kind in {
                MemberKind.TYPE_ALIAS, MemberKind.NAME_ALIAS, MemberKind.ALIAS_TEMPLATE}:
            bound = self.bind(symbol, argument_nodes, scope, environment, origin, frame,
                              argument_context=(actual_scope, actual_environment, actual_frame),
                              definition_dependent=definition_dependent)
            selected = bound.selected_body
            key = bound.key
            guard = self.alias_expansion.enter(key,
                lambda: self.fail(f"circular type alias: {name}", origin,
                                  DiagnosticCode.CYCLE, (symbol.origin,)),
                lambda: self.fail('alias expansion exceeds supported depth', origin,
                                  DiagnosticCode.CYCLE, (symbol.origin,)))
            guard.__enter__()
            try:
                target = selected.declared_type_syntax
                if selected.declaration_kind is MemberKind.ALIAS_TEMPLATE:
                    target = next((n for n in reversed(children(selected.syntax))
                                   if n['node'] not in {'name', 'template_parameters'}), None)
                elif selected.declaration_kind is MemberKind.NAME_ALIAS:
                    target = selected.declared_type_syntax
                # `alias` is transparent; an ordinary selected type definition
                # establishes the same body barrier as other non-alias kinds.
                from contextlib import nullcontext
                boundary = (self.probes.definition_body()
                            if selected.declaration_kind is MemberKind.TYPE_ALIAS else nullcontext())
                with boundary:
                    result = self.resolve(
                        target,
                        selected.parameter_scope,
                        bound.environment,
                        origin,
                        frame,
                        )
                    return TemplateArgument(result.key, result.value,
                        substituted=combine_dependence(result.substituted, bound.environment.substituted))
            finally:
                guard.__exit__(None, None, None)
        if isinstance(declaration, Member) and declaration.declaration_kind is MemberKind.CONCEPT:
            from .conditions import condition_body
            bound = self.bind(symbol, argument_nodes, scope, environment, origin, frame,
                              argument_context=(actual_scope, actual_environment, actual_frame),
                              definition_dependent=definition_dependent)
            with self.alias_expansion.enter(('concept', bound.key),
                    lambda: self.fail('circular concept: '+name, origin, DiagnosticCode.CYCLE),
                    lambda: self.fail('concept expansion exceeds supported depth', origin, DiagnosticCode.CYCLE)):
                value = self.conditions.evaluate(condition_body(bound.selected_body.syntax),
                    bound.selected_body.parameter_scope, bound.environment, origin, frame)
            if value is None:
                return self.pending_constant(node, scope, environment, origin)
            return TemplateArgument((ArgumentTag.VALUE, value.canonical_key), value,
                                    substituted=bound.environment.substituted)
        if isinstance(declaration, Module):
            if not argument_nodes:
                return TemplateArgument((ArgumentTag.MODULE, symbol.symbol_id), symbol)
            bound = self.bind(symbol, argument_nodes, scope, environment, origin, frame,
                              argument_context=(actual_scope, actual_environment, actual_frame),
                              definition_dependent=definition_dependent)
            return TemplateArgument((ArgumentTag.MODULE, bound.key), bound,
                substituted=bound.environment.substituted)
        if isinstance(declaration, Member):
            if argument_nodes or declaration.parameters or any(children(declaration.syntax or {}, kind)
                    for kind in ('template_requires_clause', 'template_requires_all_clause')):
                bound = self.bind(symbol, argument_nodes, scope, environment, origin, frame,
                                  argument_context=(actual_scope, actual_environment, actual_frame),
                              definition_dependent=definition_dependent)
                return TemplateArgument((ArgumentTag.DECLARATION, bound.key,
                    owner_frame.item.component.identity if owner_frame else None), bound,
                    substituted=bound.environment.substituted)
            symbol = declaration
            captured = self.capture_environment(symbol, environment)
            if captured.bindings and symbol.declaration_kind is not MemberKind.RESOURCE:
                bound = BoundModule(symbol, symbol, captured)
                return TemplateArgument((ArgumentTag.DECLARATION, bound.key,
                    owner_frame.item.component.identity if owner_frame else None), bound,
                    substituted=bound.environment.substituted)
            return TemplateArgument(
                (
                    ArgumentTag.DECLARATION,
                    symbol.symbol_id,
                    owner_frame.item.component.identity if owner_frame else None,
                ),
                symbol,
            )
        self.fail(f"cannot resolve argument: {name}", origin)

    @staticmethod
    def declaring_frame(symbol, frame):
        scope = symbol.declaration_scope
        while scope is not None and not isinstance(scope.owner, Module):
            scope = scope.lexical_parent
        while frame is not None:
            if (
                scope is not None
                and scope.owner is frame.item.component.definition.selected_body
            ):
                return frame
            frame = frame.enclosing
        return None

    def bind(self, target, argument_nodes, scope, enclosing, origin, frame=None, *, argument_context=None, definition_dependent=frozenset(), _select=True):
        module = target.primary if isinstance(target, TemplateFamily) else target
        if not isinstance(module, (Module, Member)):
            self.fail("application requires a template definition", origin)
        actual_scope, actual_environment, actual_frame = argument_context or (scope, enclosing, frame)
        enclosing = self.capture_environment(module, enclosing)
        from .template_core import bind_formals
        bindings = {}
        def missing(formal):
            self.probes.fail(SubstitutionFailureKind.INVALID_TYPE,
                f"missing template argument: {formal.name}", origin, (formal.origin,),
                dependent=definition_dependent)
            self.fail(f"missing template argument: {formal.name}", origin,
                      DiagnosticCode.MISSING_ARGUMENT, (formal.origin,))
        def extra():
            self.substitution_failure(SubstitutionFailureKind.INVALID_TYPE,
                "too many template arguments", origin, dependent=definition_dependent)
        def bind_one(formal, node, supplied, index):
            if formal.constraint_syntax is not None and formal.parameter_kind is not ParameterKind.VALUE:
                self.fail(f"constraint checking is not yet supported for {formal.name}",
                          origin, DiagnosticCode.UNSUPPORTED, (formal.origin,))
            current = BindingEnvironment(bindings, enclosing)
            arg_scope = actual_scope if supplied else module.parameter_scope
            env = actual_environment if supplied else current
            cause_start = len(self.argument_causes)
            argument = self.resolve_formal_argument(formal, node, arg_scope, env, current,
                                                   origin, actual_frame if supplied else frame)
            argument = self.check_kind(formal, argument, origin, current)
            bindings[formal.symbol_id] = ArgumentBinding(
                formal,
                argument,
                Provenance(
                    ProvenanceKind.BINDING,
                    origin.site,
                    formal.name,
                    (origin, formal.origin) + tuple(self.argument_causes[cause_start:]),
                ),
            )
            return argument
        def recover(failure, formal, syntax, supplied, index):
            if not self.probes.context.can_reject(failure.dependent):
                raise failure
            argument = self.recovery_argument(formal, syntax, module.parameter_scope,
                BindingEnvironment(bindings, enclosing), origin, failure.dependent)
            if formal is None:
                return argument
            bindings[formal.symbol_id] = ArgumentBinding(formal, argument, formal.origin)
            return argument
        bind_formals(module.parameters, argument_nodes, lambda f: f.default_syntax,
                     bind_one, missing, extra, failure_types=(SubstitutionFailure,), recover=recover,
                     inspect_extra=lambda node, index: self.resolve(
                         node, actual_scope, actual_environment, origin, actual_frame))
        environment = BindingEnvironment(bindings, enclosing)
        arguments = tuple(bindings[p.symbol_id].argument for p in module.parameters)
        if not _select:
            return BoundModule(module, module, environment)
        request = Provenance(
            ProvenanceKind.CREATION,
            origin.site,
            origin.label,
            (origin,) + tuple(b.origin for b in bindings.values()),
        )
        from contextlib import nullcontext
        if isinstance(module, (Module, Member)):
            owner = self.declaring_frame(module, frame)
            key = ('selection', module.symbol_id, environment.semantic_key(),
                   owner.item.component.identity if owner else None)
            boundary = self.alias_expansion.enter(key,
                lambda: self.fail('circular template selection: '+module.name, origin, DiagnosticCode.CYCLE),
                lambda: self.fail('alias expansion exceeds supported depth', origin, DiagnosticCode.CYCLE))
        else:
            boundary = nullcontext()
        with boundary:
            selected, extra = self.select(target, arguments, environment, request, frame)
        if extra:
            environment = BindingEnvironment(extra, environment)
        if first(selected.syntax or {}, "base_spec"):
            self.fail(
                "inheritance expansion is not yet supported",
                origin,
                DiagnosticCode.UNSUPPORTED,
                (selected.origin,),
            )
        return BoundModule(module, selected, environment)

    @staticmethod
    def capture_environment(declaration, environment):
        captured = {}
        scope = declaration.declaration_scope
        while scope is not None:
            for formal in getattr(scope.owner, 'parameters', ()):
                try:
                    captured[formal.symbol_id] = environment.lookup(formal)
                except KeyError:
                    pass  # Still-dependent lexical captures remain unresolved.
            scope = scope.lexical_parent
        return BindingEnvironment(captured)

    def resolve_formal_argument(self, formal, node, scope, environment, bindings, origin, frame=None):
        if formal.parameter_kind is ParameterKind.VALUE and reference_spine(node) is None:
            expected, dependent = self.constant_parameter_type(formal, bindings, origin, with_dependence=True)
            return self.resolve_constant(node, scope, environment, origin, frame, expected, dependent,
                expected_pending=expected is None and formal.constraint_syntax is not None)
        argument = self.resolve(node, scope, environment, origin, frame)
        if formal.parameter_kind is ParameterKind.VALUE:
            from ..values import Value
            if isinstance(argument.value, Value):
                expected = self.constant_parameter_type(formal, bindings, origin)
                if expected is None and formal.constraint_syntax is not None:
                    # The referenced value is known, but its formal type still
                    # depends on a deduction variable. Replay with that type.
                    return self.pending_constant(node, scope, environment, origin)
        return argument

    def constant_parameter_type(self, formal, environment, origin, *, with_dependence=False):
        from ..values import ValueKind
        if formal.constraint_syntax is None:
            return (None, frozenset()) if with_dependence else None
        expected = self.resolve(formal.constraint_syntax, formal.declaration_scope, environment, origin)
        from ..values.types import constant_type_identity
        from ..values import EvaluationError
        def describe(typed):
            if isinstance(typed, DependentMember):
                return None
            if isinstance(typed, TypeValue) and typed.pattern_kind is not None:
                return None
            if not isinstance(typed, TypeValue):
                self.fail('constant parameter needs a supported value type', origin, DiagnosticCode.UNSUPPORTED)
            return typed.constructor, tuple(a.value for a in typed.arguments)
        try:
            identity = constant_type_identity(expected.value, describe)
            return (identity, expected.substituted) if with_dependence else identity
        except EvaluationError as error:
            self.fail(error.message, origin, DiagnosticCode.UNSUPPORTED)

    def check_kind(self, formal, argument, origin, environment=None):
        kind, value = formal.parameter_kind, argument.value
        constraint_dependent = frozenset()
        if isinstance(value, TypeValue) and value.pattern_kind is not None:
            from .template_core import accepts_kind
            if not accepts_kind(kind.value, value.pattern_kind.value):
                self.fail(f'argument has the wrong kind for {formal.name}', origin)
            return argument
        if kind is ParameterKind.COMPONENT:
            valid = isinstance(value, Component)
        elif kind in {ParameterKind.MODULE, ParameterKind.MODULE_FAMILY}:
            if isinstance(value, Component):
                value = value.definition
                argument = TemplateArgument((ArgumentTag.MODULE, value.key), value,
                                            substituted=argument.substituted)
            declaration = value.primary if isinstance(value, TemplateFamily) else (
                value.declaration if isinstance(value, BoundModule) else value)
            valid = isinstance(declaration, Module)
            if valid and kind is ParameterKind.MODULE_FAMILY:
                actual = (
                    ()
                    if isinstance(value, BoundModule)
                    else (
                        value.primary if isinstance(value, TemplateFamily) else value
                    ).parameters
                )
                if tuple(p.parameter_kind for p in actual) != tuple(
                    p.parameter_kind for p in formal.parameters
                ):
                    self.fail(
                        f"module family parameter kinds do not match {formal.name}",
                        origin,
                        related=(formal.origin,),
                    )
                if any(p.constraint_syntax is not None for p in formal.parameters):
                    self.fail(
                        "nested module-family constraints are not yet supported",
                        origin,
                        DiagnosticCode.UNSUPPORTED,
                    )
        elif kind in {ParameterKind.TYPE, ParameterKind.INTENT, ParameterKind.RECORD}:
            valid = isinstance(value, TypeValue) or (
                isinstance(value, Member)
                and value.declaration_kind is not MemberKind.RESOURCE
            ) or (isinstance(value, BoundModule) and isinstance(value.declaration, Member)
                  and value.declaration.declaration_kind is not MemberKind.RESOURCE)
        elif kind is ParameterKind.VALUE:
            from ..values import Value, ValueKind, ListValue
            valid = isinstance(value, (Value, DependentExpression))
            if isinstance(value, Value) and formal.constraint_syntax is not None:
                expected, constraint_dependent = self.constant_parameter_type(
                    formal, environment or BindingEnvironment(), origin, with_dependence=True)
                actual = ('list', value.element_type) if isinstance(value, ListValue) else value.kind
                valid = actual == expected
        else:
            valid = True  # The shared kind table below owns remaining categories.
        from .template_core import accepts_kind
        actual_kind = self.argument_kind(argument)
        formal_kind = 'family' if kind is ParameterKind.MODULE_FAMILY else kind.value
        valid = valid and accepts_kind(formal_kind, actual_kind)
        if not valid:
            message = (f"argument is not a supported type for {formal.name}" if kind is ParameterKind.TYPE
                       else f"argument has the wrong kind for {formal.name}")
            self.substitution_failure(SubstitutionFailureKind.WRONG_CATEGORY, message, origin,
                (formal.origin,), dependent=combine_dependence(argument.substituted, constraint_dependent))
        return argument

    @staticmethod
    def argument_kind(argument):
        from ..values import Value
        value = argument.value
        if isinstance(value, Component):
            return 'component'
        if isinstance(value, (DependentMember, DependentExpression)):
            return 'dependent'
        if isinstance(value, Value):
            return 'value'
        if isinstance(value, TypeValue):
            return value.pattern_kind.value if value.pattern_kind else 'type_expression'
        if isinstance(value, TemplateFamily):
            value = value.primary
        if isinstance(value, BoundModule):
            value = value.declaration
        if isinstance(value, Module):
            return 'module'
        if isinstance(value, Member):
            return {MemberKind.TYPE_ALIAS: 'type', MemberKind.VALUE: 'value_type',
                    MemberKind.RESOURCE: 'target', MemberKind.CONTEXTUAL: 'function'}.get(
                        value.declaration_kind, value.declaration_kind.value.removesuffix('_decl'))
        return 'unsupported'

    def is_type_argument(self, argument):
        from .template_core import accepts_kind
        return accepts_kind('type', self.argument_kind(argument))

    def select(self, *args, **kwargs):
        return SpecializationSelector(self).select(*args, **kwargs)

    @classmethod
    def argument_dependent(cls, argument):
        value = argument.value
        if isinstance(value, (DependentMember, DependentExpression)):
            return True
        if isinstance(value, TypeValue):
            return value.pattern_kind is not None or any(cls.argument_dependent(a) for a in value.arguments)
        return False

    def substitute_environment(self, environment, captures):
        from .template_core import substitute_tree
        def describe(argument):
            value = argument.value
            if isinstance(value, TypeValue):
                if isinstance(value.constructor, tuple) and value.constructor[0] is ArgumentTag.PATTERN:
                    return value.constructor[1], ()
                return None, value.arguments
            return None, ()
        def rebuild(argument, arguments):
            value = argument.value
            if isinstance(value, TypeValue) and arguments:
                return TemplateArgument((ArgumentTag.TYPE, value.constructor,
                                          tuple(a.key for a in arguments)),
                                         TypeValue(value.constructor, arguments),
                                         substituted=combine_dependence(argument.substituted,
                                                                        *(a.substituted for a in arguments)))
            return argument
        bindings = {key: ArgumentBinding(binding.formal,
            substitute_tree(binding.argument, captures, describe, rebuild), binding.origin)
            for key, binding in environment.bindings.items()}
        enclosing = (self.substitute_environment(environment.enclosing, captures)
                     if environment.enclosing else None)
        return BindingEnvironment(bindings, enclosing)
