"""Flat graph transport contract; see dev-docs/schemas/ResolvedGraphTaut-DRAFT.md.

Graph edges are NodeRef IDs, never nested graph objects. Taut Ref below embeds
a record type; it does not itself create an identity-bearing graph edge.
Native Taut oneof rules enforce tagged payloads. Nullable oneof payloads may
be absent in JSON; ordinary optional fields retain their required-nullable policy.
"""

from taut.ir.dsl import BOOL, INT, STR, Case, Enum, F, List, Map, Msg, OneOf, Ref, schema


NodeTag = Enum("NodeTag",
        declaration=0, binding=1, sequence=2, target_attachment=3,
        expression=4, call_argument=5, syntax=6, requirement=7,
        value=8, symbolic_input=9, pending=10, generic_dependency=11, cause=12,
        component_view=13, component_edge=14, lookup=15,
    )

DeclarationView = Enum("DeclarationView",
        declaration=0, world=1, resource=2, type_view=3,
        field=4, callable=5, concept=6, relation=7,
    )

SequenceKind = Enum("SequenceKind",items=0, slice=1, concat=2)

ExpressionView = Enum("ExpressionView",
        structural=0, name=1, call=2, concept_application=3,
        literal=4, validation_input=5,
    )

ValueKind = Enum("ValueKind",integer=0, boolean=1, text=2, list_value=3, decimal_literal=4, null_literal=5)

PendingOperation = Enum("PendingOperation",application=0, value=1, expansion=2, member=3, index=4)

SegmentKind = Enum("SegmentKind",known=0, expansion=1)


SCHEMA = schema(
    ResultState=Enum(complete=0, pending=1, failed=2),
    RootRole=Enum(world=0, library=1),
    Severity=Enum(error=0, warning=1, note=2),
    NodeTag=NodeTag,
    DeclarationView=DeclarationView,
    ImplementationKind=Enum(garns=0, builtin=1, external=2),
    SequenceKind=SequenceKind,
    ExpressionView=ExpressionView,
    SyntaxForm=Enum(tree=0, token=1),
    RequirementRole=Enum(family=0, local=1),
    ValueKind=ValueKind,
    DecimalSign=Enum(positive=0, negative=1),
    ScalarValueKind=Enum(integer=0, boolean=1, text=2),
    SymbolicRole=Enum(value=0, type_role=1, module=2, family=3, pack=4),
    PendingOperation=PendingOperation,
    SegmentKind=SegmentKind,
    ComponentViewRole=Enum(created_primary=0, owned_base=1, definition=2, surface_projection=3),
    MemberLookupStatus=Enum(complete=0, pending=1),
    ComponentEdgeRole=Enum(owned_base=0, shared_base=1, owned_creation=2, supplied_component=3),
    Visibility=Enum(public=0, protected=1, private=2),
    LookupMode=Enum(initial=0, member=1),
    LookupOutcome=Enum(found=0, inaccessible=1, ambiguous=2, unavailable=3, absent=4),
    LookupUnavailableReason=Enum(pending=0, unsupported=1),

    NodeRef=Msg(
        node_id=F(1, STR),
        next_id=2,
    ),
    SourceRecord=Msg(
        source_id=F(1, STR),
        path=F(2, STR),
        next_id=3,
    ),
    OriginRecord=Msg(
        source_id=F(1, STR),
        line=F(2, INT, optional=True),
        column=F(3, INT, optional=True),
        end_line=F(4, INT, optional=True),
        end_column=F(5, INT, optional=True),
        next_id=6,
    ),
    NamePath=Msg(
        components=F(1, List(STR)),
        next_id=2,
    ),
    RootOutcome=Msg(
        role=F(1, Ref.RootRole),
        selector=F(2, List(STR)),
        state=F(3, Ref.ResultState),
        node=F(4, Ref.NodeRef, optional=True),
        diagnostics=F(5, List(STR)),
        generic_dependencies=F(6, List(Ref.NodeRef)),
        source_id=F(7, STR, optional=True),  # Required for failed-root source recovery.
        next_id=8,
    ),
    RelatedDiagnostic=Msg(
        message=F(1, STR),
        origin=F(2, Ref.OriginRecord, optional=True),
        next_id=3,
    ),
    CandidateDiagnostic=Msg(
        label=F(1, STR),
        rejection_kind=F(2, STR),
        substitution_kind=F(3, STR, optional=True),
        reason=F(4, STR),
        origin=F(5, Ref.OriginRecord, optional=True),
        failure_origin=F(6, Ref.OriginRecord, optional=True),
        notes=F(7, List(Ref.RelatedDiagnostic)),
        next_id=8,
    ),
    DiagnosticRecord=Msg(
        diagnostic_id=F(1, STR),
        severity=F(2, Ref.Severity),
        code=F(3, STR),
        message=F(4, STR),
        origin=F(5, Ref.OriginRecord, optional=True),
        related=F(6, List(Ref.RelatedDiagnostic)),
        candidates=F(7, List(Ref.CandidateDiagnostic)),
        provenance=F(8, Ref.NodeRef, optional=True),
        next_id=9,
    ),

    SequenceItems=Msg(
        items=F(1, List(Ref.NodeRef)),
        next_id=2,
    ),
    SequenceSlice=Msg(
        source=F(1, Ref.NodeRef),
        start=F(2, STR),  # Nat decimal, not a bounded wire integer.
        next_id=3,
    ),
    SequenceConcat=Msg(
        parts=F(1, List(Ref.NodeRef)),
        next_id=2,
    ),
    SequenceRecord=Msg(
        length=F(1, STR),  # Nat decimal.
        representation=F(2, OneOf(SequenceKind, exhaustive=True)),
        items=F(3, Ref.SequenceItems, Case(representation=SequenceKind.case.items)),
        slice=F(4, Ref.SequenceSlice, Case(representation=SequenceKind.case.slice)),
        concat=F(5, Ref.SequenceConcat, Case(representation=SequenceKind.case.concat)),
        next_id=6,
    ),

    WorldDetails=Msg(
        declarations=F(1, Ref.NodeRef),
        primary_view=F(2, Ref.NodeRef, optional=True),
        lookups=F(3, Ref.NodeRef, optional=True),
        next_id=4,
    ),
    CapturedLexicalScope=Msg(
        members=F(1, Ref.NodeRef),
        bindings=F(2, Ref.NodeRef),
        next_id=3,
    ),
    ProjectionMember=Msg(
        name=F(1, STR),
        public_sources=F(2, List(Ref.NodeRef)),
        next_id=3,
    ),
    ComponentViewRecord=Msg(
        role=F(1, Ref.ComponentViewRole),
        component=F(2, Ref.NodeRef, optional=True),
        facade=F(3, Ref.NodeRef),
        definition=F(4, Ref.NodeRef),
        bindings=F(5, Ref.NodeRef),
        members=F(6, Ref.NodeRef),
        edges=F(7, Ref.NodeRef),
        lexical_scopes=F(8, List(Ref.CapturedLexicalScope)),
        projection_of=F(9, Ref.NodeRef, optional=True),
        projection_members=F(10, List(Ref.ProjectionMember)),
        member_lookup_status=F(11, Ref.MemberLookupStatus),
        next_id=12,
    ),
    ComponentEdgeRecord=Msg(
        source_view=F(1, Ref.NodeRef),
        target_view=F(2, Ref.NodeRef),
        role=F(3, Ref.ComponentEdgeRole),
        alias=F(4, STR, optional=True),
        visibility=F(5, Ref.Visibility),
        origin=F(6, Ref.OriginRecord, optional=True),
        binding_formal=F(7, Ref.NodeRef, optional=True),
        next_id=8,
    ),
    LookupRecord=Msg(
        root_world=F(1, Ref.NodeRef),
        context_view=F(2, Ref.NodeRef),
        mode=F(3, Ref.LookupMode),
        path=F(4, List(STR)),
        outcome=F(5, Ref.LookupOutcome),
        selected_source=F(6, Ref.NodeRef, optional=True),
        target=F(7, Ref.NodeRef, optional=True),
        continuation_view=F(8, Ref.NodeRef, optional=True),
        candidates=F(9, Ref.NodeRef),
        unavailable_reason=F(10, Ref.LookupUnavailableReason, optional=True),
        next_id=11,
    ),
    ResourceDetails=Msg(
        row_type=F(1, Ref.NodeRef, optional=True),
        fields=F(2, Ref.NodeRef),
        identity_paths=F(3, List(Ref.NamePath), optional=True),
        constraints=F(4, Ref.NodeRef),
        target_name=F(5, Ref.NodeRef, optional=True),
        next_id=6,
    ),
    RelationDetails=Msg(
        declared_row=F(1, Ref.NodeRef),
        key_paths=F(2, List(Ref.NamePath)),
        query=F(3, Ref.NodeRef, optional=True),
        forwarded_fields=F(4, Ref.NodeRef),
        next_id=5,
    ),
    TypeDetails=Msg(
        base_type=F(1, Ref.NodeRef, optional=True),
        requires=F(2, Ref.NodeRef),
        fields=F(3, Ref.NodeRef),
        next_id=4,
    ),
    FieldDetails=Msg(
        declared_type=F(1, Ref.NodeRef),
        default_expressions=F(2, Ref.NodeRef, optional=True),
        policy_expressions=F(3, Ref.NodeRef, optional=True),
        next_id=4,
    ),
    CallableDetails=Msg(
        parameters=F(1, Ref.NodeRef),
        body=F(2, Ref.NodeRef, optional=True),
        implementation_kind=F(3, Ref.ImplementationKind),
        next_id=4,
    ),
    ConceptDetails=Msg(
        condition=F(1, Ref.NodeRef),
        next_id=2,
    ),
    DeclarationRecord=Msg(
        view=F(1, OneOf(DeclarationView, exhaustive=False)),
        kind=F(2, STR),
        name=F(3, STR),
        path=F(4, List(STR)),
        origin=F(5, Ref.OriginRecord, optional=True),
        bindings=F(6, Ref.NodeRef),
        arguments=F(7, Ref.NodeRef),
        template_requirements=F(8, Ref.NodeRef),
        target_scopes=F(9, Ref.NodeRef),
        alias_target=F(10, Ref.NodeRef, optional=True),
        constant_value=F(11, Ref.NodeRef, optional=True),
        world=F(12, Ref.WorldDetails, Case(view=DeclarationView.case.world)),
        resource=F(13, Ref.ResourceDetails, Case(view=DeclarationView.case.resource)),
        type_details=F(14, Ref.TypeDetails, Case(view=DeclarationView.case.type_view)),
        field=F(15, Ref.FieldDetails, Case(view=DeclarationView.case.field)),
        callable=F(16, Ref.CallableDetails, Case(view=DeclarationView.case.callable)),
        concept=F(17, Ref.ConceptDetails, Case(view=DeclarationView.case.concept)),
        owner=F(18, Ref.NodeRef, optional=True),
        component_view=F(19, Ref.NodeRef, optional=True),
        relation=F(20, Ref.RelationDetails, Case(view=DeclarationView.case.relation)),
        referent=F(21, Ref.NodeRef, optional=True),
        role_owner=F(22, Ref.NodeRef, optional=True),
        semantic_reference=F(23, Ref.NodeRef, optional=True),
        next_id=24,
    ),
    BindingRecord=Msg(
        formal=F(1, Ref.NodeRef),
        actual=F(2, Ref.NodeRef),
        next_id=3,
    ),
    TargetAttachmentRecord=Msg(
        module=F(1, Ref.NodeRef),
        owner_path=F(2, List(STR)),
        origin=F(3, Ref.OriginRecord, optional=True),
        next_id=4,
    ),

    NameExpressionDetails=Msg(
        referenced_declaration=F(1, Ref.NodeRef),
        next_id=2,
    ),
    CallExpressionDetails=Msg(
        callee=F(1, Ref.NodeRef),
        arguments=F(2, Ref.NodeRef),
        next_id=3,
    ),
    ConceptExpressionDetails=Msg(
        concept=F(1, Ref.NodeRef),
        arguments=F(2, Ref.NodeRef),
        next_id=3,
    ),
    LiteralExpressionDetails=Msg(
        value=F(1, Ref.NodeRef),
        next_id=2,
    ),
    ValidationExpressionDetails=Msg(
        validation_owner=F(1, Ref.NodeRef),
        next_id=2,
    ),
    ExpressionRecord=Msg(
        view=F(1, OneOf(ExpressionView, exhaustive=False)),
        syntax_kind=F(2, STR),
        children=F(3, Ref.NodeRef),
        result_type=F(4, Ref.NodeRef, optional=True),
        syntax=F(5, Ref.NodeRef),
        name_details=F(6, Ref.NameExpressionDetails, Case(view=ExpressionView.case.name)),
        call=F(7, Ref.CallExpressionDetails, Case(view=ExpressionView.case.call)),
        concept_application=F(8, Ref.ConceptExpressionDetails, Case(view=ExpressionView.case.concept_application)),
        literal=F(9, Ref.LiteralExpressionDetails, Case(view=ExpressionView.case.literal)),
        validation_input=F(10, Ref.ValidationExpressionDetails, Case(view=ExpressionView.case.validation_input)),
        next_id=11,
    ),
    CallArgumentRecord=Msg(
        label=F(1, STR, optional=True),
        expression=F(2, Ref.NodeRef),
        next_id=3,
    ),
    SyntaxRecord=Msg(
        form=F(1, Ref.SyntaxForm),
        kind=F(2, STR),
        text=F(3, STR, optional=True),
        children=F(4, Ref.NodeRef),
        origin=F(5, Ref.OriginRecord, optional=True),
        next_id=6,
    ),
    RequirementRecord=Msg(
        role=F(1, Ref.RequirementRole),
        expression=F(2, Ref.NodeRef),
        origin=F(3, Ref.OriginRecord, optional=True),
        next_id=4,
    ),

    ValueTypeRecord=Msg(
        scalar_kind=F(1, Ref.ScalarValueKind),
        list_depth=F(2, STR),  # Nat; zero is scalar, one is list-of-scalar.
        next_id=3,
    ),
    ListValueDetails=Msg(
        element_type=F(1, Ref.ValueTypeRecord),
        items=F(2, Ref.NodeRef),
        next_id=3,
    ),
    DecimalLiteralDetails=Msg(
        sign=F(1, Ref.DecimalSign),
        coefficient=F(2, STR),
        exponent=F(3, STR),
        next_id=4,
    ),
    NullLiteralDetails=Msg(next_id=1),
    ValueRecord=Msg(
        kind=F(1, OneOf(ValueKind, exhaustive=True)),
        integer_value=F(2, STR, Case(kind=ValueKind.case.integer)),  # Exact signed decimal.
        boolean_value=F(3, BOOL, Case(kind=ValueKind.case.boolean)),
        text_value=F(4, STR, Case(kind=ValueKind.case.text)),
        list_value=F(5, Ref.ListValueDetails, Case(kind=ValueKind.case.list_value)),
        decimal_literal=F(6, Ref.DecimalLiteralDetails, Case(kind=ValueKind.case.decimal_literal)),
        null_literal=F(7, Ref.NullLiteralDetails, Case(kind=ValueKind.case.null_literal)),
        next_id=8,
    ),
    SymbolicInputRecord=Msg(
        formal=F(1, Ref.NodeRef),
        role=F(2, Ref.SymbolicRole),
        constraint=F(3, Ref.NodeRef, optional=True),
        origin=F(4, Ref.OriginRecord, optional=True),
        next_id=5,
    ),
    PendingSegment=Msg(
        kind=F(1, OneOf(SegmentKind, exhaustive=True)),
        items=F(2, Ref.NodeRef, Case(kind=SegmentKind.case.known)),
        expansion=F(3, Ref.NodeRef, Case(kind=SegmentKind.case.expansion)),
        next_id=4,
    ),
    PendingApplicationDetails=Msg(
        family=F(1, Ref.NodeRef),
        segments=F(2, List(Ref.PendingSegment)),
        next_id=3,
    ),
    PendingEvaluationDetails=Msg(
        syntax=F(1, Ref.NodeRef),
        bindings=F(2, Ref.NodeRef),
        next_id=3,
    ),
    PendingMemberDetails=Msg(
        receiver=F(1, Ref.NodeRef),
        name=F(2, STR),
        next_id=3,
    ),
    PendingIndexDetails=Msg(
        receiver=F(1, Ref.NodeRef),
        index=F(2, Ref.NodeRef),
        next_id=3,
    ),
    PendingRecord=Msg(
        operation=F(1, OneOf(PendingOperation, exhaustive=True)),
        symbolic_inputs=F(2, Ref.NodeRef),
        origin=F(3, Ref.OriginRecord, optional=True),
        application=F(4, Ref.PendingApplicationDetails, Case(operation=PendingOperation.case.application)),
        evaluation=F(5, Ref.PendingEvaluationDetails, Case(operation=PendingOperation.case.value), Case(operation=PendingOperation.case.expansion)),
        member=F(6, Ref.PendingMemberDetails, Case(operation=PendingOperation.case.member)),
        index=F(7, Ref.PendingIndexDetails, Case(operation=PendingOperation.case.index)),
        next_id=8,
    ),
    GenericDependencyRecord=Msg(
        pending=F(1, Ref.NodeRef),
        symbolic_inputs=F(2, Ref.NodeRef),
        dependents=F(3, Ref.NodeRef),
        origin=F(4, Ref.OriginRecord, optional=True),
        causes=F(5, Ref.NodeRef),
        next_id=6,
    ),
    CauseRecord=Msg(
        kind=F(1, STR),
        label=F(2, STR),
        origin=F(3, Ref.OriginRecord, optional=True),
        causes=F(4, Ref.NodeRef),
        next_id=5,
    ),

    NodeRecord=Msg(
        tag=F(1, OneOf(NodeTag, exhaustive=True)),
        declaration=F(2, Ref.DeclarationRecord, Case(tag=NodeTag.case.declaration)),
        binding=F(3, Ref.BindingRecord, Case(tag=NodeTag.case.binding)),
        sequence=F(4, Ref.SequenceRecord, Case(tag=NodeTag.case.sequence)),
        target_attachment=F(5, Ref.TargetAttachmentRecord, Case(tag=NodeTag.case.target_attachment)),
        expression=F(6, Ref.ExpressionRecord, Case(tag=NodeTag.case.expression)),
        call_argument=F(7, Ref.CallArgumentRecord, Case(tag=NodeTag.case.call_argument)),
        syntax=F(8, Ref.SyntaxRecord, Case(tag=NodeTag.case.syntax)),
        requirement=F(9, Ref.RequirementRecord, Case(tag=NodeTag.case.requirement)),
        value=F(10, Ref.ValueRecord, Case(tag=NodeTag.case.value)),
        symbolic_input=F(11, Ref.SymbolicInputRecord, Case(tag=NodeTag.case.symbolic_input)),
        pending=F(12, Ref.PendingRecord, Case(tag=NodeTag.case.pending)),
        generic_dependency=F(13, Ref.GenericDependencyRecord, Case(tag=NodeTag.case.generic_dependency)),
        cause=F(14, Ref.CauseRecord, Case(tag=NodeTag.case.cause)),
        component_view=F(15, Ref.ComponentViewRecord, Case(tag=NodeTag.case.component_view)),
        component_edge=F(16, Ref.ComponentEdgeRecord, Case(tag=NodeTag.case.component_edge)),
        lookup=F(17, Ref.LookupRecord, Case(tag=NodeTag.case.lookup)),
        next_id=18,
    ),
    GraphDocument=Msg(
        format=F(1, STR),
        version=F(2, INT),
        state=F(3, Ref.ResultState),
        sources=F(4, List(Ref.SourceRecord)),
        roots=F(5, List(Ref.RootOutcome)),
        nodes=F(6, Map(STR, Ref.NodeRecord)),
        diagnostics=F(7, List(Ref.DiagnosticRecord)),
        generic_dependencies=F(8, List(Ref.NodeRef)),
        next_id=9,
    ),
)


# GARNS-specific development probe, not an upstream Taut option or wire field.
# The probe generator verifies each record/field/discriminator against SCHEMA.
# These annotations express graph integrity, not name lookup or evaluation.
GRAPH_RULES_PROBE = {
    "version": 1,
    "references": {
        "check_field_type": {
            "record": "FieldDetails",
            "fields": {
                "declared_type": {"tag": "declaration", "view": "type_view"},
            },
        },
        "check_binding": {
            "record": "BindingRecord",
            "fields": {
                "formal": {"tag": "declaration", "kind": "parameter"},
                "actual": {},
            },
        },
        "check_alias": {
            "record": "DeclarationRecord",
            "fields": {
                "alias_target": {},
            },
        },
    },
    "tagged_payloads": {
        "check_node_payload": {
            "record": "NodeRecord",
            "discriminator": "tag",
            # Same-name enum members and nullable record fields identify the
            # arms. This explicit convention is validated, never guessed.
            "arms": "enum_member_names",
        },
    },
}
