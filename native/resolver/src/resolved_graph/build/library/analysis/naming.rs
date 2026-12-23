//! Naming is a read-only projection of the selected graph. Only the caller
//! can publish a proposal. No mapping is adopted or backend contacted here.
use super::*;
use sha2::{Digest, Sha256};

fn hash(text: &str) -> String {
    format!("{:x}", Sha256::digest(text.as_bytes()))
}
fn digest(data: Json) -> String {
    format!("sha256:{}", hash(&data.to_string()))
}
fn literal(word: &str) -> Json {
    serde_json::from_str(word).unwrap_or(Json::Null)
}
fn words(at: &Value) -> Vec<&str> {
    descendant_tokens(at).map(|t| t.text.as_str()).collect()
}
fn quoted(value: &Json) -> String {
    if value.is_null() {
        "none".into()
    } else {
        value.to_string()
    }
}

fn render(name: &str, header: &Json, entries: &[Json]) -> String {
    let mut text = format!(
        "export renamer {name} {{\n    format \"garns.renamer\" version 1\n    state proposed\n    target mainDeployment\n    lowerer {} mapping version 1\n    backend {}\n    namespace {}\n    proposal {}\n    baseline {{\n        mode {}\n",
        header["lowerer"],
        header["backend"].as_str().unwrap(),
        header["namespace"],
        header["destination"],
        header["mode"].as_str().unwrap()
    );
    for key in ["accepted", "applied", "physical", "model", "binding"] {
        text.push_str(&format!("        {key} {}\n", quoted(&header[key])));
    }
    text.push_str("    }\n");
    for entry in entries {
        text.push_str(&format!("    rename {} {{\n        state {}\n        object {}\n        property {} = {}\n    }}\n",entry["path"].as_str().unwrap(),entry["state"].as_str().unwrap(),quoted(&entry["object"]),entry["property"],quoted(&entry["value"])));
    }
    text.push_str("}\n");
    text
}

fn valid(backend: &str, field: bool, name: &str) -> bool {
    !name.is_empty()
        && !name.contains('\0')
        && match backend {
            "postgresql" => name.len() <= 63,
            "sqlite" => field || !name.to_ascii_lowercase().starts_with("sqlite_"),
            "mongodb" => {
                !name.contains('$')
                    && if field {
                        !name.contains('.')
                    } else {
                        !name.starts_with("system.")
                    }
            }
            _ => false,
        }
}
fn suggest(path: &str, field: bool, backend: &str, attempt: usize) -> String {
    let source = if field {
        path.rsplit('.').next().unwrap()
    } else {
        path.split_once('.').unwrap().1
    };
    let mut name = source
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect::<String>()
        .trim_matches('_')
        .to_owned();
    if name.is_empty() {
        name = if field { "field" } else { "relation" }.into();
    }
    if backend == "sqlite" && name.starts_with("sqlite_") {
        name.insert_str(0, "garns_");
    }
    if attempt > 0 || name.len() > 63 {
        name.truncate(50);
        name.push('_');
        name.push_str(
            &hash(&if attempt == 0 {
                path.to_owned()
            } else {
                format!("{path}{attempt}")
            })[..12],
        );
    }
    name
}

impl Library<'_> {
    pub(super) fn attachment(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        path: Vec<String>,
        walk: &mut Walk,
    ) {
        self.check_attachment(id, env, Some((path, walk)));
    }

    pub(in crate::resolved_graph::build::library) fn check_attachment(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        mut selected: Option<(Vec<String>, &mut Walk)>,
    ) {
        let s = self.session.core.symbol(id);
        let g = self.session.core.grammar();
        let mut todo = vec![s.origin.node().unwrap()];
        let scope = s.scope;
        while let Some(node) = todo.pop() {
            match g.rule(node) {
                "target_scope_clause" | "target_name_clause" => {
                    let Some(ty) = g.first(node, "type_ref") else {
                        continue;
                    };
                    let resolved = self
                        .session
                        .resolve_scheduled(ty, scope, env)
                        .and_then(|t| {
                            let t = self.session.store.unalias(t);
                            if matches!(self.session.store.term(t), Term::Family { .. }) {
                                self.session.apply_scheduled(t, ty, scope, env)
                            } else {
                                Ok(t)
                            }
                        });
                    match resolved {
                        Err(d) => self.record(id, d),
                        Ok(t) => {
                            let t = self.session.store.unalias(t);
                            if selected.is_none() {
                                match *self.session.store.term(t) {
                                    Term::Variable { symbol, .. } => {
                                        if !matches!(&self.session.core.symbol(symbol).entity, Entity::Formal(f)
                                            if matches!(f.role, crate::declarations::model::FormalRole::Module))
                                        {
                                            self.fail(
                                                id,
                                                node,
                                                "E_TARGET_MODULE",
                                                "target metadata requires a module parameter",
                                            );
                                        }
                                        continue;
                                    }
                                    Term::Member { .. }
                                        if self.session.store.contains_dependent(t) =>
                                    {
                                        continue;
                                    }
                                    Term::PendingApplication { family, .. }
                                    | Term::Application { family, .. }
                                        if self.session.store.contains_dependent(t)
                                            && self.row(family, env).is_some_and(|(id, _)| {
                                                self.session.core.symbol(id).kind() == Kind::Module
                                            }) =>
                                    {
                                        continue;
                                    }
                                    _ => {}
                                }
                            }
                            if !matches!(self.session.store.term(t), Term::Component { .. })
                                && let Some((module, bound)) = context(&mut self.session, t)
                                && self.session.core.symbol(module).kind() == Kind::Module
                            {
                                let Some((path, walk)) = selected.as_mut() else {
                                    continue;
                                };
                                let mut arguments = vec![];
                                for &formal in &self.session.core.symbol(module).formals {
                                    if let Some(value) = self.session.store.binding(bound, formal) {
                                        arguments.push(
                                            self.session
                                                .constant_value(value)
                                                .map(constant)
                                                .unwrap_or_else(|| {
                                                    self.describe(value, 0, &mut HashSet::new())
                                                }),
                                        );
                                    }
                                }
                                let (line, column) = position(node);
                                let origin = match super::super::super::application::syntax(
                                    g,
                                    node,
                                    &self.session.core.note(id).file,
                                ) {
                                    Ok(s) => s.origin,
                                    Err(_) => {
                                        self.fail(
                                            id,
                                            node,
                                            "E_TARGET_MODULE",
                                            "missing attachment origin",
                                        );
                                        continue;
                                    }
                                };
                                self.retained
                                    .attachments
                                    .insert(path.clone(), (id, t, origin));
                                walk.attachments.push(json!({"role":g.rule(node),"owner_path":path,"module":self.session.core.symbol(module).name,"arguments":arguments,"origin":{"file":self.session.core.note(id).file,"line":line,"column":column}}));
                            } else {
                                self.fail(
                                    id,
                                    node,
                                    "E_TARGET_MODULE",
                                    "target metadata requires a module definition",
                                );
                            }
                        }
                    }
                }
                "create_decl"
                | "resource_decl"
                | "resource_extent"
                | "conformed_resource_extent" => todo.extend(nodes(node)),
                _ => {}
            }
        }
    }

    pub(super) fn proposal(
        &mut self,
        id: SymbolId,
        walk: &Walk,
        trees: &[(String, Value)],
    ) -> Option<Json> {
        let s = self.session.core.symbol(id);
        let name = s.name.clone();
        let at = s.origin.node()?;
        let g = self.session.core.grammar();
        let source = self.session.core.note(id).file;
        // The grammar accepts escape sequences before JSON scalar decoding.
        // An invalid quoted value must never become an explicit none.
        if descendant_tokens(at)
            .any(|t| t.text.starts_with('"') && serde_json::from_str::<String>(&t.text).is_err())
        {
            self.fail(id, at, "E_RENAMER_FORMAT", "invalid string in renamer");
            return None;
        }
        let [store] = walk.stores.as_slice() else {
            self.fail(id, at, "E_RENAMER_BACKEND", "expected exactly one store");
            return None;
        };
        let [backend, version] = store.as_slice() else {
            self.fail(id, at, "E_RENAMER_BACKEND", "malformed backend");
            return None;
        };
        let (namespace, relation, field) = match backend.as_str() {
            "postgresql" => ("public", "relation.table_name", "field.column_name"),
            "sqlite" => ("main", "relation.table_name", "field.column_name"),
            "mongodb" => ("default", "relation.collection_name", "field.document_name"),
            _ => {
                self.fail(id, at, "E_RENAMER_BACKEND", "unknown naming contract");
                return None;
            }
        };
        let destination = literal(words(g.first(at, "renamer_proposal_destination")?).get(1)?);
        let dest = destination.as_str().unwrap_or_default();
        let output = files::import_key(&source, dest);
        if dest.is_empty()
            || dest.contains('\0')
            || trees.iter().any(|(p, _)| files::key(p) == output)
        {
            self.fail(id, at, "E_RENAMER_OUTPUT", "invalid proposal destination");
            return None;
        }
        let lowerer = format!("garns.{backend}");
        let mut header = json!({"backend":backend,"namespace":namespace,"destination":destination,"mode":"bootstrap","lowerer":lowerer,"binding":format!("naming:{}",digest(json!([source,"mainDeployment",store,namespace])))});
        let mut accepted = false;
        let mut fatal = false;
        if let Some(baseline) = g.first(at, "renamer_baseline") {
            let direct: Vec<_> = crate::cst::child_tokens(at)
                .map(|t| t.text.as_str())
                .collect();
            let property = |key: &str| {
                direct
                    .iter()
                    .position(|&w| w == key)
                    .and_then(|i| direct.get(i + 1))
                    .copied()
                    .unwrap_or("")
            };
            let paths: Vec<String> = g.named(at, "path").map(|p| words(p).concat()).collect();
            if literal(property("format")) != "garns.renamer"
                || direct
                    .iter()
                    .enumerate()
                    .any(|(i, w)| *w == "version" && direct.get(i + 1) != Some(&"1"))
            {
                self.fail(id, at, "E_RENAMER_FORMAT", "unsupported mapping version");
                fatal = true;
            }
            if paths != ["mainDeployment", backend.as_str()]
                || literal(property("lowerer")) != lowerer
            {
                self.fail(
                    id,
                    at,
                    "E_RENAMER_BACKEND",
                    "mapping does not match deployment",
                );
                // Property and collision rules depend on this backend.
                return None;
            }
            accepted = g.first(at, "renamer_file_state").and_then(first_text) == Some("accepted");
            header["namespace"] = literal(property("namespace"));
            let tokens = words(baseline);
            for key in [
                "accepted", "applied", "physical", "model", "binding", "mode",
            ] {
                if let Some(i) = tokens.iter().position(|&v| v == key)
                    && let Some(v) = tokens.get(i + 1)
                {
                    header[key] = if key == "mode" { json!(v) } else { literal(v) };
                }
            }
            if !valid(backend, true, header["namespace"].as_str().unwrap_or(""))
                || header["binding"].as_str().is_none_or(str::is_empty)
                || ["accepted", "applied", "physical"]
                    .iter()
                    .any(|k| header[*k].is_null() != (header["mode"] == "bootstrap"))
            {
                self.fail(
                    id,
                    at,
                    "E_RENAMER_BASELINE",
                    "invalid namespace, binding or predecessor pins",
                );
                fatal = true;
            }
            if !accepted {
                self.fail(
                    id,
                    at,
                    "E_RENAMER_PROPOSED",
                    "proposed mapping requires review",
                );
            }
        }
        let mut inventory = BTreeMap::new();
        let mut aliases = BTreeMap::new();
        for check in &walk.relations {
            let selected = &check["relation"];
            if selected["kind"] != "target" {
                continue;
            }
            let mut parts: Vec<String> = serde_json::from_value(selected["path"].clone()).ok()?;
            if parts.first().is_none_or(|p| p != "mainDeployment") {
                parts.insert(0, "mainDeployment".into());
            }
            let base = parts.join(".");
            if inventory
                .insert(base.clone(), (false, selected.clone()))
                .is_some()
            {
                self.fail(id, at, "E_INHERITANCE_NAME", "ambiguous storage path");
                return None;
            }
            for item in check["data_contracts"][0]["fields"].as_array()? {
                let mut selection = item["selection"].clone();
                let owner = selected["reference_id"].as_str()?.to_owned();
                let field = selection["reference_id"].as_str()?.to_owned();
                let handle = format!("{owner}:{field}");
                self.references
                    .composites
                    .insert(handle.clone(), (owner, field));
                selection["reference_id"] = json!(handle);
                inventory.insert(
                    format!("{base}.{}", item["name"].as_str()?),
                    (true, selection),
                );
            }
        }
        for (original, alias) in &walk.aliases {
            let prefix = format!("mainDeployment.{}.", original.join("."));
            for path in inventory.keys() {
                if let Some(suffix) = path.strip_prefix(&prefix) {
                    aliases.insert(
                        format!("mainDeployment.{}.{suffix}", alias.join(".")),
                        path.clone(),
                    );
                }
            }
        }
        let mut entries = vec![];
        let mut anchors = HashSet::new();
        let mut occupied = HashSet::new();
        let mut used = HashSet::new();
        let mut missing = false;
        let collision = |path: &str, is_field: bool, value: &str| {
            (
                if is_field {
                    path.rsplit_once('.').unwrap().0.to_owned()
                } else {
                    String::new()
                },
                if backend == "sqlite" {
                    value.to_ascii_lowercase()
                } else {
                    value.to_owned()
                },
            )
        };
        for node in g.named(at, "rename_entry") {
            let path = words(g.first(node, "renamer_path")?).concat();
            let state = nodes(node).find(|c| !g.is(c, "renamer_path"))?;
            let tokens = words(state);
            let mut entry = json!({"path":path,"state":tokens.get(1)?,"object":literal(tokens.get(3)?),"property":literal(tokens.get(5)?),"value":literal(tokens.get(7)?)});
            let key = aliases.get(&path).unwrap_or(&path);
            let is_field = entry["property"] == field;
            if (!is_field && entry["property"] != relation)
                || inventory.get(key).is_some_and(|(f, _)| *f != is_field)
                || entry["value"]
                    .as_str()
                    .is_some_and(|v| !valid(backend, is_field, v))
            {
                self.fail(
                    id,
                    node,
                    "E_RENAMER_PROPERTY",
                    "invalid naming property or physical name",
                );
                fatal = true;
            }
            if !used.insert(key.clone()) {
                self.fail(id, node, "E_RENAMER_DUPLICATE", "duplicate mapping");
                fatal = true;
                continue;
            }
            if let Some(anchor) = entry["object"].as_str()
                && (anchor.is_empty() || !anchors.insert(anchor.to_owned()))
            {
                self.fail(id, node, "E_RENAMER_IDENTITY", "invalid or reused anchor");
                fatal = true;
            }
            if let Some(value) = entry["value"].as_str()
                && !occupied.insert(collision(key, is_field, value))
            {
                self.fail(id, node, "E_RENAMER_COLLISION", "physical name collision");
                fatal = true;
            }
            if let Some((_, selection)) = inventory.get(key) {
                entry["selection"] = selection.clone();
                missing |= entry["state"] != "resolved";
                if entry["state"] == "unmapped" {
                    if entry["value"].is_null() {
                        entry["value"] = json!(
                            (0..)
                                .map(|i| suggest(&path, is_field, backend, i))
                                .find(|v| occupied.insert(collision(key, is_field, v)))?
                        );
                    }
                    if entry["object"].is_null() {
                        let kind = if is_field { "field" } else { "relation" };
                        entry["object"] = json!(
                            (0..)
                                .map(|i| format!(
                                    "{kind}:{}",
                                    hash(&json!([header["binding"], path, kind, i]).to_string())
                                ))
                                .find(|v| anchors.insert(v.clone()))?
                        );
                    }
                }
            } else {
                self.fail(
                    id,
                    node,
                    "E_RENAMER_PATH",
                    "mapping path no longer resolves",
                );
                entry["state"] = if entry["object"].is_null() || entry["value"].is_null() {
                    json!("unmapped")
                } else {
                    json!("unresolved")
                };
                accepted = false;
            }
            entries.push(entry);
        }
        let previous = header["model"].clone();
        header["model"] = json!(digest(json!(inventory)));
        for (path, (is_field, selection)) in inventory {
            if used.contains(&path) {
                continue;
            }
            missing = true;
            let kind = if is_field { "field" } else { "relation" };
            let value = (0..)
                .map(|i| suggest(&path, is_field, backend, i))
                .find(|v| occupied.insert(collision(&path, is_field, v)))?;
            let object = (0..)
                .map(|i| {
                    format!(
                        "{kind}:{}",
                        hash(&json!([header["binding"], path, kind, i]).to_string())
                    )
                })
                .find(|v| anchors.insert(v.clone()))?;
            entries.push(json!({"path":path,"selection":selection,"state":"unmapped","object":object,"property":if is_field{field}else{relation},"value":value}));
        }
        if missing {
            self.fail(id, at, "E_RENAMER_INCOMPLETE", "mapping requires review");
        }
        Some(
            json!({"target":"mainDeployment","renamer":name,"source":source,"destination":output,"backend":backend,"backend_version":version,"naming_valid":accepted&&!fatal&&!missing,"baseline_verified":false,"lowering_verified":false,"previous_model":previous,"entries":entries,"writable":!fatal,"text":render(&name,&header,&entries)}),
        )
    }
}
