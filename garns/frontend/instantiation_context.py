"""Candidate creation inventory and diagnostics, independent of syntax resolution.

Callers supply selected bound definitions and resolved uses. This does not infer
policy attachment from an ordinary call, solve constraints, or crawl the CST.
"""

from enum import Enum
from uuid import UUID, uuid4

from yidl_dataclass import const, dataclass, field

from .module_kinds import StructureRole, MemberKind
from .creation_arguments import SubstitutionFailureKind
from .module_policies import freeze_mapping, freeze_sequence, require_enum
from .module_structures import BoundModule, Component, Member, Provenance, Symbol
from .scope_class import freeze_scope, require_collecting, scopeclass


class UseKind(Enum):
    REFERENCE = "reference"
    QUERY = "query"
    WRITE = "write"
    RELATIONSHIP = "relationship"
    EXPORT = "export"
    ATTACHMENT = "attachment"


class Severity(Enum):
    ERROR = "error"
    WARNING = "warning"


class DiagnosticCode(Enum):
    RESOLUTION = "E_INSTANTIATE_RESOLUTION"
    UNSUPPORTED = "E_INSTANTIATE_UNSUPPORTED"
    CYCLE = "E_INSTANTIATE_CYCLE"
    LIMIT = "E_INSTANTIATE_LIMIT"
    MISSING_ARGUMENT = "E_INSTANTIATE_ARGUMENT"
    NO_BODY = "E_INSTANTIATE_BODY"
    MISSING_BINDING = "E_INSTANTIATE_BINDING"
    UNUSED = "W_INSTANTIATE_UNUSED"


class RejectionKind(Enum):
    PATTERN = "pattern_mismatch"
    UNDEDUCED = "undeduced_parameters"
    SUBSTITUTION = "substitution_failure"


@dataclass(frozen=True)
class CandidateRejection:
    request: Provenance
    candidate: Provenance
    kind: RejectionKind = field(converter=require_enum(RejectionKind))
    reason: str
    failure_origin: Provenance
    related: tuple[Provenance, ...] = ()
    substitution_kind: SubstitutionFailureKind | None = None
    signature: str | None = None


@dataclass(frozen=True)
class InstantiationDiagnostic:
    code: DiagnosticCode
    severity: Severity
    message: str
    origin: Provenance
    related: tuple[Provenance, ...] = ()


@dataclass(frozen=True)
class Use:
    target: UUID
    kind: UseKind = field(converter=require_enum(UseKind))
    origin: Provenance


@dataclass(frozen=True)
class CreationPathPart:
    name: str
    declaration_id: str
    selected_body_id: str
    arguments: tuple


@scopeclass(role=StructureRole.INSTANTIATION, key=("identity",))
class InstantiatedObject:
    """A schema occurrence, not an application runtime value."""

    component: Component = const(freeze=freeze_scope)
    name: str = const()
    declaration: Symbol = const(freeze=freeze_scope)
    parent: "InstantiatedObject | None" = field(default=None, freeze=freeze_scope)
    identity: UUID = const(default_factory=uuid4, init=False)

    def path(self) -> tuple[CreationPathPart, ...]:
        prefix = self.parent.path() if self.parent is not None else ()
        definition = self.component.definition
        declaration_id = (
            definition.declaration.symbol_id
            if self.declaration is definition.selected_body
            else self.declaration.symbol_id
        )
        return prefix + (
            CreationPathPart(
                self.name,
                declaration_id,
                definition.selected_body.symbol_id,
                definition.environment.semantic_key(),
            ),
        )


@dataclass(frozen=True)
class RequiredBinding:
    owner: UUID
    name: str
    origin: Provenance


@dataclass(frozen=True)
class Attachment:
    requirement: RequiredBinding
    target: UUID
    origin: Provenance


@dataclass(frozen=True)
class InstantiationStatistics:
    objects: int
    components: int
    uses: int
    unused: int
    required_bindings: int
    missing_bindings: int
    errors: int


@scopeclass(role=StructureRole.INSTANTIATION, key=("identity",))
class InstantiationContext:
    """Collect one result, derive diagnostics, then seal the whole graph.

    Unused findings deliberately cover every registered occurrence for now,
    including public declarations and fields. Creation is not itself a use.
    No unused warnings are generated for unselected template bodies.
    """

    identity: UUID = const(default_factory=uuid4, init=False)
    objects: list[InstantiatedObject] = field(
        default_factory=list, freeze=freeze_sequence
    )
    uses: list[Use] = field(default_factory=list, freeze=freeze_sequence)
    requirements: list[RequiredBinding] = field(
        default_factory=list, freeze=freeze_sequence
    )
    attachments: list[Attachment] = field(default_factory=list, freeze=freeze_sequence)
    diagnostics: list[InstantiationDiagnostic] = field(
        default_factory=list, freeze=freeze_sequence
    )
    target_scopes: dict = field(default_factory=dict, freeze=freeze_mapping)
    target_names: dict = field(default_factory=dict, freeze=freeze_mapping)
    resolved_types: dict = field(default_factory=dict, freeze=freeze_mapping)
    resolved_aliases: dict = field(default_factory=dict, freeze=freeze_mapping)
    candidate_rejections: list[CandidateRejection] = field(
        default_factory=list, freeze=freeze_sequence
    )
    _names: dict = field(default_factory=dict, freeze=freeze_mapping)

    def _owned(self, item: InstantiatedObject) -> None:
        if not any(candidate is item for candidate in self.objects):
            raise ValueError("object belongs to a different instantiation context")

    def create(
        self,
        name: str,
        definition: BoundModule,
        origin: Provenance,
        parent: InstantiatedObject | None = None,
    ) -> InstantiatedObject | None:
        require_collecting(self)
        if parent is not None:
            self._owned(parent)
            if parent.declaration is not parent.component.definition.selected_body:
                raise ValueError("a creation owner must be a component occurrence")
        name_key = (parent.identity if parent else None, name)
        if name_key in self._names:
            raise ValueError(f"duplicate creation name: {name}")
        missing = []
        for formal in definition.declaration.parameters:
            try:
                definition.environment.lookup(formal)
            except KeyError:
                missing.append(formal)
        for formal in missing:
            self.diagnostics.append(
                InstantiationDiagnostic(
                    DiagnosticCode.MISSING_ARGUMENT,
                    Severity.ERROR,
                    f"unresolved argument: {formal.name}",
                    origin,
                    (formal.origin,),
                )
            )
        if definition.selected_body.declaration_only:
            self.diagnostics.append(
                InstantiationDiagnostic(
                    DiagnosticCode.NO_BODY,
                    Severity.ERROR,
                    "selected definition has no body",
                    origin,
                    (definition.selected_body.origin,),
                )
            )
        if missing or definition.selected_body.declaration_only:
            return None
        component = (
            parent.component.create_child(name, definition, origin)
            if parent
            else Component(definition, origin)
        )
        item = InstantiatedObject(component, name, definition.selected_body, parent)
        self.objects.append(item)
        self._names[name_key] = item
        self._members(item, definition.selected_body.members)
        return item

    def _members(self, parent, members):
        for member in members:
            # Nested module declarations remain latent, not created occurrences.
            if (
                isinstance(member, Member)
                and member.declaration_kind is not MemberKind.CREATE
            ):
                item = InstantiatedObject(parent.component, member.name, member, parent)
                self.objects.append(item)
                self._members(item, member.members)

    def use(
        self, target: InstantiatedObject, kind: UseKind, origin: Provenance
    ) -> None:
        require_collecting(self)
        self._owned(target)
        self.uses.append(Use(target.identity, kind, origin))

    def require_binding(
        self, owner: InstantiatedObject, name: str, origin: Provenance
    ) -> RequiredBinding:
        require_collecting(self)
        self._owned(owner)
        if any(
            slot.owner == owner.identity and slot.name == name
            for slot in self.requirements
        ):
            raise ValueError(f"duplicate required binding: {name}")
        slot = RequiredBinding(owner.identity, name, origin)
        self.requirements.append(slot)
        return slot

    def attach(
        self,
        requirement: RequiredBinding,
        target: InstantiatedObject,
        origin: Provenance,
    ) -> None:
        require_collecting(self)
        self._owned(target)
        if not any(slot is requirement for slot in self.requirements):
            raise ValueError("binding requirement belongs to a different context")
        if any(link.requirement is requirement for link in self.attachments):
            raise ValueError("required binding already attached")
        self.attachments.append(Attachment(requirement, target.identity, origin))
        self.use(target, UseKind.ATTACHMENT, origin)

    def finish(self) -> "InstantiationContext":
        if self.is_frozen:
            return self
        used = {use.target for use in self.uses}
        for item in self.objects:
            if item.identity not in used:
                self.diagnostics.append(
                    InstantiationDiagnostic(
                        DiagnosticCode.UNUSED,
                        Severity.WARNING,
                        f"no recorded use: {item.name}",
                        item.component.origin,
                        (item.declaration.origin,),
                    )
                )
        for slot in self.requirements:
            if not any(link.requirement is slot for link in self.attachments):
                self.diagnostics.append(
                    InstantiationDiagnostic(
                        DiagnosticCode.MISSING_BINDING,
                        Severity.ERROR,
                        f"required binding is unattached: {slot.name}",
                        slot.origin,
                    )
                )
        self.freeze()
        return self

    def statistics(self) -> InstantiationStatistics:
        if not self.is_frozen:
            raise ValueError("statistics require a finished instantiation context")
        return InstantiationStatistics(
            len(self.objects),
            len(self._names),
            len(self.uses),
            sum(d.code is DiagnosticCode.UNUSED for d in self.diagnostics),
            len(self.requirements),
            sum(d.code is DiagnosticCode.MISSING_BINDING for d in self.diagnostics),
            sum(d.severity is Severity.ERROR for d in self.diagnostics),
        )

    def format_diagnostics(self, format=None) -> str:
        from ..diagnostics import DiagnosticFormat
        from .creation_diagnostics import format_creation_diagnostics

        return format_creation_diagnostics(
            self, DiagnosticFormat.HUMAN if format is None else format
        )
