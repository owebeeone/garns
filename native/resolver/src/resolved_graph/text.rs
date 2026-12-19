//! Supported transport slice: plain records, scalar types and scalar aliases.
//! Generated Taut records are the only transport type definitions.

use std::collections::BTreeMap;

use serde_json::{Value, json};
use xxhash_rust::xxh3::xxh3_64;

use super::generated::api::GraphDocument;
use super::json_profile::{bad, expand, flatten};
use super::*;

/// Typed flat-record reader. Linking and graph validation happen in from_json.
pub fn read_records(text: &str) -> Result<GraphDocument, Error> {
    let records = serde_json::from_value(expand(super::json_read::parse(text)?)?)
        .map_err(|e| bad(e.to_string()))?;
    validate_records(&records)?;
    Ok(records)
}

fn validate_records(records: &GraphDocument) -> Result<(), Error> {
    let report = records.validate();
    if !report.is_valid() || !report.is_complete() {
        return Err(bad(format!("invalid Taut graph records: {report:?}")));
    }
    Ok(())
}

/// Write the agreed graph JSON projection of the generated transport records.
pub fn write_records(records: &GraphDocument) -> Result<String, Error> {
    validate_records(records)?;
    let native = serde_json::to_value(records).map_err(|e| bad(e.to_string()))?;
    let flat = flatten(native)?;
    // Round through the typed reader as well, so omitted/malformed fields are
    // not accepted solely because the native DTO fields happened to serialize.
    let canonical = serde_json::to_string_pretty(&flat).map_err(|e| bad(e.to_string()))? + "\n";
    read_records(&canonical)?;
    Ok(canonical)
}

impl ResolvedGraph {
    pub fn to_json(&self) -> Result<String, Error> {
        if let Some(text) = &self.data.imported_text {
            return Ok(text.clone());
        }
        write_records(&self.to_records()?)
    }

    pub fn to_records(&self) -> Result<GraphDocument, Error> {
        if let Some(text) = &self.data.imported_text {
            return read_records(text);
        }
        let mut ids = Ids::default();
        let mut source_paths = std::collections::BTreeSet::new();
        for node in &self.data.nodes {
            if let Some(origin) = &node.origin {
                source_paths.insert(origin.file.clone());
            }
        }
        for root in &self.data.roots {
            source_paths.insert(root.request.file.clone());
        }
        for diagnostic in &self.data.diagnostics {
            if let Some(origin) = &diagnostic.origin {
                source_paths.insert(origin.file.clone());
            }
            for related in &diagnostic.related {
                if let Some(origin) = &related.origin {
                    source_paths.insert(origin.file.clone());
                }
            }
        }
        let sources = source_paths
            .into_iter()
            .map(|path| {
                let id = ids.assign("s", &json!(["garns.graph.identity", 2, "source", path]))?;
                Ok((path, id))
            })
            .collect::<Result<BTreeMap<_, _>, Error>>()?;
        let mut nodes = BTreeMap::new();
        let empty = ids.assign("n", &json!(["garns.graph.identity", 2, "sequence", []]))?;
        nodes.insert(empty.clone(), json!({"tag":"sequence", "sequence":{"length":"0","representation":"items","items":{"items":[]}}}));
        let reference = |id: &str| json!({"node_id":id});
        let values: Vec<_> = self
            .data
            .values
            .iter()
            .map(|value| {
                let payload = match value {
                    Constant::Integer(value) => {
                        json!({"kind":"integer","integer_value":value.to_string()})
                    }
                    Constant::Boolean(value) => json!({"kind":"boolean","boolean_value":value}),
                    Constant::Text(value) => json!({"kind":"text","text_value":value.as_str()}),
                    Constant::List(_) => return Err(bad("list values are not yet published")),
                };
                let id = ids.assign("n", &json!(["garns.graph.identity", 2, "value", payload]))?;
                nodes.insert(id.clone(), json!({"tag":"value","value":payload}));
                Ok(id)
            })
            .collect::<Result<Vec<_>, Error>>()?;

        let (declarations, packs) = contextual_ids(&self.data, &values, &mut ids)?;
        let target_ref = |target: Target| match target {
            Target::Declaration(index) => reference(&declarations[index]),
            Target::Value(index) => reference(&values[index]),
            Target::Pack(index) => reference(&packs[index]),
        };
        for (index, items) in self.data.packs.iter().enumerate() {
            let items: Vec<_> = items.iter().map(|&target| target_ref(target)).collect();
            nodes.insert(packs[index].clone(), json!({"tag":"sequence","sequence":{"length":items.len().to_string(),"representation":"items","items":{"items":items}}}));
        }
        for (index, node) in self.data.nodes.iter().enumerate() {
            let position = node.origin.as_ref().map(|o| json!({"source_id":sources[&o.file],"line":o.line,"column":o.column,"end_line":o.end_line,"end_column":o.end_column}));
            let mut declaration = json!({"view":"type_view", "kind":node.kind.as_str(), "name":node.name, "path":node.path, "origin":position,
                "bindings":reference(&empty), "arguments":reference(&empty),"template_requirements":reference(&empty),"target_scopes":reference(&empty),"alias_target":null,"constant_value":null});
            if !node.context.arguments.is_empty() {
                let items: Vec<_> = node
                    .context
                    .arguments
                    .iter()
                    .map(|&target| target_ref(target))
                    .collect();
                let sequence = emit_sequence(&mut ids, &mut nodes, items)?;
                declaration["arguments"] = reference(&sequence);
            }
            let context_bindings = &binding_context(&self.data, index).bindings;
            if !context_bindings.is_empty() {
                let mut bindings = Vec::with_capacity(context_bindings.len());
                for &(formal, actual) in context_bindings {
                    let payload = json!({"formal":reference(&declarations[formal]),"actual":target_ref(actual)});
                    let id =
                        ids.assign("n", &json!(["garns.graph.identity", 2, "binding", payload]))?;
                    nodes.insert(id.clone(), json!({"tag":"binding","binding":payload}));
                    bindings.push(reference(&id));
                }
                let sequence = emit_sequence(&mut ids, &mut nodes, bindings)?;
                declaration["bindings"] = reference(&sequence);
            }
            match &node.view {
                View::Resource {
                    row_type,
                    identity_paths,
                    constraints,
                } => {
                    let items = constraints
                        .iter()
                        .map(|c| {
                            emit_syntax(
                                &mut ids,
                                &mut nodes,
                                c,
                                &declarations[index],
                                &sources[&c.origin.file],
                            )
                        })
                        .collect::<Result<Vec<_>, _>>()?;
                    let clauses = emit_sequence(&mut ids, &mut nodes, items)?;
                    let fields = row_type
                        .map(|row| {
                            let View::Type { fields } = &self.data.nodes[row].view else {
                                unreachable!();
                            };
                            fields
                                .iter()
                                .map(|&field| reference(&declarations[field]))
                                .collect::<Vec<_>>()
                        })
                        .unwrap_or_default();
                    let sequence = emit_sequence(&mut ids, &mut nodes, fields)?;
                    declaration["view"] = json!("resource");
                    declaration["resource"] = json!({"row_type":row_type.map(|row| reference(&declarations[row])),
                        "fields":reference(&sequence), "identity_paths":identity_paths.as_ref().map(|paths| paths.iter().map(|path| json!({"components":path})).collect::<Vec<_>>()),
                        "constraints":reference(&clauses), "target_name":null});
                }

                View::World {
                    declarations: members,
                } => {
                    let items = members
                        .iter()
                        .map(|&member| reference(&declarations[member]))
                        .collect();
                    let sequence = emit_sequence(&mut ids, &mut nodes, items)?;
                    declaration["view"] = json!("world");
                    declaration["world"] = json!({"declarations":reference(&sequence)});
                }
                View::Base => {
                    declaration["view"] = json!("declaration");
                }
                View::Type { fields } => {
                    let items: Vec<_> = fields
                        .iter()
                        .map(|&field| reference(&declarations[field]))
                        .collect();
                    let fields_id = if fields.is_empty() {
                        empty.clone()
                    } else {
                        let id = ids
                            .assign("n", &json!(["garns.graph.identity", 2, "sequence", items]))?;
                        nodes.insert(id.clone(), json!({"tag":"sequence","sequence":{"length":fields.len().to_string(),"representation":"items","items":{"items":items}}}));
                        id
                    };
                    declaration["type_details"] = json!({"base_type":null,"requires":reference(&empty),"fields":reference(&fields_id)});
                }
                View::ValueAlias { value } => {
                    declaration["view"] = json!("declaration");
                    declaration["alias_target"] = reference(&values[*value]);
                    declaration["constant_value"] = reference(&values[*value]);
                }
                View::Alias { target } => {
                    declaration["view"] = json!("declaration");
                    declaration["alias_target"] = reference(&declarations[*target]);
                }
                View::Field { declared_type } => {
                    declaration["view"] = json!("field");
                    declaration["field"] =
                        json!({"declared_type":reference(&declarations[*declared_type])});
                }
            }
            nodes.insert(
                declarations[index].clone(),
                json!({"tag":"declaration","declaration":declaration}),
            );
        }
        let position = |origin: &Option<Origin>| {
            origin.as_ref().map(|o| json!({"source_id":sources[&o.file],"line":o.line,"column":o.column,"end_line":o.end_line,"end_column":o.end_column}))
        };
        let mut diagnostics = Vec::new();
        let mut diagnostic_ids = Vec::new();
        for diagnostic in &self.data.diagnostics {
            let related: Vec<_> = diagnostic
                .related
                .iter()
                .map(
                    |related| json!({"message":related.message,"origin":position(&related.origin)}),
                )
                .collect();
            let mut record = json!({"severity":"error","code":diagnostic.code,"message":diagnostic.message,"origin":position(&diagnostic.origin),"related":related,"candidates":[],"provenance":null});
            let id = ids.assign(
                "d",
                &json!(["garns.graph.identity", 2, "diagnostic", record]),
            )?;
            record["diagnostic_id"] = json!(id);
            diagnostic_ids.push(id);
            diagnostics.push(record);
        }
        let roots: Vec<_> = self.data.roots.iter().map(|root| {
            let diagnostic_refs: Vec<_> = root.diagnostics.iter().map(|&index| &diagnostic_ids[index]).collect();
            json!({"role":root.role,"selector":root.request.selector,"state":if root.declaration.is_some() {"complete"} else {"failed"},"source_id":sources[&root.request.file],"node":root.declaration.map(|index| reference(&declarations[index])),"diagnostics":diagnostic_refs,"generic_dependencies":[]})
        }).collect();
        let sources: Vec<_> = sources
            .into_iter()
            .map(|(path, id)| json!({"source_id":id,"path":path}))
            .collect();
        serde_json::from_value(json!({"format":"garns.resolved-graph","version":1,"state":self.state(),"sources":sources,"roots":roots,"nodes":nodes,"diagnostics":diagnostics,"generic_dependencies":[]}))
            .map_err(|e| bad(e.to_string()))
    }
}

fn emit_syntax(
    ids: &mut Ids,
    nodes: &mut BTreeMap<String, Value>,
    item: &Syntax,
    owner: &str,
    source: &str,
) -> Result<Value, Error> {
    let parts = item
        .children
        .iter()
        .map(|c| emit_syntax(ids, nodes, c, owner, source))
        .collect::<Result<Vec<_>, _>>()?;
    let sequence = emit_sequence(ids, nodes, parts)?;
    let o = &item.origin;
    let payload = json!({"form":if item.text.is_some(){"token"}else{"tree"},"kind":item.kind,"text":item.text,
        "children":{"node_id":sequence},"origin":{"source_id":source,"line":o.line,"column":o.column,"end_line":o.end_line,"end_column":o.end_column}});
    let id = ids.assign(
        "n",
        &json!(["garns.graph.identity", 2, "syntax", owner, payload]),
    )?;
    nodes.insert(id.clone(), json!({"tag":"syntax","syntax":payload}));
    Ok(json!({"node_id":id}))
}

fn emit_sequence(
    ids: &mut Ids,
    nodes: &mut BTreeMap<String, Value>,
    items: Vec<Value>,
) -> Result<String, Error> {
    let id = ids.assign("n", &json!(["garns.graph.identity", 2, "sequence", items]))?;
    nodes.insert(id.clone(), json!({"tag":"sequence","sequence":{"length":items.len().to_string(),"representation":"items","items":{"items":items}}}));
    Ok(id)
}

fn contextual_ids(
    data: &Data,
    values: &[String],
    ids: &mut Ids,
) -> Result<(Vec<String>, Vec<String>), Error> {
    let mut assigned: BTreeMap<Target, String> = values
        .iter()
        .enumerate()
        .map(|(index, id)| (Target::Value(index), id.clone()))
        .collect();
    let mut active = std::collections::BTreeSet::new();
    let roots = (0..data.nodes.len())
        .map(Target::Declaration)
        .chain((0..data.packs.len()).map(Target::Pack));
    for root in roots {
        let mut stack = vec![(root, false)];
        while let Some((target, finish)) = stack.pop() {
            if assigned.contains_key(&target) {
                continue;
            }
            if !finish {
                if !active.insert(target) {
                    return Err(bad("cyclic captured identity context is not yet supported"));
                }
                stack.push((target, true));
                let mut children = Vec::new();
                match target {
                    Target::Declaration(index) => {
                        let context = &data.nodes[index].context;
                        children.extend(context.arguments.iter().copied());
                        if let Some(owner) = context.identity_owner {
                            children.push(Target::Declaration(owner));
                        }
                        for &(formal, actual) in &context.bindings {
                            children.push(Target::Declaration(formal));
                            children.push(actual);
                        }
                    }
                    Target::Pack(index) => children.extend(data.packs[index].iter().copied()),
                    Target::Value(_) => unreachable!(),
                }
                for child in children.into_iter().rev() {
                    if !assigned.contains_key(&child) {
                        stack.push((child, false));
                    }
                }
                continue;
            }
            active.remove(&target);
            let key = match target {
                Target::Declaration(index) => {
                    let node = &data.nodes[index];
                    let base = json!([
                        "garns.graph.identity",
                        2,
                        "declaration",
                        node.kind.as_str(),
                        node.origin.as_ref().map(|o| &o.file),
                        node.path
                    ]);
                    let context = &node.context;
                    if context.role.is_empty() {
                        base
                    } else {
                        let arguments: Vec<_> = context
                            .arguments
                            .iter()
                            .map(|target| &assigned[target])
                            .collect();
                        let bindings: Vec<_> = context
                            .bindings
                            .iter()
                            .map(|(formal, actual)| {
                                json!([assigned[&Target::Declaration(*formal)], assigned[actual]])
                            })
                            .collect();
                        json!([
                            base,
                            "context",
                            context.role,
                            context.definition,
                            context
                                .identity_owner
                                .map(|owner| &assigned[&Target::Declaration(owner)]),
                            arguments,
                            bindings
                        ])
                    }
                }
                Target::Pack(index) => {
                    let items: Vec<_> = data.packs[index]
                        .iter()
                        .map(|target| json!({"node_id":assigned[target]}))
                        .collect();
                    json!(["garns.graph.identity", 2, "sequence", items])
                }
                Target::Value(_) => unreachable!(),
            };
            assigned.insert(target, ids.assign("n", &key)?);
        }
    }
    let declarations = (0..data.nodes.len())
        .map(|index| assigned[&Target::Declaration(index)].clone())
        .collect();
    let packs = (0..data.packs.len())
        .map(|index| assigned[&Target::Pack(index)].clone())
        .collect();
    Ok((declarations, packs))
}

#[derive(Default)]
struct Ids {
    buckets: BTreeMap<String, Vec<String>>,
}

impl Ids {
    fn assign(&mut self, prefix: &str, key: &Value) -> Result<String, Error> {
        let key = serde_json::to_string(key).map_err(|e| bad(e.to_string()))?;
        let digest = format!("{prefix}-{:016x}", xxh3_64(key.as_bytes()));
        Ok(self.assign_key(digest, key))
    }

    fn assign_key(&mut self, digest: String, key: String) -> String {
        let bucket = self.buckets.entry(digest.clone()).or_default();
        if let Some(index) = bucket.iter().position(|known| known == &key) {
            return if index == 0 {
                digest
            } else {
                format!("{digest}-{index}")
            };
        }
        let index = bucket.len();
        bucket.push(key);
        if index == 0 {
            digest
        } else {
            format!("{digest}-{index}")
        }
    }
}

#[test]
fn collision_suffixes_distinguish_keys_and_reuse_the_assigned_identity() {
    let mut ids = Ids::default();
    let hash = "n-forced-collision".to_owned();
    assert_eq!(ids.assign_key(hash.clone(), "first key".to_owned()), hash);
    assert_eq!(
        ids.assign_key(hash.clone(), "second key".to_owned()),
        format!("{hash}-1")
    );
    assert_eq!(
        ids.assign_key(hash.clone(), "second key".to_owned()),
        format!("{hash}-1")
    );
    assert_eq!(ids.assign_key(hash.clone(), "first key".to_owned()), hash);
}
