//! Link version-two ownership and checked namespace metadata. This consumes
//! generated records and immutable IDs only; it never resolves source.

use super::*;
use crate::resolved_graph::components::{
    ComponentEdge, ComponentView, LexicalScope, Lookup, Metadata, ProjectionMember, ReferenceLinks,
    WorldMetadata,
};

pub(super) fn link(
    records: &r::GraphDocument,
    declarations: &BTreeMap<&str, usize>,
    values: &BTreeMap<&str, usize>,
    packs: &BTreeMap<&str, usize>,
    sources: &BTreeMap<&String, &String>,
) -> Result<Metadata, Error> {
    let ids_for = |tag| {
        records
            .nodes
            .iter()
            .filter(|(_, node)| node.tag == tag)
            .enumerate()
            .map(|(index, (id, _))| (id.as_str(), index))
            .collect::<BTreeMap<_, _>>()
    };
    let view_ids = ids_for(r::NodeTag::ComponentView);
    let edge_ids = ids_for(r::NodeTag::ComponentEdge);
    let lookup_ids = ids_for(r::NodeTag::Lookup);
    let mut metadata = Metadata::default();
    metadata.owners = vec![None; declarations.len()];
    metadata.reference_links = vec![ReferenceLinks::default(); declarations.len()];
    metadata.declaration_views = vec![None; declarations.len()];
    for (id, node) in &records.nodes {
        if let Some(declaration) = &node.declaration {
            let index = declarations[id.as_str()];
            metadata.owners[index] = declaration
                .owner
                .as_ref()
                .map(|reference| lookup(declarations, reference))
                .transpose()?;
            metadata.reference_links[index] = ReferenceLinks {
                semantic_reference: declaration
                    .semantic_reference
                    .as_ref()
                    .map(|reference| lookup(declarations, reference))
                    .transpose()?,
                referent: declaration
                    .referent
                    .as_ref()
                    .map(|reference| lookup(declarations, reference))
                    .transpose()?,
                role_owner: declaration
                    .role_owner
                    .as_ref()
                    .map(|reference| lookup(declarations, reference))
                    .transpose()?,
            };
            metadata.declaration_views[index] = declaration
                .component_view
                .as_ref()
                .map(|reference| lookup(&view_ids, reference))
                .transpose()?;
            if let Some(world) = &declaration.world {
                let primary_view = lookup(
                    &view_ids,
                    world
                        .primary_view
                        .as_ref()
                        .ok_or_else(|| bad("v2 world needs its primary component view"))?,
                )?;
                let lookups = references(
                    records,
                    world
                        .lookups
                        .as_ref()
                        .ok_or_else(|| bad("v2 world needs its lookup sequence"))?,
                    &lookup_ids,
                )?;
                metadata.worlds.insert(
                    index,
                    WorldMetadata {
                        primary_view,
                        lookups,
                    },
                );
            }
        }
        if let Some(view) = &node.component_view {
            let lexical_scopes = view
                .lexical_scopes
                .iter()
                .map(|scope| {
                    Ok(LexicalScope {
                        members: references(records, &scope.members, declarations)?,
                        bindings: bindings(records, &scope.bindings, declarations, values, packs)?,
                    })
                })
                .collect::<Result<Vec<_>, Error>>()?;
            metadata.views.push(ComponentView {
                member_lookup_status: match view.member_lookup_status {
                    r::MemberLookupStatus::Complete => "complete",
                    r::MemberLookupStatus::Pending => "pending",
                },
                projection_of: view
                    .projection_of
                    .as_ref()
                    .map(|reference| lookup(&view_ids, reference))
                    .transpose()?,
                projection_members: view
                    .projection_members
                    .iter()
                    .map(|member| {
                        Ok(ProjectionMember {
                            name: member.name.clone(),
                            public_sources: member
                                .public_sources
                                .iter()
                                .map(|source| lookup(declarations, source))
                                .collect::<Result<Vec<_>, _>>()?,
                        })
                    })
                    .collect::<Result<Vec<_>, Error>>()?,
                role: match view.role {
                    r::ComponentViewRole::CreatedPrimary => "created_primary",
                    r::ComponentViewRole::OwnedBase => "owned_base",
                    r::ComponentViewRole::Definition => "definition",
                    r::ComponentViewRole::SurfaceProjection => "surface_projection",
                },
                component: view
                    .component
                    .as_ref()
                    .map(|reference| lookup(declarations, reference))
                    .transpose()?,
                facade: lookup(declarations, &view.facade)?,
                definition: lookup(declarations, &view.definition)?,
                bindings: bindings(records, &view.bindings, declarations, values, packs)?,
                members: references(records, &view.members, declarations)?,
                edges: references(records, &view.edges, &edge_ids)?,
                lexical_scopes,
            });
        }
        if let Some(edge) = &node.component_edge {
            metadata.edges.push(ComponentEdge {
                source_view: lookup(&view_ids, &edge.source_view)?,
                target_view: lookup(&view_ids, &edge.target_view)?,
                role: match edge.role {
                    r::ComponentEdgeRole::OwnedBase => "owned_base",
                    r::ComponentEdgeRole::SharedBase => "shared_base",
                    r::ComponentEdgeRole::OwnedCreation => "owned_creation",
                    r::ComponentEdgeRole::SuppliedComponent => "supplied_component",
                },
                alias: edge.alias.clone(),
                visibility: match edge.visibility {
                    r::Visibility::Public => "public",
                    r::Visibility::Protected => "protected",
                    r::Visibility::Private => "private",
                },
                origin: edge
                    .origin
                    .as_ref()
                    .map(|origin| import_origin(origin, sources))
                    .transpose()?,
                binding_formal: edge
                    .binding_formal
                    .as_ref()
                    .map(|reference| lookup(declarations, reference))
                    .transpose()?,
            });
        }
        if let Some(record) = &node.lookup {
            if record.path.len() != 1 || record.path[0].is_empty() {
                return Err(bad("v2 lookup needs exactly one nonempty name component"));
            }
            metadata.lookups.push(Lookup {
                root_world: lookup(declarations, &record.root_world)?,
                context_view: lookup(&view_ids, &record.context_view)?,
                mode: match record.mode {
                    r::LookupMode::Initial => "initial",
                    r::LookupMode::Member => "member",
                },
                name: record.path[0].clone(),
                outcome: match record.outcome {
                    r::LookupOutcome::Found => "found",
                    r::LookupOutcome::Inaccessible => "inaccessible",
                    r::LookupOutcome::Ambiguous => "ambiguous",
                    r::LookupOutcome::Unavailable => "unavailable",
                    r::LookupOutcome::Absent => "absent",
                },
                selected_source: record
                    .selected_source
                    .as_ref()
                    .map(|reference| lookup(declarations, reference))
                    .transpose()?,
                target: record
                    .target
                    .as_ref()
                    .map(|reference| lookup(declarations, reference))
                    .transpose()?,
                continuation_view: record
                    .continuation_view
                    .as_ref()
                    .map(|reference| lookup(&view_ids, reference))
                    .transpose()?,
                candidates: references(records, &record.candidates, declarations)?,
                unavailable_reason: record.unavailable_reason.map(|reason| match reason {
                    r::LookupUnavailableReason::Pending => "pending",
                    r::LookupUnavailableReason::Unsupported => "unsupported",
                }),
            });
        }
    }
    Ok(metadata)
}

fn references(
    records: &r::GraphDocument,
    reference: &r::NodeRef,
    ids: &BTreeMap<&str, usize>,
) -> Result<Vec<usize>, Error> {
    sequence(records, reference)?
        .iter()
        .map(|reference| lookup(ids, reference))
        .collect()
}

fn bindings(
    records: &r::GraphDocument,
    reference: &r::NodeRef,
    declarations: &BTreeMap<&str, usize>,
    values: &BTreeMap<&str, usize>,
    packs: &BTreeMap<&str, usize>,
) -> Result<Vec<(usize, Target)>, Error> {
    let mut seen = BTreeSet::new();
    sequence(records, reference)?
        .iter()
        .map(|reference| {
            let binding = records
                .nodes
                .get(&reference.node_id)
                .filter(|node| node.tag == r::NodeTag::Binding)
                .and_then(|node| node.binding.as_ref())
                .ok_or_else(|| bad("component bindings require binding nodes"))?;
            let formal = lookup(declarations, &binding.formal)?;
            if !seen.insert(formal) {
                return Err(bad("duplicate formal in component bindings"));
            }
            Ok((
                formal,
                import_target(&binding.actual, declarations, values, packs)?,
            ))
        })
        .collect()
}

/// Alias forwarding cannot consume a name, so unlike recursive field types a
/// cycle in this relation is malformed even when no public lookup uses it.
pub(super) fn validate_aliases(nodes: &[Node]) -> Result<(), Error> {
    let mut complete = BTreeSet::new();
    for root in 0..nodes.len() {
        let mut active = BTreeSet::new();
        let mut current = root;
        loop {
            if complete.contains(&current) {
                break;
            }
            if !active.insert(current) {
                return Err(bad("cyclic alias-only forwarding"));
            }
            let View::Alias { target } = nodes[current].view else {
                break;
            };
            current = target;
        }
        complete.extend(active);
    }
    Ok(())
}

pub(super) fn runtime_literal(value: &r::ValueRecord) -> Result<RuntimeLiteral, Error> {
    let literal = match value.kind {
        r::ValueKind::DecimalLiteral => {
            let decimal = value
                .decimal_literal
                .as_ref()
                .ok_or_else(|| bad("missing decimal literal payload"))?;
            RuntimeLiteral::Decimal {
                negative: match decimal.sign {
                    r::DecimalSign::Positive => false,
                    r::DecimalSign::Negative => true,
                },
                coefficient: decimal.coefficient.clone(),
                exponent: decimal.exponent.clone(),
            }
        }
        r::ValueKind::NullLiteral => {
            value
                .null_literal
                .as_ref()
                .ok_or_else(|| bad("missing null literal payload"))?;
            RuntimeLiteral::Null
        }
        _ => return Err(bad("expected runtime literal payload")),
    };
    literal.validate().map_err(bad)?;
    Ok(literal)
}

/// The bootstrap table is closed here for originless non-type intrinsics.
/// Authored projection declarations still require their ordinary source origin.
pub(super) fn additional_intrinsic(
    declaration: &r::DeclarationRecord,
    kind: Kind,
    arguments: &[Target],
    bindings: &[(usize, Target)],
) -> Result<bool, Error> {
    let named = match kind {
        Kind::ResourceKind => declaration.name == "resource",
        Kind::ConstraintConstructor => matches!(
            declaration.name.as_str(),
            "row" | "context" | "IdentityRoleTarget"
        ),
        Kind::Order => declaration.name == "key_ascending",
        Kind::Fields => declaration.name == "declared_mutable_fields",
        Kind::Projection => declaration.name == "all_authorized",
        _ => return Ok(false),
    };
    if kind == Kind::Projection && declaration.origin.is_some() {
        return Ok(false);
    }
    let exact = named
        && declaration.view == r::DeclarationView::Declaration
        && declaration.path.len() == 1
        && declaration.path[0] == declaration.name
        && declaration.origin.is_none()
        && declaration.owner.is_none()
        && declaration.component_view.is_none()
        && declaration.alias_target.is_none()
        && declaration.constant_value.is_none()
        && arguments.is_empty()
        && bindings.is_empty();
    if !exact {
        return Err(bad(
            "intrinsic descriptor disagrees with the native bootstrap table",
        ));
    }
    Ok(true)
}

pub(super) fn attachment(
    records: &r::GraphDocument,
    reference: &r::NodeRef,
    declarations: &BTreeMap<&str, usize>,
    sources: &BTreeMap<&String, &String>,
) -> Result<Attachment, Error> {
    let details = records
        .nodes
        .get(&reference.node_id)
        .filter(|node| node.tag == r::NodeTag::TargetAttachment)
        .and_then(|node| node.target_attachment.as_ref())
        .ok_or_else(|| bad("target name must reference a target attachment node"))?;
    if details.owner_path.is_empty() || details.owner_path.iter().any(String::is_empty) {
        return Err(bad(
            "target attachment requires nonempty owner path components",
        ));
    }
    Ok(Attachment {
        module: lookup(declarations, &details.module)?,
        owner_path: details.owner_path.clone(),
        origin: details
            .origin
            .as_ref()
            .map(|origin| import_origin(origin, sources))
            .transpose()?,
    })
}
pub(super) fn validate_attachments(
    records: &r::GraphDocument,
    declarations: &BTreeMap<&str, usize>,
    nodes: &[Node],
    sources: &BTreeMap<&String, &String>,
) -> Result<(), Error> {
    for (id, node) in &records.nodes {
        if node.tag == r::NodeTag::TargetAttachment {
            let value = attachment(
                records,
                &r::NodeRef {
                    node_id: id.clone(),
                },
                declarations,
                sources,
            )?;
            if nodes[value.module].kind != Kind::Module {
                return Err(bad("target attachment must reference a module declaration"));
            }
        }
    }
    Ok(())
}

/// Only descriptors created by Core::bootstrap may omit a formal's origin.
/// A captured actual or authored parameter is never admitted by this exception.
pub(super) fn intrinsic_formal(
    records: &r::GraphDocument,
    declaration: &r::DeclarationRecord,
    kind: Kind,
    arguments: &[Target],
    bindings: &[(usize, Target)],
) -> Result<bool, Error> {
    if kind != Kind::Parameter || declaration.origin.is_some() {
        return Ok(false);
    }
    let owner = declaration
        .owner
        .as_ref()
        .and_then(|owner| records.nodes.get(&owner.node_id))
        .filter(|node| node.tag == r::NodeTag::Declaration)
        .and_then(|node| node.declaration.as_ref())
        .ok_or_else(|| bad("originless intrinsic formal needs its raw builtin definition owner"))?;
    let allowed_name = match owner.name.as_str() {
        "identity" | "list" | "set" | "optional" | "Patch" => declaration.name == "T0",
        "object" => matches!(declaration.name.as_str(), "T0" | "T1"),
        _ => false,
    };
    let exact = allowed_name
        && declaration.view == r::DeclarationView::Declaration
        && declaration.component_view.is_none()
        && declaration.alias_target.is_none()
        && declaration.constant_value.is_none()
        && arguments.is_empty()
        && bindings.is_empty()
        && owner.kind == "builtin_type"
        && owner.view == r::DeclarationView::Declaration
        && owner.origin.is_none()
        && owner.owner.is_none()
        && owner.component_view.is_none()
        && owner.path.len() == 1
        && owner.path[0] == owner.name
        && owner.alias_target.is_none()
        && owner.constant_value.is_none()
        && sequence(records, &owner.arguments)?.is_empty()
        && sequence(records, &owner.bindings)?.is_empty()
        && sequence(records, &owner.template_requirements)?.is_empty()
        && sequence(records, &owner.target_scopes)?.is_empty();
    if !exact {
        return Err(bad(
            "originless formal disagrees with the known intrinsic definition",
        ));
    }
    Ok(true)
}

/// The reference adapter exposes an actual namespace/callable declaration on
/// reference-only prefixes. This is not a data type or an arithmetic result.
pub(super) fn reference_result(
    expression: &ExpressionNode,
    syntax: &SyntaxNode,
    nodes: &[Node],
    metadata: &Metadata,
) -> bool {
    if !matches!(
        syntax.kind.as_str(),
        "name" | "path" | "identifier" | "type_ref" | "callable_path" | "postfix_part"
    ) {
        return false;
    }
    let Some(result) = expression.result_type else {
        return false;
    };
    let actual_reference = matches!(nodes[result].view, View::Callable { .. })
        || metadata.namespace_view(result).is_some();
    if !actual_reference {
        return false;
    }
    match expression.details {
        ExpressionDetails::Structural => true,
        ExpressionDetails::Name(reference) => reference == result,
        _ => false,
    }
}

/// A creation in an unapplied definition remains a descriptor. It never claims
/// the target or continuation of a completed component creation.
pub(super) fn pending_declaration(
    records: &r::GraphDocument,
    declaration: &r::DeclarationRecord,
    arguments: &[Target],
    bindings: &[(usize, Target)],
) -> Result<(), Error> {
    let view = declaration
        .component_view
        .as_ref()
        .and_then(|view| records.nodes.get(&view.node_id))
        .and_then(|node| node.component_view.as_ref());
    if !matches!(declaration.kind.as_str(), "instance" | "name_alias")
        || declaration.view != r::DeclarationView::Declaration
        || declaration.origin.is_none()
        || declaration.alias_target.is_some()
        || declaration.constant_value.is_some()
        || !arguments.is_empty()
        || !bindings.is_empty()
        || !view.is_some_and(|view| {
            view.role == r::ComponentViewRole::Definition
                && view.component.is_none()
                && declaration.owner.as_ref() == Some(&view.facade)
        })
    {
        return Err(bad(
            "pending declaration needs its exact uncreated definition context",
        ));
    }
    Ok(())
}

/// Constant Name observations preserve source occurrence identity separately
/// from the payload-interned descriptors used by bindings and public lookup.
pub(super) fn validate_constant_descriptors(records: &r::GraphDocument) -> Result<(), Error> {
    // Per-use scalar actuals need no physical owner. Their occurrence origin
    // belongs to an explicit retained argument/binding slot, including packs.
    let mut actuals = BTreeSet::<&str>::new();
    let mut pending = Vec::new();
    for node in records.nodes.values() {
        let mut binding_sequences = Vec::new();
        if let Some(declaration) = &node.declaration {
            pending.extend(sequence(records, &declaration.arguments)?.iter());
            binding_sequences.push(&declaration.bindings);
        }
        if let Some(view) = &node.component_view {
            binding_sequences.push(&view.bindings);
            binding_sequences.extend(view.lexical_scopes.iter().map(|scope| &scope.bindings));
        }
        for bindings in binding_sequences {
            for binding in sequence(records, bindings)? {
                let binding = records
                    .nodes
                    .get(&binding.node_id)
                    .and_then(|node| node.binding.as_ref())
                    .ok_or_else(|| bad("actual slot needs its typed binding record"))?;
                pending.push(&binding.actual);
            }
        }
    }
    while let Some(actual) = pending.pop() {
        if !actuals.insert(&actual.node_id) {
            continue;
        }
        let node = records
            .nodes
            .get(&actual.node_id)
            .ok_or_else(|| bad("dangling actual slot"))?;
        if node.tag == r::NodeTag::Sequence {
            pending.extend(sequence_record(node)?.iter());
        }
    }
    let mut observations = BTreeMap::<&str, Vec<&r::OriginRecord>>::new();
    for node in records.nodes.values() {
        let Some(expression) = node.expression.as_ref() else {
            continue;
        };
        if expression.view != r::ExpressionView::Name {
            continue;
        }
        let Some(name) = &expression.name_details else {
            continue;
        };
        let Some(origin) = records
            .nodes
            .get(&expression.syntax.node_id)
            .and_then(|node| node.syntax.as_ref())
            .and_then(|syntax| syntax.origin.as_ref())
        else {
            continue;
        };
        observations
            .entry(&name.referenced_declaration.node_id)
            .or_default()
            .push(origin);
    }
    for (id, node) in &records.nodes {
        let Some(declaration) = node.declaration.as_ref() else {
            continue;
        };
        if declaration.kind != "value" {
            continue;
        }
        let common = declaration.view == r::DeclarationView::Declaration
            && declaration.constant_value.is_some()
            && declaration.alias_target.is_none()
            && declaration.semantic_reference.is_none()
            && declaration.referent.is_none()
            && declaration.role_owner.is_none()
            && sequence(records, &declaration.arguments)?.is_empty()
            && sequence(records, &declaration.bindings)?.is_empty();
        let shape = if let Some(origin) = &declaration.origin {
            let owner = declaration
                .owner
                .as_ref()
                .and_then(|owner| records.nodes.get(&owner.node_id))
                .and_then(|node| node.declaration.as_ref());
            (declaration.owner.is_none()
                && declaration.component_view.is_none()
                && declaration.name == "<constant>"
                && declaration.path == ["<constant>"]
                && actuals.contains(id.as_str()))
                || owner.is_some_and(|owner| {
                    let mut expected = owner.path.clone();
                    expected.push("<constant>".into());
                    declaration.name == "<constant>"
                        && declaration.path == expected
                        && declaration.component_view == owner.component_view
                        && observations
                            .get(id.as_str())
                            .is_some_and(|origins| origins.contains(&origin))
                })
        } else {
            declaration.path.len() == 1
                && declaration.owner.is_none()
                && declaration.component_view.is_none()
        };
        if !common || !shape {
            return Err(bad(
                "constant descriptor disagrees with its scalar or source occurrence shape",
            ));
        }
    }
    Ok(())
}

/// Decode the existing exact constant graph in dependency order. List payloads
/// share the native immutable list storage; this never evaluates expressions.
pub(super) fn constant_values(
    records: &r::GraphDocument,
    ids: &BTreeMap<&str, usize>,
) -> Result<Vec<Constant>, Error> {
    let definitions = ids
        .keys()
        .map(|id| {
            records.nodes[*id]
                .value
                .as_ref()
                .ok_or_else(|| bad("missing constant value payload"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut values = vec![None; definitions.len()];
    let mut states = vec![0u8; definitions.len()];
    for root in 0..definitions.len() {
        let mut pending = vec![(root, false)];
        while let Some((index, finish)) = pending.pop() {
            if states[index] == 2 {
                continue;
            }
            let value = definitions[index];
            if !finish {
                if states[index] == 1 {
                    return Err(bad("cyclic constant list values"));
                }
                states[index] = 1;
                if value.kind != r::ValueKind::ListValue {
                    values[index] = Some(scalar_value(value)?);
                    states[index] = 2;
                    continue;
                }
                let list = value
                    .list_value
                    .as_ref()
                    .ok_or_else(|| bad("missing list value payload"))?;
                pending.push((index, true));
                for child in sequence(records, &list.items)?.iter().rev() {
                    pending.push((lookup(ids, child)?, false));
                }
            } else {
                let list = value
                    .list_value
                    .as_ref()
                    .ok_or_else(|| bad("missing list value payload"))?;
                let depth = &list.element_type.list_depth;
                if depth.is_empty()
                    || !depth.bytes().all(|byte| byte.is_ascii_digit())
                    || depth.len() > 1 && depth.starts_with('0')
                {
                    return Err(bad("list element depth must be a canonical natural number"));
                }
                let lists = depth
                    .parse::<u32>()
                    .map_err(|_| bad("list element depth exceeds native u32 representation"))?;
                // The value itself adds one list level to its element type.
                if lists == u32::MAX {
                    return Err(bad("list value type exceeds native u32 representation"));
                }
                let scalar = match list.element_type.scalar_kind {
                    r::ScalarValueKind::Integer => garns_values::Scalar::Integer,
                    r::ScalarValueKind::Boolean => garns_values::Scalar::Boolean,
                    r::ScalarValueKind::Text => garns_values::Scalar::Text,
                };
                let items = sequence(records, &list.items)?
                    .iter()
                    .map(|child| {
                        values[lookup(ids, child)?]
                            .as_ref()
                            .cloned()
                            .ok_or_else(|| bad("incomplete list value dependency"))
                    })
                    .collect::<Result<Vec<_>, Error>>()?;
                values[index] = Some(
                    Constant::list(garns_values::ConstantType { lists, scalar }, items)
                        .map_err(|error| bad(error.to_string()))?,
                );
                states[index] = 2;
            }
        }
    }
    values
        .into_iter()
        .map(|value| value.ok_or_else(|| bad("incomplete constant value")))
        .collect()
}
