//! Allocate identities, validate/link references, then publish immutable data.
//! No parser, resolver or scheduler is invoked on the import path.

use std::collections::{BTreeMap, BTreeSet};

use super::json_profile::bad;
use super::records as r;
use super::*;

#[path = "import_v2.rs"]
mod v2;

impl ResolvedGraph {
    pub fn from_json(text: &str) -> Result<Self, Error> {
        let records = read_records(text)?;
        if records.version != 2 {
            return Err(bad(format!(
                "unsupported graph version {}; expected 2",
                records.version
            )));
        }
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
        let mut value_ids = BTreeMap::new();
        let mut runtime_literals = Vec::new();
        let mut runtime_literal_ids = BTreeMap::new();
        for (id, node) in &records.nodes {
            if node.tag == r::NodeTag::Value {
                let value = node
                    .value
                    .as_ref()
                    .ok_or_else(|| bad("missing value payload"))?;
                if matches!(
                    value.kind,
                    r::ValueKind::DecimalLiteral | r::ValueKind::NullLiteral
                ) {
                    let literal = v2::runtime_literal(value)?;
                    runtime_literal_ids.insert(id.as_str(), runtime_literals.len());
                    runtime_literals.push(literal);
                } else {
                    value_ids.insert(id.as_str(), value_ids.len());
                }
            }
        }
        validate_sequence_graph(&records)?;
        let values = v2::constant_values(&records, &value_ids)?;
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
        let expression_ids: BTreeMap<_, _> = records
            .nodes
            .iter()
            .filter(|(_, node)| node.tag == r::NodeTag::Expression)
            .enumerate()
            .map(|(index, (id, _))| (id.as_str(), index))
            .collect();
        let syntax_ids: BTreeMap<_, _> = records
            .nodes
            .iter()
            .filter(|(_, node)| node.tag == r::NodeTag::Syntax)
            .enumerate()
            .map(|(index, (id, _))| (id.as_str(), index))
            .collect();
        let mut syntax = Vec::new();
        let mut expressions = Vec::new();
        for record in records.nodes.values() {
            if let Some(value) = &record.syntax {
                let children = sequence(&records, &value.children)?
                    .iter()
                    .map(|child| lookup(&syntax_ids, child))
                    .collect::<Result<Vec<_>, _>>()?;
                if (value.form == r::SyntaxForm::Token) != value.text.is_some()
                    || (value.text.is_some() && !children.is_empty())
                    || value.kind.is_empty()
                {
                    return Err(bad("invalid syntax form"));
                }
                syntax.push(SyntaxNode {
                    identity: None,
                    kind: value.kind.clone(),
                    text: value.text.clone(),
                    children,
                    origin: value
                        .origin
                        .as_ref()
                        .map(|origin| import_origin(origin, &sources))
                        .transpose()?,
                });
            }
            if let Some(value) = &record.expression {
                let children = sequence(&records, &value.children)?
                    .iter()
                    .map(|child| lookup(&expression_ids, child))
                    .collect::<Result<Vec<_>, _>>()?;
                let details = match value.view {
                    r::ExpressionView::Structural => ExpressionDetails::Structural,
                    r::ExpressionView::Name => ExpressionDetails::Name(lookup(
                        &identities,
                        &value
                            .name_details
                            .as_ref()
                            .ok_or_else(|| bad("missing name details"))?
                            .referenced_declaration,
                    )?),
                    r::ExpressionView::Literal => {
                        let reference = &value
                            .literal
                            .as_ref()
                            .ok_or_else(|| bad("missing literal details"))?
                            .value;
                        if let Some(&index) = runtime_literal_ids.get(reference.node_id.as_str()) {
                            ExpressionDetails::RuntimeLiteral(index)
                        } else {
                            ExpressionDetails::Literal(lookup(&value_ids, reference)?)
                        }
                    }
                    r::ExpressionView::Call => {
                        let details = value
                            .call
                            .as_ref()
                            .ok_or_else(|| bad("missing call details"))?;
                        let arguments = sequence(&records, &details.arguments)?
                            .iter()
                            .map(|item| {
                                let arg = records
                                    .nodes
                                    .get(&item.node_id)
                                    .filter(|node| node.tag == r::NodeTag::CallArgument)
                                    .and_then(|node| node.call_argument.as_ref())
                                    .ok_or_else(|| bad("expected call argument"))?;
                                if arg.label.as_ref().is_some_and(String::is_empty) {
                                    return Err(bad("empty call argument label"));
                                }
                                Ok((arg.label.clone(), lookup(&expression_ids, &arg.expression)?))
                            })
                            .collect::<Result<Vec<_>, Error>>()?;
                        ExpressionDetails::Call {
                            callee: lookup(&identities, &details.callee)?,
                            arguments,
                        }
                    }
                    r::ExpressionView::ConceptApplication => {
                        let details = value
                            .concept_application
                            .as_ref()
                            .ok_or_else(|| bad("missing concept application details"))?;
                        ExpressionDetails::ConceptApplication {
                            concept: lookup(&identities, &details.concept)?,
                            arguments: sequence(&records, &details.arguments)?
                                .iter()
                                .map(|argument| lookup(&identities, argument))
                                .collect::<Result<Vec<_>, _>>()?,
                        }
                    }
                    r::ExpressionView::ValidationInput => {
                        let details = value
                            .validation_input
                            .as_ref()
                            .ok_or_else(|| bad("missing validation input details"))?;
                        ExpressionDetails::ValidationInput(lookup(
                            &identities,
                            &details.validation_owner,
                        )?)
                    }
                };
                let syntax_index = lookup(&syntax_ids, &value.syntax)?;
                expressions.push(ExpressionNode {
                    identity_owner: None,
                    syntax: syntax_index,
                    children,
                    result_type: value
                        .result_type
                        .as_ref()
                        .map(|ty| lookup(&identities, ty))
                        .transpose()?,
                    details,
                });
            }
            if let Some(arg) = &record.call_argument {
                lookup(&expression_ids, &arg.expression)?;
            }
        }
        validate_syntax_graph(&syntax)?;
        for expression in &expressions {
            let expected: Vec<_> = syntax[expression.syntax]
                .children
                .iter()
                .copied()
                .filter(|&child| syntax[child].text.is_none())
                .collect();
            let actual: Vec<_> = expression
                .children
                .iter()
                .map(|&child| expressions[child].syntax)
                .collect();
            if actual != expected {
                return Err(bad("expression children disagree with authored syntax"));
            }
        }
        for (record, expression) in records
            .nodes
            .values()
            .filter_map(|node| node.expression.as_ref())
            .zip(&expressions)
        {
            if record.syntax_kind != syntax[expression.syntax].kind {
                return Err(bad("expression syntax kind disagrees with syntax"));
            }
        }
        let requirement_ids: BTreeMap<_, _> = records
            .nodes
            .iter()
            .filter(|(_, node)| node.tag == r::NodeTag::Requirement)
            .enumerate()
            .map(|(index, (id, _))| (id.as_str(), index))
            .collect();
        let requirements = records
            .nodes
            .values()
            .filter(|node| node.tag == r::NodeTag::Requirement)
            .map(|node| {
                let requirement = node
                    .requirement
                    .as_ref()
                    .ok_or_else(|| bad("missing requirement payload"))?;
                Ok(RequirementNode {
                    role: match requirement.role {
                        r::RequirementRole::Family => "family",
                        r::RequirementRole::Local => "local",
                    },
                    expression: lookup(&expression_ids, &requirement.expression)?,
                    origin: requirement
                        .origin
                        .as_ref()
                        .map(|origin| import_origin(origin, &sources))
                        .transpose()?,
                })
            })
            .collect::<Result<Vec<_>, Error>>()?;
        let mut declaration_requirements = BTreeMap::new();
        let mut declaration_target_scopes = BTreeMap::new();
        let mut field_expressions = BTreeMap::new();
        let mut nodes = Vec::with_capacity(identities.len());
        for node in records.nodes.values() {
            if node.tag == r::NodeTag::Sequence {
                sequence_record(node)?;
                continue;
            }
            if node.tag == r::NodeTag::TargetAttachment {
                continue;
            }
            if matches!(
                node.tag,
                r::NodeTag::Value
                    | r::NodeTag::Requirement
                    | r::NodeTag::Binding
                    | r::NodeTag::Expression
                    | r::NodeTag::Syntax
                    | r::NodeTag::CallArgument
                    | r::NodeTag::ComponentView
                    | r::NodeTag::ComponentEdge
                    | r::NodeTag::Lookup
            ) {
                continue;
            }
            let declaration = node
                .declaration
                .as_ref()
                .ok_or_else(|| bad("missing declaration"))?;
            let required = sequence(&records, &declaration.template_requirements)?
                .iter()
                .map(|requirement| lookup(&requirement_ids, requirement))
                .collect::<Result<Vec<_>, _>>()?;
            if !required.is_empty() {
                declaration_requirements.insert(nodes.len(), required);
            }
            let scopes = sequence(&records, &declaration.target_scopes)?
                .iter()
                .map(|scope| v2::attachment(&records, scope, &identities, &sources))
                .collect::<Result<Vec<_>, _>>()?;
            if !scopes.is_empty() {
                declaration_target_scopes.insert(nodes.len(), scopes);
            }
            let kind =
                Kind::parse(&declaration.kind).ok_or_else(|| bad("unknown declaration kind"))?;
            if declaration.name.is_empty()
                || declaration.path.last() != Some(&declaration.name)
                || (declaration.path.iter().any(String::is_empty))
            {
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
                r::DeclarationView::Declaration
                    if kind == Kind::Value && declaration.constant_value.is_some() =>
                {
                    if declaration.alias_target.is_some() {
                        return Err(bad("scalar facade must not carry an alias target"));
                    }
                    View::Constant {
                        value: lookup(&value_ids, declaration.constant_value.as_ref().unwrap())?,
                    }
                }
                r::DeclarationView::Callable if super::build::expressions::callable_kind(kind) => {
                    let details = declaration
                        .callable
                        .as_ref()
                        .ok_or_else(|| bad("missing callable details"))?;
                    let parameters = sequence(&records, &details.parameters)?
                        .iter()
                        .map(|item| lookup(&identities, item))
                        .collect::<Result<Vec<_>, _>>()?;
                    let body = details
                        .body
                        .as_ref()
                        .map(|body| lookup(&expression_ids, body))
                        .transpose()?;
                    let implementation_kind = match details.implementation_kind {
                        r::ImplementationKind::Garns => "garns",
                        r::ImplementationKind::Builtin => "builtin",
                        r::ImplementationKind::External => "external",
                    };
                    View::Callable {
                        parameters,
                        body,
                        implementation_kind,
                    }
                }
                r::DeclarationView::Relation if matches!(kind, Kind::Source | Kind::View) => {
                    let details = declaration
                        .relation
                        .as_ref()
                        .ok_or_else(|| bad("missing relation details"))?;
                    View::Relation {
                        declared_row: lookup(&identities, &details.declared_row)?,
                        key_paths: details
                            .key_paths
                            .iter()
                            .map(|path| path.components.clone())
                            .collect(),
                        query: details
                            .query
                            .as_ref()
                            .map(|query| lookup(&expression_ids, query))
                            .transpose()?,
                        forwarded_fields: sequence(&records, &details.forwarded_fields)?
                            .iter()
                            .map(|field| lookup(&identities, field))
                            .collect::<Result<Vec<_>, _>>()?,
                    }
                }
                r::DeclarationView::Resource if kind == Kind::Target => {
                    let details = declaration
                        .resource
                        .as_ref()
                        .ok_or_else(|| bad("missing resource details"))?;
                    {
                        let row_type = details
                            .row_type
                            .as_ref()
                            .map(|row| lookup(&identities, row))
                            .transpose()?;
                        let fields = sequence(&records, &details.fields)?
                            .iter()
                            .map(|field| lookup(&identities, field))
                            .collect::<Result<Vec<_>, _>>()?;
                        let constraints = sequence(&records, &details.constraints)?
                            .iter()
                            .map(|syntax| lookup(&syntax_ids, syntax))
                            .collect::<Result<Vec<_>, _>>()?;
                        let target_name = details
                            .target_name
                            .as_ref()
                            .map(|attachment| {
                                v2::attachment(&records, attachment, &identities, &sources)
                            })
                            .transpose()?;
                        if target_name
                            .as_ref()
                            .is_some_and(|attachment| attachment.owner_path != declaration.path)
                        {
                            return Err(bad(
                                "target-name attachment owner path disagrees with its resource",
                            ));
                        }
                        View::CheckedResource {
                            row_type,
                            fields,
                            constraints,
                            target_name,
                            identity_paths: details.identity_paths.as_ref().map(|paths| {
                                paths.iter().map(|path| path.components.clone()).collect()
                            }),
                        }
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
                    {
                        let fields = sequence(&records, &details.fields)?
                            .iter()
                            .map(|field| lookup(&identities, field))
                            .collect::<Result<Vec<_>, _>>()?;
                        let requires = sequence(&records, &details.requires)?
                            .iter()
                            .map(|expression| lookup(&expression_ids, expression))
                            .collect::<Result<Vec<_>, _>>()?;
                        if let Some(base) = &details.base_type {
                            View::CheckedType {
                                fields,
                                base_type: lookup(&identities, base)?,
                                requires,
                            }
                        } else {
                            if !requires.is_empty()
                                || !matches!(
                                    kind,
                                    Kind::Record
                                        | Kind::ProjectionRow
                                        | Kind::BuiltinType
                                        | Kind::Primitive
                                        | Kind::ValueType
                                        | Kind::Trait
                                        | Kind::Context
                                        | Kind::Signature
                                        | Kind::Enum
                                )
                                || (kind == Kind::BuiltinType && !fields.is_empty())
                            {
                                return Err(bad(
                                    "type view needs its checked carrier or supported nominal category",
                                ));
                            }
                            View::Type { fields }
                        }
                    }
                }
                r::DeclarationView::Concept if kind == Kind::Concept => {
                    let details = declaration
                        .concept
                        .as_ref()
                        .ok_or_else(|| bad("missing concept details"))?;
                    if declaration.alias_target.is_some() {
                        return Err(bad("concept must not carry an alias target"));
                    }
                    let constant_value = declaration
                        .constant_value
                        .as_ref()
                        .map(|value| lookup(&value_ids, value))
                        .transpose()?;
                    if constant_value
                        .is_some_and(|value| !matches!(values[value], Constant::Boolean(_)))
                    {
                        return Err(bad("concept constant value must be a Boolean constant"));
                    }
                    View::Concept {
                        condition: lookup(&expression_ids, &details.condition)?,
                        constant_value,
                    }
                }
                r::DeclarationView::Field => {
                    if kind != Kind::Field && declaration.kind != "local" {
                        return Err(bad("field view has the wrong declaration kind"));
                    }
                    let field = declaration
                        .field
                        .as_ref()
                        .ok_or_else(|| bad("missing field details"))?;
                    let roots = |reference: Option<&r::NodeRef>| -> Result<Vec<usize>, Error> {
                        match reference {
                            Some(reference) => sequence(&records, reference)?
                                .iter()
                                .map(|root| lookup(&expression_ids, root))
                                .collect(),
                            None => Ok(Vec::new()),
                        }
                    };
                    let defaults = roots(field.default_expressions.as_ref())?;
                    let policies = roots(field.policy_expressions.as_ref())?;
                    if declaration.kind == "local" && (defaults.len() > 1 || !policies.is_empty()) {
                        return Err(bad(
                            "runtime parameter admits at most one default and no policies",
                        ));
                    }
                    if !defaults.is_empty() || !policies.is_empty() {
                        field_expressions
                            .insert(nodes.len(), FieldExpressions { defaults, policies });
                    }
                    View::Field {
                        declared_type: lookup(&identities, &field.declared_type)?,
                    }
                }
                r::DeclarationView::Declaration
                    if matches!(kind, Kind::NameAlias | Kind::Instance)
                        || (matches!(kind, Kind::Shared | Kind::ContextAlias)) =>
                {
                    if matches!(kind, Kind::Instance | Kind::NameAlias)
                        && declaration.alias_target.is_none()
                    {
                        v2::pending_declaration(&records, declaration, &arguments, &bindings)?;
                        View::Base
                    } else {
                        let target = declaration
                            .alias_target
                            .as_ref()
                            .ok_or_else(|| bad("alias declaration needs a target"))?;
                        if let Some(&value) = value_ids.get(target.node_id.as_str()) {
                            if kind == Kind::Instance {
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
                                return Err(bad(
                                    "nonconstant alias must not claim a constant value",
                                ));
                            }
                            View::Alias {
                                target: lookup(&identities, target)?,
                            }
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
                            | Kind::Parameter
                    ) =>
                {
                    View::Base
                }
                r::DeclarationView::Declaration => View::Base,
                _ => return Err(bad("declaration view not yet imported")),
            };
            if declaration.kind == "local" && !matches!(view, View::Field { .. }) {
                return Err(bad("runtime local must expose its declared type"));
            }
            if !(matches!(kind, Kind::NameAlias | Kind::Instance)
                || (matches!(kind, Kind::Shared | Kind::ContextAlias)))
                && !(matches!(view, View::Constant { .. } | View::Concept { .. }))
                && (declaration.alias_target.is_some() || declaration.constant_value.is_some())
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
            if kind == Kind::Null {
                if declaration.view != r::DeclarationView::Declaration
                    || declaration.name != "null"
                    || declaration.path != ["null"]
                    || origin.is_some()
                    || declaration.owner.is_some()
                    || declaration.component_view.is_some()
                    || declaration.alias_target.is_some()
                    || declaration.constant_value.is_some()
                    || !arguments.is_empty()
                    || !bindings.is_empty()
                {
                    return Err(bad(
                        "runtime null type needs its exact synthetic descriptor",
                    ));
                }
            }
            let additional_intrinsic =
                v2::additional_intrinsic(declaration, kind, &arguments, &bindings)?;
            let intrinsic_formal =
                v2::intrinsic_formal(&records, declaration, kind, &arguments, &bindings)?;
            let originless = matches!(kind, Kind::BuiltinType | Kind::BuiltinFunction | Kind::Null)
                || additional_intrinsic
                || intrinsic_formal
                || (matches!(view, View::Constant { .. }) && origin.is_none());
            if originless != origin.is_none() {
                return Err(bad(
                    "authored declarations need origins; builtin origins must be absent",
                ));
            }
            nodes.push(Node {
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
        let metadata = {
            let metadata = v2::link(&records, &identities, &value_ids, &pack_ids, &sources)?;
            v2::validate_constant_descriptors(&records)?;
            v2::validate_aliases(&nodes)?;
            metadata.validate(&nodes)?;
            metadata.validate_expression_locals(&nodes, &expressions)?;
            metadata
        };
        // Validate linked categories only after every identity exists. This
        // avoids recursive graph reconstruction and preserves shared links.
        for (index, node) in nodes.iter().enumerate() {
            for &(formal, _) in &node.context.bindings {
                if nodes[formal].kind != Kind::Parameter
                    || !matches!(nodes[formal].view, View::Base)
                {
                    return Err(bad("binding formal must be a parameter declaration"));
                }
            }
            match &node.view {
                View::Resource {
                    row_type,
                    identity_paths,
                } => {
                    if let Some(row) = row_type {
                        if !matches!(nodes[*row].kind, Kind::Record | Kind::BuiltinType)
                            || !matches!(nodes[*row].view, View::Type { .. })
                        {
                            return Err(bad("invalid resource row category or type details"));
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
                View::CheckedResource {
                    row_type,
                    fields,
                    identity_paths,
                    ..
                } => {
                    if let Some(row) = row_type {
                        if !matches!(
                            nodes[*row].view,
                            View::Type { .. } | View::CheckedType { .. }
                        ) {
                            return Err(bad("resource row must reference a published type view"));
                        }
                    }
                    let mut seen = BTreeSet::new();
                    for &field in fields {
                        if nodes[field].kind != Kind::Field
                            || !matches!(nodes[field].view, View::Field { .. })
                            || !seen.insert(field)
                        {
                            return Err(bad(
                                "resource fields must be unique published field declarations",
                            ));
                        }
                    }
                    if let Some(paths) = identity_paths {
                        for path in paths {
                            if field_path(&nodes, index, path).is_none() {
                                return Err(bad(
                                    "resource identity path does not select a published field",
                                ));
                            }
                        }
                    }
                }
                View::Concept { .. } | View::Relation { .. } => {}
                View::World { .. } => {}
                View::Callable {
                    parameters,
                    body,
                    implementation_kind,
                } => {
                    if (*implementation_kind == "garns") != body.is_some() {
                        return Err(bad("callable body disagrees with implementation kind"));
                    }
                    let mut seen = BTreeSet::new();
                    for &parameter in parameters {
                        let parameter = &nodes[parameter];
                        if !matches!(parameter.kind, Kind::Local | Kind::Parameter)
                            || !matches!(parameter.view, View::Field { .. })
                            || !seen.insert(&parameter.name)
                        {
                            return Err(bad("invalid runtime parameter ownership"));
                        }
                    }
                }
                View::Base => {}
                View::ValueAlias { .. } | View::Constant { .. } => {}
                View::Alias { target } => {
                    if *target == index {
                        return Err(bad("invalid completed alias target category"));
                    }
                }
                View::Field { declared_type } => {
                    if !matches!(
                        nodes[*declared_type].view,
                        View::Type { .. } | View::CheckedType { .. }
                    ) && nodes[*declared_type].kind != Kind::Null
                    {
                        return Err(bad(
                            "field type must reference a published type declaration",
                        ));
                    }
                }
                View::Type { fields } | View::CheckedType { fields, .. } => {
                    let mut names = BTreeSet::new();
                    for &field in fields {
                        let field = &nodes[field];
                        if field.kind != Kind::Field || !names.insert(&field.name) {
                            return Err(bad("invalid field identity or ownership"));
                        }
                    }
                }
            }
        }
        for expression in &expressions {
            if matches!(
                syntax[expression.syntax].kind.as_str(),
                "number" | "null" | "string" | "true" | "false"
            ) && !matches!(
                expression.details,
                ExpressionDetails::Literal(_) | ExpressionDetails::RuntimeLiteral(_)
            ) {
                return Err(bad(
                    "authored literal cannot be hidden in a structural expression",
                ));
            }

            if expression.result_type.is_some_and(|ty| {
                !matches!(nodes[ty].view, View::Type { .. } | View::CheckedType { .. })
                    && !(nodes[ty].kind == Kind::Null
                        || v2::reference_result(
                            expression,
                            &syntax[expression.syntax],
                            &nodes,
                            &metadata,
                        ))
            }) {
                return Err(bad("expression result type must be a type"));
            }
            match &expression.details {
                ExpressionDetails::ConceptApplication { concept, arguments } => {
                    if !matches!(nodes[*concept].view, View::Concept { .. })
                        || nodes[*concept].kind != Kind::Concept
                        || !matches!(
                            syntax[expression.syntax].kind.as_str(),
                            "path" | "postfix" | "identifier" | "type_ref" | "callable_path"
                        )
                        || expression.result_type.is_none_or(|result| {
                            nodes[result].kind != Kind::BuiltinType
                                || nodes[result].name != "Boolean"
                                || !matches!(nodes[result].view, View::Type { .. })
                        })
                        || nodes[*concept].context.arguments.len() != arguments.len()
                        || nodes[*concept]
                            .context
                            .arguments
                            .iter()
                            .zip(arguments)
                            .any(|(actual, &argument)| *actual != Target::Declaration(argument))
                    {
                        return Err(bad(
                            "concept application disagrees with its checked concept, arguments, syntax or Boolean result",
                        ));
                    }
                }
                ExpressionDetails::ValidationInput(owner) => {
                    if syntax[expression.syntax].kind != "validation_input"
                        || !matches!(nodes[*owner].kind, Kind::Type | Kind::Intent)
                        || !matches!(nodes[*owner].view, View::CheckedType { .. })
                        || expression.result_type.is_none()
                    {
                        return Err(bad(
                            "validation input must preserve its checked type or intent owner",
                        ));
                    }
                }
                ExpressionDetails::RuntimeLiteral(value) => {
                    let syntax_kind = &syntax[expression.syntax].kind;
                    let expected = match &runtime_literals[*value] {
                        RuntimeLiteral::Decimal { .. } if syntax_kind == "number" => "Integer",
                        RuntimeLiteral::Null if syntax_kind == "null" => "null",
                        _ => return Err(bad("runtime literal category disagrees with its syntax")),
                    };
                    if let Some(ty) = expression.result_type {
                        let correct = if expected == "null" {
                            nodes[ty].kind == Kind::Null
                        } else {
                            nodes[ty].kind == Kind::BuiltinType
                                && nodes[ty].name == expected
                                && matches!(nodes[ty].view, View::Type { .. })
                        };
                        if !correct {
                            return Err(bad(
                                "runtime literal result type has the wrong semantic category",
                            ));
                        }
                    }
                }
                ExpressionDetails::Literal(value) => {
                    let expected =
                        match (&values[*value], syntax[expression.syntax].kind.as_str()) {
                            (Constant::Boolean(true), "true")
                            | (Constant::Boolean(false), "false") => "Boolean",
                            (Constant::Text(_), "string") => "Text",
                            _ => {
                                return Err(bad(
                                    "v2 numeric/null literal needs its runtime payload category",
                                ));
                            }
                        };
                    if let Some(ty) = expression.result_type {
                        if nodes[ty].kind != Kind::BuiltinType
                            || nodes[ty].name != expected
                            || !matches!(nodes[ty].view, View::Type { .. })
                        {
                            return Err(bad("literal result type has the wrong semantic category"));
                        }
                    }
                }
                ExpressionDetails::Call { callee, .. }
                    if !matches!(nodes[*callee].view, View::Callable { .. }) =>
                {
                    return Err(bad("expression callee must be callable"));
                }
                _ => {}
            }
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
                if nodes[formal].kind != Kind::Parameter
                    || !matches!(nodes[formal].view, View::Base)
                {
                    return Err(bad("binding formal must be a parameter declaration"));
                }
                import_target(&binding.actual, &identities, &value_ids, &pack_ids)?;
            }
        }
        {
            v2::validate_attachments(&records, &identities, &nodes, &sources)?;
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
                    let supported = (nodes[id].kind == Kind::Record
                        && matches!(nodes[id].view, View::Type { .. } | View::CheckedType { .. }))
                        || (nodes[id].kind == Kind::NameAlias
                            && matches!(
                                nodes[id].view,
                                View::Alias { .. } | View::ValueAlias { .. }
                            ))
                        || (nodes[id].kind == Kind::Module
                            && matches!(nodes[id].view, View::Base)
                            && nodes[id].context.arguments.is_empty()
                            && nodes[id].context.bindings.is_empty());
                    // World selectors identify the actual creation, whereas the
                    // public declaration path names its selected authored body.
                    // The explicit primary metadata proves the created world.
                    let world = root.role == r::RootRole::World
                        && nodes[id].kind == Kind::World
                        && matches!(nodes[id].view, View::World { .. })
                        && !root.selector.is_empty()
                        && root.selector.iter().all(|part| !part.is_empty())
                        && metadata.worlds.get(&id).is_some_and(|world| {
                            metadata.views.get(world.primary_view).is_some_and(|view| {
                                view.role == "created_primary"
                                    && view.facade == id
                                    && view.component == Some(id)
                            })
                        });
                    let library = root.role == r::RootRole::Library
                        && supported
                        && root.selector == nodes[id].path;
                    if !world && !library {
                        let primary = metadata
                            .worlds
                            .get(&id)
                            .and_then(|world| metadata.views.get(world.primary_view))
                            .map(|view| (view.role, view.facade, view.component));
                        return Err(bad(format!("root boundary mismatch: role={:?} selector={:?} declaration={} path={:?} world_facet={} primary={primary:?}",
                            root.role, root.selector, nodes[id].kind.as_str(), nodes[id].path,
                            matches!(nodes[id].view, View::World { .. }))));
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
            published_nodes: (nodes.len()
                + values.len()
                + packs.len()
                + expressions.len()
                + syntax.len()
                + runtime_literals.len()
                + metadata.views.len()
                + metadata.edges.len()
                + metadata.lookups.len()) as u64,
            retained_transport_bytes: canonical.len() as u64,
            ..Work::default()
        };
        let data = Data {
            identity: Arc::new(()),
            nodes,
            constant_identities: canonical_value_identities(&values),
            values,
            runtime_literals,
            field_expressions,
            requirements,
            declaration_requirements,
            declaration_target_scopes,
            packs,
            expressions,
            syntax,
            roots,
            diagnostics,
            work,
            audit: RouteAudit::default(),
            imported_text: Some(canonical),
            metadata,
        };
        {
            super::references::validate(&data)?;
            data.metadata.validate_field_expressions(
                &data.nodes,
                &data.expressions,
                data.field_expressions
                    .iter()
                    .map(|(&field, facets)| (field, facets)),
            )?;
            for node in 0..data.nodes.len() {
                super::type_views::validate_facet(&data, node)?;
            }
        }
        Ok(Self {
            data: Arc::new(data),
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
    Ok(Origin {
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
        // External IDs are opaque. Check their lexical form without trusting
        // a payload hash or invoking a resolver.
        && matches!(parts[1].len(), 16 | 64)
        && parts[1]
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        && (parts.len() == 2
            || (!parts[2].starts_with('0')
                && !parts[2].is_empty()
                && parts[2].bytes().all(|b| b.is_ascii_digit())))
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
        r::ValueKind::ListValue => Err(bad("list values require dependency linking")),
        r::ValueKind::DecimalLiteral | r::ValueKind::NullLiteral => {
            Err(bad("runtime literal is not an evaluated constant"))
        }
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
    } else if values.contains_key(id) {
        Err(bad("scalar actual must reference its value declaration"))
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

fn validate_syntax_graph(nodes: &[SyntaxNode]) -> Result<(), Error> {
    let mut heights = BTreeMap::new();
    let mut active = BTreeSet::new();
    for root in 0..nodes.len() {
        let mut pending = vec![(root, false)];
        while let Some((node, finish)) = pending.pop() {
            if heights.contains_key(&node) {
                continue;
            }
            if finish {
                active.remove(&node);
                let height = nodes[node]
                    .children
                    .iter()
                    .map(|child| heights[child])
                    .max()
                    .unwrap_or(0)
                    + 1;
                if height > garns_syntax::MAX_CST_DEPTH {
                    return Err(bad("syntax exceeds supported depth"));
                }
                heights.insert(node, height);
                continue;
            }
            if !active.insert(node) {
                return Err(bad("cyclic syntax graph"));
            }
            pending.push((node, true));
            pending.extend(
                nodes[node]
                    .children
                    .iter()
                    .rev()
                    .map(|&child| (child, false)),
            );
        }
    }
    Ok(())
}
