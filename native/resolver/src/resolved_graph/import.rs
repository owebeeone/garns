//! Allocate identities, validate/link references, then publish immutable data.
//! No parser, resolver or scheduler is invoked on the import path.

use std::collections::{BTreeMap, BTreeSet};

use super::json_profile::bad;
use super::records as r;
use super::*;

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
        for (id, node) in &records.nodes {
            if node.tag == r::NodeTag::Value {
                let value = scalar_value(
                    node.value
                        .as_ref()
                        .ok_or_else(|| bad("missing value payload"))?,
                )?;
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
        let mut syntax_ids = BTreeSet::new();
        let mut nodes = Vec::with_capacity(identities.len());
        for node in records.nodes.values() {
            if node.tag == r::NodeTag::Sequence {
                sequence_record(node)?;
                continue;
            }
            if matches!(
                node.tag,
                r::NodeTag::Value | r::NodeTag::Binding | r::NodeTag::Syntax
            ) {
                continue;
            }
            let declaration = node
                .declaration
                .as_ref()
                .ok_or_else(|| bad("missing declaration"))?;
            for reference in [
                &declaration.template_requirements,
                &declaration.target_scopes,
            ] {
                if !sequence(&records, reference)?.is_empty() {
                    return Err(bad("requirements and targets are not yet imported"));
                }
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
                    if details.target_name.is_some() {
                        return Err(bad("resource attachments are not yet imported"));
                    }
                    let mut constraints = vec![];
                    let mut previous_end = None;
                    for clause in sequence(&records, &details.constraints)? {
                        let owner = declaration
                            .origin
                            .as_ref()
                            .ok_or_else(|| bad("missing resource origin"))?;
                        let owner = import_origin(owner, &sources)?;
                        let syntax =
                            import_syntax(&records, clause, &sources, &mut syntax_ids, &owner, 0)?;
                        if !constraint_shape(&syntax) {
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
                    if details.base_type.is_some()
                        || !sequence(&records, &details.requires)?.is_empty()
                    {
                        return Err(bad("base types and type requirements are not yet imported"));
                    }
                    let fields = sequence(&records, &details.fields)?
                        .iter()
                        .map(|field| lookup(&identities, field))
                        .collect::<Result<Vec<_>, _>>()?;
                    if !matches!(kind, Kind::Record | Kind::BuiltinType)
                        || (kind == Kind::BuiltinType && !fields.is_empty())
                    {
                        return Err(bad("unsupported type declaration"));
                    }
                    View::Type { fields }
                }
                r::DeclarationView::Field => {
                    if kind != Kind::Field {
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
                    if matches!(kind, Kind::NameAlias | Kind::Instance) =>
                {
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
                            | Kind::Parameter
                    ) =>
                {
                    View::Base
                }
                _ => return Err(bad("declaration view not yet imported")),
            };
            if !matches!(kind, Kind::NameAlias | Kind::Instance)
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
            if (kind == Kind::BuiltinType) != origin.is_none() {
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
        // This slice publishes owned closures, not shared/external records.
        // Retain world identity independently of logical paths or bindings:
        // different source files may use identical creation names and actuals.
        let mut world_owners = vec![None; nodes.len()];
        for (world, node) in nodes.iter().enumerate() {
            if let View::World { declarations } = &node.view {
                for &member in declarations {
                    if world_owners[member].is_some_and(|owner| owner != world) {
                        return Err(bad(
                            "owned declaration belongs to multiple world inventories",
                        ));
                    }
                    world_owners[member] = Some(world);
                }
            }
        }
        // Validate linked categories only after every identity exists. This
        // avoids recursive graph reconstruction and preserves shared links.
        for (index, node) in nodes.iter().enumerate() {
            for &(formal, _) in &node.context.bindings {
                if nodes[formal].kind != Kind::Parameter {
                    return Err(bad("binding formal must be a parameter declaration"));
                }
            }
            match &node.view {
                View::Resource {
                    row_type,
                    identity_paths,
                    ..
                } => {
                    if let Some(row) = row_type {
                        if !matches!(nodes[*row].kind, Kind::Record | Kind::BuiltinType)
                            || !matches!(nodes[*row].view, View::Type { .. })
                        {
                            return Err(bad("invalid resource row category or type details"));
                        }
                        if nodes[*row].kind == Kind::Record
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
                    let prefix = &node.path[..node.path.len().saturating_sub(1)];
                    let mut members = BTreeSet::new();
                    let mut paths = BTreeSet::new();
                    let mut fields = BTreeSet::new();
                    for &member in declarations {
                        let declaration = &nodes[member];
                        if !members.insert(member)
                            || !paths.insert(&declaration.path)
                            || !matches!(
                                declaration.kind,
                                Kind::Record | Kind::Field | Kind::Instance | Kind::Target
                            )
                            || declaration.path.len() <= prefix.len()
                            || !declaration.path.starts_with(prefix)
                        {
                            return Err(bad("invalid world declaration inventory"));
                        }
                        if let View::Type { fields: owned } = &declaration.view {
                            fields.extend(owned.iter().copied());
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
                    let supported = if node.kind == Kind::Instance {
                        nodes[*target].kind == Kind::Module
                            && matches!(nodes[*target].view, View::Base)
                            && nodes[*target].path.len() == node.path.len() + 1
                            && nodes[*target].path.starts_with(&node.path)
                    } else {
                        matches!(nodes[*target].kind, Kind::BuiltinType | Kind::Module)
                    };
                    if !supported {
                        return Err(bad("invalid completed alias target category"));
                    }
                }
                View::Field { declared_type } => {
                    if !matches!(nodes[*declared_type].kind, Kind::BuiltinType | Kind::Record)
                        || !matches!(nodes[*declared_type].view, View::Type { .. })
                    {
                        return Err(bad(
                            "field type must reference a published type declaration",
                        ));
                    }
                }
                View::Type { fields } => {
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
                            if nodes[declared_type].kind == Kind::Record
                                && !same_owned_component(
                                    &nodes,
                                    &world_owners,
                                    index,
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
fn constraint_shape(clause: &Syntax) -> bool {
    fn token(n: &Syntax, kind: &str, text: &str) -> bool {
        n.kind == kind && n.text.as_deref() == Some(text)
    }
    fn name(n: &Syntax) -> bool {
        n.kind == "name"
            && matches!(&n.children[..], [leaf] if leaf.text.is_some()
            && (matches!(leaf.kind.as_str(), "NAME" | "FIELD_NAME") || token(leaf, "KW_VALUE", "value")))
    }
    fn path(n: &Syntax) -> bool {
        n.kind == "path"
            && n.children.first().is_some_and(name)
            && n.children[1..].iter().all(|part| {
                part.kind == "postfix_part" && matches!(&part.children[..], [dot, field] if token(dot, "DOT", ".") && name(field))
            })
    }
    fn predicate(n: &Syntax) -> bool {
        n.kind == "boolean_sequence" && n.children.len() % 2 == 1
            && n.children.iter().enumerate().all(|(i, part)| {
                if i % 2 == 1 {
                    return part.kind == "boolean_operator" && matches!(&part.children[..], [op] if token(op, "KW_AND", "and") || token(op, "KW_OR", "or"));
                }
                match (part.kind.as_str(), &part.children[..]) {
                    ("true", [v]) => token(v, "KW_TRUE", "true"),
                    ("false", [v]) => token(v, "KW_FALSE", "false"),
                    ("comparison", [a, op, b]) => path(a) && path(b)
                        && (token(op, "__ANON_0", "==") || token(op, "__ANON_1", "!=")),
                    _ => path(part),
                }
            })
    }
    let mut parts = clause.children.as_slice();
    if clause.kind == "rule_decl" {
        if parts.first().is_some_and(|p| token(p, "KW_FINAL", "final")) {
            parts = &parts[1..];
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
        r::ValueKind::ListValue => Err(bad("list values are not yet imported")),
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

// Owned record/resource paths end with their declaration name; the prefix
// identifies their created component only within the same world inventory.
fn same_owned_component(
    nodes: &[Node],
    owners: &[Option<usize>],
    left: usize,
    right: usize,
) -> bool {
    owners[left].is_some()
        && owners[left] == owners[right]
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
