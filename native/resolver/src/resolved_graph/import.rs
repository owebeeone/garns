//! Allocate identities, validate/link references, then publish immutable data.
//! No parser, resolver or scheduler is invoked on the import path.

use std::collections::{BTreeMap, BTreeSet};

use super::json_profile::bad;
use super::records as r;
use super::*;

mod expressions;
mod arithmetic;
mod enums;
mod evidence;
mod record_rows;
mod ownership;
mod keyless;
mod insertions;
mod predicate;
mod rules;
pub(super) use rules::{record_rule, relationship_key};
impl ResolvedGraph {
    pub fn from_json(text: &str) -> Result<Self, Error> {
        let records = read_records(text)?;
        let canonical = write_records(&records)?;
        let sources: BTreeMap<_, _> = records
            .sources
            .iter()
            .map(|s| (&s.source_id, &s.path))
            .collect();
        if sources.len() != records.sources.len() {
            return Err(bad("duplicate source IDs"));
        }
        let mut identities = BTreeMap::new();
        for (id, node) in &records.nodes {
            if !valid_id(id, "n") {
                return Err(bad("invalid node ID"));
            }
            if node.tag == r::NodeTag::Declaration {
                identities.insert(id.as_str(), identities.len());
            }
        }
        let mut values = Vec::new();
        let mut value_ids = BTreeMap::new();
        let mut decoded = BTreeMap::new();
        for (id, node) in &records.nodes {
            if node.tag == r::NodeTag::Value {
                let value = read_value(&records, id, &mut decoded, 0)?;
                value_ids.insert(id.as_str(), values.len());
                values.push(value);
            }
        }
        validate_sequence_graph(&records)?;
        let mut pending_packs = Vec::new();
        for node in records.nodes.values() {
            if let Some(binding) = &node.binding {
                if records
                    .nodes
                    .get(&binding.actual.node_id)
                    .is_some_and(|node| node.tag == r::NodeTag::Sequence)
                {
                    pending_packs.push(binding.actual.node_id.clone());
                }
            }
            if let Some(declaration) = &node.declaration {
                for item in sequence(&records, &declaration.arguments)? {
                    if records
                        .nodes
                        .get(&item.node_id)
                        .is_some_and(|node| node.tag == r::NodeTag::Sequence)
                    {
                        pending_packs.push(item.node_id.clone());
                    }
                }
            }
        }
        let mut used_packs = BTreeSet::new();
        while let Some(id) = pending_packs.pop() {
            if !used_packs.insert(id.clone()) {
                continue;
            }
            for item in sequence_record(&records.nodes[&id])? {
                if records
                    .nodes
                    .get(&item.node_id)
                    .is_some_and(|node| node.tag == r::NodeTag::Sequence)
                {
                    pending_packs.push(item.node_id.clone());
                }
            }
        }
        let pack_ids: BTreeMap<_, _> = used_packs
            .iter()
            .enumerate()
            .map(|(index, id)| (id.as_str(), index))
            .collect();
        let packs = used_packs
            .iter()
            .map(|id| {
                sequence_record(&records.nodes[id])?
                    .iter()
                    .map(|item| import_target(item, &identities, &value_ids, &pack_ids))
                    .collect::<Result<Vec<_>, _>>()
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut reader = expressions::Reader {
            records: &records,
            sources: &sources,
            ids: &identities,
            values: &value_ids,
            seen: BTreeSet::new(),
        };
        let mut syntax_ids = BTreeSet::new();
        let mut attachments = BTreeSet::new();
        let mut scopes = BTreeMap::new();
        let mut nodes = Vec::with_capacity(identities.len());
        let mut have_empty_shape = false;
        for node in records.nodes.values() {
            if node.tag == r::NodeTag::Sequence {
                sequence_record(node)?;
                continue;
            }
            if matches!(
                node.tag,
                r::NodeTag::Value
                    | r::NodeTag::Binding
                    | r::NodeTag::Syntax
                    | r::NodeTag::TargetAttachment
                    | r::NodeTag::Expression
                    | r::NodeTag::Requirement
                    | r::NodeTag::CallArgument
            ) {
                continue;
            }
            let declaration = node
                .declaration
                .as_ref()
                .ok_or_else(|| bad("missing declaration"))?;
            let mut facts = Facts::default();
            let mut read_attachment = |link: &r::NodeRef| -> Result<Attachment, Error> {
                let item = records
                    .nodes
                    .get(&link.node_id)
                    .and_then(|n| n.target_attachment.as_ref())
                    .ok_or_else(|| bad("missing target attachment"))?;
                attachments.insert(link.node_id.clone());
                let origin = import_origin(
                    item.origin
                        .as_ref()
                        .ok_or_else(|| bad("missing attachment origin"))?,
                    &sources,
                )?;
                let module = lookup(&identities, &item.module)?;
                if item.owner_path.is_empty()
                    || !declaration.path.starts_with(&item.owner_path)
                    || !records.nodes[&item.module.node_id]
                        .declaration
                        .as_ref()
                        .is_some_and(|d| d.kind == "module")
                {
                    return Err(bad("invalid target attachment owner or module"));
                }
                Ok(Attachment {
                    module,
                    path: item.owner_path.clone(),
                    origin,
                })
            };
            for reference in sequence(&records, &declaration.target_scopes)? {
                let scope = read_attachment(reference)?;
                if scope.path.len() >= declaration.path.len()
                    || facts
                        .scopes
                        .last()
                        .is_some_and(|s| s.path.len() >= scope.path.len())
                {
                    return Err(bad("invalid target scope order"));
                }
                facts.scopes.push(scope);
            }
            for link in sequence(&records, &declaration.template_requirements)? {
                let clause = records
                    .nodes
                    .get(&link.node_id)
                    .and_then(|n| n.requirement.as_ref())
                    .ok_or_else(|| bad("expected requirement"))?;
                reader.seen.insert(link.node_id.clone());
                let role = match clause.role {
                    r::RequirementRole::Family => "family",
                    r::RequirementRole::Local => "local",
                };
                let at = import_origin(
                    clause
                        .origin
                        .as_ref()
                        .ok_or_else(|| bad("missing requirement origin"))?,
                    &sources,
                )?;
                facts.requirements.push((
                    role,
                    at,
                    reader.tree(&clause.expression, &mut syntax_ids, None)?,
                ));
            }
            let kind =
                Kind::parse(&declaration.kind).ok_or_else(|| bad("unknown declaration kind"))?;
            if declaration.name.is_empty() || declaration.path.last() != Some(&declaration.name) {
                return Err(bad("declaration path must end with its name"));
            }
            let arguments = sequence(&records, &declaration.arguments)?
                .iter()
                .map(|item| import_target(item, &identities, &value_ids, &pack_ids))
                .collect::<Result<Vec<_>, _>>()?;
            let mut bindings = Vec::new();
            let mut seen_formals = BTreeSet::new();
            for reference in sequence(&records, &declaration.bindings)? {
                let binding = records
                    .nodes
                    .get(&reference.node_id)
                    .filter(|node| node.tag == r::NodeTag::Binding)
                    .and_then(|node| node.binding.as_ref())
                    .ok_or_else(|| bad("expected a binding node"))?;
                let formal = lookup(&identities, &binding.formal)?;
                if !seen_formals.insert(formal) {
                    return Err(bad("duplicate formal in declaration bindings"));
                }
                bindings.push((
                    formal,
                    import_target(&binding.actual, &identities, &value_ids, &pack_ids)?,
                ));
            }
            let view = match declaration.view {
                r::DeclarationView::Resource if kind == Kind::Target => {
                    let details = declaration
                        .resource
                        .as_ref()
                        .ok_or_else(|| bad("missing resource details"))?;
                    if let Some(link) = &details.target_name {
                        let target = read_attachment(link)?;
                        if target.path != declaration.path {
                            return Err(bad("invalid target name owner"));
                        }
                        facts.target_name = Some(target);
                    }
                    let mut constraints = vec![];
                    let mut previous_end = None;
                    let clauses = sequence(&records, &details.constraints)?;
                    for clause in clauses {
                        let owner = declaration
                            .origin
                            .as_ref()
                            .ok_or_else(|| bad("missing resource origin"))?;
                        let owner = import_origin(owner, &sources)?;
                        let syntax =
                            import_syntax(&records, clause, &sources, &mut syntax_ids, &owner, 0)?;
                        if syntax.kind == "KW_KEYLESS" {
                            if syntax.text.as_deref() != Some("keyless")
                                || syntax.origin.start != owner.start
                                || syntax.origin.line != owner.line
                                || syntax.origin.column != owner.column
                                || syntax.origin.end_line != Some(owner.line)
                                || syntax.origin.end_column != owner.column.checked_add("keyless".len())
                                || details.identity_paths.is_some()
                                || details.row_type.is_none()
                                || clauses.len() != 1
                            {
                                return Err(bad("invalid keyless resource marker"));
                            }
                        } else if !constraint_shape(&syntax)
                            && !(syntax.kind == "catalogue_decl"
                                && super::extended::catalogue(&syntax))
                        {
                            return Err(bad("expected resource constraint syntax"));
                        }
                        let start = (syntax.origin.line, syntax.origin.column);
                        if previous_end.is_some_and(|end| start < end) {
                            return Err(bad("overlapping or reversed resource constraints"));
                        }
                        previous_end = syntax.origin.end_line.zip(syntax.origin.end_column);
                        constraints.push(syntax);
                    }
                    let fields = sequence(&records, &details.fields)?;
                    let row_type = if let Some(row) = &details.row_type {
                        let row_record = records
                            .nodes
                            .get(&row.node_id)
                            .and_then(|node| node.declaration.as_ref())
                            .filter(|row| row.view == r::DeclarationView::TypeView)
                            .and_then(|row| row.type_details.as_ref())
                            .ok_or_else(|| bad("resource row must be a type view"))?;
                        if fields != sequence(&records, &row_record.fields)? {
                            return Err(bad("resource fields disagree with row type"));
                        }
                        Some(lookup(&identities, row)?)
                    } else {
                        if !fields.is_empty() {
                            return Err(bad("resource without row type has fields"));
                        }
                        None
                    };
                    View::Resource {
                        row_type,
                        constraints,
                        identity_paths: details.identity_paths.as_ref().map(|paths| {
                            paths.iter().map(|path| path.components.clone()).collect()
                        }),
                    }
                }

                r::DeclarationView::World if kind == Kind::World => {
                    let details = declaration
                        .world
                        .as_ref()
                        .ok_or_else(|| bad("missing world details"))?;
                    let declarations = sequence(&records, &details.declarations)?
                        .iter()
                        .map(|reference| lookup(&identities, reference))
                        .collect::<Result<Vec<_>, _>>()?;
                    View::World { declarations }
                }

                r::DeclarationView::TypeView => {
                    let details = declaration
                        .type_details
                        .as_ref()
                        .ok_or_else(|| bad("missing type details"))?;
                    if kind == Kind::Value {
                        let value = declaration.constant_value.as_ref().ok_or_else(|| bad("missing typed constant"))?;
                        facts.value = Some(lookup(&value_ids, value)?);
                    }
                    if let Some(rules) = &details.operators {
                        for rule in rules {
                            facts.operators.push((rule.token.clone(),
                                reader.decl(&rule.right, &[Kind::Intent])?,
                                reader.decl(&rule.result, &[Kind::Intent])?));
                        }
                    }
                    facts.base = details
                        .base_type
                        .as_ref()
                        .map(|r| {
                            reader.decl(
                                r,
                                &[
                                    Kind::Record,
                                    Kind::BuiltinType,
                                    Kind::Type,
                                    Kind::Enum,
                                    Kind::Intent,
                                    Kind::ValueType,
                                    Kind::Format,
                                    Kind::Primitive,
                                    Kind::Signature,
                                    Kind::Trait,
                                    Kind::Parameter,
                                ],
                            )
                        })
                        .transpose()?;
                    if let Some(list) = &details.rules {
                        let clauses = sequence(&records, list)?;
                        if !matches!(kind, Kind::Record | Kind::Trait) || clauses.is_empty() {
                            return Err(bad("unexpected record rules"));
                        }
                        for r in clauses {
                            facts.rules.push(reader.tree(r, &mut syntax_ids, Some(nodes.len()))?);
                        }
                    }
                    for r in sequence(&records, &details.requires)? {
                        facts
                            .requires
                            .push(reader.tree(r, &mut syntax_ids, Some(nodes.len()))?);
                    }
                    let fields = sequence(&records, &details.fields)?
                        .iter()
                        .map(|field| lookup(&identities, field))
                        .collect::<Result<Vec<_>, _>>()?;
                    if !matches!(
                        kind,
                        Kind::Record | Kind::Context | Kind::Value
                            | Kind::BuiltinType
                            | Kind::Type
                            | Kind::Enum
                            | Kind::Intent
                            | Kind::ValueType
                            | Kind::Format
                            | Kind::Primitive
                            | Kind::Signature
                            | Kind::Trait
                            | Kind::Parameter
                    ) || (!matches!(kind, Kind::Record | Kind::Trait | Kind::Parameter | Kind::Context) && !fields.is_empty())
                        || kind == Kind::Parameter && !facts.requires.is_empty()
                        || (matches!(kind, Kind::Signature | Kind::Trait | Kind::Primitive)
                            && (facts.base.is_some() || !facts.requires.is_empty()))
                    {
                        return Err(bad("unsupported type declaration"));
                    }
                    if let Some(variants) = &details.variants {
                        if kind != Kind::Enum || !fields.is_empty() || facts.base.is_some()
                            || !facts.requires.is_empty() || details.rules.is_some()
                        {
                            return Err(bad("invalid enum details"));
                        }
                        for member in sequence(&records, variants)? {
                            facts.variants.push(reader.decl(member, &[Kind::EnumVariant])?);
                        }
                    }
                    View::Type { fields }
                }
                r::DeclarationView::Relation if matches!(kind, Kind::View | Kind::Source) => {
                    let rel = declaration
                        .relation
                        .as_ref()
                        .ok_or_else(|| bad("missing relation"))?;
                    facts.relation_row = Some(reader.decl(&rel.row_type, &[Kind::Record])?);
                    if (kind == Kind::View) != rel.body.is_some() {
                        return Err(bad("invalid relation body"));
                    }
                    facts.body = rel
                        .body
                        .as_ref()
                        .map(|r| reader.tree(r, &mut syntax_ids, None))
                        .transpose()?;
                    let at = import_origin(
                        declaration
                            .origin
                            .as_ref()
                            .ok_or_else(|| bad("missing relation origin"))?,
                        &sources,
                    )?;
                    for key in sequence(&records, &rel.keys)? {
                        let syntax =
                            import_syntax(&records, key, &sources, &mut syntax_ids, &at, 0)?;
                        if syntax.kind != "collection_key" {
                            return Err(bad("invalid collection key"));
                        }
                        facts.keys.push(syntax);
                    }
                    View::Base
                }
                r::DeclarationView::Callable
                    if matches!(
                        kind,
                        Kind::BuiltinFunction
                            | Kind::Derived
                            | Kind::Policy
                            | Kind::Predicate
                            | Kind::Host
                            | Kind::Function
                            | Kind::Method
                            | Kind::Workflow
                            | Kind::Coordination
                            | Kind::Operation
                            | Kind::Recipe
                            | Kind::Query
                    ) =>
                {
                    let c = declaration
                        .callable
                        .as_ref()
                        .ok_or_else(|| bad("missing callable"))?;
                    facts.parameters = sequence(&records, &c.parameters)?
                        .iter()
                        .map(|r| reader.decl(r, &[Kind::Parameter]))
                        .collect::<Result<Vec<_>, _>>()?;
                    let mut names = BTreeSet::new();
                    for p in sequence(&records, &c.parameters)? {
                        let param = records.nodes[&p.node_id].declaration.as_ref().unwrap();
                        if !param.path.starts_with(&declaration.path)
                            || param.path.len() != declaration.path.len() + 1
                            || !names.insert(&param.name)
                        {
                            return Err(bad("invalid callable parameter owner or order"));
                        }
                    }
                    let expected = if kind == Kind::BuiltinFunction {
                        r::ImplementationKind::Builtin
                    } else if c.body.is_some() {
                        r::ImplementationKind::Garns
                    } else {
                        r::ImplementationKind::External
                    };
                    if c.implementation_kind != expected
                        || (matches!(kind, Kind::BuiltinFunction | Kind::Host | Kind::Method) && c.body.is_some())
                        || (kind == Kind::Derived && !facts.parameters.is_empty())
                        || (matches!(
                            kind,
                            Kind::Derived
                                | Kind::Query
                                | Kind::Policy
                                | Kind::Predicate
                                | Kind::Operation
                                | Kind::Workflow
                                | Kind::Coordination
                        ) && c.body.is_none())
                    {
                        return Err(bad("invalid callable implementation"));
                    }
                    facts.body = c
                        .body
                        .as_ref()
                        .map(|r| reader.tree(r, &mut syntax_ids, None))
                        .transpose()?;
                    View::Base
                }
                r::DeclarationView::Concept if kind == Kind::Concept => {
                    let c = declaration
                        .concept
                        .as_ref()
                        .ok_or_else(|| bad("missing concept"))?;
                    facts.body = Some(reader.tree(&c.condition, &mut syntax_ids, None)?);
                    if let Some(v) = &declaration.constant_value {
                        let id = lookup(&value_ids, v)?;
                        if !matches!(values[id], Constant::Boolean(_)) {
                            return Err(bad("concept requires Boolean"));
                        }
                        facts.value = Some(id);
                    }
                    View::Base
                }
                r::DeclarationView::Declaration
                    if kind == Kind::NameAlias
                        && declaration.alias_target.is_none()
                        && declaration.constant_value.is_none()
                        && declaration.path.len() > 1 =>
                {
                    View::Base
                }
                r::DeclarationView::Relationship if kind == Kind::Field => {
                    let edge = declaration
                        .relationship
                        .as_ref()
                        .ok_or_else(|| bad("missing relationship details"))?;
                    for path in edge.inverse.iter().chain(&edge.deletion) {
                        if !property_path(path) {
                            return Err(bad("invalid relationship property path"));
                        }
                    }
                    scopes.insert(nodes.len(), edge.target_scope.as_str());
                    facts.relationship = Some(Relationship {
                        inverse_order: edge.inverse_order,
                        target: lookup(&identities, &edge.target)?,
                        inverse: edge.inverse.clone(),
                        deletion: edge.deletion.clone(),
                        optional: edge.optional,
                    });
                    View::Field {
                        declared_type: lookup(&identities, &edge.declared_type)?,
                    }
                }
                r::DeclarationView::Field => {
                    if !matches!(kind, Kind::Field | Kind::Host | Kind::Member) {
                        return Err(bad("field view has the wrong declaration kind"));
                    }
                    let field = declaration
                        .field
                        .as_ref()
                        .ok_or_else(|| bad("missing field details"))?;
                    View::Field {
                        declared_type: lookup(&identities, &field.declared_type)?,
                    }
                }
                r::DeclarationView::Declaration
                    if matches!(kind, Kind::NameAlias | Kind::Instance | Kind::Shared) =>
                {
                    let target = declaration
                        .alias_target
                        .as_ref()
                        .ok_or_else(|| bad("alias declaration needs a target"))?;
                    if let Some(&value) = value_ids.get(target.node_id.as_str()) {
                        if matches!(kind, Kind::Instance | Kind::Shared) {
                            return Err(bad("a creation must select a module declaration"));
                        }
                        if declaration.constant_value.as_ref() != Some(target) {
                            return Err(bad(
                                "constant alias must reference its value consistently",
                            ));
                        }
                        View::ValueAlias { value }
                    } else {
                        if declaration.constant_value.is_some() {
                            return Err(bad("nonconstant alias must not claim a constant value"));
                        }
                        View::Alias {
                            target: lookup(&identities, target)?,
                        }
                    }
                }
                r::DeclarationView::Declaration
                    if matches!(
                        kind,
                        Kind::Module
                            | Kind::World
                            | Kind::Build
                            | Kind::Deployment
                            | Kind::EnumVariant
                            | Kind::Task
                            | Kind::Value
                            | Kind::Parameter
                    ) =>
                {
                    View::Base
                }
                _ => return Err(bad("declaration view not yet imported")),
            };
            if !matches!(kind, Kind::NameAlias | Kind::Instance | Kind::Shared)
                && (declaration.alias_target.is_some()
                    || (kind != Kind::Concept && facts.value.is_none() && declaration.constant_value.is_some()))
            {
                return Err(bad(
                    "only alias declarations may carry alias targets in this slice",
                ));
            }
            let origin = declaration
                .origin
                .as_ref()
                .map(|o| import_origin(o, &sources))
                .transpose()?;
            // The empty structural type is one closed builtin. Imported
            // applications cannot attach parameters or an owner to it.
            if declaration.name == "{}" {
                if have_empty_shape
                    || kind != Kind::BuiltinType
                    || declaration.path.len() != 1
                    || !matches!(&view, View::Type { fields } if fields.is_empty())
                    || !arguments.is_empty()
                    || !bindings.is_empty()
                    || !facts.requirements.is_empty()
                    || !facts.rules.is_empty()
                {
                    return Err(bad("invalid empty structural type"));
                }
                have_empty_shape = true;
            }
            if matches!(kind, Kind::BuiltinType | Kind::BuiltinFunction) != origin.is_none() {
                return Err(bad(
                    "authored declarations need origins; builtin origins must be absent",
                ));
            }

            nodes.push(Node {
                facts,
                name: declaration.name.clone(),
                kind,
                path: declaration.path.clone(),
                origin,
                view,
                context: Context {
                    arguments,
                    bindings,
                    ..Context::default()
                },
            });
        }
        if attachments.len()
            != records
                .nodes
                .values()
                .filter(|n| n.target_attachment.is_some())
                .count()
        {
            return Err(bad("unused target attachment"));
        }
        // An explicit shared edge authorizes only its provider subtree.
        // Retain world identity independently of logical paths or bindings:
        // different source files may use identical creation names and actuals.
        let text_keys = transparent_text_keys(&nodes);
        validate_type_cycles(&nodes, &packs, &text_keys)?;
        validate_argument_cycles(&nodes, &packs)?;
        let actual_scopes = relationship_scopes(&nodes);
        for (field, scope) in scopes {
            if scope != actual_scopes.get(&field).copied().unwrap_or("external") {
                return Err(bad(
                    "relationship target scope disagrees with world membership",
                ));
            }
        }
        // A generic identity[T] and a constant identity[Items] can have
        // identical parameter lists. Recover dependence from the open body.
        let declaration_key = |node: &Node| node.origin.as_ref().map(|o| (o.file.clone(), o.line, o.column, node.name.clone()));
        let mut identity_formals = BTreeMap::new();
        for intent in &nodes {
            if intent.kind == Kind::Intent && intent.context.arguments.is_empty()
                && let Some(base) = intent.facts.base
                && nodes[base].kind == Kind::BuiltinType && nodes[base].name == "identity"
                && let [Target::Declaration(formal)] = nodes[base].context.arguments.as_slice()
                && nodes[*formal].kind == Kind::Parameter
            {
                let key = declaration_key(intent).ok_or_else(|| bad("missing identity intent origin"))?;
                if identity_formals.insert(key, *formal).is_some_and(|old| old != *formal) {
                    return Err(bad("inconsistent identity intent formal"));
                }
            }
        }
        for intent in &nodes {
            if intent.kind != Kind::Intent || (intent.context.arguments.is_empty() && intent.context.bindings.is_empty()) {
                continue;
            }
            if let Some(formal) = declaration_key(intent).and_then(|key| identity_formals.get(&key)) {
                let actual = intent.context.bindings.iter().find(|(p, _)| p == formal)
                    .map(|&(_, actual)| actual).ok_or_else(|| bad("missing identity intent binding"))?;
                let base = intent.facts.base.ok_or_else(|| bad("missing applied identity base"))?;
                if nodes[base].kind != Kind::BuiltinType || nodes[base].name != "identity"
                    || nodes[base].context.arguments != [actual]
                    || !intent.context.arguments.contains(&actual)
                    || !matches!(actual, Target::Declaration(r) if matches!(nodes[r].view, View::Resource { .. }))
                {
                    return Err(bad("identity wrapper disagrees with its resource"));
                }
            }
        }
        let mut identity_types = BTreeSet::new();
        let mut relationship_owners = BTreeSet::new();
        for (index, node) in nodes.iter().enumerate() {
            if node.kind == Kind::BuiltinType && node.name == "identity" {
                for arg in &node.context.arguments {
                    if let Target::Declaration(resource) = *arg
                        && (nodes[resource].view.is_keyless()
                            || matches!(nodes[resource].view, View::Alias { target }
                                if nodes[target].view.is_keyless()))
                    {
                        return Err(bad("identity applied to a keyless resource"));
                    }
                }
                if let [Target::Declaration(resource)] = node.context.arguments.as_slice()
                    && matches!(nodes[*resource].view, View::Resource { .. })
                    && !identity_types.insert(*resource)
                {
                    return Err(bad("duplicate applied identity type for one resource"));
                }
            }
            if let View::Resource { constraints, .. } = &node.view {
                super::extended::validate_catalogues(&nodes, index, constraints)?;
            }
            if let View::Type { fields } = &node.view {
                for &field in fields {
                    if nodes[field].facts.relationship.is_some()
                        && (!matches!(node.kind, Kind::Record | Kind::Trait | Kind::Context)
                            || !relationship_owners.insert(field))
                    {
                        return Err(bad("invalid relationship field owner"));
                    }
                }
            }
        }
        let mut world_owners = vec![None; nodes.len()];
        for (world, node) in nodes.iter().enumerate() {
            if let View::World { declarations } = &node.view {
                // Follow only creation and sharing markers in this inventory.
                // A detached cycle cannot authorize itself. Do not depend on
                // marker order or recurse through untrusted input.
                let prefix = &node.path[..node.path.len() - 1];
                let mut edges = BTreeMap::<_, Vec<_>>::new();
                for &member in declarations {
                    let marker = &nodes[member];
                    if matches!(marker.kind, Kind::Instance | Kind::Shared)
                        && let View::Alias { target } = marker.view
                        && let Some((_, owner)) = marker.path.split_last()
                        && let Some((_, provider)) = nodes[target].path.split_last()
                        && !provider.is_empty()
                    {
                        edges.entry(owner).or_default().push(provider);
                    }
                }
                let mut reachable = BTreeSet::new();
                let mut pending = vec![prefix];
                while let Some(owner) = pending.pop() {
                    if reachable.insert(owner)
                        && let Some(next) = edges.remove(owner)
                    {
                        pending.extend(next);
                    }
                }
                let record_paths = declarations
                    .iter()
                    .filter(|&&d| matches!(nodes[d].kind, Kind::Record | Kind::Trait))
                    .map(|&d| nodes[d].path.as_slice())
                    .collect::<BTreeSet<_>>();
                for &member in declarations {
                    if nodes[member].kind == Kind::Derived {
                        let (_, parent) = nodes[member]
                            .path
                            .split_last()
                            .ok_or_else(|| bad("missing derived path"))?;
                        if !reachable.contains(parent) && !record_paths.contains(parent) {
                            return Err(bad("missing derived owner"));
                        }
                    }
                    if !nodes[member].path.starts_with(prefix) {
                        let path = nodes[member].path.as_slice();
                        if !(1..path.len()).any(|n| reachable.contains(&path[..n])) {
                            return Err(bad("unlinked shared declaration"));
                        }
                        world_owners[member].get_or_insert(world);
                        continue;
                    }
                    if world_owners[member].is_some_and(|owner| owner != world) {
                        return Err(bad(
                            "owned declaration belongs to multiple world inventories",
                        ));
                    }
                    world_owners[member] = Some(world);
                }
            }
        }
        arithmetic::validate_rules(&nodes, &world_owners)?;
        arithmetic::validate_constants(&nodes, &values)?;
        let record_owners = record_rows::Providers::new(&nodes, &world_owners)?;
        let enum_owners = enums::owners(&nodes, &world_owners)?;
        let query_sources = std::cell::OnceCell::new();
        let has_keyless = nodes.iter().any(|n| n.view.is_keyless());
        // Record-local computed members must be attached to a record in
        // every inventory carrying them. Paths can coincide across worlds.
        let mut derived_owners = BTreeMap::new();
        for node in &nodes {
            let View::World { declarations } = &node.view else {
                continue;
            };
            let records = declarations
                .iter()
                .copied()
                .filter(|&d| matches!(nodes[d].kind, Kind::Record | Kind::Trait))
                .map(|d| (nodes[d].path.as_slice(), d))
                .collect::<BTreeMap<_, _>>();
            for &d in declarations {
                if !matches!(nodes[d].kind, Kind::Field | Kind::Derived)
                    && nodes[d]
                        .path
                        .split_last()
                        .is_some_and(|(_, parent)| records.contains_key(parent))
                {
                    return Err(bad("invalid record member category"));
                }
                if nodes[d].kind == Kind::Derived {
                    let (_, parent) = nodes[d]
                        .path
                        .split_last()
                        .ok_or_else(|| bad("missing derived path"))?;
                    let record = records.get(parent).copied();
                    if derived_owners
                        .insert(d, record)
                        .is_some_and(|prev| prev != record)
                    {
                        return Err(bad("conflicting derived owners"));
                    }
                }
            }
        }
        // A callable parameter belongs to exactly one declaration. The
        // lexical template formals are separate and may be captured.
        let mut parameter_owner = BTreeMap::new();
        for (owner, node) in nodes.iter().enumerate() {
            let mut previous = None;
            for &p in &node.facts.parameters {
                let site = nodes[p]
                    .origin
                    .as_ref()
                    .ok_or_else(|| bad("missing parameter origin"))?;
                let start = (site.line, site.column);
                if parameter_owner.insert(p, owner).is_some()
                    || previous.is_some_and(|prev| prev >= start)
                {
                    return Err(bad("shared or unordered callable parameter"));
                }
                previous = Some(start);
            }
        }
        // Validate linked categories only after every identity exists. This
        // avoids recursive graph reconstruction and preserves shared links.
        for (index, node) in nodes.iter().enumerate() {
            if node.kind == Kind::Parameter && let View::Type { fields } = &node.view {
                match parameter_owner.get(&index).map(|&owner| nodes[owner].kind) {
                    Some(Kind::Operation)
                        if fields.is_empty()
                            && node.facts.base.is_some_and(|ty| {
                                nodes[ty].kind == Kind::BuiltinType
                                    && nodes[ty].name == "identity"
                                    && nodes[ty].context.arguments.len() == 1
                            }) => {}
                    Some(Kind::Operation | Kind::Query | Kind::Question)
                        if records.version == 2 && fields.is_empty()
                            && node.facts.base.is_some_and(|t| arithmetic::intent(&nodes, t, true).is_some()) => {}
                    Some(Kind::Method) if fields.is_empty() && node.facts.base.is_some() => {}
                    Some(Kind::Operation | Kind::Function) if node.facts.base.is_none() => {}
                    _ => return Err(bad("invalid callable parameter type owner")),
                }
            }
            for &(formal, _) in &node.context.bindings {
                if nodes[formal].kind != Kind::Parameter {
                    return Err(bad("binding formal must be a parameter declaration"));
                }
            }
            let selected = if let Some(body) = &node.facts.body {
                if matches!(node.kind, Kind::Workflow) && body.syntax.kind != "workflow_decl"
                    || node.kind == Kind::Coordination && body.syntax.kind != "coordination_decl"
                {
                    return Err(bad("incorrect lifecycle body"));
                }
                super::extended::bindings(&nodes, index, &body.syntax, |name| {
                    let scope = node.path.split_last()?.1;
                    query_sources
                        .get_or_init(|| SourceIndex::new(&nodes, &world_owners))
                        .member(world_owners[index], scope, name)
                })?
            } else {
                super::extended::Edges::default()
            };
            for (tree, is_body) in node
                .facts
                .body
                .iter()
                .map(|tree| (tree, true))
                .chain(node.facts.rules.iter().map(|tree| (tree, false)))
                .chain(node.facts.requires.iter().map(|tree| (tree, false)))
                .chain(
                    node.facts
                        .requirements
                        .iter()
                        .map(|(_, _, tree)| (tree, false)),
                )
            {
                if node.kind == Kind::Derived {
                    let record = *derived_owners
                        .get(&index)
                        .ok_or_else(|| bad("missing derived owner"))?;
                    if !is_body || !matches!(tree.syntax.kind.as_str(), "boolean_sequence" | "conditional") {
                        return Err(bad("invalid derived body"));
                    }
                    validate_derived(&nodes, record, tree, &text_keys, &packs, &derived_owners)?;
                }
                let mut method_enums = BTreeSet::new();
                let mut parameter_receivers = BTreeMap::new();
                let mut writes = keyless::Writes::default();
                let inserted = if is_body && node.kind == Kind::Operation {
                    insertions::validate(&nodes, query_sources.get_or_init(|| SourceIndex::new(&nodes, &world_owners)), world_owners[index], index, tree)?
                } else { BTreeSet::new() };
                let predicate = is_body && node.kind == Kind::Predicate;
                let mut todo = vec![(
                    &tree.root,
                    &tree.syntax,
                    false,
                    false,
                    false,
                    BTreeMap::new(),
                    Vec::new(),
                    false,
                    false,
                    Vec::<usize>::new(),
                )];
                while let Some((
                    expr,
                    syntax,
                    projected_part,
                    label,
                    source_path,
                    mut aliases,
                    locals,
                    operation_guard,
                    write_site,
                    narrowed_parameters,
                )) = todo.pop()
                {
                    selected.check(syntax, expr)?;
                    arithmetic::validate_steps(&nodes, node, expr, syntax, operation_guard, &narrowed_parameters, records.version == 2)?;
                    if expr.ty.is_some() && (matches!(node.kind, Kind::Workflow | Kind::Coordination)
                        || label
                        || !locals.is_empty() && !is_body && syntax.kind == "path"
                            && syntax.children.len() == 1
                            && syntax.children[0].children.first().and_then(|n| n.text.as_deref())
                                .is_some_and(|name| locals.contains(&name)))
                    {
                        return Err(bad("unexpected type on lexical expression"));
                    }
                    let projected_part = projected_part || selected.special(syntax);
                    let binder = if (predicate
                        || !is_body && matches!(node.kind, Kind::Type | Kind::Intent))
                        && syntax.kind == "every_expr"
                    {
                        Some(predicate::every(&nodes, index, syntax, &locals, &aliases)?)
                    } else {
                        None
                    };
                    if syntax.kind != "path" && matches!(expr.link, Link::Name(id) if nodes[id].kind == Kind::EnumVariant) {
                        return Err(bad("variant binding outside a path"));
                    }
                    if node.kind == Kind::View && syntax.kind == "type_ref"
                        && let Some(row) = node.facts.relation_row
                        && let [head] = expr.children.as_slice()
                        && !matches!(head.link, Link::Name(t) if t == row
                            || matches!(nodes[t].view, View::Alias { target } if target == row))
                    {
                        return Err(bad("view row reference disagrees with metadata"));
                    }
                    let evidence = if syntax.kind == "path" {
                        evidence::validate(&nodes, &world_owners,
                            query_sources.get_or_init(|| SourceIndex::new(&nodes, &world_owners)),
                            index, expr, syntax, source_path, &mut method_enums)?
                    } else {
                        false
                    };
                    if !enum_owners.is_empty() && !label && syntax.kind == "path"
                        && !method_enums.contains(&std::ptr::from_ref(expr))
                        && (node.kind != Kind::Query || !is_body)
                    {
                        enums::validate(
                            &nodes, &enum_owners,
                            query_sources.get_or_init(|| SourceIndex::new(&nodes, &world_owners)),
                            world_owners[index], index, expr, syntax,
                        )?;
                    }
                    if (predicate || operation_guard) && syntax.kind == "exists_expr" {
                        predicate::bind(
                            &nodes,
                            query_sources.get_or_init(|| SourceIndex::new(&nodes, &world_owners)),
                            world_owners[index],
                            index,
                            expr,
                            syntax,
                            &mut aliases,
                            &locals,
                        )?;
                    }
                    if syntax.kind != "path"
                        && matches!(expr.link, Link::Name(_) | Link::Value(_))
                        && !projected_part
                        && !inserted.contains(&std::ptr::from_ref(expr))
                    {
                        return Err(bad("unexpected projection edge"));
                    }
                    if let Link::Call(callee, _) = expr.link
                        && matches!(nodes[callee].view, View::Field { .. })
                    {
                        return Err(bad("data context is not callable"));
                    }
                    if let Link::Name(slot) = expr.link
                        && nodes[slot].kind == Kind::Host
                        && !evidence && !projected_part
                    {
                        validate_context_read(
                            &nodes, &world_owners,
                            query_sources.get_or_init(|| SourceIndex::new(&nodes, &world_owners)),
                            index, slot, expr, syntax, tree,
                        )?;
                    }
                    if node.kind == Kind::Operation && is_body
                        && syntax.children.iter().any(|s| {
                            matches!(s.kind.as_str(), "KW_AFTER_COMMIT" | "KW_EFFECTS")
                                || syntax.kind == "operation_section" && s.kind == "effects_block"
                        })
                        && !(syntax.kind == "operation_section"
                            && matches!(&syntax.children[..], [keyword, block]
                                if block.kind == "effects_block"
                                    && matches!((keyword.kind.as_str(), keyword.text.as_deref()),
                                        ("KW_AFTER_COMMIT", Some("after_commit")) | ("KW_EFFECTS", Some("effects"))))
                                && matches!(expr.link, Link::Structural))
                    {
                        return Err(bad("invalid operation effect phase"));
                    }
                    if has_keyless && node.kind == Kind::Operation && is_body {
                        if syntax.kind == "effects_block" {
                            writes.block(
                                &nodes,
                                query_sources.get_or_init(|| SourceIndex::new(&nodes, &world_owners)),
                                world_owners[index],
                                index,
                                expr,
                                syntax,
                            )?;
                        }
                        if matches!(expr.link, Link::Name(target) if nodes[target].view.is_keyless())
                            && !writes.target(expr) && !writes.field(expr)
                            && !(operation_guard && syntax.kind == "path" && (source_path
                                || matches!(expr.link, Link::Name(t) if aliases.values().any(|&s| s == t))))
                        {
                            return Err(bad("invalid keyless operation reference"));
                        }
                    }
                    if syntax.kind == "binding_head" {
                        // Mapping labels never identify a declaration, even when
                        // their spelling coincides with an outer name.
                        let mut pending = vec![expr];
                        while let Some(label) = pending.pop() {
                            if !matches!(label.link, Link::Structural) || label.ty.is_some() {
                                return Err(bad("nonstructural binding label"));
                            }
                            pending.extend(&label.children);
                        }
                        continue;
                    }
                    // The producer keeps binding heads structural. Outside them,
                    // a runtime literal must retain a value of the matching kind.
                    let token = syntax.children.first().and_then(|s| s.text.as_deref());
                    let literal = match expr.link {
                        Link::Literal(id) => Some(&values[id]),
                        _ => None,
                    };
                    // Syntax requires the value edge even when the optional
                    // result type was omitted. Check any supplied type separately.
                    let type_matches = |name: &str| {
                        expr.ty.is_none_or(|ty| {
                            nodes[ty].kind == Kind::BuiltinType && nodes[ty].name == name
                        })
                    };
                    let valid = match syntax.kind.as_str() {
                        "string" => {
                            matches!(literal, Some(Constant::Text(_))) && type_matches("Text")
                        }
                        "number"
                            if token.is_some_and(|n| {
                                !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())
                            }) || expr.ty.is_some() =>
                        {
                            matches!(literal, Some(Constant::Integer(_))) && type_matches("Integer")
                        }
                        "true" | "false" => {
                            matches!(literal, Some(Constant::Boolean(b)) if *b == (syntax.kind == "true"))
                                && type_matches("Boolean")
                        }
                        _ => true,
                    };
                    if !valid {
                        return Err(bad("missing or mismatched literal value"));
                    }
                    if let Link::Name(target) = expr.link
                        && nodes[target].kind == Kind::Parameter
                    {
                        // An omitted parameter list cannot turn a callable's
                        // local reference into a captured template formal.
                        let path = &nodes[target].path;
                        let local = is_body
                            && path.len() == node.path.len() + 1
                            && path.starts_with(&node.path)
                            && !node
                                .context
                                .bindings
                                .iter()
                                .any(|&(formal, _)| formal == target)
                            && matches!(
                                node.kind,
                                Kind::Predicate
                                    | Kind::Query
                                    | Kind::Operation
                                    | Kind::Function
                                    | Kind::Recipe
                            );
                        match parameter_owner.get(&target) {
                            Some(&owner) if !is_body || owner != index => {
                                return Err(bad("foreign callable parameter"));
                            }
                            None if local => return Err(bad("orphaned callable parameter")),
                            _ => {}
                        }
                    }
                    let mut projection = evidence;
                    if syntax.kind == "path" {
                        if !is_body && matches!(node.kind, Kind::Record | Kind::Trait) {
                            projection = rules::key_read(&nodes, index, expr, syntax);
                        }
                        let first = syntax
                            .children
                            .first()
                            .and_then(|s| s.children.first())
                            .and_then(|s| s.text.as_deref());
                        let parameter_path = node.kind == Kind::Operation && node.facts.parameters.iter()
                            .any(|&p| Some(nodes[p].name.as_str()) == first);
                        let predicate_row = (predicate || operation_guard && !parameter_path)
                            && !source_path
                            && !selected.special(syntax)
                            && predicate::operand(&nodes, expr, syntax, first, &aliases)?;
                        if (predicate || !locals.is_empty())
                            && !source_path
                            && !predicate_row
                            && syntax.children.len() == 1
                            && matches!(expr.link, Link::Structural)
                                != first.is_some_and(|name| locals.contains(&name))
                        {
                            return Err(bad("unbound predicate element"));
                        }
                        // A host argument in a predicate or type guard also
                        // needs the edge when its spelling selects local data.
                        if (predicate || matches!(node.kind, Kind::Type | Kind::Intent))
                            && !source_path && !predicate_row && syntax.children.len() == 1
                            && let Some(name) = first
                            && !locals.contains(&name)
                            && !node.facts.parameters.iter().any(|&p| nodes[p].name == name)
                            && let Some((_, scope)) = node.path.split_last()
                            && let Some(slot) = query_sources
                                .get_or_init(|| SourceIndex::new(&nodes, &world_owners))
                                .member(world_owners[index], scope, name)
                            && nodes[slot].kind == Kind::Host
                            && matches!(nodes[slot].view, View::Field { .. })
                            && !matches!(expr.link, Link::Name(t) if t == slot)
                        {
                            return Err(bad("missing data context read"));
                        }
                        if let Some((receiver, inverse)) = expr.projection {
                            // Guards and operation assignments can follow required relationships.
                            // Each intermediate edge is checked by validate_projection.
                            let operation_field = parameter_path
                                && !inverse
                                && (expr.children.len() == 2 || (operation_guard || write_site) && expr.children.len() > 2)
                                && expr.children.len() == syntax.children.len()
                                && syntax.children[0].kind == "name"
                                && syntax.children[1..].iter().all(|part| part.kind == "postfix_part"
                                    && matches!(&part.children[..], [dot, field]
                                        if dot.kind == "DOT" && dot.text.as_deref() == Some(".")
                                            && field.kind == "name"))
                                && expr.children[1..expr.children.len()-1].iter()
                                    .all(|hop| matches!(hop.link, Link::Name(_)));
                            if !is_body || !(node.kind == Kind::Query || predicate_row || operation_field || writes.field(expr)) {
                                return Err(bad("projection outside supported body"));
                            }
                            projection = true;
                            validate_projection(&nodes, node, expr, syntax, receiver, inverse)?;
                            if operation_field {
                                let root = &expr.children[0];
                                let Link::Name(parameter) = root.link else {
                                    return Err(bad("missing operation parameter"));
                                };
                                let identity = root.ty.ok_or_else(|| bad("missing parameter identity"))?;
                                if nodes[identity].kind != Kind::BuiltinType
                                    || nodes[identity].name != "identity"
                                    || nodes[identity].context.arguments != [Target::Declaration(receiver)]
                                    || records.version == 2 && nodes[parameter].facts.base != Some(identity)
                                    || parameter_receivers.insert(parameter, receiver)
                                        .is_some_and(|previous| previous != receiver)
                                {
                                    return Err(bad("inconsistent operation parameter identity"));
                                }
                            }
                        }
                        if is_body
                            && matches!(node.kind, Kind::Predicate | Kind::Operation | Kind::Function)
                            && !projection
                            && syntax
                                .children
                                .get(1)
                                .and_then(|p| p.children.first())
                                .and_then(|s| s.text.as_deref())
                                == Some(".")
                            && let Some(&param) = node
                                .facts
                                .parameters
                                .iter()
                                .find(|&&p| Some(nodes[p].name.as_str()) == first)
                        {
                            let [root, suffix] = expr.children.as_slice() else {
                                return Err(bad("invalid predicate projection"));
                            };
                            let row = if matches!(node.kind, Kind::Operation | Kind::Function) {
                                if root.ty.is_some() || !matches!(nodes[param].view, View::Type { .. }) {
                                    return Err(bad("missing structural input"));
                                }
                                param
                            } else {
                                root.ty.ok_or_else(|| bad("missing predicate receiver"))?
                            };
                            let Link::Name(member) = suffix.link else {
                                return Err(bad("missing predicate field"));
                            };
                            let part = &syntax.children[1];
                            if (node.kind == Kind::Predicate && nodes[row].kind != Kind::Record)
                                || !matches!(expr.link, Link::Name(p) if p == param)
                                || !matches!(root.link, Link::Name(p) if p == param)
                                || part.kind != "postfix_part"
                                || !matches!(&part.children[..], [dot, field] if dot.kind == "DOT" && field.kind == "name"
                                    && matches!(&field.children[..], [leaf] if leaf.text.as_ref() == Some(&nodes[member].name)))
                                || !matches!(nodes[member].view, View::Field {declared_type} if expr.ty == Some(declared_type))
                                || field_path(
                                    &nodes,
                                    row,
                                    std::slice::from_ref(&nodes[member].name),
                                ) != Some(member)
                                || parameter_receivers
                                    .insert(param, row)
                                    .is_some_and(|previous| previous != row)
                            {
                                return Err(bad("inconsistent predicate field"));
                            }
                            projection = true;
                        }
                        if !projection
                            && !label
                            && is_body
                            && let Some(&param) = node
                                .facts
                                .parameters
                                .iter()
                                .find(|&&p| Some(nodes[p].name.as_str()) == first)
                            && (!matches!(expr.link,Link::Name(target) if param==target)
                                || node.kind == Kind::Operation && syntax.children.len() != 1)
                        {
                            return Err(bad("missing or redirected parameter reference"));
                        }
                        if let Link::Name(target) = expr.link
                            && nodes[target].kind == Kind::Value && nodes[target].facts.value.is_some()
                            && (first != Some(nodes[target].name.as_str()) || syntax.children.len() != 1
                                || !same_owned_component(&nodes, &world_owners, index, target)
                                || expr.ty.is_some_and(|ty| Some(ty) != nodes[target].facts.base))
                        {
                            return Err(bad("inconsistent typed constant reference"));
                        }
                        if let Link::Name(target) = expr.link
                            && parameter_owner.contains_key(&target)
                            && first != Some(nodes[target].name.as_str())
                        {
                            return Err(bad("parameter reference name mismatch"));
                        }
                        if (node.kind == Kind::Predicate && is_body
                            || !is_body
                                && matches!(node.kind, Kind::Type | Kind::Intent)
                                && tree.syntax.kind == "boolean_sequence")
                            && syntax.children.len() == 2
                            && syntax.children[1]
                                .children
                                .first()
                                .and_then(|s| s.text.as_deref())
                                == Some("(")
                        {
                            let Link::Call(callee, ref arguments) = expr.link else {
                                return Err(bad("missing callable edge"));
                            };
                            if node.kind == Kind::Predicate && nodes[callee].kind == Kind::Host
                                && !valid_host_arguments(&nodes, callee, arguments)
                            {
                                return Err(bad("invalid predicate host arguments"));
                            }
                            if first != Some(nodes[callee].name.as_str()) {
                                return Err(bad("mismatched callable name"));
                            }
                        }
                    }
                    todo.extend(
                        expr.children
                            .iter()
                            .zip(syntax.children.iter().filter(|s| s.text.is_none()))
                            .enumerate()
                            .map(|(i, (child, part))| {
                                (
                                    child,
                                    part,
                                    projection || source_path || writes.target(expr)
                                        || (syntax.kind == "path" && i == 0
                                            && matches!(expr.link, Link::Name(v) if nodes[v].kind == Kind::EnumVariant)
                                            && matches!(child.link, Link::Name(m) if nodes[m].kind == Kind::Module))
                                        || (projected_part && node.kind == Kind::Query
                                            && syntax.kind == "postfix_part" && part.kind == "name"
                                            && matches!(expr.link, Link::Name(t) if matches!(nodes[t].kind, Kind::Source | Kind::View | Kind::Target))
                                            && matches!(child.link, Link::Name(m) if matches!(nodes[m].kind, Kind::Module | Kind::World)))
                                        || (node.kind == Kind::Query && syntax.kind == "path"
                                            && expr.children.len() > 1
                                            && matches!(expr.link, Link::Name(t) if matches!(nodes[t].kind, Kind::Source | Kind::View | Kind::Target))
                                            && ((i + 1 == expr.children.len()
                                                && matches!(child.link, Link::Name(m) if nodes[m].kind == Kind::Module || matches!(expr.link, Link::Name(t) if t == m)))
                                                || (i == 0 && matches!(child.link, Link::Name(m) if matches!(nodes[m].kind, Kind::Module | Kind::World))))),
                                    node.kind == Kind::Query && projection_label(syntax, i),
                                    (node.kind == Kind::View && (syntax.kind == "depends_clause"
                                        || syntax.kind == "authority_section" || source_path
                                        || (syntax.kind == "query_clauses" && i == 0 && part.kind == "path")))
                                        || (node.kind == Kind::Query || predicate || operation_guard)
                                        && syntax.kind == "exists_expr"
                                        && i == 0
                                        && part.kind == "path",
                                    aliases.clone(),
                                    {
                                        let mut child_scope = locals.clone();
                                        if part.kind == "condition_block" && let Some(name) = binder {
                                            child_scope.push(name);
                                        }
                                        child_scope
                                    },
                                    operation_guard || is_body && node.kind == Kind::Operation
                                        && (syntax.kind == "require_section" && part.kind == "condition_block"
                                            || syntax.kind == "if_effect" && i == 0),
                                    write_site || is_body && node.kind == Kind::Operation && syntax.kind == "set_effect",
                                    {
                                        let mut narrowed = narrowed_parameters.clone();
                                        if i == 2 && let Some(p) = arithmetic::guarded_parameter(expr, syntax) {
                                            narrowed.push(p);
                                        }
                                        narrowed
                                    },
                                )
                            }),
                    );
                }
            }
            if node.kind == Kind::Query {
                let body = node
                    .facts
                    .body
                    .as_ref()
                    .ok_or_else(|| bad("missing query body"))?;
                if body.syntax.kind != "read_body" {
                    return Err(bad("invalid query body"));
                }
                // Query clauses and existential filters introduce row aliases
                // only for the operands following their source. Keep the
                // outer row visible across nested existential filters.
                let show = body
                    .syntax
                    .children
                    .iter()
                    .any(|part| part.text.as_deref() == Some("show"));
                let mut todo = vec![(&body.root, &body.syntax, false, BTreeMap::new(), false)];
                let mut selections = 0;
                while let Some((expr, syntax, label, aliases, authority)) = todo.pop() {
                    if syntax.kind == "path" {
                        if selected.special(syntax) {
                            if matches!(expr.link,Link::Name(t) if nodes[t].kind==Kind::Target) {
                                selections += 1;
                            }
                            continue;
                        }
                        if label {
                            if !matches!(expr.link, Link::Structural) || expr.ty.is_some() {
                                return Err(bad("invalid projection label"));
                            }
                            continue;
                        }
                        let first = syntax
                            .children
                            .first()
                            .and_then(|n| n.children.first())
                            .and_then(|n| n.text.as_deref());
                        if !enum_owners.is_empty() && !first.is_some_and(|name| aliases.contains_key(name)) {
                            enums::validate(
                                &nodes, &enum_owners,
                                query_sources.get_or_init(|| SourceIndex::new(&nodes, &world_owners)),
                                world_owners[index], index, expr, syntax,
                            )?;
                        }
                        if let Link::Call(host, args) = &expr.link {
                            if !matches!(nodes[*host].kind, Kind::Host | Kind::Method)
                                || !valid_arguments(&nodes, *host, args)
                                || !matches_call_path(syntax, &nodes[*host].name)
                            {
                                return Err(bad("invalid query host call"));
                            }
                            if show {
                                selections += 1;
                            }
                            todo.extend(
                                expr.children
                                    .iter()
                                    .zip(syntax.children.iter().filter(|c| c.text.is_none()))
                                    .map(|(e, s)| (e, s, false, aliases.clone(), authority)),
                            );
                            continue;
                        }
                        let Link::Name(target) = expr.link else {
                            return Err(bad("missing query relation edge"));
                        };
                        if nodes[target].kind == Kind::EnumVariant {
                            if first.is_some_and(|name| aliases.contains_key(name)) {
                                return Err(bad("query alias shadows enum"));
                            }
                            continue;
                        }
                        if nodes[target].kind == Kind::Host || (nodes[target].kind == Kind::Value && nodes[target].facts.value.is_some()) {
                            if !show && !authority && aliases.is_empty()
                                || aliases.contains_key(nodes[target].name.as_str())
                            {
                                return Err(bad("context outside its lexical scope"));
                            }
                            continue;
                        }
                        if (show || authority || !aliases.is_empty()) && node.facts.parameters.contains(&target)
                        {
                            if syntax.children.len() != 1 {
                                return Err(bad("invalid query parameter path"));
                            }
                            continue;
                        }
                        if show
                            || !matches!(
                                nodes[target].kind,
                                Kind::Source | Kind::Target | Kind::View
                            )
                        {
                            return Err(bad("wrong query relation category"));
                        }
                        if expr.projection.is_none() && expr.ty.is_some() {
                            return Err(bad("unexpected result type on resource read"));
                        }
                        if authority && expr.projection.is_none() {
                            return Err(bad("unexpected relation in query authority"));
                        }
                        if authority || !aliases.is_empty() {
                            if nodes[target].view.is_keyless() && expr.projection.is_none() {
                                return Err(bad("keyless occurrence has no identity operand"));
                            }
                            if expr.projection.is_some() && (expr.children.len() != syntax.children.len()
                                || expr.children[1..expr.children.len() - 1].iter()
                                    .any(|hop| !matches!(hop.link, Link::Name(_))))
                            {
                                return Err(bad("incomplete row projection"));
                            }
                            if expr.projection.is_some()
                                && syntax.children.len() >= 2
                                && node
                                    .facts
                                    .parameters
                                    .iter()
                                    .any(|&p| Some(nodes[p].name.as_str()) == first)
                            {
                                // validate_projection checked the parameter edge.
                                continue;
                            }
                            if first.and_then(|name| aliases.get(name)) != Some(&target)
                                || (syntax.children.len() > 1) != expr.projection.is_some()
                            {
                                return Err(bad("query operand refers to another resource"));
                            }
                        } else {
                            if expr.projection.is_none() && syntax.children.len() > 1 {
                                let inventory = query_sources.get_or_init(|| SourceIndex::new(&nodes, &world_owners));
                                let bound = expr.children.last().filter(|last| matches!(last.link, Link::Name(_)));
                                if let Some(Link::Name(member)) = bound.map(|last| &last.link)
                                    && matches!(nodes[*member].kind, Kind::Target | Kind::View | Kind::Source)
                                {
                                    ownership::qualified_member(&nodes, &world_owners, expr, target, *member)?;
                                } else if inventory.resolve_path(&nodes, world_owners[index], index, syntax, bound.map(|_| expr)) != Some(target) {
                                    return Err(bad("redirected qualified query selection"));
                                }
                            }
                            selections += 1;
                        }
                        continue;
                    }
                    let mut scope = aliases;
                    let scoped = matches!(syntax.kind.as_str(), "query_clauses" | "exists_expr")
                        || (syntax.kind == "query_selection" && expr.children.len() > 1);
                    if scoped {
                        let mut head = expr
                            .children
                            .first()
                            .ok_or_else(|| bad("missing clause source"))?;
                        if syntax.kind == "query_selection" && head.children.len() == 1 {
                            head = &head.children[0];
                        }
                        let Link::Name(source) = head.link else {
                            return Err(bad("missing clause source"));
                        };
                        if syntax.kind == "exists_expr" {
                            // A correlation may never read its alias. Check the
                            // actual head edge before extending the alias scope.
                            let path = syntax
                                .children
                                .iter()
                                .find(|n| n.kind == "path")
                                .ok_or_else(|| bad("missing existential source"))?;
                            let first = path
                                .children
                                .first()
                                .and_then(|n| n.children.first())
                                .and_then(|n| n.text.as_deref())
                                .ok_or_else(|| bad("missing existential name"))?;
                            if scope.contains_key(first)
                                || nodes[source].kind != Kind::Target
                                || head.projection.is_some()
                            {
                                return Err(bad("invalid existential source"));
                            }
                            let inventory = query_sources
                                .get_or_init(|| SourceIndex::new(&nodes, &world_owners));
                            if inventory.resolve(&nodes, world_owners[index], index, path, head)
                                != Some(source)
                            {
                                return Err(bad("redirected existential source"));
                            }
                        }
                        let alias = syntax
                            .children
                            .iter()
                            .find(|n| n.kind == "name")
                            .and_then(|n| n.children.first())
                            .and_then(|n| n.text.as_deref())
                            .unwrap_or("row");
                        if scope.insert(alias, source).is_some() {
                            return Err(bad("duplicate query alias"));
                        }
                        if syntax.kind != "exists_expr" {
                            scope.insert("row", source);
                        }
                    }
                    todo.extend(
                        expr.children
                            .iter()
                            .zip(syntax.children.iter().filter(|c| c.text.is_none()))
                            .enumerate()
                            .map(|(i, (child, part))| {
                                let label = projection_label(syntax, i);
                                let active = if scoped && i == 0 {
                                    BTreeMap::new()
                                } else {
                                    scope.clone()
                                };
                                (child, part, label, active, authority || part.kind == "authority_section")
                            }),
                    );
                }
                if selections == 0 {
                    return Err(bad("query has no selected relation"));
                }
            }
            let mut previous_end = None;
            for tree in &node.facts.rules {
                let site = &tree.syntax.origin;
                if previous_end.is_some_and(|end| end > (site.line, site.column)) {
                    return Err(bad("record rules out of order"));
                }
                previous_end = site.end_line.zip(site.end_column);
                if !record_rule(&nodes, index, tree) {
                    return Err(bad("invalid record rule binding"));
                }
            }
            if matches!(node.kind, Kind::Record | Kind::BuiltinType)
                && !node.facts.requires.is_empty()
            {
                return Err(bad("unexpected type predicates"));
            }
            if let Some(base) = node.facts.base
                && (base == index
                    || !matches!(node.kind, Kind::Type | Kind::Intent | Kind::ValueType | Kind::Format | Kind::Parameter | Kind::Value))
            {
                return Err(bad("invalid type base"));
            }
            if let Some(row) = node.facts.relation_row
                && !record_owners.permits(index, row)
                && !same_owned_component(&nodes, &world_owners, index, row)
            {
                return Err(bad("relation row owner mismatch"));
            }
            match &node.view {
                View::Resource {
                    row_type,
                    identity_paths,
                    constraints,
                } => {
                    let typed = constraints.iter().filter(|c| c.kind == "identity_clause").count();
                    if typed > 1 || (typed == 1 && identity_paths.is_some()) {
                        return Err(bad("conflicting resource identities"));
                    }
                    if node.view.is_keyless() {
                        if !row_type.is_some_and(|row| nodes[row].kind == Kind::Record
                            && matches!(&nodes[row].view, View::Type { fields }
                                if fields.iter().all(|&f| nodes[f].facts.relationship.as_ref().is_none_or(|r| r.inverse.is_none())))) {
                            return Err(bad("keyless resource requires a record row"));
                        }
                    } else if typed == 0 && identity_paths.as_ref().is_none_or(Vec::is_empty) {
                        return Err(bad("missing resource identity or keyless marker"));
                    }
                    if let Some(row) = row_type {
                        if !matches!(nodes[*row].kind, Kind::Record | Kind::BuiltinType)
                            || !matches!(nodes[*row].view, View::Type { .. })
                        {
                            return Err(bad("invalid resource row category or type details"));
                        }
                        if nodes[*row].kind == Kind::Record
                            && !record_owners.permits(index, *row)
                            && (!same_owned_component(&nodes, &world_owners, index, *row)
                                || !same_bindings(&node.context, &nodes[*row].context))
                        {
                            return Err(bad("resource row is outside its owning component"));
                        }
                    }
                    if let Some(paths) = identity_paths {
                        for path in paths {
                            if row_type
                                .and_then(|row| field_path(&nodes, row, path))
                                .is_none()
                            {
                                return Err(bad(
                                    "resource identity path does not select a published field",
                                ));
                            }
                        }
                    }
                }
                View::World { declarations } => {
                    let mut members = BTreeSet::new();
                    let mut direct = BTreeMap::new();
                    let mut shares = BTreeMap::new();
                    let mut fields = BTreeSet::new();
                    for &member in declarations {
                        let declaration = &nodes[member];
                        let paths = if declaration.kind == Kind::Shared {
                            &mut shares
                        } else {
                            &mut direct
                        };
                        if !members.insert(member)
                            || paths.insert(&declaration.path, member).is_some()
                            || !matches!(
                                declaration.kind,
                                Kind::Record
                                    | Kind::Field
                                    | Kind::Instance
                                    | Kind::Target
                                    | Kind::Source
                                    | Kind::View
                                    | Kind::Shared
                                    | Kind::Type
                                    | Kind::Enum
                                    | Kind::Intent
                                    | Kind::ValueType
                                    | Kind::Signature | Kind::Context | Kind::Method | Kind::Member | Kind::Policy
                                    | Kind::Trait
                                    | Kind::Format
                                    | Kind::Primitive
                                    | Kind::Task
                                    | Kind::Value
                                    | Kind::Derived
                                    | Kind::Predicate
                                    | Kind::Host
                                    | Kind::Workflow
                                    | Kind::Coordination
                                    | Kind::Operation
                                    | Kind::Recipe
                                    | Kind::Query
                                    | Kind::Function
                                    | Kind::NameAlias
                                    | Kind::Module
                                    | Kind::Concept
                            )
                            || declaration.path.len() < 2
                        {
                            return Err(bad("invalid world declaration inventory"));
                        }
                        if let View::Type { fields: owned } = &declaration.view {
                            fields.extend(owned.iter().copied());
                        }
                    }
                    for (id, label) in shared_marker_labels(&nodes, declarations)
                        .ok_or_else(|| bad("invalid shared marker path"))?
                    {
                        if nodes[id].name != label {
                            return Err(bad("shared marker and provider disagree"));
                        }
                    }
                    // A share identifies its provider, not another direct name.
                    // A local provider must have its own creation marker, and
                    // both markers must reference exactly the same instance.
                    for (path, share) in shares {
                        let View::Alias { target } = nodes[share].view else {
                            return Err(bad("invalid shared provider"));
                        };
                        let local = nodes[target]
                            .path
                            .split_last()
                            .is_some_and(|(_, p)| p == path);
                        if let Some(&creation) = direct.get(path) {
                            if nodes[creation].kind != Kind::Instance
                                || !matches!(nodes[creation].view, View::Alias { target: other } if other == target)
                            {
                                return Err(bad("conflicting world declaration inventory"));
                            }
                        } else if local {
                            return Err(bad("missing local shared creation"));
                        }
                    }
                    if !fields.is_subset(&members)
                        || declarations.iter().any(|member| {
                            nodes[*member].kind == Kind::Field && !fields.contains(member)
                        })
                    {
                        return Err(bad("world field inventory disagrees with record ownership"));
                    }
                }
                View::Base => {}
                View::ValueAlias { .. } => {}
                View::Alias { target } => {
                    if node.kind == Kind::NameAlias
                        && !node.context.arguments.is_empty()
                        && node.context.bindings.iter().map(|(_, actual)| actual)
                            .ne(&node.context.arguments)
                    {
                        return Err(bad("applied alias bindings disagree with arguments"));
                    }
                    let supported = if node.kind == Kind::Shared {
                        nodes[*target].kind == Kind::Module
                            && nodes[*target].path.len() >= 2
                            && (world_owners[index].is_some()
                                || nodes[*target].path[nodes[*target].path.len() - 2] == node.name)
                    } else if node.kind == Kind::Instance {
                        nodes[*target].kind == Kind::Module
                            && matches!(nodes[*target].view, View::Base)
                            && nodes[*target].path.len() == node.path.len() + 1
                            && nodes[*target].path.starts_with(&node.path)
                    } else if nodes[*target].kind == Kind::Target {
                        node.kind == Kind::NameAlias
                            && matches!(nodes[*target].view, View::Resource { .. })
                    } else {
                        matches!(
                            nodes[*target].kind,
                            Kind::BuiltinType
                                | Kind::Module
                                | Kind::Type
                                | Kind::Enum
                                | Kind::Intent
                                | Kind::Record
                                | Kind::ValueType
                                | Kind::Primitive
                                | Kind::Signature
                                | Kind::Trait
                                | Kind::Format
                                | Kind::Parameter
                        )
                    };
                    if !supported {
                        return Err(bad("invalid completed alias target category"));
                    }
                }
                View::Field { declared_type } => {
                    let ty = &nodes[*declared_type];
                    let identity = ty.kind == Kind::BuiltinType && ty.name == "identity";
                    if matches!(node.kind, Kind::Host | Kind::Member) {
                        if node.kind == Kind::Member && ty.kind != Kind::Signature
                            || matches!(ty.kind,Kind::Context|Kind::Signature) && !same_owned_component(&nodes,&world_owners,index,*declared_type)
                            || !matches!(ty.view, View::Type { .. })
                            || !node.context.arguments.is_empty()
                            || node.origin.is_none()
                        {
                            return Err(bad("invalid data context declaration"));
                        }
                    } else if let Some(edge) = &node.facts.relationship {
                        if !relationship_owners.contains(&index)
                            || !identity
                            || !matches!(nodes[edge.target].view, View::Resource { .. })
                            || ty.context.arguments != [Target::Declaration(edge.target)]
                        {
                            return Err(bad("identity field and relationship resource disagree"));
                        }
                    } else if identity
                        || matches!(ty.view, View::Alias { target }
                        if nodes[target].kind == Kind::BuiltinType && nodes[target].name == "identity")
                    {
                        return Err(bad("identity field requires a relationship"));
                    }
                    if !published_type(ty, &nodes) {
                        return Err(bad(
                            "field type must reference a published type declaration",
                        ));
                    }
                }
                View::Type { fields } => {
                    // An inline shape adds one path segment beneath its callable.
                    // Compare components at the operation, keeping the field path
                    // and sibling checks local to the parameter itself.
                    let owner = parameter_owner.get(&index).copied().unwrap_or(index);
                    let owner_bindings = node
                        .context
                        .bindings
                        .iter()
                        .copied()
                        .collect::<BTreeMap<_, _>>();
                    let mut names = BTreeSet::new();
                    for &field in fields {
                        let field = &nodes[field];
                        if field.kind != Kind::Field
                            || !names.insert(&field.name)
                            || field.path.len() != node.path.len() + 1
                            || !field.path.starts_with(&node.path)
                        {
                            return Err(bad("invalid field identity or ownership"));
                        }
                        if field.context.bindings.len() != owner_bindings.len()
                            || field
                                .context
                                .bindings
                                .iter()
                                .any(|(formal, actual)| owner_bindings.get(formal) != Some(actual))
                        {
                            return Err(bad("field bindings disagree with their owning record"));
                        }
                        if let View::Field { declared_type } = field.view {
                            if nodes[declared_type].kind == Kind::Enum
                                && world_owners[declared_type].is_some()
                                && world_owners[owner] != world_owners[declared_type]
                            {
                                return Err(bad("enum field type is outside its selected world"));
                            }
                            if nodes[declared_type].kind == Kind::Record
                                && !record_owners.permits(owner, declared_type)
                                && !same_owned_component(
                                    &nodes,
                                    &world_owners,
                                    owner,
                                    declared_type,
                                )
                            {
                                return Err(bad(
                                    "record field type is outside its owning component",
                                ));
                            }
                        }
                    }
                }
            }
        }
        validate_derived_dependencies(&nodes, &derived_owners)?;
        let mut complete = BTreeSet::new();
        for index in 0..nodes.len() {
            let mut path = BTreeSet::new();
            let mut next = Some(index);
            while let Some(n) = next {
                if complete.contains(&n) {
                    break;
                }
                if !path.insert(n) {
                    return Err(bad("cyclic type base"));
                }
                next = nodes[n].facts.base;
            }
            complete.extend(path);
        }
        if records.nodes.iter().any(|(id, n)| {
            matches!(
                n.tag,
                r::NodeTag::Expression | r::NodeTag::Requirement | r::NodeTag::CallArgument
            ) && !reader.seen.contains(id)
        }) {
            return Err(bad("unowned expression record"));
        }
        if syntax_ids.len()
            != records
                .nodes
                .values()
                .filter(|node| node.tag == r::NodeTag::Syntax)
                .count()
        {
            return Err(bad("unowned constraint syntax"));
        }
        // Even unused sequence entries must not contain dangling references.
        for node in records.nodes.values() {
            if node.tag == r::NodeTag::Sequence {
                for item in sequence_record(node)? {
                    if !records.nodes.contains_key(&item.node_id) {
                        return Err(bad("dangling sequence item reference"));
                    }
                }
            }
        }
        for node in records.nodes.values() {
            if let Some(binding) = &node.binding {
                let formal = lookup(&identities, &binding.formal)?;
                if nodes[formal].kind != Kind::Parameter {
                    return Err(bad("binding formal must be a parameter declaration"));
                }
                import_target(&binding.actual, &identities, &value_ids, &pack_ids)?;
            }
        }
        if records.roots.is_empty() {
            return Err(bad("at least one graph root is required"));
        }
        let mut diagnostics = Vec::new();
        let mut diagnostic_ids = BTreeMap::new();
        for diagnostic in &records.diagnostics {
            if !valid_id(&diagnostic.diagnostic_id, "d")
                || diagnostic_ids
                    .insert(diagnostic.diagnostic_id.as_str(), diagnostics.len())
                    .is_some()
            {
                return Err(bad("invalid or duplicate diagnostic ID"));
            }
            if diagnostic.severity != r::Severity::Error
                || diagnostic.provenance.is_some()
                || !diagnostic.candidates.is_empty()
            {
                return Err(bad("diagnostic form is not yet imported"));
            }
            diagnostics.push(GraphDiagnostic {
                code: diagnostic.code.clone(),
                message: diagnostic.message.clone(),
                origin: diagnostic
                    .origin
                    .as_ref()
                    .map(|origin| import_origin(origin, &sources))
                    .transpose()?,
                related: diagnostic
                    .related
                    .iter()
                    .map(|related| {
                        Ok(GraphRelated {
                            message: related.message.clone(),
                            origin: related
                                .origin
                                .as_ref()
                                .map(|origin| import_origin(origin, &sources))
                                .transpose()?,
                        })
                    })
                    .collect::<Result<Vec<_>, Error>>()?,
            });
        }
        let mut roots = Vec::with_capacity(records.roots.len());
        for root in &records.roots {
            let diagnostic_refs: Vec<_> = root
                .diagnostics
                .iter()
                .map(|id| {
                    diagnostic_ids
                        .get(id.as_str())
                        .copied()
                        .ok_or_else(|| bad("dangling diagnostic reference"))
                })
                .collect::<Result<_, _>>()?;
            let declaration = match root.state {
                r::ResultState::Complete => {
                    if !diagnostic_refs.is_empty() {
                        return Err(bad("complete root has error diagnostics"));
                    }
                    let id = lookup(
                        &identities,
                        root.node.as_ref().ok_or_else(|| bad("missing root node"))?,
                    )?;
                    let supported = matches!(nodes[id].kind, Kind::Record | Kind::NameAlias)
                        || (nodes[id].kind == Kind::Module
                            && matches!(nodes[id].view, View::Base)
                            && nodes[id].context.arguments.is_empty()
                            && nodes[id].context.bindings.is_empty());
                    let world = root.role == r::RootRole::World
                        && nodes[id].kind == Kind::World
                        && matches!(nodes[id].view, View::World { .. })
                        && nodes[id].path.len() > 1
                        && root.selector == nodes[id].path[..nodes[id].path.len() - 1];
                    let library = root.role == r::RootRole::Library
                        && supported
                        && root.selector == nodes[id].path;
                    if !world && !library {
                        return Err(bad("root must select its authored declaration path"));
                    }
                    Some(id)
                }
                r::ResultState::Failed => {
                    if root.node.is_some() || diagnostic_refs.is_empty() {
                        return Err(bad("failed root needs diagnostics and no result node"));
                    }
                    None
                }
                r::ResultState::Pending => return Err(bad("pending roots are not yet imported")),
            };
            let file = if let Some(source) = &root.source_id {
                (*sources
                    .get(source)
                    .ok_or_else(|| bad("dangling root source reference"))?)
                .clone()
            } else if let Some(id) = declaration {
                nodes[id]
                    .origin
                    .as_ref()
                    .ok_or_else(|| bad("root has no authored source"))?
                    .file
                    .clone()
            } else {
                return Err(bad("failed root requires an explicit source reference"));
            };
            if root.selector.is_empty() || root.selector.iter().any(|part| part.is_empty()) {
                return Err(bad("empty root selector"));
            }
            roots.push(Root {
                role: match root.role {
                    r::RootRole::Library => "library",
                    r::RootRole::World => "world",
                },
                request: RootRequest {
                    file,
                    selector: root.selector.clone(),
                },
                declaration,
                diagnostics: diagnostic_refs,
            });
        }
        let failed = roots.iter().any(|root| root.declaration.is_none());
        if (records.state == r::ResultState::Failed) != failed
            || (records.state == r::ResultState::Complete && !diagnostics.is_empty())
        {
            return Err(bad("document state disagrees with root outcomes"));
        }
        let referenced: BTreeSet<_> = roots
            .iter()
            .flat_map(|root| root.diagnostics.iter().copied())
            .collect();
        if referenced.len() != diagnostics.len() {
            return Err(bad("unreferenced error diagnostics"));
        }
        let work = Work {
            published_nodes: (nodes.len() + values.len() + packs.len()) as u64,
            retained_transport_bytes: canonical.len() as u64,
            ..Work::default()
        };
        index_inverses(&mut nodes, &roots, true)?;
        Ok(Self {
            data: Arc::new(Data {
                identity: Arc::new(()),
                nodes,
                values,
                packs,
                roots,
                diagnostics,
                work,
                audit: RouteAudit::default(),
                imported_text: Some(canonical),
            }),
        })
    }
}

fn lookup(ids: &BTreeMap<&str, usize>, reference: &r::NodeRef) -> Result<usize, Error> {
    ids.get(reference.node_id.as_str())
        .copied()
        .ok_or_else(|| bad("dangling or wrong-kind declaration reference"))
}

fn sequence<'a>(
    graph: &'a r::GraphDocument,
    reference: &r::NodeRef,
) -> Result<&'a [r::NodeRef], Error> {
    let node = graph
        .nodes
        .get(&reference.node_id)
        .ok_or_else(|| bad("dangling sequence reference"))?;
    sequence_record(node)
}

fn sequence_record(node: &r::NodeRecord) -> Result<&[r::NodeRef], Error> {
    if node.tag != r::NodeTag::Sequence {
        return Err(bad("expected a sequence node"));
    }
    let sequence = node
        .sequence
        .as_ref()
        .ok_or_else(|| bad("missing sequence payload"))?;
    let items = &sequence
        .items
        .as_ref()
        .ok_or_else(|| bad("missing item sequence"))?
        .items;
    if sequence.length != items.len().to_string() {
        return Err(bad("invalid or noncanonical sequence length"));
    }
    Ok(items)
}

// Only the shapes published by checked row guards are part of this view.
// Validate structure without running the parser or evaluating expressions.
pub(super) fn constraint_shape(clause: &Syntax) -> bool {
    fn token(n: &Syntax, kind: &str, text: &str) -> bool {
        n.kind == kind && n.text.as_deref() == Some(text)
    }
    fn name(n: &Syntax) -> bool {
        n.kind == "name"
            && matches!(&n.children[..], [leaf] if leaf.text.as_deref().is_some_and(|text| {
                let mut bytes = text.bytes();
                bytes.next().is_some_and(|c| c.is_ascii_alphabetic() || c == b'_')
                    && bytes.all(|c| c.is_ascii_alphanumeric() || c == b'_')
            })
            && (matches!(leaf.kind.as_str(), "NAME" | "FIELD_NAME") || token(leaf, "KW_VALUE", "value")))
    }
    fn path(n: &Syntax) -> bool {
        n.kind == "path"
            && n.children.first().is_some_and(name)
            && n.children[1..].iter().all(|part| {
                part.kind == "postfix_part" && matches!(&part.children[..], [dot, field] if token(dot, "DOT", ".") && name(field))
            })
    }
    fn literal(n: &Syntax) -> bool {
        let [leaf] = &n.children[..] else { return false };
        match n.kind.as_str() {
            "true" => token(leaf, "KW_TRUE", "true"),
            "false" => token(leaf, "KW_FALSE", "false"),
            "null" => token(leaf, "KW_NULL", "null"),
            "number" => leaf.kind == "NUMBER" && leaf.text.as_deref().is_some_and(|s| {
                !s.is_empty() && (s == "0" || !s.starts_with('0'))
                    && s.bytes().all(|b| b.is_ascii_digit())
            }),
            "string" => leaf.kind == "STRING" && leaf.text.as_deref().is_some_and(|s| {
                s.starts_with('"') && s.ends_with('"') && serde_json::from_str::<String>(s).is_ok()
            }),
            _ => false,
        }
    }
    fn operand(n: &Syntax) -> bool {
        // Expression paths may apply a family. Labels and inverse names
        // still use the narrower dotted path grammar.
        if type_path(n) || literal(n) {
            return true;
        }
        match (n.kind.as_str(), &n.children[..]) {
            ("grouped", [a, inner, b]) => {
                token(a, "LPAR", "(") && predicate(inner) && token(b, "RPAR", ")")
            }
            ("path", [head, members @ .., part]) if name(head) && part.kind == "postfix_part" => {
                if !members.iter().all(|member| {
                    member.kind == "postfix_part"
                        && matches!(member.children.as_slice(), [dot, label]
                            if token(dot, "DOT", ".") && name(label))
                }) {
                    return false;
                }
                let [open, args @ .., close] = part.children.as_slice() else {
                    return false;
                };
                token(open, "LPAR", "(")
                    && token(close, "RPAR", ")")
                    && (args.is_empty() || args.len() % 2 == 1)
                    && args.iter().enumerate().all(|(i, arg)| {
                        if i % 2 == 1 {
                            return token(arg, "COMMA", ",");
                        }
                        arg.kind == "argument"
                            && match arg.children.as_slice() {
                                [expr] => initializer(expr),
                                [label, eq, expr] => {
                                    name(label) && token(eq, "EQUAL", "=") && initializer(expr)
                                }
                                _ => false,
                            }
                    })
            }
            _ => false,
        }
    }
    fn external_resource(n: &Syntax) -> bool {
        n.kind == "external_resource_type"
            && matches!(n.children.as_slice(), [external, resource]
                if token(external, "KW_EXTERNAL", "external")
                    && token(resource, "KW_RESOURCE", "resource"))
    }
    fn supports_operand(n: &Syntax) -> bool {
        match (n.kind.as_str(), n.children.as_slice()) {
            ("boolean_sequence", [atom]) if atom.kind == "external_resource_type" => {
                external_resource(atom)
            }
            ("boolean_sequence", [atom]) if atom.kind == "grouped" => {
                matches!(atom.children.as_slice(), [open, inner, close]
                    if token(open, "LPAR", "(") && supports_operand(inner)
                        && token(close, "RPAR", ")"))
            }
            _ => initializer(n),
        }
    }
    fn condition(n: &Syntax) -> bool {
        match (n.kind.as_str(), &n.children[..]) {
            ("evaluate_expr", [kw, open, inner, close]) => {
                token(kw, "KW_EVALUATE", "evaluate") && token(open, "LPAR", "(")
                    && predicate(inner) && token(close, "RPAR", ")")
            }
            ("not_expr", [op, nested]) => token(op, "KW_NOT", "not") && condition(nested),
            ("supports_expr", [kw, open, inner, close]) => {
                token(kw, "KW_SUPPORTS", "supports") && token(open, "LPAR", "(")
                    && supports_operand(inner) && token(close, "RPAR", ")")
            }
            ("comparison", [first, tail @ ..]) => {
                !tail.is_empty() && tail.len() % 2 == 0 && tighter(first, 0)
                    && tail.chunks_exact(2).all(|pair| {
                        let [op, rhs] = [&pair[0], &pair[1]];
                        if token(op, "KW_IS", "is") {
                            return token(rhs, "KW_IMMUTABLE", "immutable");
                        }
                        (token(op, "__ANON_0", "==")
                            || token(op, "__ANON_1", "!=")
                            || token(op, "__ANON_2", "<=")
                            || token(op, "__ANON_3", ">=")
                            || token(op, "LESSTHAN", "<")
                            || token(op, "MORETHAN", ">")
                            || token(op, "KW_IN", "in"))
                            && tighter(rhs, 0)
                    })
            }
            _ => operand(n) && (!literal(n) || matches!(n.kind.as_str(), "true" | "false")),
        }
    }
    fn predicate(n: &Syntax) -> bool {
        n.kind == "boolean_sequence" && n.children.len() % 2 == 1
            && n.children.iter().enumerate().all(|(i, part)| {
                if i % 2 == 1 {
                    return part.kind == "boolean_operator" && matches!(&part.children[..], [op] if token(op, "KW_AND", "and")
                        || token(op, "KW_OR", "or") || token(op, "KW_IMPLIES", "implies"));
                }
                condition(part)
            })
    }
    let mut parts = clause.children.as_slice();
    // import_syntax and the compiler both bound syntax depth. Check the
    // structure here, leaving selection and default substitution to analysis.
    fn type_expr(s: &Syntax, value_allowed: bool) -> bool {
        match (s.kind.as_str(), s.children.as_slice()) {
            ("type_expr", items) => items.len() >= 3 && items.len() % 2 == 1
                && items.iter().enumerate().all(|(i, item)| {
                    if i % 2 == 0 {
                        item.kind == "boolean_sequence" && type_expr(item, false)
                    } else {
                        token(item, "VBAR", "|")
                    }
                }),
            ("prefix_optional", [keyword, inner]) => {
                token(keyword, "KW_OPTIONAL", "optional") && type_expr(inner, false)
            }
            ("boolean_sequence", [atom]) if atom.kind == "grouped" => {
                matches!(atom.children.as_slice(), [open, inner, close]
                    if token(open, "LPAR", "(") && type_expr(inner, value_allowed)
                        && token(close, "RPAR", ")"))
            }
            ("boolean_sequence", [atom]) if atom.kind == "external_resource_type" => {
                external_resource(atom)
            }
            ("boolean_sequence", [atom]) if atom.kind == "optional_generic" => {
                matches!(atom.children.as_slice(), [keyword, args]
                    if token(keyword, "OPTIONAL_APPLY", "optional") && arguments(args, Some("optional")))
            }
            ("boolean_sequence", [atom]) if atom.kind == "path" => {
                if value_allowed { operand(atom) } else { type_path(atom) }
            }
            // User parameters can take values. Share the initializer grammar
            // without admitting values in intrinsic type-only slots.
            _ => value_allowed && initializer(s),
        }
    }
    fn arguments(args: &Syntax, family: Option<&str>) -> bool {
        let [open, items @ .., close] = args.children.as_slice() else { return false };
        if args.kind != "bracket_arguments" || !token(open, "LSQB", "[") || !token(close, "RSQB", "]") {
            return false;
        }
        let arity = match family {
            Some("optional" | "list" | "set" | "identity") => Some(1),
            Some("object") => Some(2),
            _ => None,
        };
        if items.is_empty() {
            return arity.is_none();
        }
        items.len() % 2 == 1 && arity.is_none_or(|n| items.len() == n * 2 - 1)
            && items.iter().enumerate().all(|(i, item)| {
                if i % 2 == 0 { type_expr(item, arity.is_none()) } else { token(item, "COMMA", ",") }
            })
    }
    fn type_path(reference: &Syntax) -> bool {
        let [head, rest @ ..] = reference.children.as_slice() else { return false };
        if reference.kind != "path" || !name(head) {
            return false;
        }
        let mut family = head.children[0].text.as_deref();
        let mut applied = false;
        for part in rest {
            if part.kind != "postfix_part" {
                return false;
            }
            match part.children.as_slice() {
                [dot, member] if token(dot, "DOT", ".") && name(member) => {
                    family = None;
                    applied = false;
                }
                [args] if !applied && arguments(args, family) => applied = true,
                _ => return false,
            }
        }
        true
    }
    // A field initializer is a value. Keep its wider syntax separate from
    // conditions so a bare number cannot become a Boolean requirement.
    fn initializer(n: &Syntax) -> bool {
        match (n.kind.as_str(), n.children.as_slice()) {
            ("conditional", [test, question, yes, colon, no]) => {
                predicate(test) && token(question, "QMARK", "?") && initializer(yes)
                    && token(colon, "COLON", ":") && initializer(no)
            }
            ("boolean_sequence", [atom]) => value_atom(atom),
            _ => predicate(n),
        }
    }
    // Grammar rules comparison through unary flatten equal-precedence chains.
    // A grouped expression starts a new expression at any precedence.
    fn precedence(n: &Syntax) -> u8 {
        match n.kind.as_str() {
            "not_expr" | "comparison" => 0,
            "concatenation" => 1,
            "sum" => 2,
            "product" => 3,
            _ => 4,
        }
    }
    fn tighter(n: &Syntax, parent: u8) -> bool {
        precedence(n) > parent && value_atom(n)
    }
    fn value_atom(n: &Syntax) -> bool {
        match (n.kind.as_str(), n.children.as_slice()) {
            ("grouped", [a, inner, b]) => {
                token(a, "LPAR", "(") && initializer(inner) && token(b, "RPAR", ")")
            }
            ("number", [leaf]) => leaf.kind == "NUMBER" && leaf.text.as_deref().is_some_and(|s| {
                // Validate NUMBER lexically, without converting to a machine float.
                let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
                let mantissa = if let Some((m, exp)) = s.split_once(['e', 'E']) {
                    if !digits(exp.strip_prefix(['+', '-']).unwrap_or(exp)) {
                        return false;
                    }
                    m
                } else {
                    s
                };
                let whole = if let Some((w, fraction)) = mantissa.split_once('.') {
                    if !digits(fraction) {
                        return false;
                    }
                    w
                } else {
                    mantissa
                };
                digits(whole) && (whole == "0" || !whole.starts_with('0'))
            }),
            ("negate", [minus, atom]) => token(minus, "MINUS", "-") && tighter(atom, 3),
            ("sum" | "product" | "concatenation", items) => {
                items.len() >= 3 && items.len() % 2 == 1
                    && items.iter().enumerate().all(|(i, item)| {
                        if i % 2 == 0 {
                            return tighter(item, precedence(n));
                        }
                        match n.kind.as_str() {
                            "sum" => token(item, "PLUS", "+") || token(item, "MINUS", "-"),
                            "product" => token(item, "STAR", "*") || token(item, "DIV", "/")
                                || token(item, "PERCENT", "%"),
                            _ => token(item, "__ANON_4", "++"),
                        }
                    })
            }
            ("comparison" | "not_expr" | "evaluate_expr" | "supports_expr", _) => condition(n),
            ("list_literal" | "set_literal", [open, elements @ .., close]) => {
                let delimiters = if n.kind == "set_literal" {
                    !elements.is_empty() && token(open, "LBRACE", "{") && token(close, "RBRACE", "}")
                } else {
                    token(open, "LSQB", "[") && token(close, "RSQB", "]")
                };
                delimiters
                    && (elements.is_empty() || elements.len() % 2 == 1)
                    && elements.iter().enumerate().all(|(i, item)| {
                        if i % 2 == 0 { initializer(item) } else { token(item, "COMMA", ",") }
                    })
            }
            ("object_literal", [open, bindings @ .., close]) => {
                token(open, "LBRACE", "{") && token(close, "RBRACE", "}")
                    && (bindings.is_empty() || bindings.len() % 2 == 1)
                    && bindings.iter().enumerate().all(|(i, binding)| {
                        if i % 2 == 1 {
                            return token(binding, "COMMA", ",");
                        }
                        let [head, value] = binding.children.as_slice() else { return false };
                        binding.kind == "binding" && head.kind == "binding_head"
                            && matches!(head.children.as_slice(), [label, equal]
                                if path(label) && token(equal, "EQUAL", "="))
                            && initializer(value)
                    })
            }
            _ => operand(n),
        }
    }
    fn assignment(n: &Syntax) -> bool {
        let [kw, expr, on, names] = n.children.as_slice() else { return false };
        n.kind == "assignment_policy" && token(kw, "KW_ASSIGNED", "assigned")
            && initializer(expr) && token(on, "KW_ON", "on")
            && names.kind == "name_list" && names.children.len() % 2 == 1
            && names.children.iter().enumerate().all(|(i, item)| {
                if i % 2 == 0 { name(item) } else { token(item, "COMMA", ",") }
            })
    }
    if clause.kind == "identity_clause" {
        return matches!(parts, [keyword, ty] if token(keyword, "KW_IDENTITY", "identity")
            && ty.kind == "type_ref" && matches!(ty.children.as_slice(), [reference] if type_path(reference)));
    }
    if matches!(clause.kind.as_str(), "relationship_decl" | "use_field") {
        let use_field = clause.kind == "use_field";
        let [keyword, a, separator, b, suffix @ ..] = parts else { return false };
        if use_field {
            if !token(keyword, "KW_USE", "use") || !type_expr(a, false)
                || !token(separator, "KW_AS", "as") || !name(b)
            {
                return false;
            }
        } else if !token(keyword, "KW_IDENTITY", "identity") || !name(a)
            || !token(separator, "COLON", ":") || !type_expr(b, false)
        {
            return false;
        }
        let mut tail = suffix;
        if let [block, rest @ ..] = tail && block.kind == "field_block" {
            let [open, modifiers @ .., close] = block.children.as_slice() else { return false };
            if !token(open, "LBRACE", "{") || !token(close, "RBRACE", "}") {
                return false;
            }
            let mut separator_allowed = false;
            for m in modifiers {
                if separator_allowed && token(m, "SEMICOLON", ";") {
                    separator_allowed = false;
                    continue;
                }
                if !(token(m, "KW_OPTIONAL", "optional") || token(m, "KW_KEY", "key")
                    || token(m, "KW_IMMUTABLE", "immutable") || assignment(m)
                    || (m.kind == "field_modifier" && matches!(m.children.as_slice(), [kw, arg]
                        if ((token(kw, "KW_INVERSE", "inverse") || token(kw, "KW_DELETION", "deletion")) && path(arg))
                        || (token(kw, "KW_DEFAULT", "default") && initializer(arg)))))
                {
                    return false;
                }
                separator_allowed = true;
            }
            tail = rest;
        }
        return tail.is_empty() || (use_field && matches!(tail, [kw, expr]
            if token(kw, "KW_REQUIRES", "requires") && predicate(expr)));
    }
    if clause.kind == "rule_decl" {
        if parts.first().is_some_and(|p| token(p, "KW_FINAL", "final")) {
            parts = &parts[1..];
        }
        if let [rule, block] = parts
            && token(rule, "KW_RULE", "rule")
            && block.kind == "condition_block"
            && let [open, body @ .., close] = block.children.as_slice()
        {
            return token(open, "LBRACE", "{")
                && token(close, "RBRACE", "}")
                && !body.is_empty()
                && body.iter().enumerate().all(|(i, item)| {
                    if i % 2 == 0 {
                        predicate(item)
                    } else {
                        token(item, "SEMICOLON", ";")
                    }
                });
        }
        return matches!(parts, [rule, colon, expr] if token(rule, "KW_RULE", "rule")
            && token(colon, "COLON", ":") && predicate(expr));
    }
    if clause.kind != "unique_clause"
        || !parts
            .first()
            .is_some_and(|p| token(p, "KW_UNIQUE", "unique"))
    {
        return false;
    }
    parts = &parts[1..];
    if parts.first().is_some_and(name) {
        parts = &parts[1..];
    }
    let [left, paths, right, rest @ ..] = parts else {
        return false;
    };
    if !token(left, "LPAR", "(")
        || !token(right, "RPAR", ")")
        || paths.kind != "path_list"
        || paths.children.len() % 2 != 1
        || !paths.children.iter().enumerate().all(|(i, p)| {
            if i % 2 == 0 {
                path(p)
            } else {
                token(p, "COMMA", ",")
            }
        })
    {
        return false;
    }
    parts = rest;
    if let [when, expr, rest @ ..] = parts
        && token(when, "KW_WHEN", "when")
        && predicate(expr)
    {
        parts = rest;
    }
    parts.is_empty()
        || matches!(parts, [a, b] if token(a, "KW_ABSENCE", "absence") && token(b, "KW_EQUAL", "equal"))
}

fn import_syntax(
    records: &r::GraphDocument,
    id: &r::NodeRef,
    sources: &BTreeMap<&String, &String>,
    seen: &mut BTreeSet<String>,
    parent: &Origin,
    depth: usize,
) -> Result<Syntax, Error> {
    if depth > garns_syntax::MAX_CST_DEPTH || !seen.insert(id.node_id.clone()) {
        return Err(bad("cyclic, repeated or overdeep syntax"));
    }
    let item = records
        .nodes
        .get(&id.node_id)
        .and_then(|n| n.syntax.as_ref())
        .ok_or_else(|| bad("expected syntax reference"))?;
    let origin = import_origin(
        item.origin
            .as_ref()
            .ok_or_else(|| bad("missing syntax origin"))?,
        sources,
    )?;
    let start = (origin.line, origin.column);
    let end = origin
        .end_line
        .zip(origin.end_column)
        .ok_or_else(|| bad("missing syntax end"))?;
    if item.kind.is_empty()
        || origin.file != parent.file
        || start < (parent.line, parent.column)
        || start >= end
        || Some(end) > parent.end_line.zip(parent.end_column)
    {
        return Err(bad("invalid constraint span"));
    }
    let refs = sequence(records, &item.children)?;
    match item.form {
        r::SyntaxForm::Token
            if refs.is_empty() && item.text.as_ref().is_some_and(|s| !s.is_empty()) => {}
        r::SyntaxForm::Tree if !refs.is_empty() && item.text.is_none() => {}
        _ => return Err(bad("invalid constraint syntax shape")),
    }
    let mut children = vec![];
    let mut previous = start;
    for child in refs {
        let part = import_syntax(records, child, sources, seen, &origin, depth + 1)?;
        if (part.origin.line, part.origin.column) < previous {
            return Err(bad("overlapping constraint syntax"));
        }
        previous = part.origin.end_line.zip(part.origin.end_column).unwrap();
        children.push(part);
    }
    Ok(Syntax {
        start: origin.start,
        kind: item.kind.clone(),
        text: item.text.clone(),
        origin,
        children,
    })
}

fn import_origin(
    origin: &r::OriginRecord,
    sources: &BTreeMap<&String, &String>,
) -> Result<Origin, Error> {
    let file = sources
        .get(&origin.source_id)
        .ok_or_else(|| bad("dangling source reference"))?;
    let coordinate = |value: Option<i64>| -> Result<Option<usize>, Error> {
        value
            .map(|value| {
                if !(1..=9_007_199_254_740_991).contains(&value) {
                    return Err(bad("invalid source coordinate"));
                }
                usize::try_from(value).map_err(|_| bad("source coordinate exceeds platform range"))
            })
            .transpose()
    };
    let line = coordinate(origin.line)?.ok_or_else(|| bad("missing line"))?;
    let column = coordinate(origin.column)?.ok_or_else(|| bad("missing column"))?;
    if origin.end_line.is_some() != origin.end_column.is_some()
        || origin
            .end_line
            .zip(origin.end_column)
            .is_some_and(|(l, c)| (l, c) < (line as i64, column as i64))
    {
        return Err(bad("inconsistent source span"));
    }
    let start = match origin.start {
        Some(n)
            if (0..=9_007_199_254_740_991).contains(&n)
                && (line > 1 || n as usize == column - 1)
                && n as usize >= line + column - 2 =>
        {
            Some(n as usize)
        }
        Some(_) => return Err(bad("invalid source offset")),
        None if line == 1 => Some(column - 1),
        None => None,
    };
    Ok(Origin {
        start,
        file: (*file).clone(),
        line: coordinate(origin.line)?
            .ok_or_else(|| bad("source line unavailable in this slice"))?,
        column: coordinate(origin.column)?
            .ok_or_else(|| bad("source column unavailable in this slice"))?,
        end_line: coordinate(origin.end_line)?,
        end_column: coordinate(origin.end_column)?,
    })
}

fn valid_id(id: &str, prefix: &str) -> bool {
    let parts: Vec<_> = id.split('-').collect();
    (parts.len() == 2 || parts.len() == 3)
        && parts[0] == prefix
        // External IDs are opaque. Accept the earlier document shape too;
        // no old hashing algorithm or resolver is invoked to import it.
        && matches!(parts[1].len(), 16 | 64)
        && parts[1]
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        && (parts.len() == 2
            || (!parts[2].starts_with('0')
                && !parts[2].is_empty()
                && parts[2].bytes().all(|b| b.is_ascii_digit())))
}

fn read_value(
    records: &r::GraphDocument,
    id: &str,
    cache: &mut BTreeMap<String, Constant>,
    depth: usize,
) -> Result<Constant, Error> {
    if depth > garns_syntax::MAX_CST_DEPTH {
        return Err(bad("cyclic or overdeep list value"));
    }
    if let Some(v) = cache.get(id) {
        return Ok(v.clone());
    }
    let value = records
        .nodes
        .get(id)
        .and_then(|n| n.value.as_ref())
        .ok_or_else(|| bad("expected value"))?;
    let result = if let Some(list) = &value.list_value {
        let lists = list
            .element_type
            .list_depth
            .parse::<u32>()
            .map_err(|_| bad("invalid list depth"))?;
        if lists as usize >= garns_syntax::MAX_CST_DEPTH
            || lists.to_string() != list.element_type.list_depth
        {
            return Err(bad("invalid list depth"));
        }
        let scalar = match list.element_type.scalar_kind {
            r::ScalarValueKind::Integer => garns_values::Scalar::Integer,
            r::ScalarValueKind::Boolean => garns_values::Scalar::Boolean,
            r::ScalarValueKind::Text => garns_values::Scalar::Text,
        };
        let items = sequence(records, &list.items)?
            .iter()
            .map(|item| read_value(records, &item.node_id, cache, depth + 1))
            .collect::<Result<Vec<_>, _>>()?;
        Constant::list(garns_values::ConstantType { lists, scalar }, items)
            .map_err(|_| bad("wrong list item type"))?
    } else {
        scalar_value(value)?
    };
    cache.insert(id.to_owned(), result.clone());
    Ok(result)
}

fn scalar_value(value: &r::ValueRecord) -> Result<Constant, Error> {
    match value.kind {
        r::ValueKind::Integer => {
            let text = value
                .integer_value
                .as_ref()
                .ok_or_else(|| bad("missing integer value"))?;
            let integer = text.parse().map_err(|_| bad("invalid integer value"))?;
            let constant = Constant::Integer(integer);
            if let Constant::Integer(integer) = &constant {
                if integer.to_string() != *text {
                    return Err(bad("noncanonical integer value"));
                }
            }
            Ok(constant)
        }
        r::ValueKind::Boolean => Ok(Constant::Boolean(
            value
                .boolean_value
                .ok_or_else(|| bad("missing Boolean value"))?,
        )),
        r::ValueKind::Text => {
            let text = value
                .text_value
                .as_ref()
                .ok_or_else(|| bad("missing text value"))?;
            let constant = Constant::text(text).map_err(|error| bad(error.to_string()))?;
            if let Constant::Text(normalized) = &constant {
                if normalized.as_str() != text {
                    return Err(bad("noncanonical text value"));
                }
            }
            Ok(constant)
        }
        r::ValueKind::ListValue => Err(bad("missing list payload")),
    }
}

fn import_target(
    reference: &r::NodeRef,
    declarations: &BTreeMap<&str, usize>,
    values: &BTreeMap<&str, usize>,
    packs: &BTreeMap<&str, usize>,
) -> Result<Target, Error> {
    let id = reference.node_id.as_str();
    if let Some(&index) = declarations.get(id) {
        Ok(Target::Declaration(index))
    } else if let Some(&index) = values.get(id) {
        Ok(Target::Value(index))
    } else if let Some(&index) = packs.get(id) {
        Ok(Target::Pack(index))
    } else {
        Err(bad("dangling or wrong-kind argument reference"))
    }
}

fn validate_sequence_graph(records: &r::GraphDocument) -> Result<(), Error> {
    let mut complete = BTreeSet::new();
    let mut active = BTreeSet::new();
    for (id, node) in &records.nodes {
        if node.tag != r::NodeTag::Sequence {
            continue;
        }
        let mut stack = vec![(id.as_str(), false)];
        while let Some((id, finish)) = stack.pop() {
            if complete.contains(id) {
                continue;
            }
            if finish {
                active.remove(id);
                complete.insert(id);
                continue;
            }
            if !active.insert(id) {
                return Err(bad("cyclic sequence representation"));
            }
            stack.push((id, true));
            let node = &records.nodes[id];
            for item in sequence_record(node)?.iter().rev() {
                let child = records
                    .nodes
                    .get(&item.node_id)
                    .ok_or_else(|| bad("dangling sequence item reference"))?;
                if child.tag == r::NodeTag::Sequence {
                    stack.push((item.node_id.as_str(), false));
                }
            }
        }
    }
    Ok(())
}

// Only selected declarations are in scope. A creation or sharing marker
// points to the actual component, whose path ends in its definition name.
// Resources published outside an inventory (e.g. a file-level creation)
// remain distinct from same-named members inside a world.
fn static_modules<'a>(nodes: &'a [Node], worlds: &[Option<usize>])
    -> BTreeMap<(&'a [String], &'a String), &'a Node>
{
    nodes.iter().enumerate().filter_map(|(i, module)| {
        if module.kind != Kind::Module || worlds[i].is_some() || !module.context.bindings.is_empty()
            || !module.context.arguments.is_empty() {
            return None;
        }
        Some(((module.path.as_slice(), &module.origin.as_ref()?.file), module))
    }).collect()
}

type Owner<'a> = (Option<usize>, &'a [String]);
#[derive(Default)]
struct SourceIndex<'a> {
    static_variants: BTreeSet<(&'a str, &'a str)>,
    static_enums: BTreeMap<(&'a [String], &'a str), usize>,
    components: BTreeSet<&'a [String]>,
    modules: BTreeMap<Owner<'a>, Option<usize>>,
    names: BTreeMap<Owner<'a>, BTreeMap<&'a str, Option<usize>>>,
    shared: BTreeMap<Owner<'a>, Vec<&'a [String]>>,
}

impl<'a> SourceIndex<'a> {
    fn new(nodes: &'a [Node], owners: &[Option<usize>]) -> Self {
        let mut index = Self::default();
        for (world, node) in nodes.iter().enumerate() {
            if let View::World { declarations } = &node.view {
                for &member in declarations {
                    index.insert(nodes, Some(world), member);
                }
            }
            if node.kind == Kind::Enum && owners[world].is_none() {
                if let Some(origin) = &node.origin {
                    for &variant in &node.facts.variants {
                        index.static_variants.insert((&node.name, &nodes[variant].name));
                    }
                    index.static_enums.insert((&node.path, &origin.file), world);
                }
            }
            if node.kind == Kind::Module
                && let Some((_, path)) = node.path.split_last()
            {
                index.components.insert(path);
                index.modules.entry((owners[world], path))
                    .and_modify(|entry| *entry = None)
                    .or_insert(Some(world));
            }
            if owners[world].is_none()
                && matches!(
                    node.kind,
                    Kind::Instance | Kind::NameAlias | Kind::Target | Kind::Shared | Kind::Host | Kind::Source | Kind::View
                )
            {
                index.insert(nodes, None, world);
            }
        }
        index
    }

    fn insert(&mut self, nodes: &'a [Node], world: Option<usize>, member: usize) {
        let node = &nodes[member];
        let Some((_, prefix)) = node.path.split_last() else {
            return;
        };
        let key = (world, prefix);
        let names = self.names.entry(key).or_default();
        // A share names its provider for graph identity. It does not
        // introduce that spelling as a direct member of the receiver.
        if node.kind == Kind::Shared {
            if let View::Alias { target } = node.view
                && let Some((_, provider)) = nodes[target].path.split_last()
            {
                self.shared.entry(key).or_default().push(provider);
            }
            return;
        }
        // Duplicate direct declarations remain ambiguous.
        names
            .entry(&node.name)
            .and_modify(|entry| *entry = None)
            .or_insert(Some(member));
    }

    fn member(&self, world: Option<usize>, prefix: &[String], name: &str) -> Option<usize> {
        self.names
            .get(&(world, prefix))?
            .get(name)
            .copied()
            .flatten()
    }

    // A source name can be inherited through multiple shared providers.
    // Follow only published sharing links, using the checked owner to
    // distinguish visible candidates. A direct declaration takes precedence.
    fn candidate(
        &self,
        nodes: &[Node],
        world: Option<usize>,
        prefix: &[String],
        name: &str,
        owner: Option<&[String]>,
        exact: Option<usize>,
    ) -> Option<usize> {
        let mut selected = None;
        let mut effective = None;
        let mut todo = vec![prefix];
        let mut seen = BTreeSet::new();
        while let Some(scope) = todo.pop() {
            if !seen.insert(scope) {
                continue;
            }
            // A detached share can point into the current world inventory.
            // Re-evaluate ownership at each hop, never across other worlds.
            let inventory = world.filter(|_| self.names.contains_key(&(world, scope)));
            if let Some(member) = self
                .names
                .get(&(inventory, scope))
                .and_then(|m| m.get(name))
            {
                let member = (*member)?;
                let target = match nodes[member].view {
                    View::Alias { target } => target,
                    _ => member,
                };
                if scope == prefix {
                    return Some(member);
                }
                if exact.is_none_or(|id| id == target)
                    && owner.is_none_or(|p| {
                        nodes[target]
                            .path
                            .split_last()
                            .is_some_and(|(_, path)| path == p)
                    })
                {
                    // Different paths may forward the very same declaration.
                    if effective.replace(target).is_some_and(|old| old != target) {
                        return None;
                    }
                    selected = Some(member);
                }
            } else if let Some(providers) = self.shared.get(&(inventory, scope)) {
                todo.extend(providers.iter().copied());
            }
        }
        selected
    }

    fn resolve(
        &self,
        nodes: &[Node],
        world: Option<usize>,
        query: usize,
        path: &Syntax,
        expr: &Expr,
    ) -> Option<usize> {
        self.resolve_path(nodes, world, query, path, Some(expr))
    }

    fn creation_at(
        &self,
        nodes: &[Node],
        world: Option<usize>,
        scope: &[String],
    ) -> Option<Option<usize>> {
        let instance = scope.split_last().and_then(|(name, parent)| {
            self.names.get(&(world, parent))?.get(name.as_str())
        });
        let module = match instance {
            Some(Some(id)) if nodes[*id].kind == Kind::Instance => {
                let View::Alias { target } = nodes[*id].view else {
                    return None;
                };
                if nodes[target].kind != Kind::Module
                    || nodes[target].path.split_last()?.1 != scope
                {
                    return None;
                }
                Some(target)
            }
            Some(None) => return None,
            _ if world.is_none() => self.modules.get(&(None, scope)).copied().flatten(),
            _ => None,
        };
        Some(module)
    }

    // Only formals declared here consume argument positions. A capture
    // must be checked at the enclosing creation that actually supplied it.
    fn local_component(
        declaration: &Node,
        nodes: &[Node],
        first: &str,
    ) -> Option<Option<(usize, Target)>> {
        let creation = &declaration.context;
        if !creation.arguments.iter().any(|arg| {
            matches!(arg, Target::Declaration(provider) if nodes[*provider].kind == Kind::Module)
        }) {
            return Some(None);
        }
        let origin = declaration.origin.as_ref()?;
        let mut positions = BTreeMap::new();
        let mut found = None;
        for &(formal, actual) in &creation.bindings {
            let parameter = &nodes[formal];
            let (_, parent) = parameter.path.split_last()?;
            if parent.last() != Some(&declaration.name) {
                continue;
            }
            let at = parameter.origin.as_ref()?;
            let key = (at.line, at.column);
            if at.file != origin.file || key <= (origin.line, origin.column)
                || key >= (origin.end_line?, origin.end_column?)
            {
                continue;
            }
            if positions.insert(key, actual).is_some() {
                return None;
            }
            if parameter.name == first && found.replace((formal, actual)).is_some() {
                return None;
            }
        }
        if positions.into_values().ne(creation.arguments.iter().copied()) {
            return None;
        }
        Some(found)
    }

    // Outer None means inconsistent evidence. Only Some(None) allows
    // lexical lookup in place of a component argument.
    fn bound_source(
        &self,
        nodes: &[Node],
        world: Option<usize>,
        mut scope: &[String],
        query: usize,
        first: &str,
    ) -> Option<Option<usize>> {
        // Captures can contain several identically named parameters. Resolve
        // the nearest declaration first, then check copies by formal identity.
        let mut readers = vec![query];
        let mut child = query;
        while let Some(module) = self.creation_at(nodes, world, scope)? {
            let declaration = &nodes[module];
            if child != query {
                // Creation nesting alone does not imply lexical capture.
                let outer = declaration.origin.as_ref()?;
                let inner = nodes[child].origin.as_ref()?;
                let start = (inner.line, inner.column);
                if outer.file != inner.file || start <= (outer.line, outer.column)
                    || start >= (outer.end_line?, outer.end_column?)
                {
                    // A sibling may instantiate the reader without declaring
                    // its parameters. Keep the lexical child and walk past it.
                    scope = scope.split_last()?.1;
                    continue;
                }
            }
            if let Some(expected) = Self::local_component(declaration, nodes, first)? {
                return match expected.1 {
                    Target::Declaration(id) if nodes[id].kind == Kind::Module => {
                        if !readers.iter().all(|&reader| nodes[reader].context.bindings.contains(&expected)) {
                            return None;
                        }
                        Some(Some(id))
                    }
                    _ => Some(None),
                };
            }
            readers.push(module);
            child = module;
            scope = scope.split_last()?.1;
        }
        if readers.iter().any(|&reader| {
            nodes[reader].context.bindings.iter().any(|(formal, actual)| {
                nodes[*formal].name == first
                    && matches!(actual, Target::Declaration(id) if nodes[*id].kind == Kind::Module)
            })
        }) {
            return None;
        }
        Some(None)
    }

    // Without bindings, classify an authored path from the declaration inventory
    // alone. This lookup must never substitute for checking the owner edge.
    fn resolve_path(
        &self,
        nodes: &[Node],
        world: Option<usize>,
        query: usize,
        path: &Syntax,
        bindings: Option<&Expr>,
    ) -> Option<usize> {
        self.resolve_parts(nodes, world, query, path, &path.children, bindings)
    }

    // Source bindings use the entire path. A variant lookup passes the
    // prefix before its final member to verify the selected enum independently.
    fn resolve_parts(
        &self,
        nodes: &[Node],
        world: Option<usize>,
        query: usize,
        path: &Syntax,
        parts: &[Syntax],
        bindings: Option<&Expr>,
    ) -> Option<usize> {
        let (head, suffix) = parts.split_first()?;
        if head.kind != "name"
            || head.children.len() != 1
            || bindings.is_some_and(|expr| expr.children.len() != path.children.len())
        {
            return None;
        }
        let first = head.children.first()?.text.as_deref()?;
        let (owner, inherited_head, detached) = if let Some(expr) = bindings {
            let Link::Name(marker) = expr.children.last()?.link else {
                return None;
            };
            let mut inherited_head = None;
            let detached = match expr.children.first()?.link {
                Link::Name(component)
                    if !suffix.is_empty() && nodes[component].kind == Kind::Module =>
                {
                    inherited_head = Some(component);
                    None
                }
                Link::Name(alias) if nodes[alias].kind == Kind::NameAlias => {
                    if nodes[alias].path.len() != 1
                        || nodes[alias].name != first
                        || self.member(None, &[], first) != Some(alias)
                    {
                        return None;
                    }
                    Some(alias)
                }
                Link::Structural if !suffix.is_empty() => None,
                Link::Name(_) if suffix.is_empty() => None,
                _ => return None,
            };
            for (i, part) in expr.children.iter().enumerate() {
                if part.ty.is_some()
                    || part.projection.is_some()
                    || (i > 0
                        && i + 1 < expr.children.len()
                        && !matches!(part.link, Link::Structural | Link::Name(_)))
                {
                    return None;
                }
            }
            let owner = match nodes[marker].view {
                View::Alias { target }
                    if nodes[marker].kind == Kind::Shared && nodes[target].kind == Kind::Module =>
                {
                    Some(nodes[target].path.split_last()?.1)
                }
                View::Alias { target }
                    if nodes[marker].kind == Kind::NameAlias && nodes[target].kind == Kind::Target =>
                {
                    None
                }
                _ if nodes[marker].kind == Kind::World && Some(marker) == world => {
                    Some(nodes[marker].path.split_last()?.1)
                }
                _ if nodes[marker].kind == Kind::Module => {
                    let prefix = nodes[marker].path.split_last()?.1;
                    // Inventory declarations include uninstantiated module definitions.
                    if self.member(world, prefix, &nodes[marker].name) == Some(marker) {
                        return None;
                    }
                    Some(nodes[marker].path.split_last()?.1)
                }
                _ => return None,
            };
            (owner, inherited_head, detached)
        } else {
            (None, None, None)
        };
        let (_, mut scope) = nodes[query].path.split_last()?;
        // A checked file alias is lexical. Only a direct declaration in
        // the enclosing scopes can shadow it, never a shared provider.
        // Also reject replacing that head with an inherited component.
        let lexical = self.member(None, &[], first).filter(|&id| {
            nodes[id].kind == Kind::NameAlias
                && nodes[id]
                    .origin
                    .as_ref()
                    .is_some_and(|origin| origin.file == path.origin.file)
        });
        // Resolve a component formal through its checked creation. A
        // detached top-level provider has no world instance declaration.
        let mut external = vec![first.to_owned()];
        // The creation determines whether this head denotes a formal.
        // Omitting a query binding must never expose an outer namesake.
        let component = if suffix.is_empty() {
            None
        } else {
            self.bound_source(nodes, world, scope, query, first)?
        };
        if component.is_some() && (detached.is_some() || inherited_head.is_some()) {
            return None;
        }
        let mut selected = loop {
            if let Some(provider) = component {
                let (_, path) = nodes[provider].path.split_last()?;
                let (name, parent) = path.split_last()?;
                if let Some(instance) = self.member(world, parent, name) {
                    if !matches!(nodes[instance].view, View::Alias { target } if target == provider) {
                        return None;
                    }
                    break Some(instance);
                }
                if !parent.is_empty() || self.modules.get(&(None, path)) != Some(&Some(provider))
                    || world.is_some() && (self.names.contains_key(&(world, path))
                        || self.modules.contains_key(&(world, path)))
                {
                    return None;
                }
                external = path.to_vec();
                break None;
            }
            if detached.is_some() || lexical.is_some() {
                if let Some(local) = self.member(world, scope, first) {
                    if detached.is_some() {
                        return None;
                    }
                    break Some(local);
                }
            } else if let Some(local) = self.candidate(
                nodes,
                world,
                scope,
                first,
                owner.filter(|_| suffix.is_empty()),
                inherited_head,
            ) {
                break Some(local);
            }
            if let Some((_, outer)) = scope.split_last()
                && self.names.contains_key(&(world, outer))
            {
                scope = outer;
                continue;
            }
            if lexical.is_some() && detached.is_none() {
                if bindings.is_none() {
                    break lexical;
                }
                return None;
            }
            break detached;
        };
        if let Some(component) = inherited_head
            && !matches!(nodes[selected?].view, View::Alias {target} if target == component)
        {
            return None;
        }
        for (i, step) in suffix.iter().enumerate() {
            let [dot, name] = step.children.as_slice() else {
                return None;
            };
            if step.kind != "postfix_part"
                || dot.text.as_deref() != Some(".")
                || name.kind != "name"
                || name.children.len() != 1
            {
                return None;
            }
            let part = name.children.first()?.text.as_deref()?;
            let prefix = if let Some(member) = selected {
                let View::Alias { target } = nodes[member].view else {
                    return None;
                };
                if nodes[target].kind != Kind::Module {
                    return None;
                }
                nodes[target].path.split_last()?.1
            } else {
                &external[..]
            };
            let provider = if self.names.contains_key(&(world, prefix)) {
                world
            } else {
                None
            };
            let last = i + 1 == suffix.len();
            let mut creation_prefix = prefix;
            let inherited;
            let mut exact = None;
            let step_link = bindings.map_or(&Link::Structural, |expr| &expr.children[i + 1].link);
            let expected = match *step_link {
                Link::Name(link) if !last && nodes[link].kind == Kind::Module => {
                    Some(nodes[link].path.split_last()?.1)
                }
                Link::Name(link) if !last && nodes[link].kind == Kind::Shared => {
                    let View::Alias { target } = nodes[link].view else {
                        return None;
                    };
                    creation_prefix = nodes[target].path.split_last()?.1;
                    inherited = [creation_prefix, &[part.to_owned()]].concat();
                    Some(inherited.as_slice())
                }
                Link::Name(link) if nodes[link].kind == Kind::NameAlias => {
                    let View::Alias { target } = nodes[link].view else {
                        return None;
                    };
                    exact = Some(target);
                    Some(nodes[target].path.split_last()?.1)
                }
                _ => owner.filter(|_| last),
            };
            selected = self.candidate(nodes, world, prefix, part, expected, exact);
            if let Link::Name(link) = *step_link {
                match nodes[link].kind {
                    Kind::NameAlias if selected == Some(link) => {}
                    // A detached receiver may also be inventoried through
                    // a world share. Both routes must bind the same target.
                    Kind::NameAlias
                        if self.member(None, prefix, part) == Some(link) && provider.is_some() =>
                    {
                        let View::Alias { target } = nodes[link].view else {
                            return None;
                        };
                        if !matches!(nodes[selected?].view, View::Alias {target: other} if other == target)
                        {
                            return None;
                        }
                    }
                    Kind::Shared if nodes[link].path.split_last()?.1 == prefix => {
                        if !last && let Some(member) = selected {
                            let View::Alias { target } = nodes[member].view else {
                                return None;
                            };
                            if nodes[target].path.split_last()?.1 != expected? {
                                return None;
                            }
                        }
                    }
                    Kind::Module if !last => {
                        if let Some(member) = selected {
                            if !matches!(nodes[member].view, View::Alias {target} if target == link)
                            {
                                return None;
                            }
                        } else {
                            let (created, parent) =
                                nodes[link].path.split_last()?.1.split_last()?;
                            if created != part || parent != prefix {
                                return None;
                            }
                        }
                    }
                    _ if i + 1 == suffix.len()
                        && matches!(nodes[link].kind, Kind::Module | Kind::World) => {}
                    _ => return None,
                }
            }
            if selected.is_none() {
                // Detached creations lack an inventory marker. Only a published
                // component with the exact creation path can bridge that step.
                if provider.is_some() || i + 1 == suffix.len() {
                    return None;
                }
                external = creation_prefix.to_vec();
                external.push(part.to_owned());
                if !self.components.contains(external.as_slice()) {
                    return None;
                }
            }
        }
        let member = selected?;
        let target = match nodes[member].view {
            View::Resource { .. } => member,
            _ if matches!(nodes[member].kind, Kind::Source | Kind::View) => member,
            View::Type { .. }
                if nodes[member].kind == Kind::Enum && parts.len() < path.children.len() => member,
            View::Alias { target } if nodes[member].kind == Kind::NameAlias => target,
            _ => return None,
        };
        if owner.is_some_and(|p| nodes[target].path.split_last().map(|(_, path)| path) != Some(p)) {
            return None;
        }
        Some(target)
    }
}

// Data contexts share the host declaration kind with functions. Only a
// typed slot can supply a bare read in its own selected lexical component.
fn validate_context_read(
    nodes: &[Node],
    owners: &[Option<usize>],
    inventory: &SourceIndex<'_>,
    reader: usize,
    slot: usize,
    expr: &Expr,
    syntax: &Syntax,
    tree: &Expression,
) -> Result<(), Error> {
    // A canonical codec is a provider reference, never a data read.
    let codec = nodes[reader].kind == Kind::Format
        && tree.syntax.kind == "format_property"
        && matches!(&tree.syntax.children[..], [keyword, path] if keyword.kind == "KW_CANONICAL"
            && keyword.text.as_deref() == Some("canonical") && std::ptr::eq(path, syntax))
        && matches!(&tree.root.children[..], [operand] if std::ptr::eq(operand, expr));
    let expected = match nodes[slot].view {
        View::Field { declared_type } => Some(declared_type),
        View::Base if codec => None,
        _ => return Err(bad("callable used as a data context")),
    };
    let (_, scope) = nodes[reader].path.split_last().ok_or_else(|| bad("missing context scope"))?;
    let world = owners[reader];
    if syntax.kind != "path"
        || !matches!(&syntax.children[..], [name] if name.kind == "name"
            && matches!(&name.children[..], [token] if matches!(token.kind.as_str(), "NAME" | "FIELD_NAME" | "KW_VALUE")
                && token.text.as_ref() == Some(&nodes[slot].name)))
        || !matches!(&expr.children[..], [name] if matches!(name.link, Link::Structural) && name.ty.is_none())
        || expr.ty != expected
        || (world.is_none() && !inventory.components.contains(scope))
        || inventory.member(world, scope, &nodes[slot].name) != Some(slot)
        || !same_owned_component(nodes, owners, reader, slot)
        || !same_bindings(&nodes[reader].context, &nodes[slot].context)
    {
        return Err(bad("invalid data context reference or type"));
    }
    Ok(())
}

// Owned record/resource paths end with their declaration name; the prefix
// identifies their created component only within the same world inventory.
fn same_owned_component(
    nodes: &[Node],
    owners: &[Option<usize>],
    left: usize,
    right: usize,
) -> bool {
    owners[left] == owners[right]
        && nodes[left].path.len() == nodes[right].path.len()
        && nodes[left].path[..nodes[left].path.len().saturating_sub(1)]
            == nodes[right].path[..nodes[right].path.len().saturating_sub(1)]
}

fn same_bindings(left: &Context, right: &Context) -> bool {
    if left.bindings.len() != right.bindings.len() {
        return false;
    }
    let bindings = left.bindings.iter().copied().collect::<BTreeMap<_, _>>();
    right
        .bindings
        .iter()
        .all(|(formal, actual)| bindings.get(formal) == Some(actual))
}

// Query paths keep the selected dependency on the path and the concrete
// field on its final suffix. Check both before exposing a restored result.
fn validate_projection(
    nodes: &[Node],
    query: &Node,
    expr: &Expr,
    syntax: &Syntax,
    receiver: usize,
    inverse: bool,
) -> Result<(), Error> {
    let Link::Name(source) = expr.link else {
        return Err(bad("missing projection resource"));
    };
    let [root, .., suffix] = expr.children.as_slice() else {
        return Err(bad("missing projection suffix"));
    };
    // The path owns the result. Its suffix and field label are references.
    // Only predicate and operation receivers carry a separate input type.
    if (query.kind == Kind::Query && root.ty.is_some())
        || expr.children[1..].iter().any(|part| part.ty.is_some()
            || part.children.iter().any(|label| label.ty.is_some()))
    {
        return Err(bad("unexpected projection component type"));
    }
    let Link::Name(member) = suffix.link else {
        return Err(bad("missing projection field"));
    };
    let field = &nodes[member];
    let View::Field { declared_type } = field.view else {
        return Err(bad("expected projection field"));
    };
    let mut current = source;
    let middle = &expr.children[1..expr.children.len()-1];
    if middle.iter().any(|child| !matches!(child.link, Link::Structural)) {
        if inverse || expr.children.len() != syntax.children.len() {
            return Err(bad("invalid projection chain"));
        }
        for (child, part) in middle.iter().zip(syntax.children.iter().skip(1)) {
            let Link::Name(via) = child.link else { return Err(bad("missing projection hop")) };
            let label = part.children.last().and_then(|s| s.children.first()).and_then(|s| s.text.as_ref());
            if child.ty.is_some() || part.kind != "postfix_part"
                || !matches!(&part.children[..], [dot, name] if dot.kind == "DOT" && dot.text.as_deref() == Some(".") && name.kind == "name")
                || label != Some(&nodes[via].name)
                || field_path(nodes, current, std::slice::from_ref(&nodes[via].name)) != Some(via)
            {
                return Err(bad("wrong projection hop"));
            }
            current = nodes[via].facts.relationship.as_ref().filter(|r| !r.optional)
                .ok_or_else(|| bad("expected required projection hop"))?.target;
        }
    }
    if !matches!(nodes[source].kind, Kind::Target | Kind::Source | Kind::View)
        || field_path(nodes, current, std::slice::from_ref(&field.name)) != Some(member)
    {
        return Err(bad("foreign projection field"));
    }
    let name = syntax
        .children
        .last()
        .filter(|s| s.kind == "postfix_part")
        .and_then(|s| s.children.last())
        .and_then(|s| s.children.first())
        .and_then(|s| s.text.as_deref())
        .ok_or_else(|| bad("missing projection member"))?;
    let expected = syntax
        .children
        .first()
        .and_then(|s| s.children.first())
        .and_then(|s| s.text.as_ref());
    if let Some(&param) = query
        .facts
        .parameters
        .iter()
        .find(|&&p| Some(&nodes[p].name) == expected)
    {
        if !matches!(root.link,Link::Name(t) if t==param) {
            return Err(bad("missing or redirected parameter reference"));
        }
    } else if !matches!(root.link, Link::Structural) {
        return Err(bad("unexpected projection receiver"));
    }
    let argument = |ty: usize, kind: &str| match nodes[ty].context.arguments.as_slice() {
        [Target::Declaration(t)]
            if nodes[ty].kind == Kind::BuiltinType && nodes[ty].name == kind =>
        {
            Some(*t)
        }
        _ => None,
    };
    let ty = expr.ty.ok_or_else(|| bad("missing projection result"))?;
    if !inverse {
        if source != receiver || field.name != name || declared_type != ty {
            return Err(bad("incorrect direct projection"));
        }
        return Ok(());
    }
    if field
        .facts
        .relationship
        .as_ref()
        .filter(|r| r.target == receiver)
        .and_then(|r| r.inverse.as_deref())
        != Some(name)
        || argument(ty, "list").and_then(|t| argument(t, "identity")) != Some(source)
    {
        return Err(bad("incorrect inverse projection"));
    }
    Ok(())
}

// Labels name formal parameters. An unlabeled argument takes the formal
// at its written position, including after an out-of-order named argument.
fn valid_host_arguments(
    nodes: &[Node],
    host: usize,
    args: &[(Option<String>, Vec<usize>)],
) -> bool {
    nodes[host].kind == Kind::Host && valid_arguments(nodes, host, args)
}

fn matches_call_path(syntax: &Syntax, name: &str) -> bool {
    let [root, middle @ .., call] = syntax.children.as_slice() else { return false };
    if root.kind != "name" || call.kind != "postfix_part"
        || call.children.first().and_then(|part| part.text.as_deref()) != Some("(")
    {
        return false;
    }
    let mut terminal = root;
    for part in middle {
        let [dot, member] = part.children.as_slice() else { return false };
        if part.kind != "postfix_part" || dot.text.as_deref() != Some(".") || member.kind != "name" {
            return false;
        }
        terminal = member;
    }
    terminal.children.first().and_then(|n| n.text.as_deref()) == Some(name)
}

fn valid_arguments(
    nodes: &[Node],
    host: usize,
    args: &[(Option<String>, Vec<usize>)],
) -> bool {
    let params = &nodes[host].facts.parameters;
    if params.len() != args.len() {
        return false;
    }
    let mut available = params
        .iter()
        .map(|&p| nodes[p].name.as_str())
        .collect::<BTreeSet<_>>();
    args.iter()
        .zip(params)
        .all(|((label, _), &p)| available.remove(label.as_deref().unwrap_or(&nodes[p].name)))
}

fn transparent_base(n: &Node) -> Option<usize> {
    if n.kind == Kind::Type && n.facts.requires.is_empty() && n.facts.requirements.is_empty() {
        n.facts.base
    } else {
        None
    }
}

// Resolve all transparent Text aliases once, independently of the payload
// traversal. Only nodes reachable from a real Text leaf can qualify, so
// cycles cannot prove their own eligibility or cause unbounded traversal.
fn transparent_text_keys(nodes: &[Node]) -> Vec<bool> {
    let mut aliases = vec![Vec::new(); nodes.len()];
    let mut text = vec![false; nodes.len()];
    let mut pending = Vec::new();
    for (index, node) in nodes.iter().enumerate() {
        if let Some(base) = transparent_base(node) {
            aliases[base].push(index);
        } else if node.kind == Kind::BuiltinType
            && node.name == "Text"
            && node.context.arguments.is_empty()
        {
            pending.push(index);
        }
    }
    while let Some(index) = pending.pop() {
        if !text[index] {
            text[index] = true;
            pending.extend(aliases[index].iter().copied());
        }
    }
    text
}

// Compare only transparent type wrappers and structural builtin applications.
// Nominal leaves (including resources and intents) require the same node.
// All supported structural applications have one variable payload. For
// object the other argument must be the same fixed key. Advancing each
// side at most once per declaration bounds even cyclic list/object inputs.
fn same_carrier(
    nodes: &[Node],
    text_keys: &[bool],
    left: Option<usize>,
    right: Option<usize>,
) -> bool {
    let (Some(mut a), Some(mut b)) = (left, right) else {
        return false;
    };
    for _ in 0..nodes.len().saturating_mul(2) {
        if a == b {
            return true;
        }
        let left = &nodes[a];
        let right = &nodes[b];
        if let Some(base) = transparent_base(left) {
            a = base;
            continue;
        }
        if let Some(base) = transparent_base(right) {
            b = base;
            continue;
        }
        if left.kind != Kind::BuiltinType
            || right.kind != Kind::BuiltinType
            || left.name != right.name
        {
            return false;
        }
        (a, b) = match (
            left.name.as_str(),
            left.context.arguments.as_slice(),
            right.context.arguments.as_slice(),
        ) {
            ("list" | "set" | "optional", [Target::Declaration(x)], [Target::Declaration(y)]) => {
                (*x, *y)
            }
            (
                "object",
                [Target::Declaration(k), Target::Declaration(x)],
                [Target::Declaration(l), Target::Declaration(y)],
            ) if text_keys[*k] && text_keys[*l] => (*x, *y),
            _ => return false,
        };
    }
    false
}

// Check the links and type annotations of the supported scalar expression
// forms. Import does not perform name resolution or evaluate the expression.
fn boolean_guard(nodes: &[Node], mut ty: usize) -> bool {
    for _ in 0..nodes.len() {
        let node = &nodes[ty];
        if let Some(base) = transparent_base(node) {
            ty = base;
        } else {
            return node.kind == Kind::BuiltinType && node.name == "Boolean";
        }
    }
    false
}

// Imported sibling references must obey the same acyclic ordering as
// checked declarations. Use an explicit stack for long dependency chains.
fn validate_derived_dependencies(nodes: &[Node], owners: &BTreeMap<usize, Option<usize>>) -> Result<(), Error> {
    let mut complete = BTreeSet::new();
    let mut active = BTreeSet::new();
    for &id in owners.keys() {
        let mut stack = vec![(id, false)];
        while let Some((current, done)) = stack.pop() {
            if done {
                complete.insert(current);
                active.remove(&current);
                continue;
            }
            if complete.contains(&current) {
                continue;
            }
            if !active.insert(current) {
                return Err(bad("cyclic derived dependency"));
            }
            stack.push((current, true));
            if let Some(body) = &nodes[current].facts.body {
                let mut parts = vec![&body.root];
                while let Some(part) = parts.pop() {
                    if let Link::Name(dep) = part.link && nodes[dep].kind == Kind::Derived {
                        stack.push((dep, false));
                    }
                    parts.extend(&part.children);
                }
            }
        }
    }
    Ok(())
}

fn list_alternative(nodes: &[Node], packs: &[Vec<Target>], ty: usize) -> bool {
    let list = |node: &Node| node.kind == Kind::BuiltinType && node.name == "list"
        && matches!(node.context.arguments.as_slice(), [Target::Declaration(_)]);
    list(&nodes[ty]) || (nodes[ty].name == "<type_union>"
        && matches!(nodes[ty].context.arguments.as_slice(), [Target::Pack(p)]
            if packs[*p].iter().any(|arg| matches!(arg, Target::Declaration(t) if list(&nodes[*t])))))
}

fn presence_field(nodes: &[Node], mut test: &Expr) -> Option<usize> {
    while matches!(test.link, Link::Structural) && test.children.len() == 1 {
        test = &test.children[0];
    }
    let Link::Call(callee, args) = &test.link else { return None };
    if nodes[*callee].kind != Kind::BuiltinFunction || nodes[*callee].name != "present" {
        return None;
    }
    for &pos in &args.first()?.1 {
        test = test.children.get(pos)?;
    }
    while matches!(test.link, Link::Structural) && test.children.len() == 1 {
        test = &test.children[0];
    }
    if let Link::Name(field) = test.link { Some(field) } else { None }
}

fn exact_union(nodes: &[Node], packs: &[Vec<Target>], target: &Node) -> bool {
    if target.kind != Kind::Intent {
        return false;
    }
    let mut base = target.facts.base;
    for _ in 0..nodes.len() {
        let Some(index) = base else { return false };
        let ty = &nodes[index];
        if ty.kind == Kind::BuiltinType && ty.name == "<type_union>" {
            return matches!(ty.context.arguments.as_slice(), [Target::Pack(p)]
                if packs[*p].iter().any(|arg| matches!(arg, Target::Declaration(t)
                    if nodes[*t].kind == Kind::BuiltinType && nodes[*t].name == "ExactNumber")));
        }
        base = ty.facts.base;
    }
    false
}

fn numeric_arm(mut syntax: &Syntax, target: &Node, nodes: &[Node], packs: &[Vec<Target>]) -> bool {
    while syntax.kind == "boolean_sequence" && syntax.children.len() == 1 {
        syntax = &syntax.children[0];
    }
    if let [minus, number] = syntax.children.as_slice()
        && syntax.kind == "negate" && minus.text.as_deref() == Some("-")
    {
        syntax = number;
    }
    let [leaf] = syntax.children.as_slice() else { return false };
    let Some(text) = leaf.text.as_deref() else { return false };
    if syntax.kind != "number" || text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    if target.kind == Kind::BuiltinType && target.name == "Float64" {
        // Fixed notation exposes rounded units even above 2^53.
        return text.parse::<f64>().is_ok_and(|v| v.is_finite()
            && format!("{v:.0}").trim_start_matches('0') == text.trim_start_matches('0'));
    }
    // The checker proved the literal against the selected intent. Import
    // validates its carrier without executing user constraints.
    exact_union(nodes, packs, target)
}

fn validate_derived(
    nodes: &[Node],
    record: Option<usize>,
    tree: &Expression,
    text_keys: &[bool],
    packs: &[Vec<Target>],
    owners: &BTreeMap<usize, Option<usize>>,
) -> Result<(), Error> {
    let fields = match record.map(|r| &nodes[r].view) {
        Some(View::Type { fields }) => fields.as_slice(),
        None => &[],
        _ => return Err(bad("invalid derived owner")),
    };
    let mut todo = vec![(&tree.root, &tree.syntax)];
    let mut arguments = BTreeSet::new();
    let mut narrowed = BTreeMap::new();
    while let Some((expr, syntax)) = todo.pop() {
        let site_key = std::ptr::from_ref(expr);
        if arguments.contains(&site_key) && expr.ty.is_none()
            && syntax.kind == "boolean_sequence"
            && let ([child], [site]) = (expr.children.as_slice(), syntax.children.as_slice())
            && matches!(child.link, Link::Call(c, _) if nodes[c].kind == Kind::Query)
        {
            arguments.insert(std::ptr::from_ref(child));
            todo.push((child, site));
            continue;
        }
        if arguments.contains(&site_key) && let Link::Call(callee, args) = &expr.link
            && nodes[*callee].kind == Kind::Query
            && expr.ty.is_none()
            && syntax.kind == "path"
            && syntax.children.len() == 2
            && matches_call_path(syntax, &nodes[*callee].name)
            && valid_arguments(nodes, *callee, args)
        {
            for (_, path) in args {
                let (mut part, mut site) = (expr, syntax);
                for &pos in path {
                    part = part.children.get(pos).ok_or_else(|| bad("missing query argument"))?;
                    site = site.children.iter().filter(|s| s.text.is_none()).nth(pos)
                        .ok_or_else(|| bad("missing query argument syntax"))?;
                }
                todo.push((part, site));
            }
            continue;
        }
        let ty = expr.ty.ok_or_else(|| bad("missing derived result type"))?;
        let name = nodes[ty].name.as_str();
        if matches!(syntax.kind.as_str(), "sum" | "product" | "negate")
            && nodes[ty].kind != Kind::BuiltinType
        {
            return Err(bad("invalid derived result type"));
        }
        let parts = syntax.children.as_slice();
        let token = |s: &Syntax, kind: &str, text: &str| {
            s.kind == kind && s.text.as_deref() == Some(text) && s.children.is_empty()
        };
        match (syntax.kind.as_str(), &expr.link) {
            ("path", Link::Call(callee, args))
                if ((matches!(nodes[*callee].kind, Kind::Host | Kind::Method)
                    && valid_arguments(nodes, *callee, args))
                    || (nodes[*callee].kind == Kind::BuiltinFunction && nodes[*callee].name == "present"
                        && matches!(args.as_slice(), [(None, _)]) && parts.len() == 2
                        && boolean_guard(nodes, ty)))
                    && matches_call_path(syntax, &nodes[*callee].name) =>
            {
                for (i, (_, path)) in args.iter().enumerate() {
                    let arg = expr
                        .children
                        .last()
                        .and_then(|args| args.children.get(i))
                        .ok_or_else(|| bad("missing derived argument"))?;
                    let site = parts.last().ok_or_else(|| bad("missing call site"))?
                        .children
                        .iter()
                        .filter(|c| c.text.is_none())
                        .nth(i)
                        .ok_or_else(|| bad("missing derived argument"))?;
                    let Some(&index) = path.last() else {
                        return Err(bad("missing argument index"));
                    };
                    let body = arg
                        .children
                        .get(index)
                        .ok_or_else(|| bad("missing derived argument"))?;
                    let value = site
                        .children
                        .iter()
                        .filter(|c| c.text.is_none())
                        .nth(index)
                        .ok_or_else(|| bad("missing derived syntax"))?;
                    if nodes[*callee].kind == Kind::Host {
                        arguments.insert(std::ptr::from_ref(body));
                    }
                    todo.push((body, value));
                }
                continue;
            }
            ("path", Link::Name(target))
                if syntax.children.len() == 1
                    && syntax.children[0].kind == "name"
                    && syntax.children[0]
                        .children
                        .first()
                        .and_then(|s| s.text.as_ref())
                        == Some(&nodes[*target].name)
                    && ((fields.contains(target)
                        && matches!(nodes[*target].view,View::Field {declared_type} if ty==declared_type
                            || (narrowed.get(&site_key) == Some(target)
                                && nodes[declared_type].kind == Kind::BuiltinType
                                && nodes[declared_type].name == "optional"
                                && matches!(nodes[declared_type].context.arguments.as_slice(), [Target::Declaration(inner)] if *inner == ty))))
                        || (nodes[*target].kind == Kind::Derived && record.is_some()
                            && owners.get(target) == Some(&record)
                            && nodes[*target].facts.body.as_ref().is_some_and(|b| b.root.ty == Some(ty))))
                    && expr
                        .children
                        .iter()
                        .all(|n| matches!(n.link, Link::Structural)) =>
            {
                continue;
            }
            ("string" | "number" | "true" | "false", Link::Literal(_))
                if expr.children.is_empty() =>
            {
                continue;
            }
            ("conditional", Link::Structural)
                if matches!(parts, [test, question, yes, colon, no]
                    if test.kind == "boolean_sequence" && token(question, "QMARK", "?")
                    && token(colon, "COLON", ":")
                    && matches!(yes.kind.as_str(), "boolean_sequence" | "conditional")
                    && matches!(no.kind.as_str(), "boolean_sequence" | "conditional"))
                && matches!(&expr.children[..], [test, yes, no]
                    if test.ty.is_some_and(|t| boolean_guard(nodes, t))
                    && ((yes.ty == Some(ty) && same_carrier(nodes, text_keys, yes.ty, no.ty))
                        || (yes.ty == Some(ty) && numeric_arm(&parts[4], &nodes[ty], nodes, packs))
                        || (no.ty == Some(ty) && numeric_arm(&parts[2], &nodes[ty], nodes, packs)))) =>
            {
                if let Some(field) = presence_field(nodes, &expr.children[0]) {
                    let mut branch = vec![&expr.children[1]];
                    while let Some(part) = branch.pop() {
                        if matches!(part.link, Link::Name(f) if f == field) {
                            narrowed.insert(std::ptr::from_ref(part), field);
                        }
                        branch.extend(&part.children);
                    }
                }
                todo.extend(expr.children.iter().zip(parts.iter().step_by(2)));
                continue;
            }
            ("comparison", Link::Structural)
                if nodes[ty].kind == Kind::BuiltinType
                    && name == "Boolean"
                    && expr.children.len() == 2
                    && matches!(parts,[a,op,b] if
                        ((token(op,"__ANON_0","==") || token(op,"__ANON_1","!="))
                            && same_carrier(nodes, text_keys, expr.children[0].ty, expr.children[1].ty))
                        || (matches!(op.text.as_deref(),Some("<"|">"|"<="|">="|"=="|"!="))
                            && expr.children.iter().enumerate().any(|(i, child)| child.ty.is_some_and(|t|
                                nodes[t].kind == Kind::BuiltinType && nodes[t].name == "Float64"
                                && (expr.children[1-i].ty == Some(t) || numeric_arm(if i == 0 { b } else { a }, &nodes[t], nodes, packs)))))) =>
            {
                todo.extend(expr.children.iter().zip(parts.iter().step_by(2)));
                continue;
            }
            ("null", Link::Structural)
                if nodes[ty].kind == Kind::BuiltinType
                    && name == "optional"
                    && matches!(nodes[ty].context.arguments.as_slice(), [Target::Declaration(_)])
                    && matches!(parts, [word] if token(word, "KW_NULL", "null"))
                    && expr.children.is_empty() => {}
            ("list_literal", Link::Structural)
                if expr.children.is_empty() && matches!(parts, [a,b] if a.text.as_deref()==Some("[") && b.text.as_deref()==Some("]"))
                    && list_alternative(nodes, packs, ty) => {}
            ("set_literal", Link::Structural)
                if nodes[ty].kind == Kind::BuiltinType && name == "set" =>
            {
                let [Target::Declaration(element)] = nodes[ty].context.arguments.as_slice() else {
                    return Err(bad("missing derived set argument"));
                };
                if nodes[*element].kind != Kind::BuiltinType
                    || nodes[*element].name != "Text"
                    || expr.children.is_empty()
                    || parts.len() != 2 * expr.children.len() + 1
                    || !parts.iter().enumerate().all(|(i, part)| {
                        if i == 0 {
                            token(part, "LBRACE", "{")
                        } else if i == parts.len() - 1 {
                            token(part, "RBRACE", "}")
                        } else if i % 2 == 0 {
                            token(part, "COMMA", ",")
                        } else {
                            part.kind == "boolean_sequence"
                                && part.children.len() == 1
                                && part.children[0].kind == "string"
                        }
                    })
                    || expr.children.iter().any(|item| item.ty != Some(*element))
                {
                    return Err(bad("invalid derived text set"));
                }
                todo.extend(expr.children.iter().zip(parts.iter().skip(1).step_by(2)));
                continue;
            }
            ("boolean_sequence", Link::Structural)
                if expr.children.len() == 1 && parts.len() == 1 => {}
            ("grouped", Link::Structural)
                if expr.children.len() == 1
                    && matches!(parts, [open, _, close] if token(open,"LPAR","(") && token(close,"RPAR",")")) =>
                {}
            ("negate", Link::Structural)
                if expr.children.len() == 1
                    && name == "Integer"
                    && matches!(parts, [minus, _] if token(minus,"MINUS","-")) => {}
            (op @ ("sum" | "product"), Link::Structural)
                if expr.children.len() >= 2 && (name == "Integer" || (op == "sum" && name == "Float64")) =>
            {
                if parts.len() != expr.children.len() * 2 - 1
                    || !parts.iter().enumerate().all(|(i, s)| {
                        if i % 2 == 0 {
                            s.text.is_none()
                        } else if op == "sum" {
                            token(s, "PLUS", "+") || token(s, "MINUS", "-")
                        } else {
                            token(s, "STAR", "*")
                                || token(s, "DIV", "/")
                                || token(s, "PERCENT", "%")
                        }
                    })
                {
                    return Err(bad("invalid derived operator sequence"));
                }
            }
            _ => return Err(bad("invalid derived expression")),
        }
        let arithmetic = matches!(syntax.kind.as_str(), "sum" | "product" | "negate");
        if expr.children.iter().any(|part| {
            part.ty != Some(ty)
                && !(arithmetic && same_carrier(nodes, text_keys, part.ty, Some(ty)))
        }) {
            return Err(bad("inconsistent derived result type"));
        }
        todo.extend(
            expr.children
                .iter()
                .zip(syntax.children.iter().filter(|s| s.text.is_none())),
        );
    }
    Ok(())
}

fn projection_label(syntax: &Syntax, index: usize) -> bool {
    syntax.kind == "projection_item"
        && index == 0
        && matches!(&syntax.children[..], [path, equal, _] if path.kind == "path" && equal.text.as_deref() == Some("="))
}


// Identity construction follows argument references, including packs.
// Unlike type recursion, even a list cannot guard a cycle in an identity.
// Record fields and alias targets are separate edges, checked elsewhere.
fn validate_argument_cycles(nodes: &[Node], packs: &[Vec<Target>]) -> Result<(), Error> {
    let mut edges = vec![Vec::new(); nodes.len() + packs.len()];
    let mut incoming = vec![0usize; edges.len()];
    let arguments = nodes.iter().map(|node| &node.context.arguments).chain(packs);
    for (index, args) in arguments.enumerate() {
        for &arg in args {
            let child = match arg {
                Target::Declaration(i) => i,
                Target::Pack(i) => nodes.len() + i,
                Target::Value(_) => continue,
            };
            edges[index].push(child);
            incoming[child] += 1;
        }
    }
    reject_cycles(edges, incoming, "cyclic argument identity")
}

fn published_type(ty: &Node, nodes: &[Node]) -> bool {
    ty.kind == Kind::Parameter
        || matches!(ty.view, View::Type { .. })
        || matches!(ty.view, View::Alias { target } if ty.kind == Kind::NameAlias
            && (matches!(nodes[target].view, View::Type { .. })
                || nodes[target].kind == Kind::Parameter))
}

// The producer can link recursive declarations through list elements and
// object values. Remove only those edges, then require the residual graph
// to be acyclic, including components below a removed edge.
fn validate_type_cycles(
    nodes: &[Node],
    packs: &[Vec<Target>],
    text_keys: &[bool],
) -> Result<(), Error> {
    let mut edges = vec![Vec::new(); nodes.len()];
    let mut incoming = vec![0usize; nodes.len()];
    for (index, node) in nodes.iter().enumerate() {
        let mut link = |next: usize| {
            edges[index].push(next);
            incoming[next] += 1;
        };
        if let Some(base) = node.facts.base {
            link(base);
        }
        if let View::Alias { target } = node.view {
            link(target);
        }
        if node.kind != Kind::BuiltinType {
            continue;
        }
        let args = &node.context.arguments;
        match (node.name.as_str(), args.as_slice()) {
            // Bare families have no arguments. Only an applied union
            // may carry a pack, and it must be the sole argument.
            (_, []) => {}
            ("list", [Target::Declaration(_)]) => {}
            ("object", [Target::Declaration(key), Target::Declaration(_)]) if text_keys[*key] => {
                link(*key);
            }
            ("<type_union>", [Target::Pack(pack)]) => {
                for arg in &packs[*pack] {
                    let Target::Declaration(child) = *arg else {
                        return Err(bad("union alternative must be a declaration"));
                    };
                    if !published_type(&nodes[child], nodes) {
                        return Err(bad("union alternative must reference a published type"));
                    }
                    link(child);
                }
            }
            ("<type_union>", _) => return Err(bad("expected one union alternatives pack")),
            _ => {
                for arg in args {
                    match *arg {
                        Target::Declaration(child) => link(child),
                        Target::Pack(_) => return Err(bad("unexpected pack in builtin type")),
                        Target::Value(_) => {}
                    }
                }
            }
        }
    }
    reject_cycles(edges, incoming, "unguarded recursive type")
}

fn reject_cycles(edges: Vec<Vec<usize>>, mut incoming: Vec<usize>, message: &str) -> Result<(), Error> {
    let mut roots: Vec<_> = (0..edges.len()).filter(|&i| incoming[i] == 0).collect();
    while let Some(index) = roots.pop() {
        for &child in &edges[index] {
            incoming[child] -= 1;
            if incoming[child] == 0 {
                roots.push(child);
            }
        }
    }
    if incoming.iter().any(|&n| n != 0) {
        return Err(bad(message));
    }
    Ok(())
}
