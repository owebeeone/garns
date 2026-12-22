//! Render references only after the consumer-local coverage walks finish.
//! Internal handles identify checked facts and never enter the published digest.
use super::*;
use crate::declarations::references::{Step, spine};
use sha2::{Digest, Sha256};
use std::cell::RefCell;

// A member use begins at its suffix, including the separating dot.
pub(in crate::resolved_graph::build::library) fn access_position(at: &Value) -> (usize, usize) {
    let mut site = None;
    for token in descendant_tokens(at) {
        if matches!(token.text.as_str(), "(" | "{" | "[") {
            break;
        }
        if token.text == "."
            || site.is_none()
            || matches!(first_text(at), Some("enqueue" | "remove")) && site == Some(position(at))
        {
            site = Some((token.span.start.line, token.span.start.column));
        }
    }
    site.unwrap_or_else(|| position(at))
}

#[derive(Default)]
pub(in crate::resolved_graph::build::library) struct Sources {
    pub(super) selections: RefCell<BTreeMap<String, (SymbolId, EnvironmentId)>>,
    pub(super) methods: BTreeMap<String, (String, SymbolId, EnvironmentId)>,
    pub(super) composites: BTreeMap<String, (String, String)>,
    pub(super) actuals: BTreeSet<(String, String, usize, String)>,
    pub(super) shapes: BTreeMap<String, BTreeMap<String, TermId>>,
    terms: BTreeMap<String, TermId>,
}

impl Sources {
    pub(super) fn term(&mut self, t: TermId) -> Json {
        let handle = format!("term:{t:?}");
        self.terms.insert(handle.clone(), t);
        json!({"reference_id":handle})
    }
}

// Historical identity wire encoding uses ASCII JSON, sorted keys and spaces.
fn canonical(v: &Json) -> String {
    match v {
        Json::Array(a) => format!(
            "[{}]",
            a.iter().map(canonical).collect::<Vec<_>>().join(", ")
        ),
        Json::Object(o) => {
            let mut fields = o.iter().collect::<Vec<_>>();
            fields.sort_by_key(|(k, _)| *k);
            format!(
                "{{{}}}",
                fields
                    .into_iter()
                    .map(|(k, v)| format!("{}: {}", canonical(&json!(k)), canonical(v)))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        }
        _ => {
            use std::fmt::Write;
            let mut s = String::new();
            for u in v.to_string().encode_utf16() {
                if u < 127 {
                    s.push(u as u8 as char);
                } else {
                    write!(s, "\\u{u:04x}").unwrap();
                }
            }
            s
        }
    }
}

#[derive(Default)]
struct Table {
    rows: BTreeMap<String, Json>,
    labels: BTreeMap<String, Vec<Json>>,
    terms: Map<TermId, String>,
}
impl Table {
    fn label(&self, key: &str) -> String {
        let row = &self.rows[key];
        let name = row["name"].as_str().unwrap();
        let args = row["arguments"].as_array().unwrap();
        if args.is_empty() {
            return name.to_owned();
        }
        let labels = args
            .iter()
            .map(|a| self.label(a.as_str().unwrap()))
            .collect::<Vec<_>>();
        if name == "type_union" {
            return labels.join(" | ");
        }
        format!("{name}<{}>", labels.join(", "))
    }

    fn insert(&mut self, name: &str, kind: &str, identity: Json) -> String {
        let key = format!("{:x}", Sha256::digest(canonical(&identity)));
        self.rows.entry(key.clone()).or_insert_with(|| {
            let mut row = identity;
            row["name"] = json!(name);
            row["kind"] = json!(kind);
            row["reference_id"] = json!(key);
            row["provenance"] = json!([]);
            row
        });
        key
    }
}

impl Library<'_> {
    fn uid(&self, id: SymbolId) -> String {
        let sym = self.session.core.symbol(id);
        let (file, offset) = match sym.origin.node() {
            Some(node) => (
                self.session.core.note(id).file,
                descendant_tokens(node)
                    .next()
                    .map_or(0, |t| t.span.start.offset),
            ),
            None => ("<builtin>".to_owned(), 0),
        };
        format!("{file}:{offset}:{}:{}", sym.kind().as_str(), sym.name)
    }

    fn report_term(&self, t: TermId, table: &mut Table) -> String {
        let store = &self.session.store;
        let t = store.unalias(t);
        if let Some(key) = table.terms.get(&t) {
            return key.clone();
        }
        let empty = store.empty_environment();
        let plain = |uid: String, args: Vec<String>| json!({"declaration":uid,"instance":[],"surface":false,"arguments":args,"bindings":{},"role_owner":null});
        let key = match *store.term(t) {
            Term::Declared { reference, .. } => self.report_term(reference, table),
            Term::Nominal { symbol, .. } | Term::Variable { symbol, .. } => {
                self.report_symbol(symbol, empty, None, table)
            }
            Term::Bound {
                symbol,
                environment,
                ..
            }
            | Term::Family {
                symbol,
                environment,
                ..
            } => self.report_symbol(symbol, environment, None, table),
            Term::Application {
                family, arguments, ..
            } => {
                let base = self.report_term(family, table);
                let args = store
                    .elements(arguments)
                    .map(|a| self.report_term(a, table))
                    .collect::<Vec<_>>();
                let mut row = table.rows[&base].clone();
                let obj = row.as_object_mut().unwrap();
                let name = obj.remove("name").unwrap();
                let kind = obj.remove("kind").unwrap();
                obj.remove("reference_id");
                obj.remove("provenance");
                if let Some((symbol, _)) = self.row(family, empty) {
                    for (&formal, value) in
                        self.session.core.symbol(symbol).formals.iter().zip(&args)
                    {
                        row["bindings"][self.uid(formal)] = json!(value);
                    }
                }
                row["arguments"] = json!(args);
                table.insert(name.as_str().unwrap(), kind.as_str().unwrap(), row)
            }
            Term::Constant { .. } => {
                let value = self.session.constant_value(t).expect("checked constant");
                table.insert(
                    "<constant>",
                    "value",
                    plain(format!("constant:{}", constant_key(value)), vec![]),
                )
            }
            Term::Pack(p) => {
                let args = store
                    .elements(p)
                    .map(|a| self.report_term(a, table))
                    .collect();
                table.insert("pack", "pack", plain("<builtin>:0:pack".into(), args))
            }
            Term::Component { instance, .. } => {
                let k = store.instance_key(instance);
                let mut sites = store.creation_sites(k.creation).collect::<Vec<_>>();
                sites.reverse();
                let base = self.report_symbol(k.declaration, k.environment, None, table);
                let mut row = plain(self.uid(k.declaration), vec![]);
                row["bindings"] = table.rows[&base]["bindings"].clone();
                row["instance"] = json!(sites.iter().map(|i| self.uid(*i)).collect::<Vec<_>>());
                row["surface"] = json!(k.surface);
                let sym = self.session.core.symbol(k.declaration);
                table.insert(&sym.name, sym.kind().as_str(), row)
            }
            Term::Surface(child) => {
                let target = self.report_term(child, table);
                let mut row = plain("<builtin>:0:surface".into(), vec![target]);
                row["surface"] = json!(true);
                table.insert("surface", "surface", row)
            }
            Term::FamilyView { family, formal, .. } => {
                let target = self.report_term(family, table);
                table.insert(
                    &self.session.core.symbol(formal).name,
                    "family_view",
                    plain(self.uid(formal), vec![target]),
                )
            }
            _ => table.insert("pending", "pending", plain("<pending>".into(), vec![])),
        };
        table.terms.insert(t, key.clone());
        key
    }

    fn argument_site(
        &self,
        sites: &[SymbolId],
        parent: SymbolId,
        index: usize,
    ) -> Option<(String, usize)> {
        let core = &self.session.core;
        let g = core.grammar();
        let owner = core.symbol(parent);
        for &creator in sites.iter().rev() {
            let Some(at) = core.symbol(creator).origin.node() else {
                continue;
            };
            let Some(ty) = g.first(at, "type_ref") else {
                continue;
            };
            let Ok(Some(path)) = spine(g, ty) else {
                continue;
            };
            let Some((Step::Bracket { arguments, .. }, prefix)) = path.steps.split_last() else {
                continue;
            };
            let name = match prefix.last() {
                Some(Step::Member { name, .. }) => Some(*name),
                None => path.name,
                _ => None,
            };
            if name == Some(owner.name.as_str())
                && index < arguments.len()
                && arguments.len() <= owner.formals.len()
            {
                return Some((core.note(creator).file, position(arguments[index]).0));
            }
        }
        None
    }

    fn report_symbol(
        &self,
        id: SymbolId,
        env: EnvironmentId,
        owner: Option<&str>,
        table: &mut Table,
    ) -> String {
        let core = &self.session.core;
        let sym = core.symbol(id);
        let sites = self.sites(env);
        let instance = sites.iter().map(|&i| self.uid(i)).collect::<Vec<_>>();
        let mut owners = vec![id];
        while let ScopeRole::Owned(parent) =
            core.scope(core.symbol(*owners.last().unwrap()).scope).role
        {
            owners.push(parent);
        }
        let mut bindings = BTreeMap::new();
        let mut labels = vec![];
        for parent in owners.into_iter().rev() {
            let scope = core.symbol(parent);
            for (index, &formal) in scope.formals.iter().enumerate() {
                if let Some(t) = self.session.store.binding(env, formal) {
                    let key = self.report_term(t, table);
                    bindings.insert(self.uid(formal), key.clone());
                    let param = format!("{}.{}", scope.name, core.symbol(formal).name);
                    if let Some((file, line)) = self.argument_site(&sites, parent, index) {
                        let site =
                            json!({"file":file,"line":line,"argument":format!("argument {param}")});
                        let origins = table.rows.get_mut(&key).unwrap()["provenance"]
                            .as_array_mut()
                            .unwrap();
                        if !origins.contains(&site) {
                            origins.push(site);
                        }
                    }
                    labels
                        .push(json!({"parameter":param,"label":table.label(&key),"selection":key}));
                }
            }
        }
        let key=table.insert(&sym.name,sym.kind().as_str(),json!({"declaration":self.uid(id),"instance":instance,"surface":false,"arguments":[],"bindings":bindings,"role_owner":owner}));
        table.labels.insert(key.clone(), labels);
        key
    }

    pub(super) fn publish_references(&self, report: &mut Json) {
        let mut table = Table::default();
        let mut ids = BTreeMap::new();
        let selections = self.references.selections.borrow();
        for (handle, &(id, env)) in selections.iter() {
            ids.insert(
                handle.clone(),
                self.report_symbol(id, env, None, &mut table),
            );
        }
        for (handle, &term) in &self.references.terms {
            ids.insert(handle.clone(), self.report_term(term, &mut table));
        }
        for (handle, fields) in &self.references.shapes {
            let labels = fields.keys().collect::<Vec<_>>();
            let args = fields
                .values()
                .map(|t| self.report_term(*t, &mut table))
                .collect::<Vec<_>>();
            let shape = table.insert(&format!("{{{}}}", labels.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ")), "record",
                json!({"declaration":format!("<structural>:{labels:?}"), "arguments":args, "bindings":{}, "instance":[], "surface":false,"role_owner":null}));
            let list = self.session.core.intrinsic("list").unwrap();
            let key = table.insert("list", "builtin_type", json!({"declaration":self.uid(list),"arguments":[shape],"bindings":{},"instance":[],"surface":false,"role_owner":null}));
            ids.insert(handle.clone(), key);
        }
        for (handle, (owner, id, env)) in &self.references.methods {
            let target = self.report_symbol(*id, *env, Some(&ids[owner]), &mut table);
            ids.insert(handle.clone(), target);
        }
        for (handle, (owner, field)) in &self.references.composites {
            let parent = &ids[owner];
            let base = if field == "key" {
                parent.clone()
            } else if let Some(key) = ids.get(field) {
                key.clone()
            } else {
                continue;
            };
            let mut row = table.rows[&base].clone();
            if field == "key" {
                row["declaration"] = json!(format!("{}:key", row["declaration"].as_str().unwrap()));
                row["name"] = json!("key");
                row["kind"] = json!("field");
            }
            let name = row["name"].as_str().unwrap().to_owned();
            let kind = row["kind"].as_str().unwrap().to_owned();
            for k in ["name", "kind", "reference_id", "provenance"] {
                row.as_object_mut().unwrap().remove(k);
            }
            row["role_owner"] = json!(parent);
            ids.insert(handle.clone(), table.insert(&name, &kind, row));
        }
        report
            .as_object_mut()
            .unwrap()
            .remove("relation_references");
        for (handle, file, line, argument) in &self.references.actuals {
            let origins = table.rows.get_mut(&ids[handle]).unwrap()["provenance"]
                .as_array_mut()
                .unwrap();
            let site = json!({"file":file,"line":line,"argument":argument});
            if !origins.contains(&site) {
                origins.push(site);
            }
        }
        for row in table.rows.values_mut() {
            row["provenance"].as_array_mut().unwrap().sort_by(|a, b| {
                let key = |r: &Json| {
                    (
                        r["file"].to_string(),
                        r["line"].as_u64(),
                        r["argument"].to_string(),
                    )
                };
                key(a).cmp(&key(b))
            });
        }
        project(report, &ids, &table);
        if let Some(edges) = report.get_mut("reference_edges").and_then(Json::as_array_mut) {
            let mut seen = BTreeSet::new();
            edges.retain(|edge| {
                seen.insert((
                    edge["origin"]["reference_id"].as_str().unwrap().to_owned(),
                    edge["target"]["reference_id"].as_str().unwrap().to_owned(),
                ))
            });
        }
        report["relation_references"] = json!(table.rows);
    }
}

fn project(v: &mut Json, ids: &BTreeMap<String, String>, table: &Table) {
    match v {
        Json::Array(a) => {
            for child in a {
                project(child, ids, table);
            }
        }
        Json::Object(obj) => {
            if let Some(handle) = obj.get("reference_id").and_then(Json::as_str) {
                if let Some(key) = ids.get(handle) {
                    obj.extend(table.rows[key].as_object().unwrap().clone());
                }
                return;
            }
            for child in obj.values_mut() {
                project(child, ids, table);
            }
            if obj.contains_key("label")
                && obj.contains_key("selection")
                && let Some(key) = obj["selection"]["reference_id"].as_str()
            {
                obj.insert("label".into(), json!(table.label(key)));
            }
            if obj.contains_key("signature")
                || obj.contains_key("targets") && !obj.contains_key("accessed")
            {
                let target = obj.get("target").or_else(|| obj.get("selection"));
                if let Some(key) = target.and_then(|t| t["reference_id"].as_str()) {
                    let mut labels = table.labels.get(key).cloned().unwrap_or_default();
                    for binding in &mut labels {
                        binding["selection"] =
                            table.rows[binding["selection"].as_str().unwrap()].clone();
                    }
                    let name = target.unwrap()["name"].as_str().unwrap().to_owned();
                    if let Some(signature) = obj.get_mut("signature").filter(|s| s.is_object()) {
                        let params = signature["parameters"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(|p| {
                                format!(
                                    "{}: {}",
                                    p["name"].as_str().unwrap(),
                                    p["label"].as_str().unwrap()
                                )
                            })
                            .collect::<Vec<_>>()
                            .join(", ");
                        let mut label = format!("{name}({params})");
                        if let Some(result) = signature["result"]["label"].as_str() {
                            label.push_str(&format!(": {result}"));
                        }
                        signature["label"] = json!(label);
                    }
                    obj.insert("bindings".into(), json!(labels));
                    obj.entry("signature").or_insert(Json::Null);
                }
            }
        }
        _ => {}
    }
}

// The v1 declaration key is the exact constant tuple, with unbounded hex integers.
fn constant_key(value: &garns_values::Constant) -> String {
    use garns_values::{Constant, Scalar};
    match value {
        Constant::Integer(n) => format!("('integer', {n:#x})"),
        Constant::Boolean(v) => format!("('boolean', {})", if *v { "True" } else { "False" }),
        Constant::Text(v) => {
            let s = v.as_str();
            let quote = if s.contains('\'') && !s.contains('"') {
                '"'
            } else {
                '\''
            };
            let mut text = String::new();
            for c in s.chars() {
                match c {
                    '\n' => text.push_str("\\n"),
                    '\r' => text.push_str("\\r"),
                    '\t' => text.push_str("\\t"),
                    c if c == quote || c == '\\' => {
                        text.push('\\');
                        text.push(c);
                    }
                    c if c.is_control() || c == '\u{a0}' => {
                        text.push_str(&format!("\\x{:02x}", c as u32))
                    }
                    c => text.push(c),
                }
            }
            format!("('string', {quote}{text}{quote})")
        }
        Constant::List(v) => {
            let element = v.element();
            let mut ty = match element.scalar {
                Scalar::Text => "<ValueKind.STRING: 'string'>",
                Scalar::Boolean => "<ValueKind.BOOLEAN: 'boolean'>",
                Scalar::Integer => "<ValueKind.INTEGER: 'integer'>",
            }
            .to_owned();
            for _ in 0..element.lists {
                ty = format!("('list', {ty})");
            }
            let mut items = v
                .items()
                .iter()
                .map(constant_key)
                .collect::<Vec<_>>()
                .join(", ");
            if v.items().len() == 1 {
                items.push(',');
            }
            format!("('list', {ty}, ({items}))")
        }
    }
}
