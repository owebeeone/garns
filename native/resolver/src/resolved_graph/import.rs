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
        let mut nodes = Vec::with_capacity(identities.len());
        for node in records.nodes.values() {
            if node.tag == r::NodeTag::Sequence {
                sequence_record(node)?;
                continue;
            }
            if node.tag == r::NodeTag::Value {
                continue;
            }
            let declaration = node
                .declaration
                .as_ref()
                .ok_or_else(|| bad("missing declaration"))?;
            for reference in [
                &declaration.bindings,
                &declaration.arguments,
                &declaration.template_requirements,
                &declaration.target_scopes,
            ] {
                if !sequence(&records, reference)?.is_empty() {
                    return Err(bad(
                        "bindings, arguments, requirements and targets are not yet imported",
                    ));
                }
            }
            let kind =
                Kind::parse(&declaration.kind).ok_or_else(|| bad("unknown declaration kind"))?;
            if declaration.name.is_empty() || declaration.path.last() != Some(&declaration.name) {
                return Err(bad("declaration path must end with its name"));
            }
            let view = match declaration.view {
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
                r::DeclarationView::Declaration if kind == Kind::NameAlias => {
                    let target = declaration
                        .alias_target
                        .as_ref()
                        .ok_or_else(|| bad("alias declaration needs a target"))?;
                    if let Some(&value) = value_ids.get(target.node_id.as_str()) {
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
                _ => return Err(bad("declaration view not yet imported")),
            };
            if kind != Kind::NameAlias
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
            });
        }
        // Validate linked categories only after every identity exists. This
        // avoids recursive graph reconstruction and preserves shared links.
        for node in &nodes {
            match &node.view {
                View::ValueAlias { .. } => {}
                View::Alias { target } => {
                    if nodes[*target].kind != Kind::BuiltinType {
                        return Err(bad("this slice requires a scalar builtin alias target"));
                    }
                }
                View::Field { declared_type } => {
                    if nodes[*declared_type].kind != Kind::BuiltinType {
                        return Err(bad("this slice requires a scalar builtin field type"));
                    }
                }
                View::Type { fields } => {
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
                    }
                }
            }
        }
        // Even unused sequence entries must not contain dangling references.
        for node in records.nodes.values() {
            if node.tag == r::NodeTag::Sequence {
                for item in sequence_record(node)? {
                    lookup(&identities, item)?;
                }
            }
        }
        if records.roots.is_empty() {
            return Err(bad("at least one graph root is required"));
        }
        let mut roots = Vec::with_capacity(records.roots.len());
        for root in &records.roots {
            let id = lookup(
                &identities,
                root.node.as_ref().ok_or_else(|| bad("missing root node"))?,
            )?;
            if !matches!(nodes[id].kind, Kind::Record | Kind::NameAlias)
                || root.selector != nodes[id].path
            {
                return Err(bad("root must select its authored declaration path"));
            }
            roots.push(Root {
                request: RootRequest {
                    file: nodes[id].origin.as_ref().unwrap().file.clone(),
                    selector: root.selector.clone(),
                },
                declaration: id,
            });
        }
        let work = Work {
            published_nodes: (nodes.len() + values.len()) as u64,
            retained_transport_bytes: canonical.len() as u64,
            ..Work::default()
        };
        Ok(Self {
            data: Arc::new(Data {
                identity: Arc::new(()),
                nodes,
                values,
                roots,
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
