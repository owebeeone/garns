// Generated from the explicit graph-contract probe. Do not edit.
// No application-specific runtime helper is called.
#[derive(Debug, PartialEq, Eq)]
pub enum ProbeGraphError {
    MissingTarget(&'static str),
    WrongTarget(&'static str),
    NullReference(&'static str),
    InvalidPayload(&'static str),
}

fn probe_payload_declaration_record(value: &r::DeclarationRecord) -> Result<(), ProbeGraphError> {
    let active = 0 + usize::from(value.callable.is_some()) + usize::from(value.concept.is_some()) + usize::from(value.field.is_some()) + usize::from(value.relation.is_some()) + usize::from(value.relationship.is_some()) + usize::from(value.resource.is_some()) + usize::from(value.type_details.is_some()) + usize::from(value.world.is_some());
    match value.view {
        r::DeclarationView::Callable => {
            if active != 1 || value.callable.is_none() {
                return Err(ProbeGraphError::InvalidPayload("DeclarationRecord"));
            }
        }
        r::DeclarationView::Concept => {
            if active != 1 || value.concept.is_none() {
                return Err(ProbeGraphError::InvalidPayload("DeclarationRecord"));
            }
        }
        r::DeclarationView::Declaration => {
            if active != 0 {
                return Err(ProbeGraphError::InvalidPayload("DeclarationRecord"));
            }
        }
        r::DeclarationView::Field => {
            if active != 1 || value.field.is_none() {
                return Err(ProbeGraphError::InvalidPayload("DeclarationRecord"));
            }
        }
        r::DeclarationView::Relation => {
            if active != 1 || value.relation.is_none() {
                return Err(ProbeGraphError::InvalidPayload("DeclarationRecord"));
            }
        }
        r::DeclarationView::Relationship => {
            if active != 1 || value.relationship.is_none() {
                return Err(ProbeGraphError::InvalidPayload("DeclarationRecord"));
            }
        }
        r::DeclarationView::Resource => {
            if active != 1 || value.resource.is_none() {
                return Err(ProbeGraphError::InvalidPayload("DeclarationRecord"));
            }
        }
        r::DeclarationView::TypeView => {
            if active != 1 || value.type_details.is_none() {
                return Err(ProbeGraphError::InvalidPayload("DeclarationRecord"));
            }
        }
        r::DeclarationView::World => {
            if active != 1 || value.world.is_none() {
                return Err(ProbeGraphError::InvalidPayload("DeclarationRecord"));
            }
        }
    }
    Ok(())
}

fn probe_payload_node_record(value: &r::NodeRecord) -> Result<(), ProbeGraphError> {
    let active = 0 + usize::from(value.binding.is_some()) + usize::from(value.call_argument.is_some()) + usize::from(value.cause.is_some()) + usize::from(value.declaration.is_some()) + usize::from(value.expression.is_some()) + usize::from(value.generic_dependency.is_some()) + usize::from(value.pending.is_some()) + usize::from(value.requirement.is_some()) + usize::from(value.sequence.is_some()) + usize::from(value.symbolic_input.is_some()) + usize::from(value.syntax.is_some()) + usize::from(value.target_attachment.is_some()) + usize::from(value.value.is_some());
    match value.tag {
        r::NodeTag::Binding => {
            if active != 1 || value.binding.is_none() {
                return Err(ProbeGraphError::InvalidPayload("NodeRecord"));
            }
        }
        r::NodeTag::CallArgument => {
            if active != 1 || value.call_argument.is_none() {
                return Err(ProbeGraphError::InvalidPayload("NodeRecord"));
            }
        }
        r::NodeTag::Cause => {
            if active != 1 || value.cause.is_none() {
                return Err(ProbeGraphError::InvalidPayload("NodeRecord"));
            }
        }
        r::NodeTag::Declaration => {
            if active != 1 || value.declaration.is_none() {
                return Err(ProbeGraphError::InvalidPayload("NodeRecord"));
            }
            let selected = value.declaration.as_ref().ok_or(ProbeGraphError::InvalidPayload("NodeRecord"))?;
            probe_payload_declaration_record(selected)?;
        }
        r::NodeTag::Expression => {
            if active != 1 || value.expression.is_none() {
                return Err(ProbeGraphError::InvalidPayload("NodeRecord"));
            }
        }
        r::NodeTag::GenericDependency => {
            if active != 1 || value.generic_dependency.is_none() {
                return Err(ProbeGraphError::InvalidPayload("NodeRecord"));
            }
        }
        r::NodeTag::Pending => {
            if active != 1 || value.pending.is_none() {
                return Err(ProbeGraphError::InvalidPayload("NodeRecord"));
            }
        }
        r::NodeTag::Requirement => {
            if active != 1 || value.requirement.is_none() {
                return Err(ProbeGraphError::InvalidPayload("NodeRecord"));
            }
        }
        r::NodeTag::Sequence => {
            if active != 1 || value.sequence.is_none() {
                return Err(ProbeGraphError::InvalidPayload("NodeRecord"));
            }
        }
        r::NodeTag::SymbolicInput => {
            if active != 1 || value.symbolic_input.is_none() {
                return Err(ProbeGraphError::InvalidPayload("NodeRecord"));
            }
        }
        r::NodeTag::Syntax => {
            if active != 1 || value.syntax.is_none() {
                return Err(ProbeGraphError::InvalidPayload("NodeRecord"));
            }
        }
        r::NodeTag::TargetAttachment => {
            if active != 1 || value.target_attachment.is_none() {
                return Err(ProbeGraphError::InvalidPayload("NodeRecord"));
            }
        }
        r::NodeTag::Value => {
            if active != 1 || value.value.is_none() {
                return Err(ProbeGraphError::InvalidPayload("NodeRecord"));
            }
        }
    }
    Ok(())
}

pub fn validate_alias_reference(graph: &r::GraphDocument, value: &r::DeclarationRecord) -> Result<(), ProbeGraphError> {
    if let Some(reference) = &value.alias_target {
        let target0 = graph.nodes.get(&reference.node_id).ok_or(ProbeGraphError::MissingTarget("DeclarationRecord.alias_target"))?;
        probe_payload_node_record(target0)?;
    }
    Ok(())
}

pub fn validate_field_reference(graph: &r::GraphDocument, value: &r::FieldDetails) -> Result<(), ProbeGraphError> {
    {
        let reference = &value.declared_type;
        let target0 = graph.nodes.get(&reference.node_id).ok_or(ProbeGraphError::MissingTarget("FieldDetails.declared_type"))?;
        probe_payload_node_record(target0)?;
        if target0.tag != r::NodeTag::Declaration {
            return Err(ProbeGraphError::WrongTarget("FieldDetails.declared_type"));
        }
        let target1 = target0.declaration.as_ref().ok_or(ProbeGraphError::InvalidPayload("NodeRecord"))?;
        if target1.view != r::DeclarationView::TypeView {
            return Err(ProbeGraphError::WrongTarget("FieldDetails.declared_type"));
        }
    }
    Ok(())
}

pub fn validate_required_type_root(graph: &r::GraphDocument, value: &r::RootOutcome) -> Result<(), ProbeGraphError> {
    {
        let reference = value.node.as_ref().ok_or(ProbeGraphError::NullReference("RootOutcome.node"))?;
        let target0 = graph.nodes.get(&reference.node_id).ok_or(ProbeGraphError::MissingTarget("RootOutcome.node"))?;
        probe_payload_node_record(target0)?;
        if target0.tag != r::NodeTag::Declaration {
            return Err(ProbeGraphError::WrongTarget("RootOutcome.node"));
        }
        let target1 = target0.declaration.as_ref().ok_or(ProbeGraphError::InvalidPayload("NodeRecord"))?;
        if target1.view != r::DeclarationView::TypeView {
            return Err(ProbeGraphError::WrongTarget("RootOutcome.node"));
        }
    }
    Ok(())
}
