"""Candidate declaration/instantiation data model, not wired into the resolver.

An AST collector populates declarations and lexical scopes. A later binder supplies
canonical arguments and chooses specializations. Definition memoization never owns
components. Host expressions remain syntax; collecting/binding does not evaluate them.
No parser, visibility checker, partial-pattern solver or expansion algorithm lives here.
"""

from __future__ import annotations

from abc import ABC, abstractmethod
from collections.abc import Hashable, Mapping
from pathlib import Path
from typing import ClassVar
from uuid import UUID, uuid4
from yidl_dataclass import dataclass, field, const, initvar

from .module_kinds import (
    DeclarationModifier,
    MemberKind,
    ModuleKind,
    ParameterKind,
    ProvenanceKind,
    SymbolKind,
    Visibility,
    StructureRole,
)
from .scope_class import scopeclass, freeze_scope, require_collecting
from .module_policies import (
    require_enum,
    modifier_values,
    freeze_sequence,
    freeze_mapping,
    freeze_syntax,
    binding_snapshot,
    binding_keys_valid,
    freeze_environment,
    freeze_partials,
)


@dataclass(frozen=True)
class SourceSpan:
    file: Path
    line: int
    column: int
    end_line: int | None = None
    end_column: int | None = None


@dataclass(frozen=True, eq=False)
class Provenance:
    """An explanation edge/node; causes may branch across supplied arguments."""

    kind: ProvenanceKind
    site: SourceSpan
    label: str
    causes: tuple[Provenance, ...] = ()


@scopeclass(role=StructureRole.DECLARATION, key=("symbol_id",), kw_only=True)
class Symbol(ABC):
    symbol_id: str = const()  # Declaration identity, not a display name.
    name: str
    origin: Provenance
    visibility: Visibility = field(
        default=Visibility.PUBLIC, converter=require_enum(Visibility)
    )
    exported: bool = False
    modifiers: frozenset[DeclarationModifier] = field(
        default=frozenset(), converter=modifier_values
    )
    declaration_scope: Scope | None = field(default=None, freeze=freeze_scope)

    @property
    @abstractmethod
    def symbol_kind(self) -> ModuleKind | SymbolKind | MemberKind:
        """The declaration category used by the collector/binder."""


@scopeclass(role=StructureRole.LEXICAL_SCOPE, key=("identity",))
class Scope:
    lexical_parent: Scope | None = field(default=None, freeze=freeze_scope)
    owner: Symbol | None = field(default=None, freeze=freeze_scope)
    names: Mapping[str, Symbol] = field(default_factory=dict, freeze=freeze_mapping)
    identity: UUID = const(default_factory=uuid4, init=False)

    def declare(self, symbol: Symbol) -> None:
        require_collecting(self)
        if symbol.name in self.names:
            raise DuplicateName(self.names[symbol.name], symbol)
        self.names[symbol.name] = symbol

    def lookup(self, name: str) -> Symbol:
        """Lexical lookup only: imports, inheritance and access checks are separate."""
        scope: Scope | None = self
        while scope is not None:
            if name in scope.names:
                return scope.names[name]
            scope = scope.lexical_parent
        raise KeyError(name)

    def lookup_local(self, name: str) -> Symbol:
        return self.names[name]


class DuplicateName(ValueError):
    def __init__(self, previous: Symbol, incoming: Symbol):
        super().__init__(f"duplicate declaration: {incoming.name}")
        self.previous = previous
        self.incoming = incoming


@scopeclass(role=StructureRole.DECLARATION, key=("symbol_id",), kw_only=True)
class Parameter(Symbol):
    parameter_kind: ParameterKind = field(converter=require_enum(ParameterKind))
    visibility: Visibility = field(
        default=Visibility.PRIVATE, converter=require_enum(Visibility)
    )
    constraint_syntax: Mapping[str, object] | None = field(
        default=None, freeze=freeze_syntax
    )
    default_syntax: Mapping[str, object] | None = field(
        default=None, freeze=freeze_syntax
    )
    syntax: Mapping[str, object] | None = field(default=None, freeze=freeze_syntax)
    parameters: tuple[Parameter, ...] = field(default=(), freeze=freeze_sequence)

    @property
    def public(self) -> bool:
        return self.visibility is Visibility.PUBLIC

    @property
    def symbol_kind(self) -> ModuleKind | SymbolKind | MemberKind:
        return SymbolKind.PARAMETER


@scopeclass(role=StructureRole.DECLARATION, key=("symbol_id",), kw_only=True)
class Member(Symbol):
    declaration_kind: MemberKind = field(converter=require_enum(MemberKind))
    syntax: Mapping[str, object] | None = field(default=None, freeze=freeze_syntax)
    declared_type_syntax: Mapping[str, object] | None = field(
        default=None, freeze=freeze_syntax
    )
    member_scope: Scope | None = field(default=None, freeze=freeze_scope)
    parameters: tuple[Parameter, ...] = field(default=(), freeze=freeze_sequence)
    members: list[Symbol] = field(
        default_factory=list, init=False, freeze=freeze_sequence
    )
    scope_owner_link: None = initvar(
        init=False,
        default_factory=lambda member_scope, self: self._attach_member_owner(member_scope),
        allow_self_factory=True,
    )

    def _attach_member_owner(self, member_scope: Scope | None) -> None:
        """Attach the scope after its explicit factory dependency is ready."""
        if member_scope is not None:
            member_scope.owner = self

    def add_member(self, member: Symbol) -> None:
        require_collecting(self)
        if self.member_scope is None:
            raise ValueError("this declaration has no member scope")
        if member.name:
            self.member_scope.declare(member)
        self.members.append(member)

    @property
    def symbol_kind(self) -> ModuleKind | SymbolKind | MemberKind:
        return self.declaration_kind

    @property
    def parameter_scope(self) -> Scope:
        return self.member_scope.lexical_parent if self.member_scope else self.declaration_scope

    @property
    def declaration_only(self) -> bool:
        return False


@scopeclass(role=StructureRole.DECLARATION, key=("symbol_id",), kw_only=True)
class Module(Symbol):
    """An ordinary module declaration. Its body is not a selected component."""

    module_kind: ClassVar[ModuleKind] = ModuleKind.MODULE
    declaration_scope: Scope = field(freeze=freeze_scope)
    parameters: tuple[Parameter, ...] = field(default=(), freeze=freeze_sequence)
    body_syntax: Mapping[str, object] | None = field(default=None, freeze=freeze_syntax)
    syntax: Mapping[str, object] | None = field(default=None, freeze=freeze_syntax)
    declaration_only: bool = False
    members: list[Symbol] = field(
        default_factory=list, init=False, freeze=freeze_sequence
    )
    parameter_scope: Scope = field(
        init=False,
        default_factory=lambda declaration_scope, parameters, self: self._build_parameter_scope(
            declaration_scope, parameters
        ),
        allow_self_factory=True,
        freeze=freeze_scope,
    )
    member_scope: Scope = field(
        init=False,
        default_factory=lambda parameter_scope, self: self._build_member_scope(parameter_scope),
        allow_self_factory=True,
        freeze=freeze_scope,
    )

    def _build_parameter_scope(
        self, declaration_scope: Scope, parameters: tuple[Parameter, ...]
    ) -> Scope:
        scope = Scope(declaration_scope, self)
        for parameter in parameters:
            parameter.declaration_scope = scope
            scope.declare(parameter)
        return scope

    def _build_member_scope(self, parameter_scope: Scope) -> Scope:
        return Scope(parameter_scope, self)

    def add_member(self, member: Symbol) -> None:
        require_collecting(self)
        if member.name:
            self.member_scope.declare(member)
        self.members.append(member)

    @property
    def symbol_kind(self) -> ModuleKind | SymbolKind | MemberKind:
        return self.module_kind


@scopeclass(role=StructureRole.DECLARATION, key=("symbol_id",), kw_only=True)
class World(Module):
    module_kind: ClassVar[ModuleKind] = ModuleKind.WORLD


@scopeclass(role=StructureRole.DECLARATION, key=("symbol_id",), kw_only=True)
class Build(Module):
    module_kind: ClassVar[ModuleKind] = ModuleKind.BUILD


@scopeclass(role=StructureRole.DECLARATION, key=("symbol_id",), kw_only=True)
class Deployment(Module):
    module_kind: ClassVar[ModuleKind] = ModuleKind.DEPLOYMENT


@dataclass(frozen=True)
class TemplateArgument:
    """The binder supplies canonical type/value identity, not display spelling.

    Keys for applied types/definitions include their bound and captured arguments.
    Component arguments must retain their selected component identity.
    """

    key: Hashable
    value: object = field(compare=False, hash=False)
    substituted: frozenset = field(default=frozenset(), compare=False, hash=False)

    @classmethod
    def component(cls, component: Component) -> TemplateArgument:
        return cls((ParameterKind.COMPONENT, component.identity), component)


@dataclass(frozen=True)
class ArgumentBinding:
    formal: Parameter
    argument: TemplateArgument
    origin: Provenance


@dataclass(frozen=True)
class BindingEnvironment:
    """Bound formals use declaration IDs, so identically named captures stay distinct."""

    bindings: Mapping[str, ArgumentBinding] = field(
        default_factory=dict, converter=binding_snapshot, validator=binding_keys_valid
    )
    enclosing: BindingEnvironment | None = None

    def lookup(self, formal: Parameter) -> ArgumentBinding:
        environment: BindingEnvironment | None = self
        while environment is not None:
            if formal.symbol_id in environment.bindings:
                return environment.bindings[formal.symbol_id]
            environment = environment.enclosing
        raise KeyError(formal.symbol_id)

    def semantic_key(self) -> tuple[tuple[str, Hashable], ...]:
        values = dict(self.enclosing.semantic_key()) if self.enclosing else {}
        values.update(
            (key, binding.argument.key) for key, binding in self.bindings.items()
        )
        return tuple(sorted(values.items()))

    @property
    def substituted(self):
        inherited = self.enclosing.substituted if self.enclosing else frozenset()
        return inherited.union(*(binding.argument.substituted for binding in self.bindings.values()))


@dataclass(frozen=True)
class ParameterPattern:
    formal: Parameter


@dataclass(frozen=True)
class AppliedPattern:
    constructor_id: str
    arguments: tuple[ParameterPattern | AppliedPattern, ...] = ()


@dataclass(frozen=True)
class PartialSpecialization:
    patterns: tuple[ParameterPattern | AppliedPattern, ...]
    body: Module
    origin: Provenance


class PartialSelector(ABC):
    @abstractmethod
    def select(
        self,
        family: TemplateFamily,
        arguments: tuple[TemplateArgument, ...],
        origin: Provenance,
    ) -> Module:
        """Choose a unique most-specific body, or report ambiguity/no body.

        Diagnostics retain the request origin and conflicting declaration origins.
        The primary body is a fallback only when defined and no partial matches.
        Pattern matching and constraint/type checking belong to the future binder.
        """


@scopeclass(role=StructureRole.DECLARATION, key=("symbol_id",), kw_only=True)
class TemplateFamily(Symbol):
    primary: Module | Member = field(freeze=freeze_scope)
    full: Mapping[tuple[Hashable, ...], Module] = field(
        default_factory=dict, freeze=freeze_mapping
    )
    partial: list[PartialSpecialization] = field(
        default_factory=list, freeze=freeze_partials
    )
    selector: PartialSelector | None = None

    @property
    def symbol_kind(self) -> ModuleKind | SymbolKind | MemberKind:
        return SymbolKind.TEMPLATE

    def select(
        self, arguments: tuple[TemplateArgument, ...], origin: Provenance
    ) -> Module:
        exact = self.full.get(tuple(argument.key for argument in arguments))
        if exact is not None:
            return exact
        if self.partial:
            if self.selector is None:
                raise NotImplementedError(
                    "partial-specialization selection needs a binder"
                )
            return self.selector.select(self, arguments, origin)
        if self.primary.declaration_only:
            raise LookupError("no specialization body")
        return self.primary


@dataclass(frozen=True)
class DefinitionKey:
    declaration_id: str
    selected_body_id: str
    bindings: tuple[tuple[str, Hashable], ...]


@scopeclass(role=StructureRole.BOUND, key=lambda value: value.key)
class BoundModule:
    declaration: Module | Member = const(freeze=freeze_scope)
    selected_body: Module | Member = const(freeze=freeze_scope)
    environment: BindingEnvironment = const(freeze=freeze_environment)

    @property
    def key(self) -> DefinitionKey:
        return DefinitionKey(
            self.declaration.symbol_id,
            self.selected_body.symbol_id,
            self.environment.semantic_key(),
        )


@dataclass
class DefinitionCache:
    """One resolution context; only completed bound definitions may be inserted.

    A cache hit does not supply creation provenance or allocate/reuse a component.
    The binder owns completion/cycle checks; this structure does not certify closure.
    """

    finished: dict[DefinitionKey, BoundModule] = field(default_factory=dict)

    def intern(self, definition: BoundModule) -> BoundModule:
        definition.freeze()
        return self.finished.setdefault(definition.key, definition)


@scopeclass(role=StructureRole.COMPONENT, key=("identity",))
class Component:
    definition: BoundModule = const(freeze=freeze_scope)
    origin: Provenance
    owner: Component | None = field(default=None, freeze=freeze_scope)
    # Compilation-local owner identity, not a database/wire/migration identifier.
    identity: UUID = const(default_factory=uuid4, init=False)
    owned_children: Mapping[str, Component] = field(
        default_factory=dict, init=False, freeze=freeze_mapping
    )
    references: Mapping[str, Component] = field(
        default_factory=dict, init=False, freeze=freeze_mapping
    )

    def create_child(
        self, name: str, definition: BoundModule, origin: Provenance
    ) -> Component:
        self._check_name(name)
        child = Component(definition, origin, self)
        self.owned_children[name] = child
        return child

    def share(self, name: str, component: Component) -> None:
        self._check_name(name)
        self.references[name] = component

    def _check_name(self, name: str) -> None:
        require_collecting(self)
        if name in self.owned_children or name in self.references:
            raise ValueError(f"duplicate component binding: {name}")


@dataclass(frozen=True)
class BoundReference:
    """A resolved use of a declaration; not a wrapper in the symbol table.

    Its component carries resource ownership, its environment carries substitution,
    and its origin belongs to this use even when the definition came from a cache.
    """

    symbol: Symbol
    environment: BindingEnvironment
    origin: Provenance
    component: Component | None = None
