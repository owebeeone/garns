"""Candidate declaration/instantiation data model, not wired into the resolver.

An AST collector populates declarations and lexical scopes. A later binder supplies
canonical arguments and chooses specializations. Definition memoization never owns
components. Host expressions remain syntax; collecting/binding does not evaluate them.
No parser, visibility checker, partial-pattern solver or expansion algorithm lives here.
"""
from __future__ import annotations

from abc import ABC, abstractmethod
from collections.abc import Hashable, Mapping
from dataclasses import dataclass, field
from pathlib import Path
from types import MappingProxyType
from typing import ClassVar
from uuid import UUID, uuid4

from .module_kinds import (DeclarationModifier, MemberKind, ModuleKind, ParameterKind,
                           ProvenanceKind, SymbolKind, Visibility)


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


@dataclass(eq=False, kw_only=True)
class Symbol(ABC):
    symbol_id: str  # Declaration identity, not an unqualified display name.
    name: str
    origin: Provenance
    visibility: Visibility = Visibility.PUBLIC
    exported: bool = False
    modifiers: frozenset[DeclarationModifier] = frozenset()
    declaration_scope: Scope | None = None

    def __post_init__(self) -> None:
        if not isinstance(self.visibility, Visibility):
            raise TypeError('visibility must be a Visibility enum')
        if not all(isinstance(item, DeclarationModifier) for item in self.modifiers):
            raise TypeError('modifiers must contain DeclarationModifier enums')

    @property
    @abstractmethod
    def symbol_kind(self) -> ModuleKind | SymbolKind | MemberKind:
        """The declaration category used by the collector/binder."""


@dataclass(eq=False)
class Scope:
    lexical_parent: Scope | None = None
    owner: Symbol | None = None
    names: dict[str, Symbol] = field(default_factory=dict)

    def declare(self, symbol: Symbol) -> None:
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
        super().__init__(f'duplicate declaration: {incoming.name}')
        self.previous = previous
        self.incoming = incoming


@dataclass(eq=False, kw_only=True)
class Parameter(Symbol):
    parameter_kind: ParameterKind
    visibility: Visibility = Visibility.PRIVATE
    constraint_syntax: Mapping[str, object] | None = None
    default_syntax: Mapping[str, object] | None = None
    syntax: Mapping[str, object] | None = None
    parameters: tuple[Parameter, ...] = ()

    def __post_init__(self) -> None:
        super().__post_init__()
        if not isinstance(self.parameter_kind, ParameterKind):
            raise TypeError('parameter_kind must be a ParameterKind enum')

    @property
    def public(self) -> bool:
        return self.visibility is Visibility.PUBLIC

    @property
    def symbol_kind(self) -> ModuleKind | SymbolKind | MemberKind:
        return SymbolKind.PARAMETER


@dataclass(eq=False, kw_only=True)
class Member(Symbol):
    declaration_kind: MemberKind
    syntax: Mapping[str, object] | None = None
    declared_type_syntax: Mapping[str, object] | None = None
    member_scope: Scope | None = None
    parameters: tuple[Parameter, ...] = ()
    members: list[Symbol] = field(default_factory=list, init=False)

    def __post_init__(self) -> None:
        super().__post_init__()
        if not isinstance(self.declaration_kind, MemberKind):
            raise TypeError('declaration_kind must be a MemberKind enum')
        if self.member_scope is not None:
            self.member_scope.owner = self

    def add_member(self, member: Symbol) -> None:
        if self.member_scope is None:
            raise ValueError('this declaration has no member scope')
        if member.name:
            self.member_scope.declare(member)
        self.members.append(member)

    @property
    def symbol_kind(self) -> ModuleKind | SymbolKind | MemberKind:
        return self.declaration_kind


@dataclass(eq=False, kw_only=True)
class Module(Symbol):
    """An ordinary module declaration. Its body is not a selected component."""
    module_kind: ClassVar[ModuleKind] = ModuleKind.MODULE
    declaration_scope: Scope
    parameters: tuple[Parameter, ...] = ()
    body_syntax: Mapping[str, object] | None = None
    syntax: Mapping[str, object] | None = None
    declaration_only: bool = False
    members: list[Symbol] = field(default_factory=list, init=False)
    parameter_scope: Scope = field(init=False)
    member_scope: Scope = field(init=False)

    def __post_init__(self) -> None:
        super().__post_init__()
        self.parameter_scope = Scope(self.declaration_scope, self)
        self.member_scope = Scope(self.parameter_scope, self)
        for parameter in self.parameters:
            parameter.declaration_scope = self.parameter_scope
            self.parameter_scope.declare(parameter)

    def add_member(self, member: Symbol) -> None:
        if member.name:
            self.member_scope.declare(member)
        self.members.append(member)

    @property
    def symbol_kind(self) -> ModuleKind | SymbolKind | MemberKind:
        return self.module_kind


@dataclass(eq=False, kw_only=True)
class World(Module):
    module_kind: ClassVar[ModuleKind] = ModuleKind.WORLD


@dataclass(eq=False, kw_only=True)
class Build(Module):
    module_kind: ClassVar[ModuleKind] = ModuleKind.BUILD


@dataclass(eq=False, kw_only=True)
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
    bindings: Mapping[str, ArgumentBinding] = field(default_factory=dict)
    enclosing: BindingEnvironment | None = None

    def __post_init__(self) -> None:
        if any(key != binding.formal.symbol_id for key, binding in self.bindings.items()):
            raise ValueError('binding keys must identify their formal declarations')
        object.__setattr__(self, 'bindings', MappingProxyType(dict(self.bindings)))

    def lookup(self, formal: Parameter) -> ArgumentBinding:
        environment: BindingEnvironment | None = self
        while environment is not None:
            if formal.symbol_id in environment.bindings:
                return environment.bindings[formal.symbol_id]
            environment = environment.enclosing
        raise KeyError(formal.symbol_id)

    def semantic_key(self) -> tuple[tuple[str, Hashable], ...]:
        values = dict(self.enclosing.semantic_key()) if self.enclosing else {}
        values.update((key, binding.argument.key) for key, binding in self.bindings.items())
        return tuple(sorted(values.items()))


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
    def select(self, family: TemplateFamily, arguments: tuple[TemplateArgument, ...],
               origin: Provenance) -> Module:
        """Choose a unique most-specific body, or report ambiguity/no body.

        Diagnostics retain the request origin and conflicting declaration origins.
        The primary body is a fallback only when defined and no partial matches.
        Pattern matching and constraint/type checking belong to the future binder.
        """


@dataclass(eq=False, kw_only=True)
class TemplateFamily(Symbol):
    primary: Module
    full: dict[tuple[Hashable, ...], Module] = field(default_factory=dict)
    partial: list[PartialSpecialization] = field(default_factory=list)
    selector: PartialSelector | None = None

    @property
    def symbol_kind(self) -> ModuleKind | SymbolKind | MemberKind:
        return SymbolKind.TEMPLATE

    def select(self, arguments: tuple[TemplateArgument, ...], origin: Provenance) -> Module:
        exact = self.full.get(tuple(argument.key for argument in arguments))
        if exact is not None:
            return exact
        if self.partial:
            if self.selector is None:
                raise NotImplementedError('partial-specialization selection needs a binder')
            return self.selector.select(self, arguments, origin)
        if self.primary.declaration_only:
            raise LookupError('no specialization body')
        return self.primary


@dataclass(frozen=True)
class DefinitionKey:
    declaration_id: str
    selected_body_id: str
    bindings: tuple[tuple[str, Hashable], ...]


@dataclass(frozen=True, eq=False)
class BoundModule:
    declaration: Module
    selected_body: Module
    environment: BindingEnvironment

    @property
    def key(self) -> DefinitionKey:
        return DefinitionKey(self.declaration.symbol_id, self.selected_body.symbol_id,
                             self.environment.semantic_key())


@dataclass
class DefinitionCache:
    """One resolution context; only completed bound definitions may be inserted.

    A cache hit does not supply creation provenance or allocate/reuse a component.
    The binder owns completion/cycle checks; this structure does not certify closure.
    """
    finished: dict[DefinitionKey, BoundModule] = field(default_factory=dict)

    def intern(self, definition: BoundModule) -> BoundModule:
        return self.finished.setdefault(definition.key, definition)


@dataclass(eq=False)
class Component:
    definition: BoundModule
    origin: Provenance
    owner: Component | None = None
    # Compilation-local owner identity, not a database/wire/migration identifier.
    identity: UUID = field(default_factory=uuid4, init=False)
    owned_children: dict[str, Component] = field(default_factory=dict, init=False)
    references: dict[str, Component] = field(default_factory=dict, init=False)

    def create_child(self, name: str, definition: BoundModule, origin: Provenance) -> Component:
        self._check_name(name)
        child = Component(definition, origin, self)
        self.owned_children[name] = child
        return child

    def share(self, name: str, component: Component) -> None:
        self._check_name(name)
        self.references[name] = component

    def _check_name(self, name: str) -> None:
        if name in self.owned_children or name in self.references:
            raise ValueError(f'duplicate component binding: {name}')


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
