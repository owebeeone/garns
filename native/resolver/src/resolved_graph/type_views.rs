//! Specialized immutable views of already checked contracts. These methods only
//! follow published links; they retain no semantic session or syntax evaluator.
use super::*;

#[derive(Clone, Debug)]
pub(super) struct Attachment {
    pub(super) module: usize,
    pub(super) owner_path: Vec<String>,
    pub(super) origin: Option<Origin>,
}

#[derive(Clone, Debug)]
pub struct TargetAttachment {
    data: Arc<Data>,
    declaration: usize,
    location: AttachmentLocation,
}
#[derive(Clone, Debug)]
enum AttachmentLocation {
    TargetName,
    Scope(usize),
}
impl TargetAttachment {
    fn details(&self) -> &Attachment {
        if let AttachmentLocation::Scope(index) = self.location {
            return &self.data.declaration_target_scopes[&self.declaration][index];
        }
        let View::CheckedResource {
            target_name: Some(attachment),
            ..
        } = &self.data.nodes[self.declaration].view
        else {
            unreachable!("published attachment view");
        };
        attachment
    }
    pub fn module(&self) -> Declaration {
        Declaration {
            data: self.data.clone(),
            node: self.details().module,
        }
    }
    pub fn owner_path(&self) -> &[String] {
        &self.details().owner_path
    }
    pub fn origin(&self) -> Option<&Origin> {
        self.details().origin.as_ref()
    }
}

#[derive(Clone, Debug)]
pub struct Requirement {
    data: Arc<Data>,
    index: usize,
}
impl Requirement {
    pub fn role(&self) -> &'static str {
        self.data.requirements[self.index].role
    }
    pub fn expression(&self) -> Expression {
        Expression {
            data: self.data.clone(),
            index: self.data.requirements[self.index].expression,
        }
    }
    pub fn origin(&self) -> Option<&Origin> {
        self.data.requirements[self.index].origin.as_ref()
    }
}

fn canonical_facet_declaration(data: &Data, node: usize) -> usize {
    let canonical = data.metadata.canonical_reference(node);
    data.metadata
        .contextual_referent(canonical)
        .unwrap_or(canonical)
}

impl Declaration {
    pub fn template_requirements(&self) -> impl ExactSizeIterator<Item = Requirement> + '_ {
        let canonical = canonical_facet_declaration(&self.data, self.node);
        let indices = self
            .data
            .declaration_requirements
            .get(&self.node)
            .filter(|indices| !indices.is_empty())
            .or_else(|| self.data.declaration_requirements.get(&canonical))
            .map_or(&[][..], Vec::as_slice);
        indices.iter().map(|&index| Requirement {
            data: self.data.clone(),
            index,
        })
    }
    pub fn target_scopes(&self) -> impl ExactSizeIterator<Item = TargetAttachment> + '_ {
        let canonical = canonical_facet_declaration(&self.data, self.node);
        let declaration = if self
            .data
            .declaration_target_scopes
            .get(&self.node)
            .is_some_and(|scopes| !scopes.is_empty())
        {
            self.node
        } else {
            canonical
        };
        let count = self
            .data
            .declaration_target_scopes
            .get(&declaration)
            .map_or(0, Vec::len);
        (0..count).map(move |index| TargetAttachment {
            data: self.data.clone(),
            declaration,
            location: AttachmentLocation::Scope(index),
        })
    }
    pub fn base_type(&self) -> Option<Declaration> {
        let View::CheckedType { base_type, .. } = self.data.nodes[self.node].view else {
            return None;
        };
        Some(Declaration {
            data: self.data.clone(),
            node: base_type,
        })
    }
    pub fn requires(&self) -> Option<impl ExactSizeIterator<Item = Expression> + '_> {
        let roots = match &self.data.nodes[self.node].view {
            View::CheckedType { requires, .. } => requires.as_slice(),
            View::Type { .. } => &[],
            _ => {
                return None;
            }
        };
        Some(roots.iter().map(|&index| Expression {
            data: self.data.clone(),
            index,
        }))
    }
    pub fn condition(&self) -> Option<Expression> {
        let View::Concept { condition, .. } = self.data.nodes[self.node].view else {
            return None;
        };
        Some(Expression {
            data: self.data.clone(),
            index: condition,
        })
    }
    pub fn constraints(&self) -> Option<impl ExactSizeIterator<Item = Syntax> + '_> {
        let roots = match &self.data.nodes[self.node].view {
            View::CheckedResource { constraints, .. } => constraints.as_slice(),
            View::Resource { .. } => &[],
            _ => {
                return None;
            }
        };
        Some(roots.iter().map(|&index| Syntax {
            data: self.data.clone(),
            index,
        }))
    }
    pub fn target_name(&self) -> Option<TargetAttachment> {
        let View::CheckedResource {
            target_name: Some(_),
            ..
        } = &self.data.nodes[self.node].view
        else {
            return None;
        };
        Some(TargetAttachment {
            data: self.data.clone(),
            declaration: self.node,
            location: AttachmentLocation::TargetName,
        })
    }
}

pub(super) enum FacetRecord {
    Type(records::TypeDetails),
    Concept(records::ConceptDetails),
    Resource(records::ResourceDetails),
}

/// The schema-generated records remain the transport contract. Callers provide
/// arena-ID/sequence emitters; this helper introduces no alternate wire layout.
pub(super) fn transport_facet(
    view: &View,
    declaration: impl Fn(usize) -> records::NodeRef,
    expression: impl Fn(usize) -> records::NodeRef,
    syntax: impl Fn(usize) -> records::NodeRef,
    mut sequence: impl FnMut(Vec<records::NodeRef>) -> Result<records::NodeRef, Error>,
    mut attachment: impl FnMut(&Attachment) -> Result<records::NodeRef, Error>,
) -> Result<Option<FacetRecord>, Error> {
    Ok(Some(match view {
        View::CheckedType {
            fields,
            base_type,
            requires,
        } => FacetRecord::Type(records::TypeDetails {
            base_type: Some(declaration(*base_type)),
            fields: sequence(fields.iter().copied().map(&declaration).collect())?,
            requires: sequence(requires.iter().copied().map(&expression).collect())?,
        }),
        View::Concept { condition, .. } => FacetRecord::Concept(records::ConceptDetails {
            condition: expression(*condition),
        }),
        View::CheckedResource {
            row_type,
            fields,
            identity_paths,
            constraints,
            target_name,
        } => FacetRecord::Resource(records::ResourceDetails {
            row_type: row_type.map(&declaration),
            fields: sequence(fields.iter().copied().map(&declaration).collect())?,
            identity_paths: identity_paths.as_ref().map(|paths| {
                paths
                    .iter()
                    .map(|path| records::NamePath {
                        components: path.clone(),
                    })
                    .collect()
            }),
            constraints: sequence(constraints.iter().copied().map(&syntax).collect())?,
            target_name: target_name.as_ref().map(&mut attachment).transpose()?,
        }),
        _ => {
            return Ok(None);
        }
    }))
}

/// Category/ownership consistency only. Compiler decisions are checked facts;
/// import must never type-check a refinement or evaluate a concept condition.
pub(super) fn validate_facet(data: &Data, node: usize) -> Result<(), Error> {
    let fail = super::json_profile::bad;
    let typed = |index: usize| {
        matches!(
            data.nodes[index].kind,
            Kind::BuiltinType
                | Kind::Record
                | Kind::Context
                | Kind::Trait
                | Kind::Type
                | Kind::Intent
                | Kind::Primitive
                | Kind::Enum
                | Kind::ValueType
                | Kind::Format
                | Kind::ProjectionRow
                | Kind::Null
        )
    };
    match &data.nodes[node].view {
        View::CheckedType {
            base_type,
            fields,
            requires,
        } => {
            if !matches!(
                data.nodes[node].kind,
                Kind::Type | Kind::Intent | Kind::Primitive | Kind::Format | Kind::ValueType
            ) || !typed(*base_type)
            {
                return Err(fail("checked type has an invalid carrier category"));
            }
            let mut carrier = *base_type;
            let mut seen = std::collections::BTreeSet::from([node]);
            loop {
                if !seen.insert(carrier) {
                    return Err(fail("cyclic checked type carrier"));
                }
                let View::CheckedType {
                    base_type: next, ..
                } = data.nodes[carrier].view
                else {
                    break;
                };
                carrier = next;
            }
            for &field in fields {
                if data.nodes[field].kind != Kind::Field {
                    return Err(fail("checked type field is not a field declaration"));
                }
            }
            let mut pending = requires.clone();
            let mut seen = std::collections::BTreeSet::new();
            while let Some(root) = pending.pop() {
                if !seen.insert(root) {
                    continue;
                }
                let expression = data
                    .expressions
                    .get(root)
                    .ok_or_else(|| fail("checked type has a dangling requirement expression"))?;
                if let ExpressionDetails::ValidationInput(owner) = expression.details {
                    if owner != node || expression.result_type != Some(*base_type) {
                        return Err(fail(
                            "refinement validation input disagrees with its owning type/carrier",
                        ));
                    }
                }
                pending.extend(expression.children.iter().copied());
            }
        }
        View::Concept {
            condition,
            constant_value,
        } => {
            if data.nodes[node].kind != Kind::Concept || *condition >= data.expressions.len() {
                return Err(fail(
                    "concept condition must reference a published expression",
                ));
            }
            if constant_value
                .is_some_and(|value| !matches!(data.values.get(value), Some(Constant::Boolean(_))))
            {
                return Err(fail("concept cached value must be a Boolean constant"));
            }
        }
        View::CheckedResource {
            row_type,
            fields,
            constraints,
            target_name,
            ..
        } => {
            if !matches!(
                data.nodes[node].kind,
                Kind::Target | Kind::Source | Kind::View
            ) {
                return Err(fail("resource view has the wrong declaration kind"));
            }
            if row_type.is_some_and(|row| !typed(row)) {
                return Err(fail("resource row has the wrong type category"));
            }
            if *fields != checked_row_fields(&data.nodes, *row_type, false)? {
                return Err(fail(
                    "resource field identities/order disagree with checked row carrier",
                ));
            }
            for &field in fields {
                if data.nodes[field].kind != Kind::Field {
                    return Err(fail("resource fields must select field declarations"));
                }
            }
            for &root in constraints {
                if root >= data.syntax.len() {
                    return Err(fail("resource constraint must reference syntax"));
                }
            }
            if let Some(attachment) = target_name {
                if data.nodes[attachment.module].kind != Kind::Module {
                    return Err(fail("target attachment must select a module definition"));
                }
                if data.metadata.declaration_views[attachment.module]
                    .is_some_and(|view| data.metadata.views[view].component.is_some())
                {
                    return Err(fail("target attachment cannot select a created component"));
                }
            }
        }
        _ => {}
    }
    Ok(())
}

/// Resolve only the already published nominal carrier links. Record-field
/// recursion is not followed; every returned field keeps its actual owner.
pub(super) fn checked_row_fields(
    nodes: &[Node],
    row_type: Option<usize>,
    allow_incomplete: bool,
) -> Result<Vec<usize>, Error> {
    let mut current = row_type;
    let mut seen = std::collections::BTreeSet::new();
    while let Some(row) = current {
        if !seen.insert(row) {
            return Err(super::json_profile::bad("cyclic resource row carrier"));
        }
        let node = nodes
            .get(row)
            .ok_or_else(|| super::json_profile::bad("dangling resource row carrier"))?;
        match &node.view {
            View::CheckedType { base_type, .. } => {
                current = Some(*base_type);
            }
            View::Type { fields }
                if matches!(
                    node.kind,
                    Kind::Record
                        | Kind::Context
                        | Kind::Trait
                        | Kind::ValueType
                        | Kind::ProjectionRow
                ) =>
            {
                return Ok(fields.clone());
            }
            View::Base
                if allow_incomplete
                    && matches!(node.kind, Kind::Record | Kind::Type | Kind::Intent) =>
            {
                return Ok(Vec::new());
            }
            _ => {
                return Err(super::json_profile::bad(
                    "resource row carrier must select a published record",
                ));
            }
        }
    }
    Ok(Vec::new())
}
