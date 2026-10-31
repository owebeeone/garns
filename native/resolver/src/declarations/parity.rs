//! Entry points, and the canonical dump compared with `tools/core_parity.py`.
//!
//! The dump is a projection of the typed model to the Python reference's strings
//! (kinds, visibility, flags); nothing in the model is shaped by it.

use garns_syntax::{Parser, Value, MAX_CST_DEPTH};
use serde_json::{json, Value as Json};

use super::model::*;
use super::Core;
use super::LinkState;
use crate::intern::Map;

/// A diagnostic as the reference sorts it: code, message, file, line, column, notes.
type DiagnosticRow<'d> = (&'d str, &'d str, &'d str, usize, usize, Vec<String>);

/// What linking a program produced.
pub struct Linked {
    pub dump: Json,
    pub diagnostics: Vec<Diagnostic>,
    pub counters: Counters,
    /// Deepest import nesting reached, and the stack linking used at that point.
    pub deepest_link: usize,
    pub link_stack_bytes: usize,
}

/// Collect and link parsed `documents` (path, syntax tree) on a thread with room for
/// every recursion path: import nesting (at most one level per file) and collection
/// (at most the parser's tree depth).
pub fn link_documents(parser: &Parser, documents: &[(String, Value)]) -> Result<Linked, String> {
    let levels = documents.len().max(MAX_CST_DEPTH);
    crate::stack::run(levels, || {
        let mut core = Core::new(parser, documents)?;
        core.link_all();
        let mut dump = core.dump();
        if !core.unsupported.is_empty() {
            dump["unsupported"] = json!(core.unsupported);
        }
        Ok(Linked {
            dump,
            diagnostics: core.diagnostics().to_vec(),
            counters: core.counters.clone(),
            deepest_link: core.deepest_link,
            link_stack_bytes: core.link_stack_bytes,
        })
    })?
}

/// Parse, collect and link `files` (path, source).
pub fn link_program(parser: &Parser, files: &[(String, String)]) -> Result<Linked, String> {
    let mut documents = Vec::with_capacity(files.len());
    for (path, source) in files {
        let (root, _) = parser.parse(source).map_err(|failure| match failure {
            garns_syntax::Failure::Syntax { message, .. } => format!("syntax error in {path}: {message}"),
            garns_syntax::Failure::Internal(message) => format!("internal parser error: {message}"),
            garns_syntax::Failure::Limit => "syntax tree exceeds the depth limit".to_owned(),
        })?;
        documents.push((path.clone(), root));
    }
    link_documents(parser, &documents)
}

/// Parse, collect and link `files` (path, source), and return the canonical dump.
pub fn core_dump(parser: &Parser, files: &[(String, String)]) -> Result<Json, String> {
    link_program(parser, files).map(|linked| linked.dump)
}

impl<'a> Core<'a> {
    fn where_json(&self, symbol: SymbolId, index: &Map<SymbolId, usize>) -> Json {
        if let Some(&i) = index.get(&symbol) {
            return json!(["symbol", i]);
        }
        let s = &self.symbols[symbol];
        let (line, column) = s.origin.position();
        json!(["other", s.kind().as_str(), s.name, self.origin_file(s.origin), line, column])
    }

    /// The reference's `scope_owner`: the owning symbol, or the file of a root scope.
    fn scope_owner_json(&self, scope: ScopeId, index: &Map<SymbolId, usize>) -> Json {
        self.counters.provenance.bump();
        match self.scopes[scope].role {
            ScopeRole::Owned(owner) => self.where_json(owner, index),
            ScopeRole::File(file) => json!(["file", self.files[file].path]),
            ScopeRole::Builtins => Json::Null,
        }
    }

    fn names_json(&self, names: &Names, index: &Map<SymbolId, usize>) -> Json {
        let mut entries: Vec<(String, Json)> = names.iter().map(|(n, s)| (n.to_owned(), self.where_json(s, index))).collect();
        entries.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.to_string().cmp(&b.1.to_string())));
        Json::Array(entries.into_iter().map(|(n, w)| json!([n, w])).collect())
    }

    /// The reference's `sorted(symbol.flags)`: a declaration's modifiers, or a formal's
    /// category.
    fn flags_json(symbol: &Symbol<'_>) -> Json {
        let mut flags: Vec<&str> = match &symbol.entity {
            Entity::Declaration(declaration) => declaration.modifiers.iter().map(|m| m.as_str()).collect(),
            Entity::Formal(formal) => vec![formal.role.category().as_str()],
            Entity::Builtin(_) | Entity::EnumVariant | Entity::Package { .. } => Vec::new(),
        };
        flags.sort_unstable();
        json!(flags)
    }

    pub fn dump(&self) -> Json {
        let index: Map<SymbolId, usize> = self.declared.iter().enumerate().map(|(i, &s)| (s, i)).collect();
        let symbols: Vec<Json> = self
            .declared
            .iter()
            .map(|&id| {
                let s = &self.symbols[id];
                let (line, column) = s.origin.position();
                let declaration = s.declaration();
                json!({
                    "name": s.name, "kind": s.kind().as_str(), "file": self.origin_file(s.origin),
                    "at": [line, column], "visibility": s.visibility.as_str(), "flags": Self::flags_json(s),
                    "scope": self.scope_owner_json(s.scope, &index),
                    "declared_type": declaration.is_some_and(|d| d.declared_type.is_some()),
                    "declaration_only": declaration.is_some_and(|d| d.declaration_only),
                    "formals": s.formals.iter().map(|&f| {
                        let f = &self.symbols[f];
                        let (constraint, default) = match &f.entity {
                            Entity::Formal(formal) => (formal.constraint.is_some(), formal.default.is_some()),
                            _ => (false, false),
                        };
                        json!({"name": f.name, "flags": Self::flags_json(f), "visibility": f.visibility.as_str(),
                               "constraint": constraint, "default": default, "formals": f.formals.len()})
                    }).collect::<Vec<_>>(),
                    "members": s.members().map_or(Json::Null, |m| self.names_json(self.names(m), &index)),
                })
            })
            .collect();
        let mut files = serde_json::Map::new();
        let mut exports = serde_json::Map::new();
        for (_, file) in self.files.iter() {
            files.insert(file.path.clone(), self.names_json(self.names(file.scope), &index));
            if let LinkState::Busy(table) | LinkState::Done(table) = file.state {
                exports.insert(file.path.clone(), self.names_json(&self.exports[table], &index));
            }
        }
        let mut rows: Vec<DiagnosticRow<'_>> = self
            .diagnostics()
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
