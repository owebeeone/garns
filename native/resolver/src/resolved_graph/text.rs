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
        let declarations: Vec<_> = self
            .data
            .nodes
            .iter()
            .map(|node| {
                ids.assign(
                    "n",
                    &json!([
                        "garns.graph.identity",
                        2,
                        "declaration",
                        node.kind.as_str(),
                        node.origin.as_ref().map(|o| &o.file),
                        node.path
                    ]),
                )
            })
            .collect::<Result<_, _>>()?;
        let mut sources = BTreeMap::new();
        for node in &self.data.nodes {
            if let Some(origin) = &node.origin
                && !sources.contains_key(&origin.file)
            {
                sources.insert(
                    origin.file.clone(),
                    ids.assign(
                        "s",
                        &json!(["garns.graph.identity", 2, "source", origin.file]),
                    )?,
                );
            }
        }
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

        for (index, node) in self.data.nodes.iter().enumerate() {
            let position = node.origin.as_ref().map(|o| json!({"source_id":sources[&o.file],"line":o.line,"column":o.column,"end_line":o.end_line,"end_column":o.end_column}));
            let mut declaration = json!({"view":"type_view", "kind":node.kind.as_str(), "name":node.name, "path":node.path, "origin":position,
                "bindings":reference(&empty), "arguments":reference(&empty),"template_requirements":reference(&empty),"target_scopes":reference(&empty),"alias_target":null,"constant_value":null});
            match &node.view {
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
        let roots: Vec<_> = self.data.roots.iter().map(|root| json!({"role":"library","selector":root.request.selector,"state":"complete","node":reference(&declarations[root.declaration]),"diagnostics":[],"generic_dependencies":[]})).collect();
        let sources: Vec<_> = sources
            .into_iter()
            .map(|(path, id)| json!({"source_id":id,"path":path}))
            .collect();
        serde_json::from_value(json!({"format":"garns.resolved-graph","version":1,"state":"complete","sources":sources,"roots":roots,"nodes":nodes,"diagnostics":[],"generic_dependencies":[]}))
            .map_err(|e| bad(e.to_string()))
    }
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
