"""Canonical binding for the standalone candidate creation pass.

Unsupported syntax and constraints fail explicitly. No expression execution or
mutation of frozen source specialization tables occurs here.
"""

from enum import Enum
from yidl_dataclass import dataclass

from .instantiation_context import DiagnosticCode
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


class ArgumentTag(Enum):
    TYPE = "type"
    DECLARATION = "declaration"
    MODULE = "module"
    PATTERN = "pattern"


@dataclass(frozen=True)
class TypeValue:
    constructor: str | tuple[ArgumentTag, str]
    arguments: tuple[TemplateArgument, ...] = ()


class CreationFailure(ValueError):
    def __init__(self, code, message, origin, related=()):
        super().__init__(message)
        self.code, self.origin, self.related = code, origin, tuple(related)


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
    def __init__(
        self, collection, lookup_creation, frame_for_component, record_reference
    ):
        self.collection = collection
        self.lookup_creation = lookup_creation
        self.frame_for_component = frame_for_component
        self.record_reference = record_reference
        self.active_aliases = set()
        self.argument_causes = []

    def fail(self, message, origin, code=DiagnosticCode.RESOLUTION, related=()):
        raise CreationFailure(code, message, origin, related)

    def resolve(self, node, scope, environment, origin, frame=None):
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
            if isinstance(value, Component):
                frame = self.frame_for_component(value)
                scope = value.definition.selected_body.member_scope
                environment = value.definition.environment
            elif isinstance(value, Member) and value.member_scope is not None:
                scope = value.member_scope
            else:
                self.fail(
                    "qualified access requires a created component or member scope",
                    origin,
                )
            name = tokens(segments[-1])[0]
            if name not in scope.names:
                self.fail(f"unknown qualified member: {name}", origin)
            symbol = scope.lookup_local(name)
            if symbol.visibility is not Visibility.PUBLIC:
                while caller_frame is not None and caller_frame is not frame:
                    caller_frame = caller_frame.enclosing
                if caller_frame is None:
                    self.fail(f"qualified member is not public: {name}", origin)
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
                elif not isinstance(argument.value, (TypeValue, Member)) or resource:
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
            component = self.lookup_creation(symbol, frame)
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
                self.fail(f"{name} is not a supported type argument", origin)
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
        if len(argument_nodes) > len(module.parameters):
            self.fail("too many template arguments", origin)
        bindings = {}
        for index, formal in enumerate(module.parameters):
            if formal.constraint_syntax is not None:
                self.fail(
                    f"constraint checking is not yet supported for {formal.name}",
                    origin,
                    DiagnosticCode.UNSUPPORTED,
                    (formal.origin,),
                )
            if index < len(argument_nodes):
                node, arg_scope, env = argument_nodes[index], scope, enclosing
            elif formal.default_syntax is not None:
                node, arg_scope = formal.default_syntax, module.parameter_scope
                env = BindingEnvironment(bindings, enclosing)
            else:
                self.fail(
                    f"missing template argument: {formal.name}",
                    origin,
                    DiagnosticCode.MISSING_ARGUMENT,
                    (formal.origin,),
                )
            cause_start = len(self.argument_causes)
            argument = self.resolve(node, arg_scope, env, origin, frame)
            argument = self.check_kind(formal, argument, origin)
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
        environment = BindingEnvironment(bindings, enclosing)
        arguments = tuple(bindings[p.symbol_id].argument for p in module.parameters)
        selected, extra = self.select(target, arguments, environment, origin, frame)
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

    def check_kind(self, formal, argument, origin):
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
        else:
            self.fail(
                f"parameter kind {kind.value} is not yet supported",
                origin,
                DiagnosticCode.UNSUPPORTED,
            )
        if not valid:
            self.fail(
                f"argument has the wrong kind for {formal.name}",
                origin,
                related=(formal.origin,),
            )
        return argument

    def select(self, target, arguments, environment, origin, frame=None):
        module = target.primary if isinstance(target, TemplateFamily) else target
        candidates = []
        for declaration in self.collection.specializations:
            segments = children(declaration.target_syntax, "type_segment")
            if len(segments) != 1:
                self.fail(
                    "qualified specialization targets are not yet supported",
                    origin,
                    DiagnosticCode.UNSUPPORTED,
                    (declaration.origin,),
                )
            try:
                family = declaration.declaration_scope.lookup(tokens(segments[0])[0])
            except KeyError:
                continue
            if family is not target:
                continue
            if any(
                p.parameter_kind is not ParameterKind.TYPE
                or p.constraint_syntax is not None
                for p in declaration.body.parameters
            ):
                self.fail(
                    "specialization pattern constraints/kinds are not yet supported",
                    origin,
                    DiagnosticCode.UNSUPPORTED,
                    (declaration.origin,),
                )
            pattern_bindings = {
                p.symbol_id: ArgumentBinding(
                    p,
                    TemplateArgument(
                        (ArgumentTag.PATTERN, p.symbol_id),
                        TypeValue((ArgumentTag.PATTERN, p.symbol_id)),
                    ),
                    p.origin,
                )
                for p in declaration.body.parameters
            }
            patterns = tuple(
                self.resolve(
                    n,
                    declaration.body.parameter_scope,
                    BindingEnvironment(pattern_bindings, environment),
                    declaration.origin,
                    frame,
                )
                for n in children(first(segments[0], "type_arguments") or {})
            )
            captures = {}
            if len(patterns) == len(arguments) and all(
                self.match(p, a, captures) for p, a in zip(patterns, arguments)
            ):
                candidates.append((patterns, declaration, captures))
        winners = [
            candidate
            for candidate in candidates
            if not any(
                self.subsumes(candidate[0], other[0])
                and not self.subsumes(other[0], candidate[0])
                for other in candidates
                if other is not candidate
            )
        ]
        if len(winners) > 1:
            self.fail(
                "ambiguous specialization",
                origin,
                related=tuple(c[1].origin for c in winners),
            )
        if winners:
            _, declaration, captures = winners[0]
            extra = {
                p.symbol_id: ArgumentBinding(
                    p,
                    captures[p.symbol_id],
                    Provenance(
                        ProvenanceKind.BINDING,
                        origin.site,
                        p.name,
                        (origin, declaration.origin, p.origin),
                    ),
                )
                for p in declaration.body.parameters
                if p.symbol_id in captures
            }
            if len(extra) != len(declaration.body.parameters):
                self.fail(
                    "specialization has undeduced parameters",
                    origin,
                    related=(declaration.origin,),
                )
            return declaration.body, extra
        if isinstance(target, TemplateFamily) and (target.full or target.partial):
            self.fail(
                "pre-registered specialization tables need a canonical adapter",
                origin,
                DiagnosticCode.UNSUPPORTED,
            )
        return module, {}

    @staticmethod
    def match(pattern, argument, captures):
        if isinstance(pattern.value, TypeValue):
            constructor = pattern.value.constructor
            if isinstance(constructor, tuple) and constructor[0] is ArgumentTag.PATTERN:
                previous = captures.setdefault(constructor[1], argument)
                return previous.key == argument.key
            if isinstance(argument.value, TypeValue):
                return (
                    constructor == argument.value.constructor
                    and len(pattern.value.arguments) == len(argument.value.arguments)
                    and all(
                        CreationBinder.match(p, a, captures)
                        for p, a in zip(
                            pattern.value.arguments, argument.value.arguments
                        )
                    )
                )
        return pattern.key == argument.key

    @classmethod
    def subsumes(cls, general, specific):
        captures = {}
        return len(general) == len(specific) and all(
            cls.match(p, a, captures) for p, a in zip(general, specific)
        )
