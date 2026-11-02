//! Private construction followed by immutable publication. Metadata comes from
//! the declaration core; every resolved link comes from the strict scheduler.

use super::*;
use crate::cst::{children, nodes};
use crate::declarations::Core;
use crate::declarations::files;
use crate::declarations::model::{Entity, SymbolId};
use crate::intern::{Map, map};
use crate::templates::{Session, Term};
use garns_syntax::{Failure, MAX_CST_DEPTH, Parser, Value};

/// Resolve selected records or scalar-result aliases with no legacy fallback.
pub fn resolve_program(
    parser: &Parser,
    files: &[(String, String)],
    requests: &[RootRequest],
    max_depth: usize,
) -> Result<ResolvedGraph, Error> {
    let mut documents = Vec::with_capacity(files.len());
    for (path, source) in files {
        let (root, _) = parser.parse(source).map_err(|failure| {
            let (code, message) = match failure {
                Failure::Syntax { message, byte } => (
                    "E_PARSE",
                    format!("syntax error in {path} at byte {byte}: {message}"),
                ),
                Failure::Internal(message) => ("E_INTERNAL", message),
                Failure::Limit => ("E_PARSE_LIMIT", "syntax depth limit exceeded".to_owned()),
            };
            error(code, message, None)
        })?;
        documents.push((path.clone(), root));
    }
    resolve_documents(parser, &documents, requests, max_depth)
}

/// Parsed-source entry. Returned views own their data and borrow neither these
/// documents nor the parser/session. Unselected declarations are not graph roots.
pub fn resolve_documents(
    parser: &Parser,
    documents: &[(String, Value)],
    requests: &[RootRequest],
    max_depth: usize,
) -> Result<ResolvedGraph, Error> {
    crate::stack::run(max_depth.max(documents.len()).max(MAX_CST_DEPTH), || {
        if requests.is_empty() {
            return Err(error("E_GRAPH_ROOT", "at least one root is required", None));
        }
        let mut core =
            Core::new(parser, documents).map_err(|message| error("E_INTERNAL", message, None))?;
        core.link_all();
        if !core.diagnostics().is_empty() {
            return Err(semantic(core.diagnostics().to_vec()));
        }
        if !core.unsupported().is_empty() {
            return Err(error(
                "E_GRAPH_UNSUPPORTED",
                format!("unsupported declaration features: {:?}", core.unsupported()),
                None,
            ));
        }
        let file_scopes: Map<_, _> = core
            .file_scopes()
            .map(|(path, scope)| (files::key(path), scope))
            .collect();
        let mut session = Session::new(core, max_depth)
            .map_err(|failure| error(failure.code, failure.message, None))?;
        let mut builder = Builder {
            session: &mut session,
            nodes: Vec::new(),
            identities: map(),
            values: Vec::new(),
            value_ids: map(),
            work: Work::default(),
        };
        let mut roots = Vec::with_capacity(requests.len());
        for request in requests {
            let mut scope = *file_scopes.get(&files::key(&request.file)).ok_or_else(|| {
                error(
                    "E_GRAPH_ROOT",
                    format!("unknown root file {}", request.file),
                    None,
                )
            })?;
            let mut selected = None;
            for (index, name) in request.selector.iter().enumerate() {
                let symbol = builder.session.core.names(scope).get(name).ok_or_else(|| {
                    error(
                        "E_GRAPH_ROOT",
                        format!("root component {name} is not declared"),
                        None,
                    )
                })?;
                selected = Some(symbol);
                if index + 1 < request.selector.len() {
                    builder.plain_module(symbol)?;
                    scope = builder.session.core.symbol(symbol).members().unwrap();
                }
            }
            let symbol = selected
                .ok_or_else(|| error("E_GRAPH_ROOT", "a root selector must not be empty", None))?;
            roots.push(Root {
                request: request.clone(),
                declaration: if builder.session.core.symbol(symbol).kind() == Kind::NameAlias {
                    builder.alias(symbol)?
                } else {
                    builder.record(symbol)?
                },
            });
        }
        if !builder.session.route_audit.root.is_empty()
            || !builder.session.route_audit.in_task.is_empty()
        {
            return Err(error(
                "E_INTERNAL",
                "graph construction escaped the scheduler",
                None,
            ));
        }
        builder.work.published_nodes = (builder.nodes.len() + builder.values.len()) as u64;
        Ok(ResolvedGraph {
            data: Arc::new(Data {
                identity: Arc::new(()),
                roots,
                nodes: builder.nodes,
                values: builder.values,
                audit: builder.session.route_audit.clone(),
                work: builder.work,
                imported_text: None,
            }),
        })
    })
    .map_err(|message| error("E_INTERNAL", message, None))?
}

struct Builder<'s, 'a> {
    session: &'s mut Session<'a>,
    nodes: Vec<Node>,
    identities: Map<SymbolId, usize>,
    values: Vec<Constant>,
    value_ids: Map<Constant, usize>,
    work: Work,
}

impl<'a> Builder<'_, 'a> {
    fn unsupported(&self, symbol: SymbolId, message: &str) -> Error {
        error(
            "E_GRAPH_UNSUPPORTED",
            message,
            origin(&self.session.core, symbol),
        )
    }

    fn plain_module(&self, symbol: SymbolId) -> Result<(), Error> {
        let view = self.session.core.symbol(symbol);
        let grammar = self.session.core.grammar();
        if view.kind() != Kind::Module
            || !view.formals.is_empty()
            || view
                .declaration()
                .is_none_or(|d| d.modifiers.iter().next().is_some())
            || view.origin.node().is_none_or(|at| {
                nodes(at).any(|part| !matches!(grammar.rule(part), "name" | "module_body"))
            })
        {
            return Err(self.unsupported(symbol, "root owners must be plain, non-generic modules"));
        }
        Ok(())
    }

    fn record(&mut self, symbol: SymbolId) -> Result<usize, Error> {
        if let Some(&id) = self.identities.get(&symbol) {
            return Ok(id);
        }
        self.work.record_visits += 1;
        let view = self.session.core.symbol(symbol);
        let grammar = self.session.core.grammar();
        if view.kind() != Kind::Record
            || !view.formals.is_empty()
            || view
                .declaration()
                .is_none_or(|d| d.modifiers.iter().next().is_some())
        {
            return Err(self.unsupported(symbol, "this graph slice supports plain record roots"));
        }
        let at = view.origin.node().unwrap();
        let extent = grammar.first(at, "record_extent");
        let body = extent
            .and_then(|extent| grammar.first(extent, "record_body"))
            .or_else(|| grammar.first(at, "record_body"));
        if nodes(at)
            .any(|part| !matches!(grammar.rule(part), "name" | "record_extent" | "record_body"))
            || extent
                .is_some_and(|extent| nodes(extent).any(|part| !grammar.is(part, "record_body")))
            || body.is_none_or(|body| nodes(body).any(|part| !grammar.is(part, "field_decl")))
        {
            return Err(self.unsupported(
                symbol,
                "record guards, conformance and non-field members are not yet published",
            ));
        }
        let name = grammar.first(at, "name").unwrap();
        let scope = view.scope;
        let members = view.members().unwrap();
        let empty = self.session.store.empty_environment();
        let term = self
            .session
            .resolve_scheduled(name, scope, empty)
            .map_err(|diagnostic| semantic(vec![diagnostic]))?;
        if !matches!(self.session.store.term(term), Term::Nominal { symbol: actual, .. } if *actual == symbol)
        {
            return Err(self.unsupported(symbol, "record root must have a closed nominal identity"));
        }
        let fields: Vec<_> = self
            .session
            .core
            .names(members)
            .iter()
            .map(|(_, id)| id)
            .collect();
        let mut published = Vec::with_capacity(fields.len());
        for field in fields {
            published.push(self.field(field)?);
        }
        Ok(self.insert(symbol, View::Type { fields: published }))
    }

    fn alias(&mut self, symbol: SymbolId) -> Result<usize, Error> {
        if let Some(&id) = self.identities.get(&symbol) {
            return Ok(id);
        }
        let view = self.session.core.symbol(symbol);
        if !view.formals.is_empty() {
            return Err(self.unsupported(symbol, "generic alias roots are not yet published"));
        }
        let rhs = crate::cst::after_token(view.origin.node().unwrap(), "=")
            .ok_or_else(|| self.unsupported(symbol, "alias root has no expression"))?;
        let scope = view.members().unwrap();
        let empty = self.session.store.empty_environment();
        let term = self
            .session
            .resolve_scheduled(rhs, scope, empty)
            .map_err(|diagnostic| semantic(vec![diagnostic]))?;
        let mut term = self.session.store.unalias(term);
        while let Term::Declared { reference, .. } = *self.session.store.term(term) {
            term = self.session.store.unalias(reference);
        }
        if let Term::Constant { .. } = self.session.store.term(term) {
            let constant = self
                .session
                .constant_value(term)
                .ok_or_else(|| self.unsupported(symbol, "constant alias has no evaluated value"))?
                .clone();
            if matches!(constant, Constant::List(_)) {
                return Err(self.unsupported(symbol, "list value aliases are not yet published"));
            }
            let value = if let Some(&index) = self.value_ids.get(&constant) {
                index
            } else {
                let index = self.values.len();
                self.values.push(constant.clone());
                self.value_ids.insert(constant, index);
                index
            };
            return Ok(self.insert(symbol, View::ValueAlias { value }));
        }
        let Term::Nominal { symbol: target, .. } = *self.session.store.term(term) else {
            return Err(self.unsupported(symbol, "alias result is not yet published"));
        };
        let target_view = self.session.core.symbol(target);
        if !matches!(target_view.entity, Entity::Builtin(Kind::BuiltinType))
            || !target_view.formals.is_empty()
        {
            return Err(self.unsupported(symbol, "alias target is not yet published"));
        }
        let target = self
            .identities
            .get(&target)
            .copied()
            .unwrap_or_else(|| self.insert(target, View::Type { fields: Vec::new() }));
        Ok(self.insert(symbol, View::Alias { target }))
    }

    fn field(&mut self, symbol: SymbolId) -> Result<usize, Error> {
        if let Some(&id) = self.identities.get(&symbol) {
            return Ok(id);
        }
        self.work.field_visits += 1;
        let view = self.session.core.symbol(symbol);
        let grammar = self.session.core.grammar();
        let declared = view
            .declaration()
            .and_then(|d| d.declared_type)
            .ok_or_else(|| self.unsupported(symbol, "field has no declared type"))?;
        let at = view.origin.node().unwrap();
        let name = grammar.first(at, "name").unwrap();
        if view.kind() != Kind::Field
            || children(at).iter().any(|part| match part {
                Value::Token(token) => token.text != ":",
                Value::Tree(_) => !std::ptr::eq(part, name) && !std::ptr::eq(part, declared),
            })
        {
            return Err(self.unsupported(
                symbol,
                "field modifiers and other field forms are not yet published",
            ));
        }
        let scope = view.scope;
        let empty = self.session.store.empty_environment();
        self.work.type_requests += 1;
        let ty = self
            .session
            .resolve_scheduled(declared, scope, empty)
            .map_err(|diagnostic| semantic(vec![diagnostic]))?;
        let Term::Nominal { symbol: target, .. } = *self.session.store.term(ty) else {
            return Err(self.unsupported(
                symbol,
                "only scalar builtin field types are published in this slice",
            ));
        };
        let target_view = self.session.core.symbol(target);
        if !matches!(target_view.entity, Entity::Builtin(Kind::BuiltinType))
            || !target_view.formals.is_empty()
        {
            return Err(self.unsupported(
                symbol,
                "only scalar builtin field types are published in this slice",
            ));
        }
        let declared_type = self
            .identities
            .get(&target)
            .copied()
            .unwrap_or_else(|| self.insert(target, View::Type { fields: Vec::new() }));
        Ok(self.insert(symbol, View::Field { declared_type }))
    }

    fn insert(&mut self, symbol: SymbolId, view: View) -> usize {
        let declaration = self.session.core.symbol(symbol);
        let mut path = vec![declaration.name.clone()];
        let mut scope = declaration.scope;
        while let crate::declarations::model::ScopeRole::Owned(owner) =
            self.session.core.scope(scope).role
        {
            let declaration = self.session.core.symbol(owner);
            path.push(declaration.name.clone());
            scope = declaration.scope;
        }
        path.reverse();
        let node = self.nodes.len();
        self.nodes.push(Node {
            name: declaration.name.clone(),
            kind: declaration.kind(),
            path,
            origin: origin(&self.session.core, symbol),
            view,
        });
        self.identities.insert(symbol, node);
        node
    }
}

fn origin(core: &Core<'_>, symbol: SymbolId) -> Option<Origin> {
    let view = core.symbol(symbol);
    let at = view.origin.node()?;
    let span = match at {
        Value::Tree(node) => node.span?,
        Value::Token(token) => token.span,
    };
    Some(Origin {
        file: core.scope_file(view.scope).to_owned(),
        line: span.start.line,
        column: span.start.column,
        end_line: Some(span.end.line),
        end_column: Some(span.end.column),
    })
}

fn error(code: &'static str, message: impl Into<String>, origin: Option<Origin>) -> Error {
    Error {
        code,
        message: message.into(),
        origin,
        diagnostics: Vec::new(),
    }
}

fn semantic(diagnostics: Vec<Diagnostic>) -> Error {
    let first = &diagnostics[0];
    Error {
        code: first.code,
        message: first.message.clone(),
        origin: Some(Origin {
            file: first.file.clone(),
            line: first.line,
            column: first.column,
            end_line: None,
            end_column: None,
        }),
        diagnostics,
    }
}
