//! Canonical dump (tools/core_parity.py).

use std::collections::BTreeSet;

use garns_syntax::Parser;
use serde_json::{json, Value as Json};

use super::model::*;
use super::Core;
use crate::cst::position;
use crate::intern::Map;

impl<'a> Core<'a> {
    pub(super) fn position_of(&self, symbol: SymbolId) -> Json {
        let (line, column) = match self.symbols[symbol].origin {
            Origin::Node(node) => position(node),
            Origin::Builtin => (1, 1),
        };
        json!([line, column])
    }

    pub(super) fn where_json(&self, symbol: SymbolId, index: &Map<SymbolId, usize>) -> Json {
        if let Some(&i) = index.get(&symbol) {
            return json!(["symbol", i]);
        }
        let s = &self.symbols[symbol];
        let (line, column) = match s.origin {
            Origin::Node(node) => position(node),
            Origin::Builtin => (1, 1),
        };
        json!(["other", s.kind, s.name, s.file, line, column])
    }

    pub(super) fn scope_owner_json(&self, scope: ScopeId, index: &Map<SymbolId, usize>) -> Json {
        let mut current = Some(scope);
        while let Some(id) = current {
            if let Some(owner) = self.scopes[id].owner {
                return self.where_json(owner, index);
            }
            if let Some(file) = self.files.iter().find(|f| f.scope == id) {
                return json!(["file", file.path]);
            }
            current = self.scopes[id].parent;
        }
        Json::Null
    }

    pub(super) fn names_json(&self, scope: Option<ScopeId>, index: &Map<SymbolId, usize>) -> Json {
        let Some(scope) = scope else { return Json::Null };
        let mut entries: Vec<(String, Json)> =
            self.names(scope).iter().map(|(n, s)| (n.to_owned(), self.where_json(s, index))).collect();
        entries.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.to_string().cmp(&b.1.to_string())));
        Json::Array(entries.into_iter().map(|(n, w)| json!([n, w])).collect())
    }

    pub(super) fn flags_json(flags: &BTreeSet<Option<String>>) -> Json {
        Json::Array(flags.iter().map(|f| f.as_ref().map_or(Json::Null, |s| json!(s))).collect())
    }

    pub fn dump(&self) -> Json {
        let index: Map<SymbolId, usize> = self.declared.iter().enumerate().map(|(i, &s)| (s, i)).collect();
        let symbols: Vec<Json> = self
            .declared
            .iter()
            .map(|&id| {
                let s = &self.symbols[id];
                json!({
                    "name": s.name, "kind": s.kind, "file": s.file, "at": self.position_of(id),
                    "visibility": s.visibility, "flags": Self::flags_json(&s.flags),
                    "scope": self.scope_owner_json(s.scope, &index),
                    "declared_type": s.declared_type.is_some(), "declaration_only": s.declaration_only,
                    "formals": s.formals.iter().map(|&f| {
                        let f = &self.symbols[f];
                        json!({"name": f.name, "flags": Self::flags_json(&f.flags), "visibility": f.visibility,
                               "constraint": f.constraint.is_some(), "default": f.default.is_some(),
                               "formals": f.formals.len()})
                    }).collect::<Vec<_>>(),
                    "members": self.names_json(s.members, &index),
                })
            })
            .collect();
        let mut files = serde_json::Map::new();
        for file in &self.files {
            files.insert(file.path.clone(), self.names_json(Some(file.scope), &index));
        }
        let mut exports = serde_json::Map::new();
        for (path, &i) in self.export_index.iter() {
            let mut entries: Vec<(String, Json)> =
                self.exports[i].iter().map(|(n, s)| (n.to_owned(), self.where_json(s, &index))).collect();
            entries.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.to_string().cmp(&b.1.to_string())));
            exports.insert(path.clone(), Json::Array(entries.into_iter().map(|(n, w)| json!([n, w])).collect()));
        }
        let mut rows: Vec<(&str, &str, &str, usize, usize, Vec<String>)> = self
            .diagnostics
            .iter()
            .map(|d| {
                let mut related: Vec<String> = d
                    .related
                    .iter()
                    .map(|n| {
                        // The reference's json.dumps(note, sort_keys=True) spelling.
                        format!(
                            "{{\"column\": {}, \"declaration\": {}, \"file\": {}, \"line\": {}}}",
                            n.column,
                            serde_json::to_string(&n.declaration).unwrap(),
                            serde_json::to_string(&n.file).unwrap(),
                            n.line
                        )
                    })
                    .collect();
                related.sort();
                (d.code, d.message.as_str(), d.file.as_str(), d.line, d.column, related)
            })
            .collect();
        // The reference sorts [code, message, file, line, column, notes] lists.
        rows.sort();
        let diagnostics: Vec<Json> = rows
            .into_iter()
            .map(|(code, message, file, line, column, related)| json!([code, message, file, line, column, related]))
            .collect();
        json!({"symbols": symbols, "files": files, "exports": exports, "diagnostics": diagnostics})
    }
}

/// Parse, collect and link `files` (path, source), and return the canonical dump.
pub fn core_dump(parser: &Parser, files: &[(String, String)]) -> Result<Json, String> {
    let mut documents = Vec::with_capacity(files.len());
    for (path, source) in files {
        let (root, _) = parser.parse(source).map_err(|failure| match failure {
            garns_syntax::Failure::Syntax { message, .. } => format!("syntax error in {path}: {message}"),
            garns_syntax::Failure::Internal(message) => format!("internal parser error: {message}"),
            garns_syntax::Failure::Limit => "syntax tree exceeds the depth limit".to_owned(),
        })?;
        documents.push((path.clone(), root));
    }
    let mut core = Core::new(parser, &documents);
    core.link_all();
    let mut dump = core.dump();
    if !core.unsupported.is_empty() {
        dump["unsupported"] = json!(core.unsupported);
    }
    Ok(dump)
}
