//! The single current graph-JSON projection over Taut-generated records.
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
    exact(value, &[from, "line", "column", "end_line", "end_column"])?;
    let map = value.as_object_mut().unwrap();
    let id = map.remove(from).unwrap();
    map.insert(to.to_owned(), id);
    Ok(())
}

pub(super) fn flatten(mut document: Value) -> Result<Value, Error> {
    version(&document)?;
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
                    "world" => "world",
                    "resource" => "resource",
                    "type_view" => "type_details",
                    "field" => "field",
                    "callable" => "callable",
                    "concept" => "concept",
                    "relation" => "relation",
                    "declaration" => "",
                    _ => return Err(bad("unknown declaration view")),
                };
                let map = payload.as_object_mut().unwrap();
                let details = if arm.is_empty() {
                    json!({})
                } else {
                    map.remove(arm)
                        .filter(|value| !value.is_null())
                        .ok_or_else(|| bad("missing declaration details"))?
                };
                for other in [
                    "world",
                    "resource",
                    "type_details",
                    "field",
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
                if view == "relation" {
                    for path in details["key_paths"]
                        .as_array_mut()
                        .ok_or_else(|| bad("relation keys must be an array"))?
                    {
                        *path = path["components"].take();
                    }
                }
                map.insert("details".to_owned(), details);
                if view == "type_view" {
                    map.insert("view".to_owned(), json!("type"));
                }
                origin(map.get_mut("origin").unwrap(), true)?;
            }
            "sequence" => {
                sequence_payload(&mut payload, true)?;
            }
            "component_view" | "component_edge" | "lookup" => {
                component_payload(&mut payload, &tag, true)?;
            }
            "target_attachment" | "requirement" | "symbolic_input" | "generic_dependency"
            | "cause" => {
                origin(
                    payload
                        .get_mut("origin")
                        .ok_or_else(|| bad("missing record origin"))?,
                    true,
                )?;
                if tag == "symbolic_input" && payload["role"] == "type_role" {
                    payload["role"] = json!("type");
                }
            }
            "binding" | "call_argument" => {}
            "pending" => pending_payload(&mut payload, true)?,
            "expression" => {
                expression_payload(&mut payload, true)?;
            }
            "syntax" => {
                origin(
                    payload
                        .get_mut("origin")
                        .ok_or_else(|| bad("missing syntax origin"))?,
                    true,
                )?;
            }
            "value" => {
                let kind = payload["kind"]
                    .as_str()
                    .ok_or_else(|| bad("missing value kind"))?;
                let field = value_arm(kind)?;
                let value = payload
                    .get(field)
                    .filter(|value| !value.is_null())
                    .ok_or_else(|| bad("missing scalar value"))?
                    .clone();
                literal_payload(kind, &value)?;
                payload = if kind == "list_value" {
                    json!({"kind":"list","element_type":value["element_type"],"items":value["items"]})
                } else {
                    json!({"kind":kind,"value":value})
                };
            }
            _ => return Err(bad("unknown node tag")),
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
    version(&document)?;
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
        || !matches!(
            document["state"].as_str(),
            Some("complete" | "pending" | "failed")
        )
    {
        return Err(bad("this graph reader requires graph v2"));
    }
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
            || !matches!(
                root["state"].as_str(),
                Some("complete" | "pending" | "failed")
            )
        {
            return Err(bad("invalid library/world root state"));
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
                let mut declaration_keys = vec![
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
                ];
                declaration_keys.extend([
                    "owner",
                    "component_view",
                    "referent",
                    "role_owner",
                    "semantic_reference",
                ]);
                exact(&payload, &declaration_keys)?;
                let view = payload["view"]
                    .as_str()
                    .ok_or_else(|| bad("missing view"))?
                    .to_owned();
                let (native, arm, keys): (&str, &str, &[&str]) = match view.as_str() {
                    "type" => (
                        "type_view",
                        "type_details",
                        &["base_type", "requires", "fields"],
                    ),
                    "world" => (
                        "world",
                        "world",
                        &["declarations", "primary_view", "lookups"],
                    ),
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
                    "field" => (
                        "field",
                        "field",
                        &["declared_type", "default_expressions", "policy_expressions"],
                    ),
                    "callable" => (
                        "callable",
                        "callable",
                        &["parameters", "body", "implementation_kind"],
                    ),
                    "concept" => ("concept", "concept", &["condition"]),
                    "relation" => (
                        "relation",
                        "relation",
                        &["declared_row", "key_paths", "query", "forwarded_fields"],
                    ),
                    "declaration" => ("declaration", "", &[]),
                    _ => return Err(bad("unknown declaration view")),
                };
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
                if view == "relation" {
                    let paths = details["key_paths"]
                        .as_array_mut()
                        .ok_or_else(|| bad("relation keys must be an array"))?;
                    if paths.is_empty() {
                        return Err(bad("relation key paths must be nonempty"));
                    }
                    let mut seen = std::collections::BTreeSet::new();
                    for path in paths {
                        let components = path
                            .as_array()
                            .ok_or_else(|| bad("relation key path must be an array"))?;
                        if components.is_empty()
                            || components
                                .iter()
                                .any(|value| value.as_str().is_none_or(str::is_empty))
                            || !seen.insert(path.to_string())
                        {
                            return Err(bad(
                                "relation key paths must be unique nonempty name paths",
                            ));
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
                sequence_payload(&mut payload, false)?;
            }
            "component_view" | "component_edge" | "lookup" => {
                component_payload(&mut payload, &tag, false)?;
            }
            "expression" => {
                expression_payload(&mut payload, false)?;
            }
            "syntax" => {
                exact(
                    &payload,
                    &["tag", "form", "kind", "text", "children", "origin"],
                )?;
                origin(payload.get_mut("origin").unwrap(), false)?;
            }
            "target_attachment" => {
                exact(&payload, &["tag", "module", "owner_path", "origin"])?;
                origin(payload.get_mut("origin").unwrap(), false)?;
            }
            "requirement" | "symbolic_input" | "generic_dependency" | "cause" => {
                let keys: &[&str] = match tag.as_str() {
                    "requirement" => &["tag", "role", "expression", "origin"],
                    "symbolic_input" => &["tag", "formal", "role", "constraint", "origin"],
                    "generic_dependency" => &[
                        "tag",
                        "pending",
                        "symbolic_inputs",
                        "dependents",
                        "origin",
                        "causes",
                    ],
                    "cause" => &["tag", "kind", "label", "origin", "causes"],
                    _ => unreachable!(),
                };
                exact(&payload, keys)?;
                origin(payload.get_mut("origin").unwrap(), false)?;
                if tag == "symbolic_input" && payload["role"] == "type_role" {
                    return Err(bad("symbolic type role must use the JSON spelling type"));
                }
                if tag == "symbolic_input" && payload["role"] == "type" {
                    payload["role"] = json!("type_role");
                }
            }
            "call_argument" => {
                exact(&payload, &["tag", "label", "expression"])?;
            }
            "binding" => {
                exact(&payload, &["tag", "formal", "actual"])?;
            }
            "pending" => pending_payload(&mut payload, false)?,
            "value" => {
                if payload["kind"] == "list" {
                    exact(&payload, &["tag", "kind", "element_type", "items"])?;
                    let details =
                        json!({"element_type":payload["element_type"],"items":payload["items"]});
                    literal_payload("list_value", &details)?;
                    payload = json!({"kind":"list_value","list_value":details});
                } else {
                    exact(&payload, &["tag", "kind", "value"])?;
                    let kind = payload["kind"]
                        .as_str()
                        .ok_or_else(|| bad("missing value kind"))?;
                    if kind == "list_value" {
                        return Err(bad("list values must use the JSON spelling list"));
                    }
                    let field = value_arm(kind)?;
                    literal_payload(kind, &payload["value"])?;
                    payload = json!({"kind":kind,field:payload["value"]});
                }
            }
            _ => return Err(bad("unknown node tag")),
        }
        payload.as_object_mut().unwrap().remove("tag");
        *node = json!({"tag":tag.clone(),tag:payload});
    }
    refs(&mut document, false);
    Ok(document)
}

fn sequence_payload(payload: &mut Value, flat: bool) -> Result<(), Error> {
    let kind = if flat {
        &payload["representation"]
    } else {
        &payload["representation"]["kind"]
    }
    .as_str()
    .ok_or_else(|| bad("missing sequence representation"))?
    .to_owned();
    let keys: &[&str] = match kind.as_str() {
        "items" => &["items"],
        "slice" => &["source", "start"],
        "concat" => &["parts"],
        _ => return Err(bad("unknown sequence representation")),
    };
    if flat {
        let mut details = payload
            .get_mut(&kind)
            .filter(|value| !value.is_null())
            .ok_or_else(|| bad("missing sequence payload"))?
            .take();
        exact(&details, keys)?;
        for other in ["items", "slice", "concat"] {
            if !payload[other].is_null() {
                return Err(bad("mismatched sequence payload"));
            }
        }
        details
            .as_object_mut()
            .unwrap()
            .insert("kind".into(), json!(kind));
        *payload = json!({"length":payload["length"],"representation":details});
    } else {
        exact(payload, &["tag", "length", "representation"])?;
        let mut expected = vec!["kind"];
        expected.extend_from_slice(keys);
        exact(&payload["representation"], &expected)?;
        let mut details = payload["representation"].take();
        details.as_object_mut().unwrap().remove("kind");
        *payload = json!({"length":payload["length"],"representation":kind.clone(),kind:details});
    }
    Ok(())
}

fn pending_payload(payload: &mut Value, flat: bool) -> Result<(), Error> {
    let operation = payload["operation"]
        .as_str()
        .ok_or_else(|| bad("missing pending operation"))?
        .to_owned();
    let (arm, keys): (&str, &[&str]) = match operation.as_str() {
        "application" => ("application", &["family", "segments"]),
        "value" | "expansion" => ("evaluation", &["syntax", "bindings"]),
        "member" => ("member", &["receiver", "name"]),
        "index" => ("index", &["receiver", "index"]),
        _ => return Err(bad("unknown pending operation")),
    };
    origin(
        payload
            .get_mut("origin")
            .ok_or_else(|| bad("missing pending origin"))?,
        flat,
    )?;
    let mut details = if flat {
        let details = payload
            .as_object_mut()
            .unwrap()
            .remove(arm)
            .filter(|value| !value.is_null())
            .ok_or_else(|| bad("missing pending payload"))?;
        for other in ["application", "evaluation", "member", "index"] {
            if payload
                .as_object_mut()
                .unwrap()
                .remove(other)
                .is_some_and(|value| !value.is_null())
            {
                return Err(bad("mismatched pending payload"));
            }
        }
        details
    } else {
        exact(
            payload,
            &["tag", "operation", "symbolic_inputs", "origin", "details"],
        )?;
        payload.as_object_mut().unwrap().remove("details").unwrap()
    };
    exact(&details, keys)?;
    if operation == "application" {
        for segment in details["segments"]
            .as_array_mut()
            .ok_or_else(|| bad("pending segments must be an array"))?
        {
            let selected = match segment["kind"].as_str() {
                Some("known") => "items",
                Some("expansion") => "expansion",
                _ => return Err(bad("unknown pending segment kind")),
            };
            if flat {
                let other = if selected == "items" {
                    "expansion"
                } else {
                    "items"
                };
                if segment
                    .as_object_mut()
                    .unwrap()
                    .remove(other)
                    .is_some_and(|value| !value.is_null())
                {
                    return Err(bad("mismatched pending segment payload"));
                }
            }
            exact(segment, &["kind", selected])?;
        }
    }
    payload
        .as_object_mut()
        .unwrap()
        .insert(if flat { "details" } else { arm }.to_owned(), details);
    Ok(())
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

fn expression_payload(payload: &mut Value, flat: bool) -> Result<(), Error> {
    let view = payload["view"]
        .as_str()
        .ok_or_else(|| bad("missing expression view"))?
        .to_owned();
    let (arm, keys): (&str, &[&str]) = match view.as_str() {
        "structural" => ("", &[]),
        "name" => ("name_details", &["referenced_declaration"]),
        "call" => ("call", &["callee", "arguments"]),
        "literal" => ("literal", &["value"]),
        "validation_input" => ("validation_input", &["validation_owner"]),
        "concept_application" => ("concept_application", &["concept", "arguments"]),
        _ => return Err(bad("unsupported expression view")),
    };
    if flat {
        let map = payload
            .as_object_mut()
            .ok_or_else(|| bad("invalid expression"))?;
        let details = if arm.is_empty() {
            json!({})
        } else {
            map.remove(arm)
                .filter(|value| !value.is_null())
                .ok_or_else(|| bad("missing expression details"))?
        };
        for other in [
            "name_details",
            "call",
            "concept_application",
            "literal",
            "validation_input",
        ] {
            if map.remove(other).is_some_and(|value| !value.is_null()) {
                return Err(bad("mismatched expression details"));
            }
        }
        map.insert("details".to_owned(), details);
    } else {
        exact(
            payload,
            &[
                "tag",
                "view",
                "syntax_kind",
                "children",
                "result_type",
                "syntax",
                "details",
            ],
        )?;
        exact(&payload["details"], keys)?;
        let map = payload.as_object_mut().unwrap();
        let details = map.remove("details").unwrap();
        if !arm.is_empty() {
            map.insert(arm.to_owned(), details);
        }
    }
    Ok(())
}

fn version(document: &Value) -> Result<(), Error> {
    if document["version"].as_i64() != Some(2) {
        return Err(bad("unsupported graph version; expected 2"));
    }
    Ok(())
}

fn component_payload(payload: &mut Value, tag: &str, flat: bool) -> Result<(), Error> {
    let mut keys = match tag {
        "component_view" => vec![
            "role",
            "component",
            "facade",
            "definition",
            "bindings",
            "members",
            "edges",
            "lexical_scopes",
            "projection_of",
            "projection_members",
            "member_lookup_status",
        ],
        "component_edge" => vec![
            "source_view",
            "target_view",
            "role",
            "alias",
            "visibility",
            "origin",
            "binding_formal",
        ],
        "lookup" => vec![
            "root_world",
            "context_view",
            "mode",
            "path",
            "outcome",
            "selected_source",
            "target",
            "continuation_view",
            "candidates",
            "unavailable_reason",
        ],
        _ => return Err(bad("unknown component metadata tag")),
    };
    if !flat {
        keys.push("tag");
    }
    exact(payload, &keys)?;
    if tag == "component_view" {
        let scopes = payload["lexical_scopes"]
            .as_array()
            .ok_or_else(|| bad("lexical_scopes must be an array"))?;
        for scope in scopes {
            exact(scope, &["members", "bindings"])?;
        }
        let projections = payload["projection_members"]
            .as_array()
            .ok_or_else(|| bad("projection_members must be an array"))?;
        for member in projections {
            exact(member, &["name", "public_sources"])?;
        }
    }
    if tag == "component_edge" {
        origin(payload.get_mut("origin").unwrap(), flat)?;
    }
    Ok(())
}

fn value_arm(kind: &str) -> Result<&'static str, Error> {
    match kind {
        "integer" => Ok("integer_value"),
        "boolean" => Ok("boolean_value"),
        "text" => Ok("text_value"),
        "list_value" => Ok("list_value"),
        "decimal_literal" => Ok("decimal_literal"),
        "null_literal" => Ok("null_literal"),
        _ => Err(bad("unknown value kind")),
    }
}

fn literal_payload(kind: &str, value: &Value) -> Result<(), Error> {
    match kind {
        "list_value" => {
            exact(value, &["element_type", "items"])?;
            exact(&value["element_type"], &["scalar_kind", "list_depth"])?;
            let depth = value["element_type"]["list_depth"]
                .as_str()
                .ok_or_else(|| bad("list depth must be a canonical nonnegative decimal string"))?;
            if depth.is_empty()
                || !depth.bytes().all(|byte| byte.is_ascii_digit())
                || (depth.len() > 1 && depth.starts_with('0'))
            {
                return Err(bad(
                    "list depth must be a canonical nonnegative decimal string",
                ));
            }
            Ok(())
        }
        "decimal_literal" => exact(value, &["sign", "coefficient", "exponent"]),
        "null_literal" => exact(value, &[]),
        _ => Ok(()),
    }
}
