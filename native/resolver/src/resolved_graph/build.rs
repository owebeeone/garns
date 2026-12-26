//! Private construction followed by immutable publication. Metadata comes from
//! the declaration core; every resolved link comes from the strict scheduler.

use super::*;
use crate::cst::{children, nodes};
use crate::declarations::Core;
use crate::declarations::files;
use crate::declarations::model::{Entity, SymbolId};
use crate::intern::{Map, map};
use crate::templates::{EnvironmentId, InstanceId, PackId, Session, Term, TermId};
use garns_syntax::{Failure, MAX_CST_DEPTH, Parser, Value};

mod application;
mod publication;
#[derive(Default)]
struct RuntimeTypes {
    unsupported: Option<&'static str>,
    predicate_fields: Map<usize, (SymbolId, EnvironmentId, SymbolId)>,
    call_results: Map<usize, TermId>,
    derived_result: Option<TermId>,
    strings: Map<usize, Constant>,
    present_fields: Map<usize, SymbolId>,
    argument_terms: Map<usize, TermId>,
    types: Map<usize, SymbolId>,
    targets: Map<usize, SymbolId>,
}
mod library;

// Match the native scalar evaluator's JSON decoding and GARNS text checks.
fn string_constant(at: &Value) -> Option<Constant> {
    let text = serde_json::from_str::<String>(crate::cst::first_text(at)?).ok()?;
    Constant::text(&text).ok()
}

/// Resolve selected records or scalar-result aliases with no legacy fallback.
pub fn resolve_program(
    parser: &Parser,
    files: &[(String, String)],
    requests: &[RootRequest],
    max_depth: usize,
) -> Result<ResolvedGraph, Error> {
    let documents = parse_sources(parser, files)?;
    resolve_documents(parser, &documents, requests, max_depth)
}

/// Inventory every authored library declaration rather than requiring Python
/// to discover roots. Unsupported application declarations fail explicitly.
pub fn resolve_library_program(
    parser: &Parser,
    files: &[(String, String)],
    max_depth: usize,
) -> Result<ResolvedGraph, Error> {
    let documents = parse_sources(parser, files)?;
    resolve_document_selection(parser, &documents, None, max_depth, None)
}

/// Resolve selected application worlds without invoking Python semantics.
/// Publication coverage remains explicit: unsupported selected bodies fail.
pub fn resolve_application_program(
    parser: &Parser,
    files: &[(String, String)],
    entry: &str,
    max_depth: usize,
) -> Result<ResolvedGraph, Error> {
    ApplicationDocuments::parse(parser, files)?.resolve(entry, max_depth)
}

/// Immutable parser-produced CSTs, tied to their original symbol table.
/// No source text, filesystem handle or Python object is retained.
pub struct ApplicationDocuments<'a> {
    parser: &'a Parser,
    trees: Vec<(String, Value)>,
}

impl<'a> ApplicationDocuments<'a> {
    pub fn snapshots(
        parser: &'a Parser,
        files: Vec<(String, Vec<garns_syntax::snapshot::Item>)>,
    ) -> Result<Self, Error> {
        let mut trees = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for (name, items) in files {
            if !seen.insert(files::key(&name)) {
                return Err(error("E_INPUT", "duplicate CST file", None));
            }
            let tree = parser
                .snapshot(items)
                .map_err(|m| error("E_INPUT", m, None))?;
            trees.push((name, tree));
        }
        Ok(Self { parser, trees })
    }

    pub fn parse(parser: &'a Parser, files: &[(String, String)]) -> Result<Self, Error> {
        let trees = parse_sources(parser, files)?;
        Ok(Self { parser, trees })
    }

    /// Each request links and checks in one fresh session over the same trees.
    pub fn resolve(&self, entry: &str, max_depth: usize) -> Result<ResolvedGraph, Error> {
        self.checked_graph(entry, max_depth).map_err(|mut failure| {
            // Complete the primary span only at an exact token start.
            if let Some(at) = &mut failure.origin
                && at.end_line.is_none()
                && let Some((_, tree)) = self.trees.iter().find(|(path, _)| *path == at.file)
                && let Some(token) = crate::cst::descendant_tokens(tree).find(|token| {
                    (token.span.start.line, token.span.start.column) == (at.line, at.column)
                })
            {
                at.end_line = Some(token.span.end.line);
                at.end_column = Some(token.span.end.column);
            }
            failure
        })
    }
}

fn parse_sources(
    parser: &Parser,
    files: &[(String, String)],
) -> Result<Vec<(String, Value)>, Error> {
    let mut documents = Vec::with_capacity(files.len());
    for (path, source) in files {
        let (root, _) = parser.parse(source).map_err(|failure| {
            let site = match &failure {
                Failure::Syntax { byte, .. } => {
                    let pos = Parser::positions(source)[*byte];
                    Some(Origin {
                        start: None,
                        file: path.clone(),
                        line: pos.line,
                        column: pos.column,
                        end_line: None,
                        end_column: None,
                    })
                }
                _ => None,
            };
            let (code, message) = match failure {
                Failure::Syntax { message, byte } => (
                    "E_PARSE",
                    format!("syntax error in {path} at byte {byte}: {message}"),
                ),
                Failure::Internal(message) => ("E_INTERNAL", message),
                Failure::Limit => ("E_PARSE_LIMIT", "syntax depth limit exceeded".to_owned()),
            };
            error(code, message, site)
        })?;
        documents.push((path.clone(), root));
    }
    Ok(documents)
}

/// Parsed-source entry. Returned views own their data and borrow neither these
/// documents nor the parser/session. Unselected declarations are not graph roots.
pub fn resolve_documents(
    parser: &Parser,
    documents: &[(String, Value)],
    requests: &[RootRequest],
    max_depth: usize,
) -> Result<ResolvedGraph, Error> {
    resolve_document_selection(parser, documents, Some(requests), max_depth, None)
}

fn resolve_document_selection(
    parser: &Parser,
    documents: &[(String, Value)],
    selection: Option<&[RootRequest]>,
    max_depth: usize,
    application_entry: Option<&str>,
) -> Result<ResolvedGraph, Error> {
    crate::stack::run(max_depth.max(documents.len()).max(MAX_CST_DEPTH), || {
        if selection.is_some_and(|requests| requests.is_empty()) {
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
        let discovered;
        let requests = if application_entry.is_some() {
            &[][..]
        } else if let Some(requests) = selection {
            requests
        } else {
            discovered = super::roots::library_roots(&core)?;
            if discovered.is_empty() {
                return Err(error(
                    "E_GRAPH_UNSUPPORTED",
                    "a declaration-free program has no publishable library roots",
                    None,
                ));
            }
            &discovered
        };
        let file_scopes: Map<_, _> = core
            .file_scopes()
            .map(|(path, scope)| (files::key(path), scope))
            .collect();
        let mut session = Session::new(core, max_depth)
            .map_err(|failure| error(failure.code, failure.message, None))?;
        let application = application_entry
            .map(|entry| crate::application::targets(&mut session, entry))
            .transpose()
            .map_err(|diagnostic| semantic(vec![diagnostic]))?;
        let mut builder = new_builder(&mut session);
        if let Some(targets) = application {
            return builder.application_graph(targets);
        }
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
            let outcome = match builder.session.core.symbol(symbol).kind() {
                Kind::NameAlias => builder.alias(symbol),
                Kind::Module if selection.is_none() => builder.module(symbol),
                _ => builder.record(symbol),
            };
            let mut diagnostics = Vec::new();
            let declaration = match outcome {
                Ok(node) => Some(node),
                Err(failure) if !failure.diagnostics.is_empty() => {
                    for diagnostic in failure.diagnostics {
                        diagnostics.push(builder.diagnostic(diagnostic));
                    }
                    None
                }
                Err(failure) => return Err(failure),
            };
            roots.push(Root {
                role: "library",
                request: request.clone(),
                declaration,
                diagnostics,
            });
        }
        builder.finish(roots)
    })
    .map_err(|message| error("E_INTERNAL", message, None))?
}

#[derive(Clone)]
struct CheckedRelationship {
    identity_type: Option<TermId>,
    target: SymbolId,
    environment: EnvironmentId,
    inverse: Option<String>,
    deletion: Option<String>,
    optional: bool,
}

#[derive(Clone, Copy)]
enum SourceBinding {
    Component(usize, InstanceId),
    Alias(usize, Option<InstanceId>, SymbolId, TermId),
    Shared(usize, InstanceId, InstanceId),
}

#[derive(Default)]
struct Retained {
    constants: Map<(SymbolId, EnvironmentId), (TermId, Constant)>,
    selected_operators: bool,
    patch_inputs: Map<(SymbolId, EnvironmentId, usize), TermId>,
    operator_inputs: Map<(SymbolId, EnvironmentId, usize), TermId>,
    arithmetic: Map<(SymbolId, EnvironmentId, usize), Vec<(EnvironmentId, SymbolId, String, SymbolId, SymbolId, bool)>>,
    method_inputs: Map<(SymbolId, EnvironmentId, usize), TermId>,
    inline_fields: Map<(SymbolId, EnvironmentId, usize), Vec<(String, TermId)>>,
    data_contexts: Map<(SymbolId, EnvironmentId), TermId>,
    relationships: Map<(SymbolId, EnvironmentId), CheckedRelationship>,
    relationship_fields: Vec<(usize, usize, SymbolId, CheckedRelationship)>,
    providers: Vec<InstanceId>,
    bases: Map<(SymbolId, EnvironmentId), Vec<(SymbolId, EnvironmentId)>>,
    calls: Map<(SymbolId, EnvironmentId, usize), (SymbolId, EnvironmentId)>,
    projections: Map<(SymbolId, EnvironmentId, usize), (SymbolId, bool)>,
    enum_values: Map<(SymbolId, EnvironmentId, usize), (SymbolId, SymbolId, EnvironmentId)>,
    references: Map<(SymbolId, EnvironmentId, usize), (SymbolId, EnvironmentId)>,
    // Existential source sites, including any file alias outside the world inventory.
    sources: Map<(SymbolId, EnvironmentId, usize), Vec<SourceBinding>>,
    shared_markers: Map<(usize, usize), usize>,
    types: Map<(SymbolId, EnvironmentId), TermId>,
    runtime: Map<(SymbolId, EnvironmentId), RuntimeTypes>,
    terms: Map<(SymbolId, EnvironmentId), Vec<(String, TermId)>>,
    attachments: Map<Vec<String>, (SymbolId, TermId, Origin)>,
}

struct Builder<'s, 'a> {
    checked: bool,
    probes: Map<(SymbolId, EnvironmentId), usize>,
    retained: Retained,
    inventory: Map<InstanceId, Vec<usize>>,
    unary_types: Map<(SymbolId, usize), usize>,
    owned: Map<(SymbolId, usize), usize>,
    completed: std::collections::HashSet<usize>,
    session: &'s mut Session<'a>,
    nodes: Vec<Node>,
    identities: Map<SymbolId, usize>,
    values: Vec<Constant>,
    value_ids: Map<Constant, usize>,
    packs: Vec<Vec<Target>>,
    pack_ids: Map<PackId, usize>,
    applied_aliases: Map<(SymbolId, SymbolId, Option<usize>, Vec<Target>), usize>,
    declared_unions: Map<Vec<Target>, usize>,
    terms: Map<TermId, Target>,
    definitions: Map<SymbolId, usize>,
    components: Map<InstanceId, usize>,
    owned_records: Map<(SymbolId, EnvironmentId), usize>,
    diagnostics: Vec<GraphDiagnostic>,
    diagnostic_ids: Map<String, usize>,
    work: Work,
}

impl<'a> Builder<'_, 'a> {
    fn finish(mut self, mut roots: Vec<Root>) -> Result<ResolvedGraph, Error> {
        if !self.session.route_audit.root.is_empty() || !self.session.route_audit.in_task.is_empty()
        {
            return Err(error(
                "E_INTERNAL",
                "graph construction escaped the scheduler",
                None,
            ));
        }
        let mut ordered: Vec<_> = self.diagnostics.into_iter().enumerate().collect();
        ordered.sort_by_key(|(_, diagnostic)| {
            (
                diagnostic
                    .origin
                    .as_ref()
                    .map(|origin| (origin.file.clone(), origin.line, origin.column)),
                diagnostic.code.clone(),
                diagnostic.message.clone(),
                format!("{:?}", diagnostic.related),
            )
        });
        let mut remap = vec![0; ordered.len()];
        for (index, (old, _)) in ordered.iter().enumerate() {
            remap[*old] = index;
        }
        let diagnostics = ordered
            .into_iter()
            .map(|(_, diagnostic)| diagnostic)
            .collect();
        for root in &mut roots {
            for diagnostic in &mut root.diagnostics {
                *diagnostic = remap[*diagnostic];
            }
        }
        index_inverses(&mut self.nodes, &roots, false)?;
        self.work.published_nodes =
            (self.nodes.len() + self.values.len() + self.packs.len()) as u64;
        Ok(ResolvedGraph {
            data: Arc::new(Data {
                identity: Arc::new(()),
                roots,
                diagnostics,
                nodes: self.nodes,
                values: self.values,
                packs: self.packs,
                audit: self.session.route_audit.clone(),
                work: self.work,
                imported_text: None,
            }),
        })
    }

    fn diagnostic(&mut self, diagnostic: Diagnostic) -> usize {
        let related: Vec<_> = diagnostic
            .related
            .iter()
            .map(|note| serde_json::json!([note.file, note.line, note.column, note.declaration]))
            .collect();
        let key = serde_json::json!([
            diagnostic.code,
            diagnostic.message,
            diagnostic.file,
            diagnostic.line,
            diagnostic.column,
            related
        ])
        .to_string();
        if let Some(&index) = self.diagnostic_ids.get(&key) {
            return index;
        }
        let origin = |file, line, column| {
            Some(Origin {
                start: None,
                file,
                line,
                column,
                end_line: None,
                end_column: None,
            })
        };
        let value = GraphDiagnostic {
            code: diagnostic.code.to_owned(),
            message: diagnostic.message,
            origin: origin(diagnostic.file, diagnostic.line, diagnostic.column),
            related: diagnostic
                .related
                .into_iter()
                .map(|note| GraphRelated {
                    message: note.declaration,
                    origin: origin(note.file, note.line, note.column),
                })
                .collect(),
        };
        let index = self.diagnostics.len();
        self.diagnostics.push(value);
        self.diagnostic_ids.insert(key, index);
        index
    }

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

    fn module(&mut self, symbol: SymbolId) -> Result<usize, Error> {
        self.plain_module(symbol)?;
        let view = self.session.core.symbol(symbol);
        let name = self
            .session
            .core
            .grammar()
            .first(view.origin.node().unwrap(), "name")
            .unwrap();
        let scope = view.scope;
        let empty = self.session.store.empty_environment();
        let term = self
            .session
            .resolve_scheduled(name, scope, empty)
            .map_err(|diagnostic| semantic(vec![diagnostic]))?;
        match self.publish_term(term, symbol)? {
            Target::Declaration(node) => Ok(node),
            _ => Err(self.unsupported(symbol, "a module root must resolve to a declaration")),
        }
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
        match self.publish_term(term, symbol)? {
            Target::Declaration(target) => Ok(self.insert(symbol, View::Alias { target })),
            Target::Value(value) => Ok(self.insert(symbol, View::ValueAlias { value })),
            Target::Pack(_) => {
                Err(self.unsupported(symbol, "pack alias roots are not yet published"))
            }
        }
    }

    fn publish_term(&mut self, term: TermId, site: SymbolId) -> Result<Target, Error> {
        let term = self.session.store.unalias(term);
        if let Some(&target) = self.terms.get(&term) {
            return Ok(target);
        }
        if self.checked && matches!(self.session.store.term(term), Term::Bound { .. } | Term::Application { .. })
            && let Some((symbol, environment)) = crate::application::context(self.session, term)
            && self.session.core.symbol(symbol).kind() == Kind::Record
        {
            let owner = self.record_provider(symbol, environment)?;
            let row = self.owned_record(symbol, environment, owner)?;
            let target = Target::Declaration(row);
            self.terms.insert(term, target);
            return Ok(target);
        }
        let target = match self.session.store.term(term).clone() {
            Term::Component { instance, .. } if self.checked => {
                Target::Declaration(self.component_node(instance)?)
            }
            Term::Declared { reference, .. } => self.publish_term(reference, site)?,
            Term::Constant { .. } => {
                let constant = self
                    .session
                    .constant_value(term)
                    .ok_or_else(|| self.unsupported(site, "constant alias has no evaluated value"))?
                    .clone();
                if !self.checked && matches!(constant, Constant::List(_)) {
                    return Err(self.unsupported(site, "list value aliases are not yet published"));
                }
                let value = if let Some(&index) = self.value_ids.get(&constant) {
                    index
                } else {
                    let index = self.values.len();
                    self.values.push(constant.clone());
                    self.value_ids.insert(constant, index);
                    index
                };
                Target::Value(value)
            }
            Term::Pack(pack) => {
                if let Some(&index) = self.pack_ids.get(&pack) {
                    Target::Pack(index)
                } else {
                    let elements: Vec<_> = self.session.store.elements(pack).collect();
                    let items = elements
                        .into_iter()
                        .map(|item| self.publish_term(item, site))
                        .collect::<Result<Vec<_>, _>>()?;
                    let index = self.packs.len();
                    self.packs.push(items);
                    self.pack_ids.insert(pack, index);
                    Target::Pack(index)
                }
            }
            Term::Nominal { symbol, .. } => {
                let kind = self.session.core.symbol(symbol).kind();
                if !matches!(kind, Kind::BuiltinType | Kind::Module | Kind::Parameter) {
                    return Err(self.unsupported(site, "nominal declaration is not yet published"));
                }
                if let Some(&node) = self.identities.get(&symbol) {
                    Target::Declaration(node)
                } else {
                    let kind = self.session.core.symbol(symbol).kind();
                    if kind == Kind::Module {
                        self.module_publishable(symbol)?;
                    }
                    let view = match kind {
                        Kind::BuiltinType => View::Type { fields: Vec::new() },
                        Kind::Module | Kind::Parameter => View::Base,
                        _ => {
                            return Err(
                                self.unsupported(site, "nominal declaration is not yet published")
                            );
                        }
                    };
                    Target::Declaration(self.insert(symbol, view))
                }
            }
            Term::Bound { symbol, environment, .. }
                if self.checked && self.session.core.symbol(symbol).kind() == Kind::Intent
                    && self.session.core.symbol(symbol).formals.is_empty()
                    && let Some(instance) = self.session.store.environment_instance(environment) =>
            {
                let provider = self.component_node(instance)?;
                Target::Declaration(self.allocate_owned(symbol, provider))
            }
            Term::Bound { symbol, environment, .. }
                if self.checked && matches!(self.session.core.symbol(symbol).kind(),
                    Kind::Enum | Kind::Primitive | Kind::Signature | Kind::Target)
                    && let Some(instance) = self.session.store.environment_instance(environment) =>
            {
                let provider = self.component_node(instance)?;
                Target::Declaration(self.allocate_owned(symbol, provider))
            }
            Term::Bound { symbol, environment, .. }
                if self.checked && (self.session.core.symbol(symbol).kind() == Kind::Enum
                    || self.session.core.symbol(symbol).kind() == Kind::Intent
                    && (self.session.core.operators.iter().any(|&(a, _, b, c)| [a, b, c].contains(&symbol))
                        || self.retained.constants.values().any(|&(ty, _)| self.session.store.unalias(ty) == term))) =>
            {
                Target::Declaration(self.static_type(symbol, environment)?)
            }
            Term::Family {
                symbol,
                environment,
                ..
            }
            | Term::Bound {
                symbol,
                environment,
                ..
            } => {
                let role = if matches!(self.session.store.term(term), Term::Family { .. }) {
                    "family"
                } else {
                    "bound"
                };
                self.contextual(term, symbol, environment, role, Vec::new(), site)?
            }
            Term::Application {
                family, arguments, ..
            } => {
                let family_target = self.publish_term(family, site)?;
                let Target::Declaration(family_node) = family_target else {
                    return Err(self.unsupported(site, "application family is not a declaration"));
                };
                let symbol = match self.session.store.term(family) {
                    Term::Family { symbol, .. } => *symbol,
                    _ => {
                        return Err(self.unsupported(
                            site,
                            "application family contract is not yet published",
                        ));
                    }
                };
                let environment = self
                    .session
                    .published_application_environment(term)
                    .or_else(|| {
                        (self.checked
                            && self.session.core.symbol(symbol).kind() == Kind::BuiltinType)
                            .then(|| self.session.store.empty_environment())
                    })
                    .ok_or_else(|| {
                        self.unsupported(site, "application has no retained binding snapshot")
                    })?;
                let (selected, environment) = self
                    .session
                    .published_application(term)
                    .unwrap_or((symbol, environment));
                // A retained selection proves the trait choice, but contextual()
                // has no applied field table. Never export an empty stand-in.
                if self.checked && self.session.core.symbol(selected).kind() == Kind::Trait {
                    return Err(self.unsupported(site, "applied trait fields are not yet published"));
                }
                let elements: Vec<_> = self.session.store.elements(arguments).collect();
                let arguments = elements
                    .into_iter()
                    .map(|item| self.publish_term(item, site))
                    .collect::<Result<Vec<_>, _>>()?;
                let target =
                    self.contextual(term, selected, environment, "application", arguments, site)?;
                // Include the applied family's contract in the instance identity.
                // This is copied metadata, not another binding or selection pass.
                let Target::Declaration(node) = target else {
                    unreachable!()
                };
                let contract = self.nodes[family_node].context.definition.clone();
                if let Some(contract) = contract {
                    self.nodes[node]
                        .context
                        .definition
                        .as_mut()
                        .unwrap()
                        .push_str(&contract);
                }
                target
            }
            Term::FamilyView {
                family,
                formal,
                environment,
                ..
            } => {
                let target = self.publish_term(family, site)?;
                let Target::Declaration(node) = target else {
                    return Err(self.unsupported(site, "family view target is not a declaration"));
                };
                let symbol = match self.session.store.term(family) {
                    Term::Family { symbol, .. }
                    | Term::Bound { symbol, .. }
                    | Term::Nominal { symbol, .. } => *symbol,
                    _ => {
                        return Err(
                            self.unsupported(site, "nested family view is not yet published")
                        );
                    }
                };
                let result =
                    self.contextual(term, symbol, environment, "family_view", Vec::new(), site)?;
                let formal = self.formal(formal);
                let Target::Declaration(view) = result else {
                    unreachable!()
                };
                self.nodes[view]
                    .context
                    .bindings
                    .retain(|&(known, _)| known != formal);
                self.nodes[view]
                    .context
                    .bindings
                    .push((formal, Target::Declaration(node)));
                result
            }
            _ => return Err(self.unsupported(site, "alias result is not yet published")),
        };
        self.terms.insert(term, target);
        Ok(target)
    }

    fn module_publishable(&self, symbol: SymbolId) -> Result<(), Error> {
        if self.checked {
            return Ok(());
        }
        let view = self.session.core.symbol(symbol);
        if let Some(at) = view.origin.node() {
            let grammar = self.session.core.grammar();
            if nodes(at).any(|part| {
                matches!(
                    grammar.rule(part),
                    "template_requires_clause" | "template_requires_all_clause" | "base_spec"
                )
            }) {
                return Err(self.unsupported(
                    symbol,
                    "module requirements and inheritance are not yet published",
                ));
            }
        }
        Ok(())
    }

    fn header(&self, symbol: SymbolId) -> Option<String> {
        self.session.core.symbol(symbol).origin.node().map(|at| {
            let tokens: Vec<_> = crate::cst::descendant_tokens(at)
                .take_while(|token| token.text != "{")
                .map(|token| token.text.as_str())
                .collect();
            serde_json::to_string(&tokens).unwrap()
        })
    }

    fn identity_owner(&mut self, symbol: SymbolId) -> Option<usize> {
        let scope = self.session.core.symbol(symbol).scope;
        if let crate::declarations::model::ScopeRole::Owned(owner) =
            self.session.core.scope(scope).role
        {
            Some(self.definition(owner))
        } else {
            None
        }
    }

    fn definition(&mut self, symbol: SymbolId) -> usize {
        if let Some(&node) = self.definitions.get(&symbol) {
            return node;
        }
        let node = self.append(symbol, View::Base);
        self.definitions.insert(symbol, node);
        let owner = self.identity_owner(symbol);
        self.nodes[node].context = Context {
            role: "definition",
            definition: self.header(symbol),
            identity_owner: owner,
            ..Context::default()
        };
        node
    }

    fn formal(&mut self, symbol: SymbolId) -> usize {
        if let Some(&node) = self.identities.get(&symbol) {
            return node;
        }
        let node = self.insert(symbol, View::Base);
        let mut definition = self.header(symbol);
        let owner = if self.checked
            && matches!(self.session.core.scope(self.session.core.symbol(symbol).scope).role,
            crate::declarations::model::ScopeRole::Owned(parent) if matches!(self.session.core.symbol(parent).kind(),Kind::Concept|Kind::Record|Kind::Trait|Kind::Type|Kind::ValueType|Kind::Format|Kind::Intent|Kind::Predicate|Kind::Recipe|Kind::Function|Kind::Query|Kind::Operation))
        {
            // The formal needs its lexical key, not a second unbound owner
            // in the exported declaration table.
            let mut chain = vec![definition];
            let mut scope = self.session.core.symbol(symbol).scope;
            while let crate::declarations::model::ScopeRole::Owned(parent) =
                self.session.core.scope(scope).role
            {
                chain.push(self.header(parent));
                scope = self.session.core.symbol(parent).scope;
            }
            definition = Some(serde_json::to_string(&chain).unwrap());
            None
        } else {
            self.identity_owner(symbol)
        };
        self.nodes[node].context = Context {
            role: "formal",
            definition,
            identity_owner: owner,
            ..Context::default()
        };
        node
    }

    fn contextual(
        &mut self,
        term: TermId,
        symbol: SymbolId,
        environment: EnvironmentId,
        role: &'static str,
        arguments: Vec<Target>,
        site: SymbolId,
    ) -> Result<Target, Error> {
        let kind = self.session.core.symbol(symbol).kind();
        if !self.checked
            && kind == Kind::BuiltinType
            && !self.session.core.symbol(symbol).formals.is_empty()
        {
            return Err(self.unsupported(
                site,
                "parameterized builtin type views are not yet published",
            ));
        }
        if kind == Kind::Module {
            self.module_publishable(symbol)?;
        }
        let view = match kind {
            Kind::Primitive | Kind::Trait | Kind::Signature | Kind::Format | Kind::ValueType | Kind::Type | Kind::Intent if self.checked => View::Type { fields: vec![] },
            Kind::Concept if self.checked => View::Base,
            Kind::Module => View::Base,
            Kind::BuiltinType => View::Type { fields: Vec::new() },
            _ => {
                return Err(
                    self.unsupported(site, "contextual declaration kind is not yet published")
                );
            }
        };
        let node = self.append(symbol, view);
        self.terms.insert(term, Target::Declaration(node));
        let mut found = map();
        let mut current = Some(environment);
        while let Some(environment) = current {
            for &(formal, actual) in self.session.store.bindings(environment) {
                found.entry(formal).or_insert(actual);
            }
            current = self.session.store.parent_environment(environment);
        }
        let mut entries: Vec<_> = found.into_iter().collect();
        entries.sort_by_key(|(formal, _)| {
            let view = self.session.core.symbol(*formal);
            let origin = origin(&self.session.core, *formal);
            (
                self.session.core.scope_file(view.scope).to_owned(),
                origin.map(|o| (o.line, o.column)),
                view.name.clone(),
            )
        });
        let mut bindings = Vec::with_capacity(entries.len());
        for (formal, actual) in entries {
            let formal = self.formal(formal);
            bindings.push((formal, self.publish_term(actual, site)?));
        }
        let definition = self.header(symbol);
        self.nodes[node].context = Context {
            role,
            arguments,
            bindings,
            definition,
            identity_owner: None,
        };
        Ok(Target::Declaration(node))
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
        let node = self.append(symbol, view);
        self.identities.insert(symbol, node);
        node
    }

    fn append(&mut self, symbol: SymbolId, view: View) -> usize {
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
            facts: Facts::default(),
            name: declaration.name.clone(),
            kind: declaration.kind(),
            path,
            origin: origin(&self.session.core, symbol),
            view,
            context: Context::default(),
        });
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
        start: Some(span.start.offset),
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
            start: None,
            file: first.file.clone(),
            line: first.line,
            column: first.column,
            end_line: None,
            end_column: None,
        }),
        diagnostics,
    }
}

fn new_builder<'s, 'a>(session: &'s mut Session<'a>) -> Builder<'s, 'a> {
    Builder {
        checked: false,
        probes: map(),
        retained: Retained::default(),
        inventory: map(),
        unary_types: map(),
        owned: map(),
        completed: Default::default(),
        session,
        nodes: Vec::new(),
        identities: map(),
        values: Vec::new(),
        value_ids: map(),
        packs: Vec::new(),
        pack_ids: map(),
        applied_aliases: map(),
        declared_unions: map(),
        terms: map(),
        definitions: map(),
        components: map(),
        owned_records: map(),
        diagnostics: Vec::new(),
        diagnostic_ids: map(),
        work: Work::default(),
    }
}
