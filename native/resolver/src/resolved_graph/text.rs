//! Graph JSON projection for selected worlds and library results.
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
            for (_, origin, _) in &node.facts.requirements {
                source_paths.insert(origin.file.clone());
            }
            for item in node.facts.scopes.iter().chain(&node.facts.target_name) {
                source_paths.insert(item.origin.file.clone());
            }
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
            .map(|value| emit_constant(&mut ids, &mut nodes, value))
            .collect::<Result<Vec<_>, _>>()?;
        let edge_scopes = relationship_scopes(&self.data.nodes);
        let selected = self.data.roots.iter().any(|r| r.role == "world");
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
            let mut position = node.origin.as_ref().map(|o| json!({"source_id":sources[&o.file],"line":o.line,"column":o.column,"end_line":o.end_line,"end_column":o.end_column}));
            if selected
                && let Some(o) = &node.origin
                && o.line > 1
                && let Some(start) = o.start
            {
                position.as_mut().unwrap()["start"] = json!(start);
            }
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
            let mut emit_attachment = |link: &Attachment| -> Result<Value, Error> {
                let o = &link.origin;
                let payload = json!({"module":reference(&declarations[link.module]), "owner_path":link.path,
                "origin":{"start":o.start,"source_id":sources[&o.file],"line":o.line,"column":o.column,"end_line":o.end_line,"end_column":o.end_column}});
                let id = ids.assign(
                    "n",
                    &json!(["garns.graph.identity", 2, "target_attachment", payload]),
                )?;
                nodes.insert(
                    id.clone(),
                    json!({"tag":"target_attachment","target_attachment":payload}),
                );
                Ok(reference(&id))
            };
            let scopes = node
                .facts
                .scopes
                .iter()
                .map(&mut emit_attachment)
                .collect::<Result<Vec<_>, _>>()?;
            let target_name = node
                .facts
                .target_name
                .as_ref()
                .map(emit_attachment)
                .transpose()?;
            if !scopes.is_empty() {
                declaration["target_scopes"] =
                    reference(&emit_sequence(&mut ids, &mut nodes, scopes)?);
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
                        "constraints":reference(&clauses), "target_name":target_name});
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
                    declaration["type_details"] = json!({"base_type":node.facts.base.map(|id|reference(&declarations[id])),"requires":reference(&empty),"fields":reference(&fields_id)});
                    if !node.facts.operators.is_empty() {
                        declaration["type_details"]["operators"] = json!(node.facts.operators.iter()
                            .map(|(token, right, result)| json!({"token":token, "right":reference(&declarations[*right]),
                                "result":reference(&declarations[*result])})).collect::<Vec<_>>());
                    }
                    if node.kind == Kind::Enum {
                        let members = node.facts.variants.iter().map(|&v| reference(&declarations[v])).collect();
                        let sequence = emit_sequence(&mut ids, &mut nodes, members)?;
                        declaration["type_details"]["variants"] = reference(&sequence);
                    }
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
                View::Field { declared_type } if node.facts.relationship.is_some() => {
                    let edge = node.facts.relationship.as_ref().unwrap();
                    declaration["view"] = json!("relationship");
                    declaration["relationship"] = json!({
                        "declared_type":reference(&declarations[*declared_type]),
                        "target":reference(&declarations[edge.target]),
                        "target_scope":edge_scopes.get(&index).copied().unwrap_or("external"),
                        "inverse_order":edge.inverse_order, "inverse":edge.inverse, "deletion":edge.deletion, "optional":edge.optional,
                    });
                }
                View::Field { declared_type } => {
                    declaration["view"] = json!("field");
                    declaration["field"] =
                        json!({"declared_type":reference(&declarations[*declared_type])});
                }
            }
            Writer {
                ids: &mut ids,
                nodes: &mut nodes,
                sources: &sources,
                declarations: &declarations,
                values: &values,
                packs: &packs,
                data: &self.data,
            }
            .facts(index, &mut declaration)?;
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
        let version = if self.data.nodes.iter().any(|n| !n.facts.operators.is_empty() || n.kind == Kind::Value && n.facts.value.is_some()) { 2 } else { 1 };
        serde_json::from_value(json!({"format":"garns.resolved-graph","version":version,"state":self.state(),"sources":sources,"roots":roots,"nodes":nodes,"diagnostics":diagnostics,"generic_dependencies":[]}))
            .map_err(|e| bad(e.to_string()))
    }
}

struct Writer<'a> {
    ids: &'a mut Ids,
    nodes: &'a mut BTreeMap<String, Value>,
    sources: &'a BTreeMap<String, String>,
    declarations: &'a [String],
    values: &'a [String],
    packs: &'a [String],
    data: &'a Data,
}

impl Writer<'_> {
    fn sequence(&mut self, items: Vec<Value>) -> Result<Value, Error> {
        Ok(json!({"node_id":emit_sequence(self.ids,self.nodes,items)?}))
    }
    fn insert(&mut self, tag: &str, payload: Value) -> Result<Value, Error> {
        let id = self
            .ids
            .assign("n", &json!(["garns.graph.identity", 2, tag, payload]))?;
        self.nodes
            .insert(id.clone(), json!({"tag":tag,(tag):payload}));
        Ok(json!({"node_id":id}))
    }
    fn declaration(&self, n: usize) -> Value {
        json!({"node_id":self.declarations[n]})
    }
    fn tree(&mut self, owner: usize, tree: &Expression) -> Result<Value, Error> {
        let source = self
            .sources
            .get(&tree.syntax.origin.file)
            .ok_or_else(|| bad("missing expression source"))?;
        // The contextual body includes the key clause. Its syntax occurrence
        // must remain distinct from the relation's standalone key inventory.
        let declaration = &self.declarations[owner];
        let body_owner;
        let occurrence = if tree.syntax.kind == "view_decl" {
            body_owner = format!("{declaration}/body");
            &body_owner
        } else {
            declaration
        };
        let syntax = emit_syntax(
            self.ids,
            self.nodes,
            &tree.syntax,
            occurrence,
            source,
        )?;
        self.expression(&tree.root, &tree.syntax, syntax)
    }
    fn expression(&mut self, part: &Expr, at: &Syntax, link: Value) -> Result<Value, Error> {
        let syntax = &self.nodes[link["node_id"].as_str().unwrap()]["syntax"];
        let children=self.nodes[syntax["children"]["node_id"].as_str().unwrap()]["sequence"]["items"]["items"].as_array().unwrap().clone();
        let mut links = vec![];
        for ((child, source), expr) in at
            .children
            .iter()
            .zip(children)
            .filter(|(c, _)| c.text.is_none())
            .zip(&part.children)
        {
            links.push(self.expression(expr, child, source)?);
        }
        let mut payload = json!({"view":"structural","syntax_kind":at.kind,"syntax":link,"children":self.sequence(links.clone())?,"result_type":part.ty.map(|id|self.declaration(id))});
        if !part.arithmetic.is_empty() {
            payload["arithmetic"] = json!(part.arithmetic.iter().map(|step| json!({
                "token":step.token, "left":self.declaration(step.left), "right":self.declaration(step.right),
                "result":self.declaration(step.result), "check_result":step.check_result
            })).collect::<Vec<_>>());
        }
        match &part.link {
            Link::Structural => {}
            Link::Name(resource) if part.projection.is_some() => {
                let (receiver, inverse) = part.projection.unwrap();
                payload["view"] = json!("projection");
                payload["projection"] = json!({"resource":self.declaration(*resource),"receiver":self.declaration(receiver),"inverse":inverse});
            }
            Link::Name(_) | Link::Value(_) => {
                payload["view"] = json!("name");
                let to = match part.link {
                    Link::Name(n) => self.declaration(n),
                    Link::Value(v) => json!({"node_id":self.values[v]}),
                    _ => unreachable!(),
                };
                payload["name_details"] = json!({"referenced_declaration":to});
            }
            Link::Literal(v) => {
                payload["view"] = json!("literal");
                payload["literal"] = json!({"value":{"node_id":self.values[*v]}});
            }
            Link::Input(n) => {
                payload["view"] = json!("validation_input");
                payload["validation_input"] = json!({"validation_owner":self.declaration(*n)});
            }
            Link::Call(n, args) => {
                let mut arguments = vec![];
                for (label, path) in args {
                    let mut item = links.get(path[0]).ok_or_else(|| bad("missing argument"))?;
                    for &index in &path[1..] {
                        let seq = &self.nodes[item["node_id"].as_str().unwrap()]["expression"]["children"]
                            ["node_id"];
                        item = self.nodes[seq.as_str().unwrap()]["sequence"]["items"]["items"]
                            .get(index)
                            .ok_or_else(|| bad("missing argument child"))?;
                    }
                    arguments.push(
                        self.insert("call_argument", json!({"label":label,"expression":item}))?,
                    );
                }
                payload["view"] = json!("call");
                payload["call"] =
                    json!({"callee":self.declaration(*n),"arguments":self.sequence(arguments)?});
            }
            Link::Concept(n) => {
                let mut args = vec![];
                for value in &self.data.nodes[*n].context.arguments {
                    args.push(match *value {
                        Target::Declaration(d) => self.declaration(d),
                        Target::Value(v) => json!({"node_id":self.values[v]}),
                        Target::Pack(v) => json!({"node_id":self.packs[v]}),
                    });
                }
                payload["view"] = json!("concept_application");
                payload["concept_application"] =
                    json!({"concept":self.declaration(*n),"arguments":self.sequence(args)?});
            }
        }
        self.insert("expression", payload)
    }
    fn facts(&mut self, index: usize, record: &mut Value) -> Result<(), Error> {
        let node = &self.data.nodes[index];
        let f = &node.facts;
        let mut requirements = vec![];
        for (role, o, expr) in &f.requirements {
            let tree = self.tree(index, expr)?;
            let origin = json!({"start":o.start,"source_id":self.sources[&o.file],"line":o.line,"column":o.column,"end_line":o.end_line,"end_column":o.end_column});
            requirements.push(self.insert(
                "requirement",
                json!({"role":role,"origin":origin,"expression":tree}),
            )?);
        }
        if !requirements.is_empty() {
            record["template_requirements"] = self.sequence(requirements)?;
        }
        if let Some(value) = f.value {
            record["constant_value"] = json!({"node_id":self.values[value]});
        }
        if !f.rules.is_empty() {
            let items = f.rules.iter().map(|e| self.tree(index, e)).collect::<Result<Vec<_>, _>>()?;
            record["type_details"]["rules"] = self.sequence(items)?;
        }
        if !f.requires.is_empty() {
            let items = f
                .requires
                .iter()
                .map(|e| self.tree(index, e))
                .collect::<Result<Vec<_>, _>>()?;
            record["type_details"]["requires"] = self.sequence(items)?;
        }
        if let Some(row) = f.relation_row {
            let body = f.body.as_ref().map(|e| self.tree(index, e)).transpose()?;
            let mut keys = vec![];
            for key in &f.keys {
                keys.push(emit_syntax(
                    self.ids,
                    self.nodes,
                    key,
                    &self.declarations[index],
                    &self.sources[&key.origin.file],
                )?);
            }
            record["view"] = json!("relation");
            record["relation"] =
                json!({"row_type":self.declaration(row),"body":body,"keys":self.sequence(keys)?});
        } else if node.kind == Kind::Concept {
            let Some(tree) = &f.body else {
                return Err(bad("missing concept condition"));
            };
            record["view"] = json!("concept");
            record["concept"] = json!({"condition":self.tree(index,tree)?});
        } else if !matches!(node.view, View::Field { .. }) && matches!(
            node.kind,
            Kind::Derived
                | Kind::Policy
                | Kind::Predicate
                | Kind::Host
                | Kind::Query
                | Kind::Workflow | Kind::Coordination | Kind::Operation
                | Kind::Recipe
                | Kind::Function
                | Kind::Method
                | Kind::BuiltinFunction
        ) {
            let params = f.parameters.iter().map(|&p| self.declaration(p)).collect();
            let body = f
                .body
                .as_ref()
                .map(|tree| self.tree(index, tree))
                .transpose()?;
            let implementation = if node.kind == Kind::BuiltinFunction {
                "builtin"
            } else if body.is_some() {
                "garns"
            } else {
                "external"
            };
            record["view"] = json!("callable");
            record["callable"] = json!({"parameters":self.sequence(params)?,"body":body,"implementation_kind":implementation});
        }
        Ok(())
    }
}

fn emit_constant(
    ids: &mut Ids,
    nodes: &mut BTreeMap<String, Value>,
    value: &Constant,
) -> Result<String, Error> {
    let payload = match value {
        Constant::Integer(n) => json!({"kind":"integer","integer_value":n.to_string()}),
        Constant::Boolean(b) => json!({"kind":"boolean","boolean_value":b}),
        Constant::Text(s) => json!({"kind":"text","text_value":s.as_str()}),
        Constant::List(list) => {
            let mut items = vec![];
            for child in list.items() {
                items.push(json!({"node_id":emit_constant(ids,nodes,child)?}));
            }
            let seq = emit_sequence(ids, nodes, items)?;
            let ty = list.element();
            let scalar = match ty.scalar {
                garns_values::Scalar::Integer => "integer",
                garns_values::Scalar::Boolean => "boolean",
                garns_values::Scalar::Text => "text",
            };
            json!({"kind":"list_value","list_value":{"element_type":{"scalar_kind":scalar,"list_depth":ty.lists.to_string()},"items":{"node_id":seq}}})
        }
    };
    let id = ids.assign("n", &json!(["garns.graph.identity", 2, "value", payload]))?;
    nodes.insert(id.clone(), json!({"tag":"value","value":payload}));
    Ok(id)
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
        "children":{"node_id":sequence},"origin":{"start":item.start,"source_id":source,"line":o.line,"column":o.column,"end_line":o.end_line,"end_column":o.end_column}});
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
