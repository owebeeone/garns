//! The first supported graph-JSON projection over Taut-generated records.
//! Serde owns JSON syntax; this module only maps the declared record layout.

use super::Error;
use serde_json::{Map, Value, json};

type Object = Map<String, Value>;

pub(super) fn bad(message: impl Into<String>) -> Error {
    Error {
        code: "E_GRAPH_FORMAT",
        message: message.into(),
        origin: None,
        diagnostics: Vec::new(),
    }
}

pub(super) fn object(value: &Value) -> Result<&Object, Error> {
    value
        .as_object()
        .ok_or_else(|| bad("expected a JSON object"))
}

pub(super) fn exact(value: &Value, keys: &[&str]) -> Result<(), Error> {
    let object = object(value)?;
    if object.len() != keys.len() || keys.iter().any(|key| !object.contains_key(*key)) {
        return Err(bad(format!("required fields are {keys:?}")));
    }
    Ok(())
}

fn refs(value: &mut Value, flat: bool) {
    match value {
        Value::Array(items) => {
            for value in items {
                refs(value, flat);
            }
        }
        Value::Object(object) => {
            let (from, to) = if flat {
                ("node_id", "ref")
            } else {
                ("ref", "node_id")
            };
            if object.len() == 1
                && let Some(value) = object.remove(from)
            {
                object.insert(to.to_owned(), value);
            }
            for value in object.values_mut() {
                refs(value, flat);
            }
        }
        _ => {}
    }
}

fn origin(value: &mut Value, flat: bool) -> Result<(), Error> {
    if value.is_null() {
        return Ok(());
    }
    let (from, to) = if flat {
        ("source_id", "source")
    } else {
        ("source", "source_id")
    };
    let mut keys = vec![from, "line", "column", "end_line", "end_column"];
    if value.get("start").is_some() {
        keys.push("start");
    }
    exact(value, &keys)?;
    if flat && value["start"].is_null() {
        value.as_object_mut().unwrap().remove("start");
    }
    let map = value.as_object_mut().unwrap();
    let id = map.remove(from).unwrap();
    map.insert(to.to_owned(), id);
    Ok(())
}

pub(super) fn flatten(mut document: Value) -> Result<Value, Error> {
    let nodes = document["nodes"]
        .as_object_mut()
        .ok_or_else(|| bad("nodes must be a map"))?;
    for node in nodes.values_mut() {
        let tag = node["tag"]
            .as_str()
            .ok_or_else(|| bad("missing node tag"))?
            .to_owned();
        let wrapper = object(node)?;
        if wrapper
            .iter()
            .any(|(key, value)| key != "tag" && key != &tag && !value.is_null())
        {
            return Err(bad("extra tagged payload"));
        }
        let mut payload = wrapper
            .get(&tag)
            .filter(|value| !value.is_null())
            .cloned()
            .ok_or_else(|| bad("missing tagged payload"))?;
        match tag.as_str() {
            "declaration" => {
                let view = payload["view"]
                    .as_str()
                    .ok_or_else(|| bad("missing declaration view"))?
                    .to_owned();
                let arm = match view.as_str() {
                    "relation" => "relation",
                    "callable" => "callable",
                    "concept" => "concept",
                    "world" => "world",
                    "resource" => "resource",
                    "type_view" => "type_details",
                    "field" => "field",
                    "relationship" => "relationship",
                    "declaration" => "",
                    _ => return Err(bad("declaration view not yet supported by this JSON slice")),
                };
                let map = payload.as_object_mut().unwrap();
                let mut details = if arm.is_empty() {
                    json!({})
                } else {
                    map.remove(arm)
                        .filter(|value| !value.is_null())
                        .ok_or_else(|| bad("missing declaration details"))?
                };
                if arm == "type_details" {
                    for key in ["rules", "variants", "operators"] {
                        if details[key].is_null() {
                            details.as_object_mut().unwrap().remove(key);
                        }
                    }
                }
                if arm == "relationship" && details["inverse_order"].is_null() {
                    details.as_object_mut().unwrap().remove("inverse_order");
                }
                for other in [
                    "world",
                    "resource",
                    "type_details",
                    "field",
                    "relationship",
                    "callable",
                    "concept",
                    "relation",
                ] {
                    if let Some(value) = map.remove(other)
                        && !value.is_null()
                    {
                        return Err(bad("mismatched declaration details"));
                    }
                }
                let mut details = details;
                if view == "resource" {
                    if let Some(paths) = details["identity_paths"].as_array_mut() {
                        for path in paths {
                            *path = path["components"].take();
                        }
                    }
                }
                map.insert("details".to_owned(), details);
                if view == "type_view" {
                    map.insert("view".to_owned(), json!("type"));
                }
                origin(map.get_mut("origin").unwrap(), true)?;
            }
            "sequence" => {
                if payload["representation"] != "items"
                    || !payload["slice"].is_null()
                    || !payload["concat"].is_null()
                {
                    return Err(bad(
                        "only item sequences are supported by this first JSON slice",
                    ));
                }
                payload = json!({"length":payload["length"], "representation":{"kind":"items", "items":payload["items"]["items"]}});
            }
            "expression" if payload["arithmetic"].is_null() => {
                payload.as_object_mut().unwrap().remove("arithmetic");
            }
            "expression" | "call_argument" => {}
            "requirement" | "syntax" | "target_attachment" => origin(&mut payload["origin"], true)?,
            "binding" => {}
            "value" => {
                let kind = payload["kind"]
                    .as_str()
                    .ok_or_else(|| bad("missing value kind"))?;
                let field = match kind {
                    "integer" => "integer_value",
                    "boolean" => "boolean_value",
                    "text" => "text_value",
                    "list_value" => "list_value",
                    _ => return Err(bad("value kind not yet supported")),
                };
                let value = payload
                    .get(field)
                    .filter(|value| !value.is_null())
                    .ok_or_else(|| bad("missing scalar value"))?
                    .clone();
                payload = json!({"kind":kind,"value":value});
            }
            _ => return Err(bad("node kind not yet supported by this JSON slice")),
        }
        payload
            .as_object_mut()
            .unwrap()
            .insert("tag".to_owned(), json!(tag));
        *node = payload;
    }
    for root in document["roots"]
        .as_array_mut()
        .ok_or_else(|| bad("roots must be an array"))?
    {
        let map = root.as_object_mut().ok_or_else(|| bad("invalid root"))?;
        if let Some(source) = map.remove("source_id").filter(|value| !value.is_null()) {
            map.insert("source".to_owned(), source);
        }
    }
    for diagnostic in document["diagnostics"]
        .as_array_mut()
        .ok_or_else(|| bad("diagnostics must be an array"))?
    {
        let map = diagnostic
            .as_object_mut()
            .ok_or_else(|| bad("invalid diagnostic"))?;
        let id = map
            .remove("diagnostic_id")
            .ok_or_else(|| bad("missing diagnostic ID"))?;
        map.insert("id".to_owned(), id);
        diagnostic_origins(diagnostic, true)?;
    }
    for source in document["sources"]
        .as_array_mut()
        .ok_or_else(|| bad("sources must be an array"))?
    {
        let map = source
            .as_object_mut()
            .ok_or_else(|| bad("invalid source"))?;
        let id = map
            .remove("source_id")
            .ok_or_else(|| bad("missing source ID"))?;
        map.insert("id".to_owned(), id);
    }
    refs(&mut document, true);
    Ok(document)
}

pub(super) fn expand(mut document: Value) -> Result<Value, Error> {
    exact(
        &document,
        &[
            "format",
            "version",
            "state",
            "sources",
            "roots",
            "nodes",
            "diagnostics",
            "generic_dependencies",
        ],
    )?;
    if document["format"] != "garns.resolved-graph"
        || !matches!(document["version"].as_u64(), Some(1 | 2))
        || !matches!(document["state"].as_str(), Some("complete" | "failed"))
    {
        return Err(bad(
            "this graph reader requires format v1 or v2 and a complete result",
        ));
    }
    if document["generic_dependencies"] != json!([]) {
        return Err(bad(
            "generic dependencies are not yet supported in this slice",
        ));
    }
    let v2 = document["version"] == 2;
    let mut signatures = false;
    for source in document["sources"]
        .as_array_mut()
        .ok_or_else(|| bad("sources must be an array"))?
    {
        exact(source, &["id", "path"])?;
        let map = source.as_object_mut().unwrap();
        let id = map.remove("id").unwrap();
        map.insert("source_id".to_owned(), id);
    }
    for root in document["roots"]
        .as_array_mut()
        .ok_or_else(|| bad("roots must be an array"))?
    {
        let mut keys = vec![
            "role",
            "selector",
            "state",
            "node",
            "diagnostics",
            "generic_dependencies",
        ];
        if object(root)?.contains_key("source") {
            keys.push("source");
        }
        exact(root, &keys)?;
        if root["role"] != "library" && root["role"] != "world"
            || !matches!(root["state"].as_str(), Some("complete" | "failed"))
            || root["generic_dependencies"] != json!([])
        {
            return Err(bad(
                "only complete or failed library/world roots are supported",
            ));
        }
        let map = root.as_object_mut().unwrap();
        let source = map.remove("source").unwrap_or(Value::Null);
        map.insert("source_id".to_owned(), source);
    }
    for diagnostic in document["diagnostics"]
        .as_array_mut()
        .ok_or_else(|| bad("diagnostics must be an array"))?
    {
        exact(
            diagnostic,
            &[
                "id",
                "severity",
                "code",
                "message",
                "origin",
                "related",
                "candidates",
                "provenance",
            ],
        )?;
        let map = diagnostic.as_object_mut().unwrap();
        let id = map.remove("id").unwrap();
        map.insert("diagnostic_id".to_owned(), id);
        diagnostic_origins(diagnostic, false)?;
    }
    for node in document["nodes"]
        .as_object_mut()
        .ok_or_else(|| bad("nodes must be a map"))?
        .values_mut()
    {
        let tag = node["tag"]
            .as_str()
            .ok_or_else(|| bad("missing tag"))?
            .to_owned();
        let mut payload = node.clone();
        match tag.as_str() {
            "declaration" => {
                if payload["kind"] == "value" && !payload["constant_value"].is_null() {
                    signatures = true;
                }
                exact(
                    &payload,
                    &[
                        "tag",
                        "view",
                        "kind",
                        "name",
                        "path",
                        "origin",
                        "bindings",
                        "arguments",
                        "template_requirements",
                        "target_scopes",
                        "alias_target",
                        "constant_value",
                        "details",
                    ],
                )?;
                let view = payload["view"]
                    .as_str()
                    .ok_or_else(|| bad("missing view"))?
                    .to_owned();
                let (native, arm, keys): (&str, &str, &[&str]) = match view.as_str() {
                    "type" => (
                        "type_view",
                        "type_details",
                        &["base_type", "requires", "fields", "rules", "variants", "operators"],
                    ),
                    "relation" => ("relation", "relation", &["row_type", "body", "keys"]),
                    "callable" => (
                        "callable",
                        "callable",
                        &["parameters", "body", "implementation_kind"],
                    ),
                    "concept" => ("concept", "concept", &["condition"]),
                    "world" => ("world", "world", &["declarations"]),
                    "resource" => (
                        "resource",
                        "resource",
                        &[
                            "row_type",
                            "fields",
                            "identity_paths",
                            "constraints",
                            "target_name",
                        ],
                    ),
                    "relationship" => (
                        "relationship",
                        "relationship",
                        &[
                            "declared_type",
                            "target",
                            "inverse",
                            "deletion",
                            "optional",
                            "target_scope",
                            "inverse_order",
                        ],
                    ),
                    "field" => ("field", "field", &["declared_type"]),
                    "declaration" => ("declaration", "", &[]),
                    _ => return Err(bad("declaration view not yet supported")),
                };
                if arm == "relationship" && payload["details"].get("inverse_order").is_none() {
                    payload["details"]
                        .as_object_mut()
                        .ok_or_else(|| bad("missing relationship details"))?
                        .insert("inverse_order".into(), Value::Null);
                }
                if arm == "type_details" {
                    let details = payload["details"]
                        .as_object_mut()
                        .ok_or_else(|| bad("missing type details"))?;
                    if details.contains_key("operators") {
                        signatures = true;
                        if !v2 || !details["operators"].as_array().is_some_and(|a| !a.is_empty()) {
                            return Err(bad("invalid operator table"));
                        }
                    }
                    for key in ["rules", "variants", "operators"] {
                        if details.get(key).is_some_and(Value::is_null) {
                            return Err(bad("missing type sequence"));
                        }
                        details.entry(key).or_insert(Value::Null);
                    }
                }
                exact(&payload["details"], keys)?;
                let map = payload.as_object_mut().unwrap();
                let mut details = map.remove("details").unwrap();
                if view == "resource" && !details["identity_paths"].is_null() {
                    let paths = details["identity_paths"]
                        .as_array_mut()
                        .ok_or_else(|| bad("identity paths must be an array or null"))?;
                    for path in paths {
                        let parts = path
                            .as_array()
                            .ok_or_else(|| bad("identity path must be an array"))?;
                        if parts.is_empty()
                            || parts
                                .iter()
                                .any(|part| part.as_str().is_none_or(str::is_empty))
                        {
                            return Err(bad("identity path requires nonempty text components"));
                        }
                        *path = json!({"components":path.take()});
                    }
                }
                map.insert("view".to_owned(), json!(native));
                if !arm.is_empty() {
                    map.insert(arm.to_owned(), details);
                }
                origin(map.get_mut("origin").unwrap(), false)?;
            }
            "sequence" => {
                exact(&payload, &["tag", "length", "representation"])?;
                exact(&payload["representation"], &["kind", "items"])?;
                if payload["representation"]["kind"] != "items" {
                    return Err(bad("only item sequences are supported"));
                }
                payload = json!({"representation":"items", "length":payload["length"], "items":{"items":payload["representation"]["items"]}});
            }
            "requirement" => {
                exact(&payload, &["tag", "role", "expression", "origin"])?;
                origin(&mut payload["origin"], false)?;
            }
            "call_argument" => exact(&payload, &["tag", "label", "expression"])?,
            "expression" => {
                let mut keys = vec![
                    "tag",
                    "view",
                    "syntax_kind",
                    "syntax",
                    "children",
                    "result_type",
                ];
                if let Some(steps) = payload.get("arithmetic") {
                    if !v2 || !steps.as_array().is_some_and(|a| !a.is_empty()) {
                        return Err(bad("invalid arithmetic evidence"));
                    }
                    keys.push("arithmetic");
                }
                match payload["view"].as_str() {
                    Some("structural") => {}
                    Some("projection") => {
                        keys.push("projection");
                        exact(&payload["projection"], &["resource", "receiver", "inverse"])?;
                    }
                    Some("name") => {
                        keys.push("name_details");
                        exact(&payload["name_details"], &["referenced_declaration"])?;
                    }
                    Some(
                        arm @ ("call" | "literal" | "validation_input" | "concept_application"),
                    ) => {
                        keys.push(arm);
                        let fields: &[&str] = match arm {
                            "call" => &["callee", "arguments"],
                            "literal" => &["value"],
                            "validation_input" => &["validation_owner"],
                            _ => &["concept", "arguments"],
                        };
                        exact(&payload[arm], fields)?;
                    }
                    _ => return Err(bad("unknown expression view")),
                }
                exact(&payload, &keys)?;
            }
            "target_attachment" => {
                exact(&payload, &["tag", "module", "owner_path", "origin"])?;
                origin(&mut payload["origin"], false)?;
            }
            "syntax" => {
                exact(
                    &payload,
                    &["tag", "form", "kind", "text", "children", "origin"],
                )?;
                origin(&mut payload["origin"], false)?;
            }
            "binding" => {
                exact(&payload, &["tag", "formal", "actual"])?;
            }
            "value" => {
                exact(&payload, &["tag", "kind", "value"])?;
                let kind = payload["kind"]
                    .as_str()
                    .ok_or_else(|| bad("missing value kind"))?;
                let field = match kind {
                    "integer" => "integer_value",
                    "boolean" => "boolean_value",
                    "text" => "text_value",
                    "list_value" => "list_value",
                    _ => return Err(bad("value kind not yet supported")),
                };
                payload = json!({"kind":kind,field:payload["value"]});
            }
            _ => return Err(bad("node kind not yet supported")),
        }
        payload.as_object_mut().unwrap().remove("tag");
        *node = json!({"tag":tag.clone(),tag:payload});
    }
    if signatures != v2 {
        return Err(bad("operator table and graph version disagree"));
    }
    refs(&mut document, false);
    Ok(document)
}

fn diagnostic_origins(value: &mut Value, flat: bool) -> Result<(), Error> {
    match value {
        Value::Array(items) => {
            for item in items {
                diagnostic_origins(item, flat)?;
            }
        }
        Value::Object(map) => {
            for (key, value) in map {
                if key == "origin" || key == "failure_origin" {
                    origin(value, flat)?;
                } else {
                    diagnostic_origins(value, flat)?;
                }
            }
        }
        _ => {}
    }
    Ok(())
}
