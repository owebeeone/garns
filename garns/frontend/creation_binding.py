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
    SubstitutionFailureKind,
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
    def resolve_constant(self, node, scope, environment, origin, frame=None, expected=None):
        from ..values import Value, EvaluationError, EvaluationErrorCode
        from ..values.evaluator import evaluate
        def lookup(path):
            syntax = {'node': 'type_ref', 'children': []}
            for index, name in enumerate(path):
                if index:
                    syntax['children'].append({'token': 'DOT', 'text': '.'})
                syntax['children'].append({'node': 'type_segment', 'children': [
                    {'token': 'TYPE_NAME', 'text': name}]})
            argument = self.resolve(syntax, scope, environment, origin, frame)
            if isinstance(argument.value, Value):
                return argument.value
            if isinstance(argument.value, DependentMember) or argument.key[0] is ArgumentTag.DEPENDENT:
                raise EvaluationError(EvaluationErrorCode.DEPENDENT, 'unbound value argument')
            raise EvaluationError(EvaluationErrorCode.RUNTIME, 'argument is not a constant')
        try:
            value = evaluate(node, lookup, expected_type=expected)
            return TemplateArgument((ArgumentTag.VALUE, value.canonical_key), value)
        except EvaluationError as error:
            if error.code is EvaluationErrorCode.UNSUPPORTED:
                self.fail(error.message, origin, DiagnosticCode.UNSUPPORTED)
            self.substitution_failure(SubstitutionFailureKind.INVALID_TYPE, error.message, origin)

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
        self.active_aliases = set()
        self.argument_causes = []

    def fail(self, message, origin, code=DiagnosticCode.RESOLUTION, related=()):
        raise CreationFailure(code, message, origin, related)

    def substitution_failure(self, kind, message, origin, related=()):
        self.probes.fail(kind, message, origin, related)
        self.fail(message, origin, related=related)

    def resolve(self, node, scope, environment, origin, frame=None):
        if node is not None and node['node'] not in {'identifier', 'type_ref'}:
            return self.resolve_constant(node, scope, environment, origin, frame)
        if node is not None and node["node"] == "identifier":
            node = {
                "node": "type_ref",
                "children": ({"node": "type_segment", "children": node["children"]},),
            }
        if node is None or node["node"] != "type_ref":
            self.fail(
                "type-expression form is not yet supported by creation",
                origin,
                DiagnosticCode.UNSUPPORTED,
            )
        segments = children(node, "type_segment")
        if len(segments) > 1:
            if first(segments[-1], "type_arguments") is not None:
                self.fail(
                    "qualified generic application needs separate argument/capture scopes",
                    origin,
                    DiagnosticCode.UNSUPPORTED,
                )
            caller_frame = frame
            prefix = self.resolve(
                {"node": "type_ref", "children": segments[:-1]},
                scope,
                environment,
                origin,
                frame,
            )
            value = prefix.value
            name = tokens(segments[-1])[0]
            if (
                isinstance(value, TypeValue)
                and isinstance(value.constructor, tuple)
                and value.constructor[0] is ArgumentTag.PATTERN
            ):
                return TemplateArgument(
                    (ArgumentTag.DEPENDENT, value.constructor[1], (name,)),
                    DependentMember(value.constructor[1], (name,)),
                )
            if isinstance(value, DependentMember):
                path = value.path + (name,)
                return TemplateArgument(
                    (ArgumentTag.DEPENDENT, value.formal_id, path),
                    DependentMember(value.formal_id, path),
                )
            if isinstance(value, (Component, BoundModule)):
                definition = value.definition if isinstance(value, Component) else value
                frame = (
                    self.frame_for_component(value)
                    if isinstance(value, Component)
                    else None
                )
                scope = definition.selected_body.member_scope
                environment = definition.environment
                if name not in scope.names:
                    for candidate in (
                        definition.selected_body.parameter_scope,
                        definition.declaration.parameter_scope,
                    ):
                        if name in candidate.names:
                            scope = candidate
                            break
            elif isinstance(value, Member) and value.member_scope is not None:
                scope = value.member_scope
            else:
                self.substitution_failure(
                    SubstitutionFailureKind.WRONG_CATEGORY,
                    "qualified access requires a created component or member scope",
                    origin,
                )
            if name not in scope.names:
                self.substitution_failure(
                    SubstitutionFailureKind.MISSING_MEMBER,
                    f"unknown qualified member: {name}",
                    origin,
                )
            symbol = scope.lookup_local(name)
            if (
                isinstance(value, BoundModule)
                and isinstance(symbol, Member)
                and symbol.declaration_kind
                not in {MemberKind.TYPE_ALIAS, MemberKind.PRIMITIVE}
            ):
                self.fail(
                    "bound-definition nominal members require a canonical type adapter",
                    origin,
                    DiagnosticCode.UNSUPPORTED,
                )
            if symbol.visibility is not Visibility.PUBLIC:
                while caller_frame is not None and caller_frame is not frame:
                    caller_frame = caller_frame.enclosing
                if caller_frame is None:
                    self.substitution_failure(
                        SubstitutionFailureKind.INACCESSIBLE_MEMBER,
                        f"qualified member is not public: {name}",
                        origin,
                        (symbol.origin,),
                    )
            return self.resolve(
                {"node": "type_ref", "children": (segments[-1],)},
                scope,
                environment,
                origin,
                frame,
            )
        segment = segments[0]
        name = tokens(segment)[0]
        argument_nodes = children(first(segment, "type_arguments") or {})
        try:
            symbol = scope.lookup(name)
        except KeyError:
            if name not in BUILTINS:
                self.fail(f"unknown name: {name}", origin)
            arguments = tuple(
                self.resolve(n, scope, environment, origin, frame)
                for n in argument_nodes
            )
            if len(arguments) != BUILTINS[name]:
                self.fail(f"wrong argument count for {name}", origin)
            for argument in arguments:
                resource = (
                    isinstance(argument.value, Member)
                    and argument.value.declaration_kind is MemberKind.RESOURCE
                )
                if name == "identity":
                    if not resource or argument.key[-1] is None:
                        self.fail("identity requires a created resource target", origin)
                elif (
                    not isinstance(argument.value, (TypeValue, Member, DependentMember))
                    or resource
                ):
                    self.fail(f"{name} requires type arguments", origin)
            key = (ArgumentTag.TYPE, name, tuple(a.key for a in arguments))
            return TemplateArgument(key, TypeValue(name, arguments))
        owner_frame = self.declaring_frame(symbol, frame)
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
        if (
            isinstance(symbol, Member)
            and symbol.declaration_kind is MemberKind.TYPE_ALIAS
        ):
            if argument_nodes:
                self.fail(
                    "applied aliases are not yet supported",
                    origin,
                    DiagnosticCode.UNSUPPORTED,
                )
            key = (symbol.symbol_id, environment.semantic_key())
            if key in self.active_aliases:
                self.fail(
                    f"circular type alias: {name}",
                    origin,
                    DiagnosticCode.CYCLE,
                    (symbol.origin,),
                )
            self.active_aliases.add(key)
            try:
                with self.probes.definition_body():
                    return self.resolve(
                        symbol.declared_type_syntax,
                        symbol.declaration_scope,
                        environment,
                        origin,
                        frame,
                    )
            finally:
                self.active_aliases.remove(key)
        if isinstance(symbol, (Module, TemplateFamily)):
            if not argument_nodes:
                return TemplateArgument((ArgumentTag.MODULE, symbol.symbol_id), symbol)
            bound = self.bind(symbol, argument_nodes, scope, environment, origin, frame)
            return TemplateArgument((ArgumentTag.MODULE, bound.key), bound)
        if isinstance(symbol, Member):
            if argument_nodes or symbol.parameters:
                self.fail(
                    "templated member arguments are not yet supported",
                    origin,
                    DiagnosticCode.UNSUPPORTED,
                )
            if symbol.declaration_kind not in {
                MemberKind.PRIMITIVE,
                MemberKind.RECORD,
                MemberKind.ENUM,
                MemberKind.VALUE,
                MemberKind.RESOURCE,
            }:
                self.substitution_failure(
                    SubstitutionFailureKind.WRONG_CATEGORY,
                    f"{name} is not a supported type argument",
                    origin,
                    (symbol.origin,),
                )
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

    def bind(self, target, argument_nodes, scope, enclosing, origin, frame=None):
        module = target.primary if isinstance(target, TemplateFamily) else target
        if not isinstance(module, Module):
            self.fail("creation requires a module definition", origin)
        from .template_core import bind_formals
        bindings = {}
        def missing(formal):
            self.fail(f"missing template argument: {formal.name}", origin,
                      DiagnosticCode.MISSING_ARGUMENT, (formal.origin,))
        def extra():
            self.fail("too many template arguments", origin)
        def bind_one(formal, node, supplied, index):
            if formal.constraint_syntax is not None and formal.parameter_kind is not ParameterKind.VALUE:
                self.fail(f"constraint checking is not yet supported for {formal.name}",
                          origin, DiagnosticCode.UNSUPPORTED, (formal.origin,))
            current = BindingEnvironment(bindings, enclosing)
            arg_scope = scope if supplied else module.parameter_scope
            env = enclosing if supplied else current
            cause_start = len(self.argument_causes)
            if formal.parameter_kind is ParameterKind.VALUE and node.get('node') not in {'identifier','type_ref'}:
                expected = self.constant_parameter_type(formal, current, origin)
                argument = self.resolve_constant(node, arg_scope, env, origin, frame, expected)
            else:
                argument = self.resolve(node, arg_scope, env, origin, frame)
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
        bind_formals(module.parameters, argument_nodes, lambda f: f.default_syntax,
                     bind_one, missing, extra)
        environment = BindingEnvironment(bindings, enclosing)
        arguments = tuple(bindings[p.symbol_id].argument for p in module.parameters)
        request = Provenance(
            ProvenanceKind.CREATION,
            origin.site,
            origin.label,
            (origin,) + tuple(b.origin for b in bindings.values()),
        )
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

    def constant_parameter_type(self, formal, environment, origin):
        from ..values import ValueKind
        if formal.constraint_syntax is None:
            return None
        expected = self.resolve(formal.constraint_syntax, formal.declaration_scope, environment, origin)
        from ..values.types import constant_type_identity
        from ..values import EvaluationError
        def describe(typed):
            if isinstance(typed, DependentMember):
                return None
            if not isinstance(typed, TypeValue):
                self.fail('constant parameter needs a supported value type', origin, DiagnosticCode.UNSUPPORTED)
            return typed.constructor, tuple(a.value for a in typed.arguments)
        try:
            return constant_type_identity(expected.value, describe)
        except EvaluationError as error:
            self.fail(error.message, origin, DiagnosticCode.UNSUPPORTED)

    def check_kind(self, formal, argument, origin, environment=None):
        kind, value = formal.parameter_kind, argument.value
        if kind is ParameterKind.COMPONENT:
            valid = isinstance(value, Component)
        elif kind in {ParameterKind.MODULE, ParameterKind.MODULE_FAMILY}:
            if isinstance(value, Component):
                value = value.definition
                argument = TemplateArgument((ArgumentTag.MODULE, value.key), value)
            valid = isinstance(value, (Module, TemplateFamily, BoundModule))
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
        elif kind is ParameterKind.TYPE:
            valid = isinstance(value, TypeValue) or (
                isinstance(value, Member)
                and value.declaration_kind is not MemberKind.RESOURCE
            )
        elif kind is ParameterKind.VALUE:
            from ..values import Value, ValueKind, ListValue
            valid = isinstance(value, Value)
            if valid and formal.constraint_syntax is not None:
                expected = self.constant_parameter_type(formal, environment or BindingEnvironment(), origin)
                actual = ('list', value.element_type) if isinstance(value, ListValue) else value.kind
                valid = actual == expected
        else:
            self.fail(
                f"parameter kind {kind.value} is not yet supported",
                origin,
                DiagnosticCode.UNSUPPORTED,
            )
        from .template_core import accepts_kind
        from ..values import Value
        if isinstance(value, Component):
            actual_kind = 'component'
        elif isinstance(value, (Module, TemplateFamily, BoundModule)):
            actual_kind = 'module'
        elif isinstance(value, TypeValue):
            actual_kind = 'type_expression'
        elif isinstance(value, Value):
            actual_kind = 'value'
        elif isinstance(value, DependentMember):
            actual_kind = 'dependent'
        elif isinstance(value, Member):
            actual_kind = {MemberKind.RECORD:'record', MemberKind.VALUE:'value_type',
                           MemberKind.PRIMITIVE:'primitive', MemberKind.ENUM:'enum',
                           MemberKind.RESOURCE:'target'}.get(value.declaration_kind, 'unsupported')
        else:
            actual_kind = 'unsupported'
        formal_kind = 'family' if kind is ParameterKind.MODULE_FAMILY else kind.value
        valid = valid and accepts_kind(formal_kind, actual_kind)
        if not valid:
            self.fail(
                f"argument has the wrong kind for {formal.name}",
                origin,
                related=(formal.origin,),
            )
        return argument

    def select(self, *args, **kwargs):
        return SpecializationSelector(self).select(*args, **kwargs)
