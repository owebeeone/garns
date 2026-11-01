"""GENERATED native Python types — do not edit."""
from __future__ import annotations
from dataclasses import dataclass
from enum import Enum

class ResultState(Enum):
    complete = 0
    pending = 1
    failed = 2

class RootRole(Enum):
    world = 0
    library = 1

class Severity(Enum):
    error = 0
    warning = 1
    note = 2

class NodeTag(Enum):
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

class DeclarationView(Enum):
    declaration = 0
    world = 1
    resource = 2
    type_view = 3
    field = 4
    callable = 5
    concept = 6

class ImplementationKind(Enum):
    garns = 0
    builtin = 1
    external = 2

class SequenceKind(Enum):
    items = 0
    slice = 1
    concat = 2

class ExpressionView(Enum):
    structural = 0
    name = 1
    call = 2
    concept_application = 3
    literal = 4
    validation_input = 5

class SyntaxForm(Enum):
    tree = 0
    token = 1

class RequirementRole(Enum):
    family = 0
    local = 1

class ValueKind(Enum):
    integer = 0
    boolean = 1
    text = 2
    list_value = 3

class ScalarValueKind(Enum):
    integer = 0
    boolean = 1
    text = 2

class SymbolicRole(Enum):
    value = 0
    type_role = 1
    module = 2
    family = 3
    pack = 4

class PendingOperation(Enum):
    application = 0
    value = 1
    expansion = 2
    member = 3
    index = 4

class SegmentKind(Enum):
    known = 0
    expansion = 1

@dataclass(slots=True)
class NodeRef:
    node_id: str

@dataclass(slots=True)
class SourceRecord:
    source_id: str
    path: str

@dataclass(slots=True)
class OriginRecord:
    source_id: str
    line: int | None
    column: int | None
    end_line: int | None
    end_column: int | None

@dataclass(slots=True)
class NamePath:
    components: list[str]

@dataclass(slots=True)
class RootOutcome:
    role: RootRole
    selector: list[str]
    state: ResultState
    node: NodeRef | None
    diagnostics: list[str]
    generic_dependencies: list[NodeRef]

@dataclass(slots=True)
class RelatedDiagnostic:
    message: str
    origin: OriginRecord | None

@dataclass(slots=True)
class CandidateDiagnostic:
    label: str
    rejection_kind: str
    substitution_kind: str | None
    reason: str
    origin: OriginRecord | None
    failure_origin: OriginRecord | None
    notes: list[RelatedDiagnostic]

@dataclass(slots=True)
class DiagnosticRecord:
    diagnostic_id: str
    severity: Severity
    code: str
    message: str
    origin: OriginRecord | None
    related: list[RelatedDiagnostic]
    candidates: list[CandidateDiagnostic]
    provenance: NodeRef | None

@dataclass(slots=True)
class SequenceItems:
    items: list[NodeRef]

@dataclass(slots=True)
class SequenceSlice:
    source: NodeRef
    start: str

@dataclass(slots=True)
class SequenceConcat:
    parts: list[NodeRef]

@dataclass(slots=True)
class SequenceRecord:
    length: str
    representation: SequenceKind
    items: SequenceItems | None
    slice: SequenceSlice | None
    concat: SequenceConcat | None

@dataclass(slots=True)
class WorldDetails:
    declarations: NodeRef

@dataclass(slots=True)
class ResourceDetails:
    row_type: NodeRef | None
    fields: NodeRef
    identity_paths: list[NamePath] | None
    constraints: NodeRef
    target_name: NodeRef | None

@dataclass(slots=True)
class TypeDetails:
    base_type: NodeRef | None
    requires: NodeRef
    fields: NodeRef

@dataclass(slots=True)
class FieldDetails:
    declared_type: NodeRef

@dataclass(slots=True)
class CallableDetails:
    parameters: NodeRef
    body: NodeRef | None
    implementation_kind: ImplementationKind

@dataclass(slots=True)
class ConceptDetails:
    condition: NodeRef

@dataclass(slots=True)
class DeclarationRecord:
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
    world: WorldDetails | None
    resource: ResourceDetails | None
    type_details: TypeDetails | None
    field: FieldDetails | None
    callable: CallableDetails | None
    concept: ConceptDetails | None

@dataclass(slots=True)
class BindingRecord:
    formal: NodeRef
    actual: NodeRef

@dataclass(slots=True)
class TargetAttachmentRecord:
    module: NodeRef
    owner_path: list[str]
    origin: OriginRecord | None

@dataclass(slots=True)
class NameExpressionDetails:
    referenced_declaration: NodeRef

@dataclass(slots=True)
class CallExpressionDetails:
    callee: NodeRef
    arguments: NodeRef

@dataclass(slots=True)
class ConceptExpressionDetails:
    concept: NodeRef
    arguments: NodeRef

@dataclass(slots=True)
class LiteralExpressionDetails:
    value: NodeRef

@dataclass(slots=True)
class ValidationExpressionDetails:
    validation_owner: NodeRef

@dataclass(slots=True)
class ExpressionRecord:
    view: ExpressionView
    syntax_kind: str
    children: NodeRef
    result_type: NodeRef | None
    syntax: NodeRef
    name_details: NameExpressionDetails | None
    call: CallExpressionDetails | None
    concept_application: ConceptExpressionDetails | None
    literal: LiteralExpressionDetails | None
    validation_input: ValidationExpressionDetails | None

@dataclass(slots=True)
class CallArgumentRecord:
    label: str | None
    expression: NodeRef

@dataclass(slots=True)
class SyntaxRecord:
    form: SyntaxForm
    kind: str
    text: str | None
    children: NodeRef
    origin: OriginRecord | None

@dataclass(slots=True)
class RequirementRecord:
    role: RequirementRole
    expression: NodeRef
    origin: OriginRecord | None

@dataclass(slots=True)
class ValueTypeRecord:
    scalar_kind: ScalarValueKind
    list_depth: str

@dataclass(slots=True)
class ListValueDetails:
    element_type: ValueTypeRecord
    items: NodeRef

@dataclass(slots=True)
class ValueRecord:
    kind: ValueKind
    integer_value: str | None
    boolean_value: bool | None
    text_value: str | None
    list_value: ListValueDetails | None

@dataclass(slots=True)
class SymbolicInputRecord:
    formal: NodeRef
    role: SymbolicRole
    constraint: NodeRef | None
    origin: OriginRecord | None

@dataclass(slots=True)
class PendingSegment:
    kind: SegmentKind
    items: NodeRef | None
    expansion: NodeRef | None

@dataclass(slots=True)
class PendingApplicationDetails:
    family: NodeRef
    segments: list[PendingSegment]

@dataclass(slots=True)
class PendingEvaluationDetails:
    syntax: NodeRef
    bindings: NodeRef

@dataclass(slots=True)
class PendingMemberDetails:
    receiver: NodeRef
    name: str

@dataclass(slots=True)
class PendingIndexDetails:
    receiver: NodeRef
    index: NodeRef

@dataclass(slots=True)
class PendingRecord:
    operation: PendingOperation
    symbolic_inputs: NodeRef
    origin: OriginRecord | None
    application: PendingApplicationDetails | None
    evaluation: PendingEvaluationDetails | None
    member: PendingMemberDetails | None
    index: PendingIndexDetails | None

@dataclass(slots=True)
class GenericDependencyRecord:
    pending: NodeRef
    symbolic_inputs: NodeRef
    dependents: NodeRef
    origin: OriginRecord | None
    causes: NodeRef

@dataclass(slots=True)
class CauseRecord:
    kind: str
    label: str
    origin: OriginRecord | None
    causes: NodeRef

@dataclass(slots=True)
class NodeRecord:
    tag: NodeTag
    declaration: DeclarationRecord | None
    binding: BindingRecord | None
    sequence: SequenceRecord | None
    target_attachment: TargetAttachmentRecord | None
    expression: ExpressionRecord | None
    call_argument: CallArgumentRecord | None
    syntax: SyntaxRecord | None
    requirement: RequirementRecord | None
    value: ValueRecord | None
    symbolic_input: SymbolicInputRecord | None
    pending: PendingRecord | None
    generic_dependency: GenericDependencyRecord | None
    cause: CauseRecord | None

@dataclass(slots=True)
class GraphDocument:
    format: str
    version: int
    state: ResultState
    sources: list[SourceRecord]
    roots: list[RootOutcome]
    nodes: dict[str, NodeRecord]
    diagnostics: list[DiagnosticRecord]
    generic_dependencies: list[NodeRef]
