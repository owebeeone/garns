"""GENERATED native Python types — do not edit."""
# Generator build: python-oneof-reference.1; descriptor=1; codec=1; owner=taut.python.foundation
from __future__ import annotations
from dataclasses import dataclass as _taut_dataclass, field as _taut_field
from enum import Enum as _taut_Enum
from typing import ClassVar as _taut_ClassVar
try:
    from taut.contracts import require_contract as _taut_require_contract
    _taut_require_contract(artifact='garns.resolved_graph.v2', descriptor=1, codec=1, capabilities=('descriptors.v1', 'codec.v1', 'oneof.v1'), generator='python-oneof-reference.1')
    from taut import facts as _taut_facts
    from taut.descriptors import publish as _taut_publish, MessageDescriptor as _taut_MessageDescriptor
except ImportError as _taut_error:
    raise ImportError('garns.resolved_graph.v2: compatible taut foundation required (owner=taut.python.foundation, descriptor=1, codec=1); supply compatible runtime and regenerate/rebind artifacts') from _taut_error
try:
    from taut.validation import (ValidationReport as _taut_ValidationReport,
        validate_record as _taut_validate, is_record_valid as _taut_is_valid)
except ImportError as _taut_error:
    raise ImportError('garns.resolved_graph.v2: required validation engine is missing/incompatible; regenerate source owner with validation or rebind compatible package runtime') from _taut_error

class ResultState(_taut_Enum):
    complete = 0
    pending = 1
    failed = 2

class RootRole(_taut_Enum):
    world = 0
    library = 1

class Severity(_taut_Enum):
    error = 0
    warning = 1
    note = 2

class NodeTag(_taut_Enum):
    declaration = 0
    binding = 1
    sequence = 2
    target_attachment = 3
    expression = 4
    call_argument = 5
    syntax = 6
    requirement = 7
    value = 8
    symbolic_input = 9
    pending = 10
    generic_dependency = 11
    cause = 12
    component_view = 13
    component_edge = 14
    lookup = 15

class DeclarationView(_taut_Enum):
    declaration = 0
    world = 1
    resource = 2
    type_view = 3
    field = 4
    callable = 5
    concept = 6
    relation = 7

class ImplementationKind(_taut_Enum):
    garns = 0
    builtin = 1
    external = 2

class SequenceKind(_taut_Enum):
    items = 0
    slice = 1
    concat = 2

class ExpressionView(_taut_Enum):
    structural = 0
    name = 1
    call = 2
    concept_application = 3
    literal = 4
    validation_input = 5

class SyntaxForm(_taut_Enum):
    tree = 0
    token = 1

class RequirementRole(_taut_Enum):
    family = 0
    local = 1

class ValueKind(_taut_Enum):
    integer = 0
    boolean = 1
    text = 2
    list_value = 3
    decimal_literal = 4
    null_literal = 5

class DecimalSign(_taut_Enum):
    positive = 0
    negative = 1

class ScalarValueKind(_taut_Enum):
    integer = 0
    boolean = 1
    text = 2

class SymbolicRole(_taut_Enum):
    value = 0
    type_role = 1
    module = 2
    family = 3
    pack = 4

class PendingOperation(_taut_Enum):
    application = 0
    value = 1
    expansion = 2
    member = 3
    index = 4

class SegmentKind(_taut_Enum):
    known = 0
    expansion = 1

class ComponentViewRole(_taut_Enum):
    created_primary = 0
    owned_base = 1
    definition = 2
    surface_projection = 3

class MemberLookupStatus(_taut_Enum):
    complete = 0
    pending = 1

class ComponentEdgeRole(_taut_Enum):
    owned_base = 0
    shared_base = 1
    owned_creation = 2
    supplied_component = 3

class Visibility(_taut_Enum):
    public = 0
    protected = 1
    private = 2

class LookupMode(_taut_Enum):
    initial = 0
    member = 1

class LookupOutcome(_taut_Enum):
    found = 0
    inaccessible = 1
    ambiguous = 2
    unavailable = 3
    absent = 4

class LookupUnavailableReason(_taut_Enum):
    pending = 0
    unsupported = 1

@_taut_dataclass(slots=True)
class NodeRef:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    node_id: str

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class SourceRecord:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    source_id: str
    path: str

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class OriginRecord:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    source_id: str
    line: int | None
    column: int | None
    end_line: int | None
    end_column: int | None

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class NamePath:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    components: list[str]

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class RootOutcome:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    role: RootRole
    selector: list[str]
    state: ResultState
    node: NodeRef | None
    diagnostics: list[str]
    generic_dependencies: list[NodeRef]
    source_id: str | None

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class RelatedDiagnostic:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    message: str
    origin: OriginRecord | None

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class CandidateDiagnostic:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    label: str
    rejection_kind: str
    substitution_kind: str | None
    reason: str
    origin: OriginRecord | None
    failure_origin: OriginRecord | None
    notes: list[RelatedDiagnostic]

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class DiagnosticRecord:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    diagnostic_id: str
    severity: Severity
    code: str
    message: str
    origin: OriginRecord | None
    related: list[RelatedDiagnostic]
    candidates: list[CandidateDiagnostic]
    provenance: NodeRef | None

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class SequenceItems:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    items: list[NodeRef]

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class SequenceSlice:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    source: NodeRef
    start: str

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class SequenceConcat:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    parts: list[NodeRef]

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class SequenceRecord:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    length: str
    representation: SequenceKind
    items: SequenceItems | None = _taut_field(default=None, kw_only=True)
    slice: SequenceSlice | None = _taut_field(default=None, kw_only=True)
    concat: SequenceConcat | None = _taut_field(default=None, kw_only=True)

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class WorldDetails:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    declarations: NodeRef
    primary_view: NodeRef | None
    lookups: NodeRef | None

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class CapturedLexicalScope:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    members: NodeRef
    bindings: NodeRef

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class ProjectionMember:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    name: str
    public_sources: list[NodeRef]

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class ComponentViewRecord:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    role: ComponentViewRole
    component: NodeRef | None
    facade: NodeRef
    definition: NodeRef
    bindings: NodeRef
    members: NodeRef
    edges: NodeRef
    lexical_scopes: list[CapturedLexicalScope]
    projection_of: NodeRef | None
    projection_members: list[ProjectionMember]
    member_lookup_status: MemberLookupStatus

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class ComponentEdgeRecord:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    source_view: NodeRef
    target_view: NodeRef
    role: ComponentEdgeRole
    alias: str | None
    visibility: Visibility
    origin: OriginRecord | None
    binding_formal: NodeRef | None

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class LookupRecord:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    root_world: NodeRef
    context_view: NodeRef
    mode: LookupMode
    path: list[str]
    outcome: LookupOutcome
    selected_source: NodeRef | None
    target: NodeRef | None
    continuation_view: NodeRef | None
    candidates: NodeRef
    unavailable_reason: LookupUnavailableReason | None

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class ResourceDetails:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    row_type: NodeRef | None
    fields: NodeRef
    identity_paths: list[NamePath] | None
    constraints: NodeRef
    target_name: NodeRef | None

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class RelationDetails:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    declared_row: NodeRef
    key_paths: list[NamePath]
    query: NodeRef | None
    forwarded_fields: NodeRef

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class TypeDetails:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    base_type: NodeRef | None
    requires: NodeRef
    fields: NodeRef

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class FieldDetails:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    declared_type: NodeRef
    default_expressions: NodeRef | None
    policy_expressions: NodeRef | None

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class CallableDetails:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    parameters: NodeRef
    body: NodeRef | None
    implementation_kind: ImplementationKind

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class ConceptDetails:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    condition: NodeRef

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class DeclarationRecord:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    view: DeclarationView
    kind: str
    name: str
    path: list[str]
    origin: OriginRecord | None
    bindings: NodeRef
    arguments: NodeRef
    template_requirements: NodeRef
    target_scopes: NodeRef
    alias_target: NodeRef | None
    constant_value: NodeRef | None
    world: WorldDetails | None = _taut_field(default=None, kw_only=True)
    resource: ResourceDetails | None = _taut_field(default=None, kw_only=True)
    type_details: TypeDetails | None = _taut_field(default=None, kw_only=True)
    field: FieldDetails | None = _taut_field(default=None, kw_only=True)
    callable: CallableDetails | None = _taut_field(default=None, kw_only=True)
    concept: ConceptDetails | None = _taut_field(default=None, kw_only=True)
    owner: NodeRef | None
    component_view: NodeRef | None
    relation: RelationDetails | None = _taut_field(default=None, kw_only=True)
    referent: NodeRef | None
    role_owner: NodeRef | None
    semantic_reference: NodeRef | None

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class BindingRecord:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    formal: NodeRef
    actual: NodeRef

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class TargetAttachmentRecord:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    module: NodeRef
    owner_path: list[str]
    origin: OriginRecord | None

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class NameExpressionDetails:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    referenced_declaration: NodeRef

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class CallExpressionDetails:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    callee: NodeRef
    arguments: NodeRef

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class ConceptExpressionDetails:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    concept: NodeRef
    arguments: NodeRef

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class LiteralExpressionDetails:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    value: NodeRef

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class ValidationExpressionDetails:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    validation_owner: NodeRef

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class ExpressionRecord:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    view: ExpressionView
    syntax_kind: str
    children: NodeRef
    result_type: NodeRef | None
    syntax: NodeRef
    name_details: NameExpressionDetails | None = _taut_field(default=None, kw_only=True)
    call: CallExpressionDetails | None = _taut_field(default=None, kw_only=True)
    concept_application: ConceptExpressionDetails | None = _taut_field(default=None, kw_only=True)
    literal: LiteralExpressionDetails | None = _taut_field(default=None, kw_only=True)
    validation_input: ValidationExpressionDetails | None = _taut_field(default=None, kw_only=True)

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class CallArgumentRecord:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    label: str | None
    expression: NodeRef

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class SyntaxRecord:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    form: SyntaxForm
    kind: str
    text: str | None
    children: NodeRef
    origin: OriginRecord | None

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class RequirementRecord:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    role: RequirementRole
    expression: NodeRef
    origin: OriginRecord | None

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class ValueTypeRecord:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    scalar_kind: ScalarValueKind
    list_depth: str

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class ListValueDetails:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    element_type: ValueTypeRecord
    items: NodeRef

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class DecimalLiteralDetails:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    sign: DecimalSign
    coefficient: str
    exponent: str

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class NullLiteralDetails:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class ValueRecord:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    kind: ValueKind
    integer_value: str | None = _taut_field(default=None, kw_only=True)
    boolean_value: bool | None = _taut_field(default=None, kw_only=True)
    text_value: str | None = _taut_field(default=None, kw_only=True)
    list_value: ListValueDetails | None = _taut_field(default=None, kw_only=True)
    decimal_literal: DecimalLiteralDetails | None = _taut_field(default=None, kw_only=True)
    null_literal: NullLiteralDetails | None = _taut_field(default=None, kw_only=True)

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class SymbolicInputRecord:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    formal: NodeRef
    role: SymbolicRole
    constraint: NodeRef | None
    origin: OriginRecord | None

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class PendingSegment:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    kind: SegmentKind
    items: NodeRef | None = _taut_field(default=None, kw_only=True)
    expansion: NodeRef | None = _taut_field(default=None, kw_only=True)

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class PendingApplicationDetails:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    family: NodeRef
    segments: list[PendingSegment]

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class PendingEvaluationDetails:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    syntax: NodeRef
    bindings: NodeRef

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class PendingMemberDetails:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    receiver: NodeRef
    name: str

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class PendingIndexDetails:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    receiver: NodeRef
    index: NodeRef

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class PendingRecord:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    operation: PendingOperation
    symbolic_inputs: NodeRef
    origin: OriginRecord | None
    application: PendingApplicationDetails | None = _taut_field(default=None, kw_only=True)
    evaluation: PendingEvaluationDetails | None = _taut_field(default=None, kw_only=True)
    member: PendingMemberDetails | None = _taut_field(default=None, kw_only=True)
    index: PendingIndexDetails | None = _taut_field(default=None, kw_only=True)

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class GenericDependencyRecord:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    pending: NodeRef
    symbolic_inputs: NodeRef
    dependents: NodeRef
    origin: OriginRecord | None
    causes: NodeRef

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class CauseRecord:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    kind: str
    label: str
    origin: OriginRecord | None
    causes: NodeRef

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class NodeRecord:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    tag: NodeTag
    declaration: DeclarationRecord | None = _taut_field(default=None, kw_only=True)
    binding: BindingRecord | None = _taut_field(default=None, kw_only=True)
    sequence: SequenceRecord | None = _taut_field(default=None, kw_only=True)
    target_attachment: TargetAttachmentRecord | None = _taut_field(default=None, kw_only=True)
    expression: ExpressionRecord | None = _taut_field(default=None, kw_only=True)
    call_argument: CallArgumentRecord | None = _taut_field(default=None, kw_only=True)
    syntax: SyntaxRecord | None = _taut_field(default=None, kw_only=True)
    requirement: RequirementRecord | None = _taut_field(default=None, kw_only=True)
    value: ValueRecord | None = _taut_field(default=None, kw_only=True)
    symbolic_input: SymbolicInputRecord | None = _taut_field(default=None, kw_only=True)
    pending: PendingRecord | None = _taut_field(default=None, kw_only=True)
    generic_dependency: GenericDependencyRecord | None = _taut_field(default=None, kw_only=True)
    cause: CauseRecord | None = _taut_field(default=None, kw_only=True)
    component_view: ComponentViewRecord | None = _taut_field(default=None, kw_only=True)
    component_edge: ComponentEdgeRecord | None = _taut_field(default=None, kw_only=True)
    lookup: LookupRecord | None = _taut_field(default=None, kw_only=True)

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

@_taut_dataclass(slots=True)
class GraphDocument:
    DESCRIPTOR: _taut_ClassVar[_taut_MessageDescriptor]
    format: str
    version: int
    state: ResultState
    sources: list[SourceRecord]
    roots: list[RootOutcome]
    nodes: dict[str, NodeRecord]
    diagnostics: list[DiagnosticRecord]
    generic_dependencies: list[NodeRef]

    def validate(self, *, recursive: bool = True) -> _taut_ValidationReport:
        return _taut_validate(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

    def is_valid(self, *, recursive: bool = True) -> bool:
        return _taut_is_valid(self, self.DESCRIPTOR, self.__taut_binding__, recursive=recursive)

SCHEMA = _taut_facts.freeze_schema(_taut_facts.Schema(enums={'ResultState': _taut_facts.EnumDef(name='ResultState', members={'complete': 0, 'pending': 1, 'failed': 2}, options={}), 'RootRole': _taut_facts.EnumDef(name='RootRole', members={'world': 0, 'library': 1}, options={}), 'Severity': _taut_facts.EnumDef(name='Severity', members={'error': 0, 'warning': 1, 'note': 2}, options={}), 'NodeTag': _taut_facts.EnumDef(name='NodeTag', members={'declaration': 0, 'binding': 1, 'sequence': 2, 'target_attachment': 3, 'expression': 4, 'call_argument': 5, 'syntax': 6, 'requirement': 7, 'value': 8, 'symbolic_input': 9, 'pending': 10, 'generic_dependency': 11, 'cause': 12, 'component_view': 13, 'component_edge': 14, 'lookup': 15}, options={}), 'DeclarationView': _taut_facts.EnumDef(name='DeclarationView', members={'declaration': 0, 'world': 1, 'resource': 2, 'type_view': 3, 'field': 4, 'callable': 5, 'concept': 6, 'relation': 7}, options={}), 'ImplementationKind': _taut_facts.EnumDef(name='ImplementationKind', members={'garns': 0, 'builtin': 1, 'external': 2}, options={}), 'SequenceKind': _taut_facts.EnumDef(name='SequenceKind', members={'items': 0, 'slice': 1, 'concat': 2}, options={}), 'ExpressionView': _taut_facts.EnumDef(name='ExpressionView', members={'structural': 0, 'name': 1, 'call': 2, 'concept_application': 3, 'literal': 4, 'validation_input': 5}, options={}), 'SyntaxForm': _taut_facts.EnumDef(name='SyntaxForm', members={'tree': 0, 'token': 1}, options={}), 'RequirementRole': _taut_facts.EnumDef(name='RequirementRole', members={'family': 0, 'local': 1}, options={}), 'ValueKind': _taut_facts.EnumDef(name='ValueKind', members={'integer': 0, 'boolean': 1, 'text': 2, 'list_value': 3, 'decimal_literal': 4, 'null_literal': 5}, options={}), 'DecimalSign': _taut_facts.EnumDef(name='DecimalSign', members={'positive': 0, 'negative': 1}, options={}), 'ScalarValueKind': _taut_facts.EnumDef(name='ScalarValueKind', members={'integer': 0, 'boolean': 1, 'text': 2}, options={}), 'SymbolicRole': _taut_facts.EnumDef(name='SymbolicRole', members={'value': 0, 'type_role': 1, 'module': 2, 'family': 3, 'pack': 4}, options={}), 'PendingOperation': _taut_facts.EnumDef(name='PendingOperation', members={'application': 0, 'value': 1, 'expansion': 2, 'member': 3, 'index': 4}, options={}), 'SegmentKind': _taut_facts.EnumDef(name='SegmentKind', members={'known': 0, 'expansion': 1}, options={}), 'ComponentViewRole': _taut_facts.EnumDef(name='ComponentViewRole', members={'created_primary': 0, 'owned_base': 1, 'definition': 2, 'surface_projection': 3}, options={}), 'MemberLookupStatus': _taut_facts.EnumDef(name='MemberLookupStatus', members={'complete': 0, 'pending': 1}, options={}), 'ComponentEdgeRole': _taut_facts.EnumDef(name='ComponentEdgeRole', members={'owned_base': 0, 'shared_base': 1, 'owned_creation': 2, 'supplied_component': 3}, options={}), 'Visibility': _taut_facts.EnumDef(name='Visibility', members={'public': 0, 'protected': 1, 'private': 2}, options={}), 'LookupMode': _taut_facts.EnumDef(name='LookupMode', members={'initial': 0, 'member': 1}, options={}), 'LookupOutcome': _taut_facts.EnumDef(name='LookupOutcome', members={'found': 0, 'inaccessible': 1, 'ambiguous': 2, 'unavailable': 3, 'absent': 4}, options={}), 'LookupUnavailableReason': _taut_facts.EnumDef(name='LookupUnavailableReason', members={'pending': 0, 'unsupported': 1}, options={})}, messages={'NodeRef': _taut_facts.MessageDef(name='NodeRef', fields=(_taut_facts.FieldDef(name='node_id', tag=1, type=_taut_facts.Scalar(kind='str'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()),), reserved_tags=(), reserved_names=(), next_id=2, options={}), 'SourceRecord': _taut_facts.MessageDef(name='SourceRecord', fields=(_taut_facts.FieldDef(name='source_id', tag=1, type=_taut_facts.Scalar(kind='str'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='path', tag=2, type=_taut_facts.Scalar(kind='str'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=3, options={}), 'OriginRecord': _taut_facts.MessageDef(name='OriginRecord', fields=(_taut_facts.FieldDef(name='source_id', tag=1, type=_taut_facts.Scalar(kind='str'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='line', tag=2, type=_taut_facts.Scalar(kind='int'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='column', tag=3, type=_taut_facts.Scalar(kind='int'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='end_line', tag=4, type=_taut_facts.Scalar(kind='int'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='end_column', tag=5, type=_taut_facts.Scalar(kind='int'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=6, options={}), 'NamePath': _taut_facts.MessageDef(name='NamePath', fields=(_taut_facts.FieldDef(name='components', tag=1, type=_taut_facts.ListOf(elem=_taut_facts.Scalar(kind='str')), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()),), reserved_tags=(), reserved_names=(), next_id=2, options={}), 'RootOutcome': _taut_facts.MessageDef(name='RootOutcome', fields=(_taut_facts.FieldDef(name='role', tag=1, type=_taut_facts.EnumRef(name='RootRole'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='selector', tag=2, type=_taut_facts.ListOf(elem=_taut_facts.Scalar(kind='str')), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='state', tag=3, type=_taut_facts.EnumRef(name='ResultState'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='node', tag=4, type=_taut_facts.MsgRef(name='NodeRef'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='diagnostics', tag=5, type=_taut_facts.ListOf(elem=_taut_facts.Scalar(kind='str')), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='generic_dependencies', tag=6, type=_taut_facts.ListOf(elem=_taut_facts.MsgRef(name='NodeRef')), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='source_id', tag=7, type=_taut_facts.Scalar(kind='str'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=8, options={}), 'RelatedDiagnostic': _taut_facts.MessageDef(name='RelatedDiagnostic', fields=(_taut_facts.FieldDef(name='message', tag=1, type=_taut_facts.Scalar(kind='str'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='origin', tag=2, type=_taut_facts.MsgRef(name='OriginRecord'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=3, options={}), 'CandidateDiagnostic': _taut_facts.MessageDef(name='CandidateDiagnostic', fields=(_taut_facts.FieldDef(name='label', tag=1, type=_taut_facts.Scalar(kind='str'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='rejection_kind', tag=2, type=_taut_facts.Scalar(kind='str'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='substitution_kind', tag=3, type=_taut_facts.Scalar(kind='str'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='reason', tag=4, type=_taut_facts.Scalar(kind='str'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='origin', tag=5, type=_taut_facts.MsgRef(name='OriginRecord'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='failure_origin', tag=6, type=_taut_facts.MsgRef(name='OriginRecord'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='notes', tag=7, type=_taut_facts.ListOf(elem=_taut_facts.MsgRef(name='RelatedDiagnostic')), optional=False, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=8, options={}), 'DiagnosticRecord': _taut_facts.MessageDef(name='DiagnosticRecord', fields=(_taut_facts.FieldDef(name='diagnostic_id', tag=1, type=_taut_facts.Scalar(kind='str'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='severity', tag=2, type=_taut_facts.EnumRef(name='Severity'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='code', tag=3, type=_taut_facts.Scalar(kind='str'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='message', tag=4, type=_taut_facts.Scalar(kind='str'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='origin', tag=5, type=_taut_facts.MsgRef(name='OriginRecord'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='related', tag=6, type=_taut_facts.ListOf(elem=_taut_facts.MsgRef(name='RelatedDiagnostic')), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='candidates', tag=7, type=_taut_facts.ListOf(elem=_taut_facts.MsgRef(name='CandidateDiagnostic')), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='provenance', tag=8, type=_taut_facts.MsgRef(name='NodeRef'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=9, options={}), 'SequenceItems': _taut_facts.MessageDef(name='SequenceItems', fields=(_taut_facts.FieldDef(name='items', tag=1, type=_taut_facts.ListOf(elem=_taut_facts.MsgRef(name='NodeRef')), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()),), reserved_tags=(), reserved_names=(), next_id=2, options={}), 'SequenceSlice': _taut_facts.MessageDef(name='SequenceSlice', fields=(_taut_facts.FieldDef(name='source', tag=1, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='start', tag=2, type=_taut_facts.Scalar(kind='str'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=3, options={}), 'SequenceConcat': _taut_facts.MessageDef(name='SequenceConcat', fields=(_taut_facts.FieldDef(name='parts', tag=1, type=_taut_facts.ListOf(elem=_taut_facts.MsgRef(name='NodeRef')), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()),), reserved_tags=(), reserved_names=(), next_id=2, options={}), 'SequenceRecord': _taut_facts.MessageDef(name='SequenceRecord', fields=(_taut_facts.FieldDef(name='length', tag=1, type=_taut_facts.Scalar(kind='str'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='representation', tag=2, type=_taut_facts.EnumRef(name='SequenceKind'), optional=False, transient=False, merge=None, options={}, oneof=_taut_facts.OneOfRule(enum='SequenceKind', virtual=False, exhaustive=True), cases=()), _taut_facts.FieldDef(name='items', tag=3, type=_taut_facts.MsgRef(name='SequenceItems'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='representation', enum='SequenceKind', member='items'),)), _taut_facts.FieldDef(name='slice', tag=4, type=_taut_facts.MsgRef(name='SequenceSlice'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='representation', enum='SequenceKind', member='slice'),)), _taut_facts.FieldDef(name='concat', tag=5, type=_taut_facts.MsgRef(name='SequenceConcat'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='representation', enum='SequenceKind', member='concat'),))), reserved_tags=(), reserved_names=(), next_id=6, options={}), 'WorldDetails': _taut_facts.MessageDef(name='WorldDetails', fields=(_taut_facts.FieldDef(name='declarations', tag=1, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='primary_view', tag=2, type=_taut_facts.MsgRef(name='NodeRef'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='lookups', tag=3, type=_taut_facts.MsgRef(name='NodeRef'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=4, options={}), 'CapturedLexicalScope': _taut_facts.MessageDef(name='CapturedLexicalScope', fields=(_taut_facts.FieldDef(name='members', tag=1, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='bindings', tag=2, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=3, options={}), 'ProjectionMember': _taut_facts.MessageDef(name='ProjectionMember', fields=(_taut_facts.FieldDef(name='name', tag=1, type=_taut_facts.Scalar(kind='str'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='public_sources', tag=2, type=_taut_facts.ListOf(elem=_taut_facts.MsgRef(name='NodeRef')), optional=False, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=3, options={}), 'ComponentViewRecord': _taut_facts.MessageDef(name='ComponentViewRecord', fields=(_taut_facts.FieldDef(name='role', tag=1, type=_taut_facts.EnumRef(name='ComponentViewRole'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='component', tag=2, type=_taut_facts.MsgRef(name='NodeRef'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='facade', tag=3, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='definition', tag=4, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='bindings', tag=5, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='members', tag=6, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='edges', tag=7, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='lexical_scopes', tag=8, type=_taut_facts.ListOf(elem=_taut_facts.MsgRef(name='CapturedLexicalScope')), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='projection_of', tag=9, type=_taut_facts.MsgRef(name='NodeRef'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='projection_members', tag=10, type=_taut_facts.ListOf(elem=_taut_facts.MsgRef(name='ProjectionMember')), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='member_lookup_status', tag=11, type=_taut_facts.EnumRef(name='MemberLookupStatus'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=12, options={}), 'ComponentEdgeRecord': _taut_facts.MessageDef(name='ComponentEdgeRecord', fields=(_taut_facts.FieldDef(name='source_view', tag=1, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='target_view', tag=2, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='role', tag=3, type=_taut_facts.EnumRef(name='ComponentEdgeRole'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='alias', tag=4, type=_taut_facts.Scalar(kind='str'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='visibility', tag=5, type=_taut_facts.EnumRef(name='Visibility'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='origin', tag=6, type=_taut_facts.MsgRef(name='OriginRecord'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='binding_formal', tag=7, type=_taut_facts.MsgRef(name='NodeRef'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=8, options={}), 'LookupRecord': _taut_facts.MessageDef(name='LookupRecord', fields=(_taut_facts.FieldDef(name='root_world', tag=1, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='context_view', tag=2, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='mode', tag=3, type=_taut_facts.EnumRef(name='LookupMode'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='path', tag=4, type=_taut_facts.ListOf(elem=_taut_facts.Scalar(kind='str')), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='outcome', tag=5, type=_taut_facts.EnumRef(name='LookupOutcome'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='selected_source', tag=6, type=_taut_facts.MsgRef(name='NodeRef'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='target', tag=7, type=_taut_facts.MsgRef(name='NodeRef'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='continuation_view', tag=8, type=_taut_facts.MsgRef(name='NodeRef'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='candidates', tag=9, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='unavailable_reason', tag=10, type=_taut_facts.EnumRef(name='LookupUnavailableReason'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=11, options={}), 'ResourceDetails': _taut_facts.MessageDef(name='ResourceDetails', fields=(_taut_facts.FieldDef(name='row_type', tag=1, type=_taut_facts.MsgRef(name='NodeRef'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='fields', tag=2, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='identity_paths', tag=3, type=_taut_facts.ListOf(elem=_taut_facts.MsgRef(name='NamePath')), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='constraints', tag=4, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='target_name', tag=5, type=_taut_facts.MsgRef(name='NodeRef'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=6, options={}), 'RelationDetails': _taut_facts.MessageDef(name='RelationDetails', fields=(_taut_facts.FieldDef(name='declared_row', tag=1, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='key_paths', tag=2, type=_taut_facts.ListOf(elem=_taut_facts.MsgRef(name='NamePath')), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='query', tag=3, type=_taut_facts.MsgRef(name='NodeRef'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='forwarded_fields', tag=4, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=5, options={}), 'TypeDetails': _taut_facts.MessageDef(name='TypeDetails', fields=(_taut_facts.FieldDef(name='base_type', tag=1, type=_taut_facts.MsgRef(name='NodeRef'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='requires', tag=2, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='fields', tag=3, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=4, options={}), 'FieldDetails': _taut_facts.MessageDef(name='FieldDetails', fields=(_taut_facts.FieldDef(name='declared_type', tag=1, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='default_expressions', tag=2, type=_taut_facts.MsgRef(name='NodeRef'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='policy_expressions', tag=3, type=_taut_facts.MsgRef(name='NodeRef'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=4, options={}), 'CallableDetails': _taut_facts.MessageDef(name='CallableDetails', fields=(_taut_facts.FieldDef(name='parameters', tag=1, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='body', tag=2, type=_taut_facts.MsgRef(name='NodeRef'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='implementation_kind', tag=3, type=_taut_facts.EnumRef(name='ImplementationKind'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=4, options={}), 'ConceptDetails': _taut_facts.MessageDef(name='ConceptDetails', fields=(_taut_facts.FieldDef(name='condition', tag=1, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()),), reserved_tags=(), reserved_names=(), next_id=2, options={}), 'DeclarationRecord': _taut_facts.MessageDef(name='DeclarationRecord', fields=(_taut_facts.FieldDef(name='view', tag=1, type=_taut_facts.EnumRef(name='DeclarationView'), optional=False, transient=False, merge=None, options={}, oneof=_taut_facts.OneOfRule(enum='DeclarationView', virtual=False, exhaustive=False), cases=()), _taut_facts.FieldDef(name='kind', tag=2, type=_taut_facts.Scalar(kind='str'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='name', tag=3, type=_taut_facts.Scalar(kind='str'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='path', tag=4, type=_taut_facts.ListOf(elem=_taut_facts.Scalar(kind='str')), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='origin', tag=5, type=_taut_facts.MsgRef(name='OriginRecord'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='bindings', tag=6, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='arguments', tag=7, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='template_requirements', tag=8, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='target_scopes', tag=9, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='alias_target', tag=10, type=_taut_facts.MsgRef(name='NodeRef'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='constant_value', tag=11, type=_taut_facts.MsgRef(name='NodeRef'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='world', tag=12, type=_taut_facts.MsgRef(name='WorldDetails'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='view', enum='DeclarationView', member='world'),)), _taut_facts.FieldDef(name='resource', tag=13, type=_taut_facts.MsgRef(name='ResourceDetails'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='view', enum='DeclarationView', member='resource'),)), _taut_facts.FieldDef(name='type_details', tag=14, type=_taut_facts.MsgRef(name='TypeDetails'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='view', enum='DeclarationView', member='type_view'),)), _taut_facts.FieldDef(name='field', tag=15, type=_taut_facts.MsgRef(name='FieldDetails'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='view', enum='DeclarationView', member='field'),)), _taut_facts.FieldDef(name='callable', tag=16, type=_taut_facts.MsgRef(name='CallableDetails'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='view', enum='DeclarationView', member='callable'),)), _taut_facts.FieldDef(name='concept', tag=17, type=_taut_facts.MsgRef(name='ConceptDetails'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='view', enum='DeclarationView', member='concept'),)), _taut_facts.FieldDef(name='owner', tag=18, type=_taut_facts.MsgRef(name='NodeRef'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='component_view', tag=19, type=_taut_facts.MsgRef(name='NodeRef'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='relation', tag=20, type=_taut_facts.MsgRef(name='RelationDetails'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='view', enum='DeclarationView', member='relation'),)), _taut_facts.FieldDef(name='referent', tag=21, type=_taut_facts.MsgRef(name='NodeRef'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='role_owner', tag=22, type=_taut_facts.MsgRef(name='NodeRef'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='semantic_reference', tag=23, type=_taut_facts.MsgRef(name='NodeRef'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=24, options={}), 'BindingRecord': _taut_facts.MessageDef(name='BindingRecord', fields=(_taut_facts.FieldDef(name='formal', tag=1, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='actual', tag=2, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=3, options={}), 'TargetAttachmentRecord': _taut_facts.MessageDef(name='TargetAttachmentRecord', fields=(_taut_facts.FieldDef(name='module', tag=1, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='owner_path', tag=2, type=_taut_facts.ListOf(elem=_taut_facts.Scalar(kind='str')), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='origin', tag=3, type=_taut_facts.MsgRef(name='OriginRecord'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=4, options={}), 'NameExpressionDetails': _taut_facts.MessageDef(name='NameExpressionDetails', fields=(_taut_facts.FieldDef(name='referenced_declaration', tag=1, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()),), reserved_tags=(), reserved_names=(), next_id=2, options={}), 'CallExpressionDetails': _taut_facts.MessageDef(name='CallExpressionDetails', fields=(_taut_facts.FieldDef(name='callee', tag=1, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='arguments', tag=2, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=3, options={}), 'ConceptExpressionDetails': _taut_facts.MessageDef(name='ConceptExpressionDetails', fields=(_taut_facts.FieldDef(name='concept', tag=1, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='arguments', tag=2, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=3, options={}), 'LiteralExpressionDetails': _taut_facts.MessageDef(name='LiteralExpressionDetails', fields=(_taut_facts.FieldDef(name='value', tag=1, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()),), reserved_tags=(), reserved_names=(), next_id=2, options={}), 'ValidationExpressionDetails': _taut_facts.MessageDef(name='ValidationExpressionDetails', fields=(_taut_facts.FieldDef(name='validation_owner', tag=1, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()),), reserved_tags=(), reserved_names=(), next_id=2, options={}), 'ExpressionRecord': _taut_facts.MessageDef(name='ExpressionRecord', fields=(_taut_facts.FieldDef(name='view', tag=1, type=_taut_facts.EnumRef(name='ExpressionView'), optional=False, transient=False, merge=None, options={}, oneof=_taut_facts.OneOfRule(enum='ExpressionView', virtual=False, exhaustive=False), cases=()), _taut_facts.FieldDef(name='syntax_kind', tag=2, type=_taut_facts.Scalar(kind='str'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='children', tag=3, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='result_type', tag=4, type=_taut_facts.MsgRef(name='NodeRef'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='syntax', tag=5, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='name_details', tag=6, type=_taut_facts.MsgRef(name='NameExpressionDetails'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='view', enum='ExpressionView', member='name'),)), _taut_facts.FieldDef(name='call', tag=7, type=_taut_facts.MsgRef(name='CallExpressionDetails'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='view', enum='ExpressionView', member='call'),)), _taut_facts.FieldDef(name='concept_application', tag=8, type=_taut_facts.MsgRef(name='ConceptExpressionDetails'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='view', enum='ExpressionView', member='concept_application'),)), _taut_facts.FieldDef(name='literal', tag=9, type=_taut_facts.MsgRef(name='LiteralExpressionDetails'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='view', enum='ExpressionView', member='literal'),)), _taut_facts.FieldDef(name='validation_input', tag=10, type=_taut_facts.MsgRef(name='ValidationExpressionDetails'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='view', enum='ExpressionView', member='validation_input'),))), reserved_tags=(), reserved_names=(), next_id=11, options={}), 'CallArgumentRecord': _taut_facts.MessageDef(name='CallArgumentRecord', fields=(_taut_facts.FieldDef(name='label', tag=1, type=_taut_facts.Scalar(kind='str'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='expression', tag=2, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=3, options={}), 'SyntaxRecord': _taut_facts.MessageDef(name='SyntaxRecord', fields=(_taut_facts.FieldDef(name='form', tag=1, type=_taut_facts.EnumRef(name='SyntaxForm'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='kind', tag=2, type=_taut_facts.Scalar(kind='str'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='text', tag=3, type=_taut_facts.Scalar(kind='str'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='children', tag=4, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='origin', tag=5, type=_taut_facts.MsgRef(name='OriginRecord'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=6, options={}), 'RequirementRecord': _taut_facts.MessageDef(name='RequirementRecord', fields=(_taut_facts.FieldDef(name='role', tag=1, type=_taut_facts.EnumRef(name='RequirementRole'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='expression', tag=2, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='origin', tag=3, type=_taut_facts.MsgRef(name='OriginRecord'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=4, options={}), 'ValueTypeRecord': _taut_facts.MessageDef(name='ValueTypeRecord', fields=(_taut_facts.FieldDef(name='scalar_kind', tag=1, type=_taut_facts.EnumRef(name='ScalarValueKind'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='list_depth', tag=2, type=_taut_facts.Scalar(kind='str'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=3, options={}), 'ListValueDetails': _taut_facts.MessageDef(name='ListValueDetails', fields=(_taut_facts.FieldDef(name='element_type', tag=1, type=_taut_facts.MsgRef(name='ValueTypeRecord'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='items', tag=2, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=3, options={}), 'DecimalLiteralDetails': _taut_facts.MessageDef(name='DecimalLiteralDetails', fields=(_taut_facts.FieldDef(name='sign', tag=1, type=_taut_facts.EnumRef(name='DecimalSign'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='coefficient', tag=2, type=_taut_facts.Scalar(kind='str'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='exponent', tag=3, type=_taut_facts.Scalar(kind='str'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=4, options={}), 'NullLiteralDetails': _taut_facts.MessageDef(name='NullLiteralDetails', fields=(), reserved_tags=(), reserved_names=(), next_id=1, options={}), 'ValueRecord': _taut_facts.MessageDef(name='ValueRecord', fields=(_taut_facts.FieldDef(name='kind', tag=1, type=_taut_facts.EnumRef(name='ValueKind'), optional=False, transient=False, merge=None, options={}, oneof=_taut_facts.OneOfRule(enum='ValueKind', virtual=False, exhaustive=True), cases=()), _taut_facts.FieldDef(name='integer_value', tag=2, type=_taut_facts.Scalar(kind='str'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='kind', enum='ValueKind', member='integer'),)), _taut_facts.FieldDef(name='boolean_value', tag=3, type=_taut_facts.Scalar(kind='bool'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='kind', enum='ValueKind', member='boolean'),)), _taut_facts.FieldDef(name='text_value', tag=4, type=_taut_facts.Scalar(kind='str'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='kind', enum='ValueKind', member='text'),)), _taut_facts.FieldDef(name='list_value', tag=5, type=_taut_facts.MsgRef(name='ListValueDetails'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='kind', enum='ValueKind', member='list_value'),)), _taut_facts.FieldDef(name='decimal_literal', tag=6, type=_taut_facts.MsgRef(name='DecimalLiteralDetails'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='kind', enum='ValueKind', member='decimal_literal'),)), _taut_facts.FieldDef(name='null_literal', tag=7, type=_taut_facts.MsgRef(name='NullLiteralDetails'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='kind', enum='ValueKind', member='null_literal'),))), reserved_tags=(), reserved_names=(), next_id=8, options={}), 'SymbolicInputRecord': _taut_facts.MessageDef(name='SymbolicInputRecord', fields=(_taut_facts.FieldDef(name='formal', tag=1, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='role', tag=2, type=_taut_facts.EnumRef(name='SymbolicRole'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='constraint', tag=3, type=_taut_facts.MsgRef(name='NodeRef'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='origin', tag=4, type=_taut_facts.MsgRef(name='OriginRecord'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=5, options={}), 'PendingSegment': _taut_facts.MessageDef(name='PendingSegment', fields=(_taut_facts.FieldDef(name='kind', tag=1, type=_taut_facts.EnumRef(name='SegmentKind'), optional=False, transient=False, merge=None, options={}, oneof=_taut_facts.OneOfRule(enum='SegmentKind', virtual=False, exhaustive=True), cases=()), _taut_facts.FieldDef(name='items', tag=2, type=_taut_facts.MsgRef(name='NodeRef'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='kind', enum='SegmentKind', member='known'),)), _taut_facts.FieldDef(name='expansion', tag=3, type=_taut_facts.MsgRef(name='NodeRef'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='kind', enum='SegmentKind', member='expansion'),))), reserved_tags=(), reserved_names=(), next_id=4, options={}), 'PendingApplicationDetails': _taut_facts.MessageDef(name='PendingApplicationDetails', fields=(_taut_facts.FieldDef(name='family', tag=1, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='segments', tag=2, type=_taut_facts.ListOf(elem=_taut_facts.MsgRef(name='PendingSegment')), optional=False, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=3, options={}), 'PendingEvaluationDetails': _taut_facts.MessageDef(name='PendingEvaluationDetails', fields=(_taut_facts.FieldDef(name='syntax', tag=1, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='bindings', tag=2, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=3, options={}), 'PendingMemberDetails': _taut_facts.MessageDef(name='PendingMemberDetails', fields=(_taut_facts.FieldDef(name='receiver', tag=1, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='name', tag=2, type=_taut_facts.Scalar(kind='str'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=3, options={}), 'PendingIndexDetails': _taut_facts.MessageDef(name='PendingIndexDetails', fields=(_taut_facts.FieldDef(name='receiver', tag=1, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='index', tag=2, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=3, options={}), 'PendingRecord': _taut_facts.MessageDef(name='PendingRecord', fields=(_taut_facts.FieldDef(name='operation', tag=1, type=_taut_facts.EnumRef(name='PendingOperation'), optional=False, transient=False, merge=None, options={}, oneof=_taut_facts.OneOfRule(enum='PendingOperation', virtual=False, exhaustive=True), cases=()), _taut_facts.FieldDef(name='symbolic_inputs', tag=2, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='origin', tag=3, type=_taut_facts.MsgRef(name='OriginRecord'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='application', tag=4, type=_taut_facts.MsgRef(name='PendingApplicationDetails'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='operation', enum='PendingOperation', member='application'),)), _taut_facts.FieldDef(name='evaluation', tag=5, type=_taut_facts.MsgRef(name='PendingEvaluationDetails'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='operation', enum='PendingOperation', member='value'), _taut_facts.CaseRule(controlling_field='operation', enum='PendingOperation', member='expansion'))), _taut_facts.FieldDef(name='member', tag=6, type=_taut_facts.MsgRef(name='PendingMemberDetails'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='operation', enum='PendingOperation', member='member'),)), _taut_facts.FieldDef(name='index', tag=7, type=_taut_facts.MsgRef(name='PendingIndexDetails'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='operation', enum='PendingOperation', member='index'),))), reserved_tags=(), reserved_names=(), next_id=8, options={}), 'GenericDependencyRecord': _taut_facts.MessageDef(name='GenericDependencyRecord', fields=(_taut_facts.FieldDef(name='pending', tag=1, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='symbolic_inputs', tag=2, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='dependents', tag=3, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='origin', tag=4, type=_taut_facts.MsgRef(name='OriginRecord'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='causes', tag=5, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=6, options={}), 'CauseRecord': _taut_facts.MessageDef(name='CauseRecord', fields=(_taut_facts.FieldDef(name='kind', tag=1, type=_taut_facts.Scalar(kind='str'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='label', tag=2, type=_taut_facts.Scalar(kind='str'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='origin', tag=3, type=_taut_facts.MsgRef(name='OriginRecord'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='causes', tag=4, type=_taut_facts.MsgRef(name='NodeRef'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=5, options={}), 'NodeRecord': _taut_facts.MessageDef(name='NodeRecord', fields=(_taut_facts.FieldDef(name='tag', tag=1, type=_taut_facts.EnumRef(name='NodeTag'), optional=False, transient=False, merge=None, options={}, oneof=_taut_facts.OneOfRule(enum='NodeTag', virtual=False, exhaustive=True), cases=()), _taut_facts.FieldDef(name='declaration', tag=2, type=_taut_facts.MsgRef(name='DeclarationRecord'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='tag', enum='NodeTag', member='declaration'),)), _taut_facts.FieldDef(name='binding', tag=3, type=_taut_facts.MsgRef(name='BindingRecord'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='tag', enum='NodeTag', member='binding'),)), _taut_facts.FieldDef(name='sequence', tag=4, type=_taut_facts.MsgRef(name='SequenceRecord'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='tag', enum='NodeTag', member='sequence'),)), _taut_facts.FieldDef(name='target_attachment', tag=5, type=_taut_facts.MsgRef(name='TargetAttachmentRecord'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='tag', enum='NodeTag', member='target_attachment'),)), _taut_facts.FieldDef(name='expression', tag=6, type=_taut_facts.MsgRef(name='ExpressionRecord'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='tag', enum='NodeTag', member='expression'),)), _taut_facts.FieldDef(name='call_argument', tag=7, type=_taut_facts.MsgRef(name='CallArgumentRecord'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='tag', enum='NodeTag', member='call_argument'),)), _taut_facts.FieldDef(name='syntax', tag=8, type=_taut_facts.MsgRef(name='SyntaxRecord'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='tag', enum='NodeTag', member='syntax'),)), _taut_facts.FieldDef(name='requirement', tag=9, type=_taut_facts.MsgRef(name='RequirementRecord'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='tag', enum='NodeTag', member='requirement'),)), _taut_facts.FieldDef(name='value', tag=10, type=_taut_facts.MsgRef(name='ValueRecord'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='tag', enum='NodeTag', member='value'),)), _taut_facts.FieldDef(name='symbolic_input', tag=11, type=_taut_facts.MsgRef(name='SymbolicInputRecord'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='tag', enum='NodeTag', member='symbolic_input'),)), _taut_facts.FieldDef(name='pending', tag=12, type=_taut_facts.MsgRef(name='PendingRecord'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='tag', enum='NodeTag', member='pending'),)), _taut_facts.FieldDef(name='generic_dependency', tag=13, type=_taut_facts.MsgRef(name='GenericDependencyRecord'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='tag', enum='NodeTag', member='generic_dependency'),)), _taut_facts.FieldDef(name='cause', tag=14, type=_taut_facts.MsgRef(name='CauseRecord'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='tag', enum='NodeTag', member='cause'),)), _taut_facts.FieldDef(name='component_view', tag=15, type=_taut_facts.MsgRef(name='ComponentViewRecord'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='tag', enum='NodeTag', member='component_view'),)), _taut_facts.FieldDef(name='component_edge', tag=16, type=_taut_facts.MsgRef(name='ComponentEdgeRecord'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='tag', enum='NodeTag', member='component_edge'),)), _taut_facts.FieldDef(name='lookup', tag=17, type=_taut_facts.MsgRef(name='LookupRecord'), optional=True, transient=False, merge=None, options={}, oneof=None, cases=(_taut_facts.CaseRule(controlling_field='tag', enum='NodeTag', member='lookup'),))), reserved_tags=(), reserved_names=(), next_id=18, options={}), 'GraphDocument': _taut_facts.MessageDef(name='GraphDocument', fields=(_taut_facts.FieldDef(name='format', tag=1, type=_taut_facts.Scalar(kind='str'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='version', tag=2, type=_taut_facts.Scalar(kind='int'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='state', tag=3, type=_taut_facts.EnumRef(name='ResultState'), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='sources', tag=4, type=_taut_facts.ListOf(elem=_taut_facts.MsgRef(name='SourceRecord')), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='roots', tag=5, type=_taut_facts.ListOf(elem=_taut_facts.MsgRef(name='RootOutcome')), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='nodes', tag=6, type=_taut_facts.MapOf(key=_taut_facts.Scalar(kind='str'), value=_taut_facts.MsgRef(name='NodeRecord')), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='diagnostics', tag=7, type=_taut_facts.ListOf(elem=_taut_facts.MsgRef(name='DiagnosticRecord')), optional=False, transient=False, merge=None, options={}, oneof=None, cases=()), _taut_facts.FieldDef(name='generic_dependencies', tag=8, type=_taut_facts.ListOf(elem=_taut_facts.MsgRef(name='NodeRef')), optional=False, transient=False, merge=None, options={}, oneof=None, cases=())), reserved_tags=(), reserved_names=(), next_id=9, options={})}, services={}, extensions=(), options={}))
SCHEMA_DESCRIPTOR, BINDING = _taut_publish(
    SCHEMA, {'NodeRef': NodeRef, 'SourceRecord': SourceRecord, 'OriginRecord': OriginRecord, 'NamePath': NamePath, 'RootOutcome': RootOutcome, 'RelatedDiagnostic': RelatedDiagnostic, 'CandidateDiagnostic': CandidateDiagnostic, 'DiagnosticRecord': DiagnosticRecord, 'SequenceItems': SequenceItems, 'SequenceSlice': SequenceSlice, 'SequenceConcat': SequenceConcat, 'SequenceRecord': SequenceRecord, 'WorldDetails': WorldDetails, 'CapturedLexicalScope': CapturedLexicalScope, 'ProjectionMember': ProjectionMember, 'ComponentViewRecord': ComponentViewRecord, 'ComponentEdgeRecord': ComponentEdgeRecord, 'LookupRecord': LookupRecord, 'ResourceDetails': ResourceDetails, 'RelationDetails': RelationDetails, 'TypeDetails': TypeDetails, 'FieldDetails': FieldDetails, 'CallableDetails': CallableDetails, 'ConceptDetails': ConceptDetails, 'DeclarationRecord': DeclarationRecord, 'BindingRecord': BindingRecord, 'TargetAttachmentRecord': TargetAttachmentRecord, 'NameExpressionDetails': NameExpressionDetails, 'CallExpressionDetails': CallExpressionDetails, 'ConceptExpressionDetails': ConceptExpressionDetails, 'LiteralExpressionDetails': LiteralExpressionDetails, 'ValidationExpressionDetails': ValidationExpressionDetails, 'ExpressionRecord': ExpressionRecord, 'CallArgumentRecord': CallArgumentRecord, 'SyntaxRecord': SyntaxRecord, 'RequirementRecord': RequirementRecord, 'ValueTypeRecord': ValueTypeRecord, 'ListValueDetails': ListValueDetails, 'DecimalLiteralDetails': DecimalLiteralDetails, 'NullLiteralDetails': NullLiteralDetails, 'ValueRecord': ValueRecord, 'SymbolicInputRecord': SymbolicInputRecord, 'PendingSegment': PendingSegment, 'PendingApplicationDetails': PendingApplicationDetails, 'PendingEvaluationDetails': PendingEvaluationDetails, 'PendingMemberDetails': PendingMemberDetails, 'PendingIndexDetails': PendingIndexDetails, 'PendingRecord': PendingRecord, 'GenericDependencyRecord': GenericDependencyRecord, 'CauseRecord': CauseRecord, 'NodeRecord': NodeRecord, 'GraphDocument': GraphDocument},
    {'ResultState': ResultState, 'RootRole': RootRole, 'Severity': Severity, 'NodeTag': NodeTag, 'DeclarationView': DeclarationView, 'ImplementationKind': ImplementationKind, 'SequenceKind': SequenceKind, 'ExpressionView': ExpressionView, 'SyntaxForm': SyntaxForm, 'RequirementRole': RequirementRole, 'ValueKind': ValueKind, 'DecimalSign': DecimalSign, 'ScalarValueKind': ScalarValueKind, 'SymbolicRole': SymbolicRole, 'PendingOperation': PendingOperation, 'SegmentKind': SegmentKind, 'ComponentViewRole': ComponentViewRole, 'MemberLookupStatus': MemberLookupStatus, 'ComponentEdgeRole': ComponentEdgeRole, 'Visibility': Visibility, 'LookupMode': LookupMode, 'LookupOutcome': LookupOutcome, 'LookupUnavailableReason': LookupUnavailableReason},
    identity='garns.resolved_graph.v2', ir_version=3, external=(),
    attributes={'NodeRef': {'node_id': 'node_id'}, 'SourceRecord': {'source_id': 'source_id', 'path': 'path'}, 'OriginRecord': {'source_id': 'source_id', 'line': 'line', 'column': 'column', 'end_line': 'end_line', 'end_column': 'end_column'}, 'NamePath': {'components': 'components'}, 'RootOutcome': {'role': 'role', 'selector': 'selector', 'state': 'state', 'node': 'node', 'diagnostics': 'diagnostics', 'generic_dependencies': 'generic_dependencies', 'source_id': 'source_id'}, 'RelatedDiagnostic': {'message': 'message', 'origin': 'origin'}, 'CandidateDiagnostic': {'label': 'label', 'rejection_kind': 'rejection_kind', 'substitution_kind': 'substitution_kind', 'reason': 'reason', 'origin': 'origin', 'failure_origin': 'failure_origin', 'notes': 'notes'}, 'DiagnosticRecord': {'diagnostic_id': 'diagnostic_id', 'severity': 'severity', 'code': 'code', 'message': 'message', 'origin': 'origin', 'related': 'related', 'candidates': 'candidates', 'provenance': 'provenance'}, 'SequenceItems': {'items': 'items'}, 'SequenceSlice': {'source': 'source', 'start': 'start'}, 'SequenceConcat': {'parts': 'parts'}, 'SequenceRecord': {'length': 'length', 'representation': 'representation', 'items': 'items', 'slice': 'slice', 'concat': 'concat'}, 'WorldDetails': {'declarations': 'declarations', 'primary_view': 'primary_view', 'lookups': 'lookups'}, 'CapturedLexicalScope': {'members': 'members', 'bindings': 'bindings'}, 'ProjectionMember': {'name': 'name', 'public_sources': 'public_sources'}, 'ComponentViewRecord': {'role': 'role', 'component': 'component', 'facade': 'facade', 'definition': 'definition', 'bindings': 'bindings', 'members': 'members', 'edges': 'edges', 'lexical_scopes': 'lexical_scopes', 'projection_of': 'projection_of', 'projection_members': 'projection_members', 'member_lookup_status': 'member_lookup_status'}, 'ComponentEdgeRecord': {'source_view': 'source_view', 'target_view': 'target_view', 'role': 'role', 'alias': 'alias', 'visibility': 'visibility', 'origin': 'origin', 'binding_formal': 'binding_formal'}, 'LookupRecord': {'root_world': 'root_world', 'context_view': 'context_view', 'mode': 'mode', 'path': 'path', 'outcome': 'outcome', 'selected_source': 'selected_source', 'target': 'target', 'continuation_view': 'continuation_view', 'candidates': 'candidates', 'unavailable_reason': 'unavailable_reason'}, 'ResourceDetails': {'row_type': 'row_type', 'fields': 'fields', 'identity_paths': 'identity_paths', 'constraints': 'constraints', 'target_name': 'target_name'}, 'RelationDetails': {'declared_row': 'declared_row', 'key_paths': 'key_paths', 'query': 'query', 'forwarded_fields': 'forwarded_fields'}, 'TypeDetails': {'base_type': 'base_type', 'requires': 'requires', 'fields': 'fields'}, 'FieldDetails': {'declared_type': 'declared_type', 'default_expressions': 'default_expressions', 'policy_expressions': 'policy_expressions'}, 'CallableDetails': {'parameters': 'parameters', 'body': 'body', 'implementation_kind': 'implementation_kind'}, 'ConceptDetails': {'condition': 'condition'}, 'DeclarationRecord': {'view': 'view', 'kind': 'kind', 'name': 'name', 'path': 'path', 'origin': 'origin', 'bindings': 'bindings', 'arguments': 'arguments', 'template_requirements': 'template_requirements', 'target_scopes': 'target_scopes', 'alias_target': 'alias_target', 'constant_value': 'constant_value', 'world': 'world', 'resource': 'resource', 'type_details': 'type_details', 'field': 'field', 'callable': 'callable', 'concept': 'concept', 'owner': 'owner', 'component_view': 'component_view', 'relation': 'relation', 'referent': 'referent', 'role_owner': 'role_owner', 'semantic_reference': 'semantic_reference'}, 'BindingRecord': {'formal': 'formal', 'actual': 'actual'}, 'TargetAttachmentRecord': {'module': 'module', 'owner_path': 'owner_path', 'origin': 'origin'}, 'NameExpressionDetails': {'referenced_declaration': 'referenced_declaration'}, 'CallExpressionDetails': {'callee': 'callee', 'arguments': 'arguments'}, 'ConceptExpressionDetails': {'concept': 'concept', 'arguments': 'arguments'}, 'LiteralExpressionDetails': {'value': 'value'}, 'ValidationExpressionDetails': {'validation_owner': 'validation_owner'}, 'ExpressionRecord': {'view': 'view', 'syntax_kind': 'syntax_kind', 'children': 'children', 'result_type': 'result_type', 'syntax': 'syntax', 'name_details': 'name_details', 'call': 'call', 'concept_application': 'concept_application', 'literal': 'literal', 'validation_input': 'validation_input'}, 'CallArgumentRecord': {'label': 'label', 'expression': 'expression'}, 'SyntaxRecord': {'form': 'form', 'kind': 'kind', 'text': 'text', 'children': 'children', 'origin': 'origin'}, 'RequirementRecord': {'role': 'role', 'expression': 'expression', 'origin': 'origin'}, 'ValueTypeRecord': {'scalar_kind': 'scalar_kind', 'list_depth': 'list_depth'}, 'ListValueDetails': {'element_type': 'element_type', 'items': 'items'}, 'DecimalLiteralDetails': {'sign': 'sign', 'coefficient': 'coefficient', 'exponent': 'exponent'}, 'NullLiteralDetails': {}, 'ValueRecord': {'kind': 'kind', 'integer_value': 'integer_value', 'boolean_value': 'boolean_value', 'text_value': 'text_value', 'list_value': 'list_value', 'decimal_literal': 'decimal_literal', 'null_literal': 'null_literal'}, 'SymbolicInputRecord': {'formal': 'formal', 'role': 'role', 'constraint': 'constraint', 'origin': 'origin'}, 'PendingSegment': {'kind': 'kind', 'items': 'items', 'expansion': 'expansion'}, 'PendingApplicationDetails': {'family': 'family', 'segments': 'segments'}, 'PendingEvaluationDetails': {'syntax': 'syntax', 'bindings': 'bindings'}, 'PendingMemberDetails': {'receiver': 'receiver', 'name': 'name'}, 'PendingIndexDetails': {'receiver': 'receiver', 'index': 'index'}, 'PendingRecord': {'operation': 'operation', 'symbolic_inputs': 'symbolic_inputs', 'origin': 'origin', 'application': 'application', 'evaluation': 'evaluation', 'member': 'member', 'index': 'index'}, 'GenericDependencyRecord': {'pending': 'pending', 'symbolic_inputs': 'symbolic_inputs', 'dependents': 'dependents', 'origin': 'origin', 'causes': 'causes'}, 'CauseRecord': {'kind': 'kind', 'label': 'label', 'origin': 'origin', 'causes': 'causes'}, 'NodeRecord': {'tag': 'tag', 'declaration': 'declaration', 'binding': 'binding', 'sequence': 'sequence', 'target_attachment': 'target_attachment', 'expression': 'expression', 'call_argument': 'call_argument', 'syntax': 'syntax', 'requirement': 'requirement', 'value': 'value', 'symbolic_input': 'symbolic_input', 'pending': 'pending', 'generic_dependency': 'generic_dependency', 'cause': 'cause', 'component_view': 'component_view', 'component_edge': 'component_edge', 'lookup': 'lookup'}, 'GraphDocument': {'format': 'format', 'version': 'version', 'state': 'state', 'sources': 'sources', 'roots': 'roots', 'nodes': 'nodes', 'diagnostics': 'diagnostics', 'generic_dependencies': 'generic_dependencies'}})

__all__ = ['ResultState', 'RootRole', 'Severity', 'NodeTag', 'DeclarationView', 'ImplementationKind', 'SequenceKind', 'ExpressionView', 'SyntaxForm', 'RequirementRole', 'ValueKind', 'DecimalSign', 'ScalarValueKind', 'SymbolicRole', 'PendingOperation', 'SegmentKind', 'ComponentViewRole', 'MemberLookupStatus', 'ComponentEdgeRole', 'Visibility', 'LookupMode', 'LookupOutcome', 'LookupUnavailableReason', 'NodeRef', 'SourceRecord', 'OriginRecord', 'NamePath', 'RootOutcome', 'RelatedDiagnostic', 'CandidateDiagnostic', 'DiagnosticRecord', 'SequenceItems', 'SequenceSlice', 'SequenceConcat', 'SequenceRecord', 'WorldDetails', 'CapturedLexicalScope', 'ProjectionMember', 'ComponentViewRecord', 'ComponentEdgeRecord', 'LookupRecord', 'ResourceDetails', 'RelationDetails', 'TypeDetails', 'FieldDetails', 'CallableDetails', 'ConceptDetails', 'DeclarationRecord', 'BindingRecord', 'TargetAttachmentRecord', 'NameExpressionDetails', 'CallExpressionDetails', 'ConceptExpressionDetails', 'LiteralExpressionDetails', 'ValidationExpressionDetails', 'ExpressionRecord', 'CallArgumentRecord', 'SyntaxRecord', 'RequirementRecord', 'ValueTypeRecord', 'ListValueDetails', 'DecimalLiteralDetails', 'NullLiteralDetails', 'ValueRecord', 'SymbolicInputRecord', 'PendingSegment', 'PendingApplicationDetails', 'PendingEvaluationDetails', 'PendingMemberDetails', 'PendingIndexDetails', 'PendingRecord', 'GenericDependencyRecord', 'CauseRecord', 'NodeRecord', 'GraphDocument', 'SCHEMA', 'SCHEMA_DESCRIPTOR', 'BINDING']
