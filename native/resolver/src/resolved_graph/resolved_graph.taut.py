"""Flat graph transport contract; see dev-docs/schemas/ResolvedGraphTaut-DRAFT.md.

Graph edges are NodeRef IDs, never nested graph objects. Taut Ref below embeds
a record type; it does not itself create an identity-bearing graph edge.
Tagged payloads require exactly the matching arm (Taut has no oneof).
optional=True means a required nullable field, not an omittable field.
"""

from taut.ir.dsl import BOOL, INT, STR, Enum, F, List, Map, Msg, Ref, schema


SCHEMA = schema(
    ResultState=Enum(complete=0, pending=1, failed=2),
    RootRole=Enum(world=0, library=1),
    Severity=Enum(error=0, warning=1, note=2),
    NodeTag=Enum(
        declaration=0, binding=1, sequence=2, target_attachment=3,
        expression=4, call_argument=5, syntax=6, requirement=7,
        value=8, symbolic_input=9, pending=10, generic_dependency=11, cause=12,
    ),
    DeclarationView=Enum(
        declaration=0, world=1, resource=2, type_view=3,
        field=4, callable=5, concept=6,
    ),
    ImplementationKind=Enum(garns=0, builtin=1, external=2),
    SequenceKind=Enum(items=0, slice=1, concat=2),
    ExpressionView=Enum(
        structural=0, name=1, call=2, concept_application=3,
        literal=4, validation_input=5,
    ),
    SyntaxForm=Enum(tree=0, token=1),
    RequirementRole=Enum(family=0, local=1),
    ValueKind=Enum(integer=0, boolean=1, text=2, list_value=3),
    ScalarValueKind=Enum(integer=0, boolean=1, text=2),
    SymbolicRole=Enum(value=0, type_role=1, module=2, family=3, pack=4),
    PendingOperation=Enum(application=0, value=1, expansion=2, member=3, index=4),
    SegmentKind=Enum(known=0, expansion=1),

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
        next_id=7,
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
        representation=F(2, Ref.SequenceKind),
        items=F(3, Ref.SequenceItems, optional=True),
        slice=F(4, Ref.SequenceSlice, optional=True),
        concat=F(5, Ref.SequenceConcat, optional=True),
        next_id=6,
    ),

    WorldDetails=Msg(
        declarations=F(1, Ref.NodeRef),
        next_id=2,
    ),
    ResourceDetails=Msg(
        row_type=F(1, Ref.NodeRef, optional=True),
        fields=F(2, Ref.NodeRef),
        identity_paths=F(3, List(Ref.NamePath), optional=True),
        constraints=F(4, Ref.NodeRef),
        target_name=F(5, Ref.NodeRef, optional=True),
        next_id=6,
    ),
    TypeDetails=Msg(
        base_type=F(1, Ref.NodeRef, optional=True),
        requires=F(2, Ref.NodeRef),
        fields=F(3, Ref.NodeRef),
        next_id=4,
    ),
    FieldDetails=Msg(
        declared_type=F(1, Ref.NodeRef),
        next_id=2,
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
        view=F(1, Ref.DeclarationView),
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
        world=F(12, Ref.WorldDetails, optional=True),
        resource=F(13, Ref.ResourceDetails, optional=True),
        type_details=F(14, Ref.TypeDetails, optional=True),
        field=F(15, Ref.FieldDetails, optional=True),
        callable=F(16, Ref.CallableDetails, optional=True),
        concept=F(17, Ref.ConceptDetails, optional=True),
        next_id=18,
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
        view=F(1, Ref.ExpressionView),
        syntax_kind=F(2, STR),
        children=F(3, Ref.NodeRef),
        result_type=F(4, Ref.NodeRef, optional=True),
        syntax=F(5, Ref.NodeRef),
        name_details=F(6, Ref.NameExpressionDetails, optional=True),
        call=F(7, Ref.CallExpressionDetails, optional=True),
        concept_application=F(8, Ref.ConceptExpressionDetails, optional=True),
        literal=F(9, Ref.LiteralExpressionDetails, optional=True),
        validation_input=F(10, Ref.ValidationExpressionDetails, optional=True),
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
    ValueRecord=Msg(
        kind=F(1, Ref.ValueKind),
        integer_value=F(2, STR, optional=True),  # Exact signed decimal.
        boolean_value=F(3, BOOL, optional=True),
        text_value=F(4, STR, optional=True),
        list_value=F(5, Ref.ListValueDetails, optional=True),
        next_id=6,
    ),
    SymbolicInputRecord=Msg(
        formal=F(1, Ref.NodeRef),
        role=F(2, Ref.SymbolicRole),
        constraint=F(3, Ref.NodeRef, optional=True),
        origin=F(4, Ref.OriginRecord, optional=True),
        next_id=5,
    ),
    PendingSegment=Msg(
        kind=F(1, Ref.SegmentKind),
        items=F(2, Ref.NodeRef, optional=True),
        expansion=F(3, Ref.NodeRef, optional=True),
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
        operation=F(1, Ref.PendingOperation),
        symbolic_inputs=F(2, Ref.NodeRef),
        origin=F(3, Ref.OriginRecord, optional=True),
        application=F(4, Ref.PendingApplicationDetails, optional=True),
        evaluation=F(5, Ref.PendingEvaluationDetails, optional=True),
        member=F(6, Ref.PendingMemberDetails, optional=True),
        index=F(7, Ref.PendingIndexDetails, optional=True),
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
        tag=F(1, Ref.NodeTag),
        declaration=F(2, Ref.DeclarationRecord, optional=True),
        binding=F(3, Ref.BindingRecord, optional=True),
        sequence=F(4, Ref.SequenceRecord, optional=True),
        target_attachment=F(5, Ref.TargetAttachmentRecord, optional=True),
        expression=F(6, Ref.ExpressionRecord, optional=True),
        call_argument=F(7, Ref.CallArgumentRecord, optional=True),
        syntax=F(8, Ref.SyntaxRecord, optional=True),
        requirement=F(9, Ref.RequirementRecord, optional=True),
        value=F(10, Ref.ValueRecord, optional=True),
        symbolic_input=F(11, Ref.SymbolicInputRecord, optional=True),
        pending=F(12, Ref.PendingRecord, optional=True),
        generic_dependency=F(13, Ref.GenericDependencyRecord, optional=True),
        cause=F(14, Ref.CauseRecord, optional=True),
        next_id=15,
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
