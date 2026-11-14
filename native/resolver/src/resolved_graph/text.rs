//! Transport for the supported owned declaration, callable and expression graph.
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
        super::references::validate(&self.data)?;
        let mut ids = Ids::default();
        let mut source_paths = std::collections::BTreeSet::new();
        for node in &self.data.nodes {
            if let Some(origin) = &node.origin {
                source_paths.insert(origin.file.clone());
            }
        }
        for syntax in &self.data.syntax {
            if let Some(origin) = &syntax.origin {
                source_paths.insert(origin.file.clone());
            }
        }
        for origin in self.data.requirements.iter().filter_map(|item| item.origin.as_ref())
            .chain(self.data.declaration_target_scopes.values().flatten().filter_map(|item| item.origin.as_ref())) {
            source_paths.insert(origin.file.clone());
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
        let mut value_ids: BTreeMap<Constant, String> = BTreeMap::new();
        let mut values = Vec::with_capacity(self.data.values.len());
        for value in &self.data.values {
            let mut pending = vec![(value, false)];
            while let Some((value, finish)) = pending.pop() {
                if value_ids.contains_key(value) {
                    continue;
                }
                if !finish {
                    pending.push((value, true));
                    if let Constant::List(list) = value {
                        for item in list.items().iter().rev() {
                            pending.push((item, false));
                        }
                    }
                    continue;
                }
                let payload = match value {
                    Constant::Integer(value) => json!({"kind":"integer","integer_value":value.to_string()}),
                    Constant::Boolean(value) => json!({"kind":"boolean","boolean_value":value}),
                    Constant::Text(value) => json!({"kind":"text","text_value":value.as_str()}),
                    Constant::List(list) => {
                        let scalar_kind = match list.element().scalar {
                            garns_values::Scalar::Integer => "integer",
                            garns_values::Scalar::Boolean => "boolean",
                            garns_values::Scalar::Text => "text",
                        };
                        let items = list.items().iter().map(|item| reference(&value_ids[item])).collect();
                        let items = emit_sequence(&mut ids, &mut nodes, items)?;
                        json!({"kind":"list","list_value":{"element_type":{"scalar_kind":scalar_kind,"list_depth":list.element().lists.to_string()},"items":reference(&items)}})
                    }
                };
                let id = ids.assign("n", &json!(["garns.graph.identity", 2, "value", payload]))?;
                nodes.insert(id.clone(), json!({"tag":"value","value":payload}));
                value_ids.insert(value.clone(), id);
            }
            values.push(value_ids[value].clone());
        }

        let runtime_literals = self.data.runtime_literals.iter().map(|literal| {
            literal.validate().map_err(bad)?;
            let payload = match literal {
                RuntimeLiteral::Decimal { negative, coefficient, exponent } => json!({"kind":"decimal_literal","decimal_literal":{"sign":if *negative {"negative"} else {"positive"},"coefficient":coefficient,"exponent":exponent}}),
                RuntimeLiteral::Null => json!({"kind":"null_literal","null_literal":{}}),
            };
            let id = ids.assign("n", &json!(["garns.graph.identity",2,"runtime_literal",payload]))?;
            nodes.insert(id.clone(),json!({"tag":"value","value":payload}));
            Ok(id)
        }).collect::<Result<Vec<_>,Error>>()?;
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

        let mut syntax_ids: Vec<String> = Vec::with_capacity(self.data.syntax.len());
        for syntax in &self.data.syntax {
            let occurrence = match syntax
                .identity
                .as_ref()
                .ok_or_else(|| bad("published syntax lacks occurrence identity"))?
            {
                SyntaxIdentity::Body(owner) => json!(["body", declarations[*owner]]),
                SyntaxIdentity::Facet {
                    owner,
                    role,
                    ordinal,
                } => json!(["facet", declarations[*owner], role, ordinal]),
                SyntaxIdentity::Child { parent, ordinal } => json!([
                    "child",
                    syntax_ids
                        .get(*parent)
                        .ok_or_else(|| bad("syntax parent identity must precede its child"))?,
                    ordinal
                ]),
            };
            syntax_ids.push(ids.assign(
                "n",
                &json!(["garns.graph.identity", 2, "syntax", occurrence]),
            )?);
        }
        for (index, syntax) in self.data.syntax.iter().enumerate() {
            let children = syntax
                .children
                .iter()
                .map(|&child| reference(&syntax_ids[child]))
                .collect();
            let children = emit_sequence(&mut ids, &mut nodes, children)?;
            let position = syntax.origin.as_ref().map(|o| json!({"source_id":sources[&o.file],"line":o.line,"column":o.column,"end_line":o.end_line,"end_column":o.end_column}));
            let payload = json!({"form":if syntax.text.is_some() {"token"} else {"tree"},"kind":syntax.kind,"text":syntax.text,"children":reference(&children),"origin":position});
            nodes.insert(
                syntax_ids[index].clone(),
                json!({"tag":"syntax","syntax":payload}),
            );
        }
        let expression_ids = self
            .data
            .expressions
            .iter()
            .map(|expression| {
                ids.assign(
                    "n",
                    &json!([
                        "garns.graph.identity",
                        2,
                        "expression",
                        expression.identity_owner.map(|owner| &declarations[owner]),
                        syntax_ids[expression.syntax]
                    ]),
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        for (index, expression) in self.data.expressions.iter().enumerate() {
            let children = emit_sequence(
                &mut ids,
                &mut nodes,
                expression
                    .children
                    .iter()
                    .map(|&child| reference(&expression_ids[child]))
                    .collect(),
            )?;
            let mut payload = json!({"view":"structural","syntax_kind":self.data.syntax[expression.syntax].kind,"children":reference(&children),"result_type":expression.result_type.map(|node| reference(&declarations[node])),"syntax":reference(&syntax_ids[expression.syntax])});
            match &expression.details {
                ExpressionDetails::Structural => {}
                ExpressionDetails::ValidationInput(owner) => {
                    payload["view"] = json!("validation_input");
                    payload["validation_input"] =
                        json!({"validation_owner":reference(&declarations[*owner])});
                }
                ExpressionDetails::Name(node) => {
                    payload["view"] = json!("name");
                    payload["name_details"] =
                        json!({"referenced_declaration":reference(&declarations[*node])});
                }
                ExpressionDetails::Literal(value) => {
                    payload["view"] = json!("literal");
                    payload["literal"] = json!({"value":reference(&values[*value])});
                }
                ExpressionDetails::RuntimeLiteral(value) => {
                    payload["view"] = json!("literal");
                    payload["literal"] = json!({"value":reference(&runtime_literals[*value])});
                }
                ExpressionDetails::Call { callee, arguments } => {
                    let mut args = Vec::new();
                    for (label, expression) in arguments {
                        let arg = json!({"label":label,"expression":reference(&expression_ids[*expression])});
                        let id = ids.assign(
                            "n",
                            &json!(["garns.graph.identity", 2, "call_argument", arg]),
                        )?;
                        nodes.insert(
                            id.clone(),
                            json!({"tag":"call_argument","call_argument":arg}),
                        );
                        args.push(reference(&id));
                    }
                    let args = emit_sequence(&mut ids, &mut nodes, args)?;
                    payload["view"] = json!("call");
                    payload["call"] = json!({"callee":reference(&declarations[*callee]),"arguments":reference(&args)});
                }
                ExpressionDetails::ConceptApplication { concept, arguments } => {
                    let arguments = emit_sequence(
                        &mut ids,
                        &mut nodes,
                        arguments
                            .iter()
                            .map(|&node| reference(&declarations[node]))
                            .collect(),
                    )?;
                    payload["view"] = json!("concept_application");
                    payload["concept_application"] = json!({"concept":reference(&declarations[*concept]),"arguments":reference(&arguments)});
                }
            }
            nodes.insert(
                expression_ids[index].clone(),
                json!({"tag":"expression","expression":payload}),
            );
        }
        for (index, node) in self.data.nodes.iter().enumerate() {
            let position = node.origin.as_ref().map(|o| json!({"source_id":sources[&o.file],"line":o.line,"column":o.column,"end_line":o.end_line,"end_column":o.end_column}));
            let mut declaration = json!({"view":"type_view", "kind":if node.kind == Kind::Parameter && matches!(node.view, View::Field { .. }) { "local" } else { node.kind.as_str() }, "name":node.name, "path":node.path, "origin":position,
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
            if let Some(requirements) = self.data.declaration_requirements.get(&index) {
                let mut items = Vec::new();
                for (ordinal, &requirement) in requirements.iter().enumerate() {
                    let requirement = &self.data.requirements[requirement];
                    let origin = requirement.origin.as_ref().map(|o| json!({"source_id":sources[&o.file],"line":o.line,"column":o.column,"end_line":o.end_line,"end_column":o.end_column}));
                    let payload = json!({"role":requirement.role,"expression":reference(&expression_ids[requirement.expression]),"origin":origin});
                    let id = ids.assign("n", &json!(["garns.graph.identity",2,"requirement",declarations[index],ordinal,requirement.role,expression_ids[requirement.expression]]))?;
                    nodes.insert(id.clone(),json!({"tag":"requirement","requirement":payload}));
                    items.push(reference(&id));
                }
                declaration["template_requirements"] = reference(&emit_sequence(&mut ids,&mut nodes,items)?);
            }
            if let Some(attachments) = self.data.declaration_target_scopes.get(&index) {
                let mut items = Vec::new();
                for (ordinal, attachment) in attachments.iter().enumerate() {
                    let origin = attachment.origin.as_ref().map(|o| json!({"source_id":sources[&o.file],"line":o.line,"column":o.column,"end_line":o.end_line,"end_column":o.end_column}));
                    let payload = json!({"module":reference(&declarations[attachment.module]),"owner_path":attachment.owner_path,"origin":origin});
                    let id = ids.assign("n", &json!(["garns.graph.identity",2,"target_scope",declarations[index],ordinal,declarations[attachment.module],attachment.owner_path]))?;
                    nodes.insert(id.clone(),json!({"tag":"target_attachment","target_attachment":payload}));
                    items.push(reference(&id));
                }
                declaration["target_scopes"] = reference(&emit_sequence(&mut ids,&mut nodes,items)?);
            }
            match &node.view {
                View::CheckedType { .. } | View::Concept { .. } | View::CheckedResource { .. } => {
                    let emit = std::cell::RefCell::new((&mut ids, &mut nodes));
                    let facet=super::type_views::transport_facet(&node.view,
                        |node| super::records::NodeRef {node_id:declarations[node].clone()},
                        |expression| super::records::NodeRef {node_id:expression_ids[expression].clone()},
                        |syntax| super::records::NodeRef {node_id:syntax_ids[syntax].clone()},
                        |items| {let mut state=emit.borrow_mut();let (ids,nodes)=&mut *state;let items=items.into_iter().map(|item|reference(&item.node_id)).collect();Ok(super::records::NodeRef {node_id:emit_sequence(ids,nodes,items)?})},
                        |attachment| {
                            let position=attachment.origin.as_ref().map(|o|json!({"source_id":sources[&o.file],"line":o.line,"column":o.column,"end_line":o.end_line,"end_column":o.end_column}));
                            let payload=json!({"module":reference(&declarations[attachment.module]),"owner_path":attachment.owner_path,"origin":position});
                            let mut state=emit.borrow_mut();let (ids,nodes)=&mut *state;
                            let id=ids.assign("n",&json!(["garns.graph.identity",2,"target_attachment",declarations[index],declarations[attachment.module],attachment.owner_path]))?;
                            nodes.insert(id.clone(),json!({"tag":"target_attachment","target_attachment":payload}));
                            Ok(super::records::NodeRef {node_id:id})
                        })?.ok_or_else(||bad("checked declaration has no transport facet"))?;
                    match facet {
                        super::type_views::FacetRecord::Type(details) => {
                            declaration["view"] = json!("type_view");
                            declaration["type_details"] = serde_json::to_value(details)
                                .map_err(|error| bad(error.to_string()))?;
                        }
                        super::type_views::FacetRecord::Concept(details) => {
                            if let View::Concept {
                                constant_value: Some(value),
                                ..
                            } = node.view
                            {
                                declaration["constant_value"] = reference(&values[value]);
                            }
                            declaration["view"] = json!("concept");
                            declaration["concept"] = serde_json::to_value(details)
                                .map_err(|error| bad(error.to_string()))?;
                        }
                        super::type_views::FacetRecord::Resource(details) => {
                            declaration["view"] = json!("resource");
                            declaration["resource"] = serde_json::to_value(details)
                                .map_err(|error| bad(error.to_string()))?;
                        }
                    }
                }
                View::Callable {
                    parameters,
                    body,
                    implementation_kind,
                } => {
                    let parameters = emit_sequence(
                        &mut ids,
                        &mut nodes,
                        parameters
                            .iter()
                            .map(|&node| reference(&declarations[node]))
                            .collect(),
                    )?;
                    declaration["view"] = json!("callable");
                    declaration["callable"] = json!({"parameters":reference(&parameters),"body":body.map(|index| reference(&expression_ids[index])),"implementation_kind":implementation_kind});
                }
                View::Resource {
                    row_type,
                    identity_paths,
                } => {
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
                        "constraints":reference(&empty), "target_name":null});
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
                View::Constant { value } => {
                    declaration["view"] = json!("declaration");
                    declaration["constant_value"] = reference(&values[*value]);
                }
                View::ValueAlias { value } => {
                    declaration["view"] = json!("declaration");
                    declaration["alias_target"] = reference(&values[*value]);
                    declaration["constant_value"] = reference(&values[*value]);
                }
                View::Relation {
                    declared_row,
                    key_paths,
                    query,
                    forwarded_fields,
                } => {
                    let fields = emit_sequence(
                        &mut ids,
                        &mut nodes,
                        forwarded_fields
                            .iter()
                            .map(|&field| reference(&declarations[field]))
                            .collect(),
                    )?;
                    declaration["view"] = json!("relation");
                    declaration["relation"] = json!({
                        "declared_row": reference(&declarations[*declared_row]),
                        "key_paths": key_paths.iter().map(|path| json!({"components":path})).collect::<Vec<_>>(),
                        "query": query.map(|root| reference(&expression_ids[root])),
                        "forwarded_fields": reference(&fields),
                    });
                }
                View::Alias { target } => {
                    declaration["view"] = json!("declaration");
                    declaration["alias_target"] = reference(&declarations[*target]);
                }
                View::Field { declared_type } => {
                    declaration["view"] = json!("field");
                    let roots = self.data.field_expressions.get(&index);
                    let defaults = roots.map(|roots| roots.defaults.as_slice()).unwrap_or(&[]);
                    let policies = roots.map(|roots| roots.policies.as_slice()).unwrap_or(&[]);
                    let defaults = if !defaults.is_empty() {
                        let sequence = emit_sequence(
                            &mut ids,
                            &mut nodes,
                            defaults
                                .iter()
                                .map(|&root| reference(&expression_ids[root]))
                                .collect(),
                        )?;
                        Some(reference(&sequence))
                    } else {
                        None
                    };
                    let policies = if !policies.is_empty() {
                        let sequence = emit_sequence(
                            &mut ids,
                            &mut nodes,
                            policies
                                .iter()
                                .map(|&root| reference(&expression_ids[root]))
                                .collect(),
                        )?;
                        Some(reference(&sequence))
                    } else {
                        None
                    };
                    declaration["field"] = json!({"declared_type":reference(&declarations[*declared_type]),"default_expressions":defaults,"policy_expressions":policies});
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
        super::text_v2::extend(
            &self.data,
            &self.data.metadata,
            &declarations,
            &values,
            &packs,
            &sources,
            &mut ids,
            &mut nodes,
        )?;
        let sources: Vec<_> = sources
            .into_iter()
            .map(|(path, id)| json!({"source_id":id,"path":path}))
            .collect();
        serde_json::from_value(json!({"format":"garns.resolved-graph","version":2,"state":self.state(),"sources":sources,"roots":roots,"nodes":nodes,"diagnostics":diagnostics,"generic_dependencies":[]}))
            .map_err(|e| bad(e.to_string()))
    }
}

pub(super) fn emit_sequence(
    ids: &mut Ids,
    nodes: &mut BTreeMap<String, Value>,
    items: Vec<Value>,
) -> Result<String, Error> {
    let id = ids.assign("n", &json!(["garns.graph.identity", 2, "sequence", items]))?;
    nodes.insert(id.clone(), json!({"tag":"sequence","sequence":{"length":items.len().to_string(),"representation":"items","items":{"items":items}}}));
    Ok(id)
}

fn semantic_target(data: &Data, target: Target) -> Target {
    let Target::Declaration(index) = target else { return target; };
    let index = data.metadata.canonical_reference(index);
    if let View::Constant { value } = data.nodes[index].view {
        Target::Value(value)
    } else {
        Target::Declaration(index)
    }
}

fn declaration_identity(
    data: &Data,
    index: usize,
    target_id: impl Fn(Target) -> String,
    semantic_id: impl Fn(Target) -> String,
) -> Value {
    let node = &data.nodes[index];
    let base = json!(["garns.graph.identity",2,"declaration",node.kind.as_str(),node.origin.as_ref().map(|o| &o.file),node.path]);
    let context = &node.context;
    let mut key = if context.role.is_empty() { base } else {
        let arguments = context.arguments.iter().map(|&target| target_id(target)).collect::<Vec<_>>();
        let bindings = context.bindings.iter().map(|&(formal, actual)| json!([semantic_id(Target::Declaration(formal)),target_id(actual)])).collect::<Vec<_>>();
        json!([base,"context",context.role,context.definition,context.identity_owner.map(|owner| semantic_id(Target::Declaration(owner))),arguments,bindings,context.identity_anchor.map(|owner| semantic_id(Target::Declaration(owner)))])
    };
    let links = data.metadata.reference_links.get(index).copied().unwrap_or_default();
    if links.semantic_reference.is_some() || links.referent.is_some() || links.role_owner.is_some() {
        key = json!([key,"reference_links",links.semantic_reference.map(|node| semantic_id(Target::Declaration(node))),links.referent.map(|node| semantic_id(Target::Declaration(node))),links.role_owner.map(|node| semantic_id(Target::Declaration(node)))]);
    }
    key
}

pub(super) fn contextual_ids(data: &Data, values: &[String], ids: &mut Ids) -> Result<(Vec<String>,Vec<String>),Error> {
    let roots = (0..data.nodes.len()).map(Target::Declaration).chain((0..data.packs.len()).map(Target::Pack)).collect::<Vec<_>>();
    let mut semantic = values.iter().enumerate().map(|(index,id)| (Target::Value(index),id.clone())).collect::<BTreeMap<_,_>>();
    let mut active = std::collections::BTreeSet::new();
    // Canonical identities depend on semantic actuals, never on their source
    // occurrence descriptors. This also permits an occurrence to anchor its
    // owning application without a false identity cycle.
    for &root in &roots {
        let mut pending = vec![(semantic_target(data,root),false)];
        while let Some((target,finish)) = pending.pop() {
            if semantic.contains_key(&target) { continue; }
            if !finish {
                if !active.insert(target) { return Err(bad("cyclic semantic identity context")); }
                pending.push((target,true));
                let mut children = Vec::new();
                match target {
                    Target::Declaration(index) => {
                        let context = &data.nodes[index].context;
                        children.extend(context.arguments.iter().copied());
                        children.extend([context.identity_owner,context.identity_anchor].into_iter().flatten().map(Target::Declaration));
                        for &(formal,actual) in &context.bindings { children.push(Target::Declaration(formal)); children.push(actual); }
                        let links=data.metadata.reference_links.get(index).copied().unwrap_or_default();
                        children.extend([links.referent,links.role_owner].into_iter().flatten().map(Target::Declaration));
                    }
                    Target::Pack(index) => children.extend(data.packs[index].iter().copied()),
                    Target::Value(_) => unreachable!(),
                }
                for child in children.into_iter().rev() {
                    let child=semantic_target(data,child);
                    if !semantic.contains_key(&child) { pending.push((child,false)); }
                }
                continue;
            }
            active.remove(&target);
            let get=|target| semantic[&semantic_target(data,target)].clone();
            let key=match target {
                Target::Declaration(index) => declaration_identity(data,index,get,get),
                Target::Pack(index) => json!(["garns.graph.identity",2,"semantic_pack",data.packs[index].iter().map(|&target| get(target)).collect::<Vec<_>>()]),
                Target::Value(_) => unreachable!(),
            };
            semantic.insert(target,ids.assign(if matches!(target,Target::Pack(_)) {"k"} else {"n"},&key)?);
        }
    }
    let mut assigned=values.iter().enumerate().map(|(index,id)| (Target::Value(index),id.clone())).collect::<BTreeMap<_,_>>();
    for (index,node) in data.nodes.iter().enumerate() {
        if !matches!(node.view,View::Constant{..}) && data.metadata.reference_links.get(index).is_none_or(|links| links.semantic_reference.is_none()) {
            assigned.insert(Target::Declaration(index),semantic[&semantic_target(data,Target::Declaration(index))].clone());
        }
    }
    for root in roots {
        let mut pending=vec![(root,false)];
        while let Some((target,finish))=pending.pop() {
            if assigned.contains_key(&target) { continue; }
            if !finish {
                if !active.insert(target) { return Err(bad("cyclic source occurrence identity context")); }
                pending.push((target,true));
                let mut children=Vec::new();
                match target {
                    Target::Declaration(index) => {
                        children.extend(data.nodes[index].context.arguments.iter().copied());
                        children.extend(data.nodes[index].context.bindings.iter().map(|(_,actual)| *actual));
                    }
                    Target::Pack(index) => children.extend(data.packs[index].iter().copied()),
                    Target::Value(_) => unreachable!(),
                }
                for child in children.into_iter().rev() { if !assigned.contains_key(&child) { pending.push((child,false)); } }
                continue;
            }
            active.remove(&target);
            let key=match target {
                Target::Declaration(index) => declaration_identity(data,index,|target| assigned[&target].clone(),|target| semantic[&semantic_target(data,target)].clone()),
                Target::Pack(index) => json!(["garns.graph.identity",2,"sequence",data.packs[index].iter().map(|target| json!({"node_id":assigned[target]})).collect::<Vec<_>>()]),
                Target::Value(_) => unreachable!(),
            };
            assigned.insert(target,ids.assign("n",&key)?);
        }
    }
    Ok(((0..data.nodes.len()).map(|index| assigned[&Target::Declaration(index)].clone()).collect(),(0..data.packs.len()).map(|index| assigned[&Target::Pack(index)].clone()).collect()))
}

#[derive(Default)]
pub(super) struct Ids {
    buckets: BTreeMap<String, Vec<String>>,
}

impl Ids {
    pub(super) fn assign(&mut self, prefix: &str, key: &Value) -> Result<String, Error> {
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
