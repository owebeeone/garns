//! Source-site and session adapter for the typed query engine.
mod metrics;
mod render;
use crate::{
    Engine,
    growth::{Metered, Metrics},
};
use garns_cases::{
    Case, DiagnosticView, Observed, Rendered, SessionParam, Step,
    order::{Order, Run, replay},
};
use garns_decl::{
    cst::{after_token, position},
    declarations::Core,
};
use garns_engine::{
    catalogue::Site,
    db::{Db, Detail, Diagnostic},
};
use garns_kernel::{FaultKind, TermId, declarations::model::SymbolId};
use garns_syntax::{Parser, Value};
pub struct Slice;
fn diagnostic(kind: FaultKind) -> &'static str {
    match kind {
        FaultKind::AliasCycle => "E_ALIAS_CYCLE",
        FaultKind::ArgumentKind => "E_ARGUMENT_KIND",
        FaultKind::Arity => "E_ARITY",
        FaultKind::ConceptCycle => "E_CONCEPT_CYCLE",
        FaultKind::ConfigurationKind => "E_CONFIGURATION_KIND",
        FaultKind::ConstantInvalidValue => "E_CONSTANT_INVALID_VALUE",
        FaultKind::ConstantOperandType => "E_CONSTANT_OPERAND_TYPE",
        FaultKind::ConstantRuntime => "E_CONSTANT_RUNTIME",
        FaultKind::ConstantUnsupported => "E_CONSTANT_UNSUPPORTED",
        FaultKind::Constraint => "E_CONSTRAINT",
        FaultKind::ConsumerCreation => "E_CONSUMER_CREATION",
        FaultKind::CreateDefinition => "E_CREATE_DEFINITION",
        FaultKind::Duplicate => "E_DUPLICATE",
        FaultKind::DuplicateSpecialization => "E_DUPLICATE_SPECIALIZATION",
        FaultKind::ExpansionNotPack => "E_EXPANSION_NOT_PACK",
        FaultKind::FamilyArgumentKind => "E_FAMILY_ARGUMENT_KIND",
        FaultKind::FamilyResultSurface => "E_FAMILY_RESULT_SURFACE",
        FaultKind::FamilySignature => "E_FAMILY_SIGNATURE",
        FaultKind::FamilySurface => "E_FAMILY_SURFACE",
        FaultKind::IndexEmpty => "E_INDEX_EMPTY",
        FaultKind::IndexType => "E_INDEX_TYPE",
        FaultKind::InstanceCycle => "E_INSTANCE_CYCLE",
        FaultKind::Internal => "E_INTERNAL",
        FaultKind::Limit => "E_ALIAS_LIMIT",
        FaultKind::Member => "E_MEMBER",
        FaultKind::Name => "E_NAME",
        FaultKind::NoSpecialization => "E_NO_SPECIALIZATION",
        FaultKind::PackElementRuntime => "E_PACK_ELEMENT_RUNTIME",
        FaultKind::PackElementUntyped => "E_PACK_ELEMENT_UNTYPED",
        FaultKind::PackExpansionContext => "E_PACK_EXPANSION_CONTEXT",
        FaultKind::PackIndex => "E_PACK_INDEX",
        FaultKind::PackLengthMismatch => "E_PACK_LENGTH_MISMATCH",
        FaultKind::PackMultiple => "E_PACK_MULTIPLE",
        FaultKind::PackPattern => "E_PACK_PATTERN",
        FaultKind::PackPosition => "E_PACK_POSITION",
        FaultKind::PackUnexpanded => "E_PACK_UNEXPANDED",
        FaultKind::SchedulerUnsupported => "E_SCHEDULER_UNSUPPORTED",
        FaultKind::SpecializationAmbiguous => "E_SPECIALIZATION_AMBIGUOUS",
        FaultKind::SpecializationArity => "E_SPECIALIZATION_ARITY",
        FaultKind::SpecializationFamily => "E_SPECIALIZATION_FAMILY",
        FaultKind::SpecializationKind => "E_SPECIALIZATION_KIND",
        FaultKind::SpecializationOwner => "E_SPECIALIZATION_OWNER",
        FaultKind::SpecializationPattern => "E_SPECIALIZATION_PATTERN",
        FaultKind::TemplateRequirement => "E_TEMPLATE_REQUIREMENT",
        FaultKind::UnboundSpecializationParameter => "E_UNBOUND_SPECIALIZATION_PARAMETER",
        FaultKind::Usage => "E_USAGE",
        FaultKind::Visibility => "E_VISIBILITY",
        FaultKind::WorldDependency => "E_WORLD_DEPENDENCY",
    }
}
type Answer = Result<TermId, Diagnostic>;
struct Session<'a> {
    db: Db<'a>,
    sites: Vec<Option<Site>>,
    latest: Vec<Option<TermId>>,
    symbols: Vec<(String, SymbolId)>,
    classes: Vec<TermId>,
}
fn documents(parser: &Parser, case: &Case) -> Result<Vec<(String, Value)>, String> {
    case.documents
        .iter()
        .map(|(p, text)| Ok((p.clone(), parser.parse(text).map_err(|_| format!("invalid document {p}"))?.0)))
        .collect()
}
fn open<'a>(parser: &'a Parser, docs: &'a [(String, Value)], case: &Case) -> Result<Session<'a>, String> {
    let mut core = Core::new(parser, docs)?;
    core.link_all();
    let db = Db::new(core, case.session.max_depth as usize)?;
    let mut names = std::collections::HashMap::new();
    for (_, symbol) in db.core.symbols() {
        let Some(rhs) = symbol.origin.node().and_then(|node| after_token(node, "=")) else { continue };
        if let Some(scope) = symbol.members() {
            names.insert((symbol.name.as_str(), position(rhs), db.core.scope_file(scope)), (rhs, scope));
        }
    }
    let mut sites = Vec::new();
    for step in &case.script {
        let query = match step {
            Step::Query { query, .. } | Step::Apply { query, .. } => query,
            Step::SetParam(_) => {
                sites.push(None);
                continue;
            }
        };
        let at = (query.line as usize, query.column as usize);
        let site = match &query.alias {
            Some(name) => {
                names.get(&(name.as_str(), at, query.file.as_str())).map(|&(rhs, scope)| db.site(rhs, scope))
            }
            None => db.site_at(&query.file, at),
        };
        sites.push(Some(site.ok_or_else(|| format!("missing site {query:?}"))?));
    }
    let latest = vec![None; sites.len()];
    Ok(Session { db, sites, latest, symbols: Vec::new(), classes: Vec::new() })
}
fn depth(case: &Case) -> usize {
    case.script.iter().fold(case.session.max_depth as usize, |n, step| match step {
        Step::SetParam(SessionParam::MaxDepth(d)) => n.max(*d as usize),
        _ => n,
    })
}
impl Session<'_> {
    fn step(&mut self, case: &Case, i: usize) -> Result<Option<Answer>, String> {
        let (receiver, context) = match &case.script[i] {
            Step::SetParam(SessionParam::MaxDepth(d)) => {
                self.db.store().max_depth = *d as usize;
                return Ok(None);
            }
            // This oracle-only audit concerns a deferred recipe representation
            // the new kernel does not use. It has no effect on language semantics.
            Step::SetParam(SessionParam::VerifyDeferredComposition(_)) => return Ok(None),
            Step::Query { environment, .. } => (None, environment),
            Step::Apply { receiver, environment, .. } => {
                let term = self.latest[..i].get(*receiver).copied().flatten().ok_or("missing receiver")?;
                (Some(term), environment)
            }
        };
        let site = self.sites[i].ok_or("missing script site")?;
        let environment = if let Some(text) = context {
            if self.symbols.is_empty() {
                self.symbols =
                    self.db.core.symbols().map(|(id, _)| (render::symbol(&self.db, id), id)).collect();
            }
            let id =
                self.db.context_from(text, &self.symbols).ok_or_else(|| format!("invalid context at {i}"))?;
            if render::context(&self.db, id)? != *text {
                return Err(format!("context did not round-trip at {i}"));
            }
            id
        } else {
            self.db.empty()
        };
        let result = match receiver {
            Some(term) => self.db.apply_in(term, site, environment),
            None => self.db.resolve_in(site, environment),
        };
        self.latest[i] = result.ok();
        Ok(Some(result))
    }
    fn observe(&mut self, answer: Answer) -> Result<Observed, String> {
        let mut view = Observed {
            result: Rendered::Term(String::new()),
            class: 0,
            equivalent_to: Vec::new(),
            dependent: false,
        };
        match answer {
            Ok(term) => {
                view.result = Rendered::Term(render::render(&self.db, term)?);
                let store = self.db.store();
                let id = store.unalias(term);
                view.dependent = store.contains_dependent(id);
                view.class = self.classes.iter().position(|v| *v == id).unwrap_or_else(|| {
                    self.classes.push(id);
                    self.classes.len() - 1
                }) as u32;
                for (i, &other) in self.classes.iter().enumerate() {
                    if other != id && store.equivalent(id, other) {
                        view.equivalent_to.push(i as u32)
                    }
                }
            }
            Err((kind, at, detail)) => {
                let loc = self.db.loc(at);
                let (line, column) = position(loc.at);
                let (message, related) = match self.db.capture_diagnostic(at, detail) {
                    Some((message, notes)) => (
                        message,
                        notes.into_iter().map(|n| (n.file, n.line as u32, n.column as u32)).collect(),
                    ),
                    None => (garns_engine::db::explanation(kind).into(), self.db.duplicate_notes(detail)),
                };
                view.result = Rendered::Error(DiagnosticView {
                    code: if detail == Detail::ConceptLimit { "E_CONCEPT_LIMIT" } else { diagnostic(kind) }
                        .into(),
                    message,
                    file: self.db.core.scope_file(loc.scope).into(),
                    line: line as u32,
                    column: column as u32,
                    related,
                })
            }
        }
        Ok(view)
    }
}
impl Engine for Slice {
    fn run(&mut self, case: &Case, order: Order) -> Result<Run, String> {
        garns_decl::stack::run(depth(case), || {
            let p = Parser::embedded()?;
            let docs = documents(&p, case)?;
            replay(
                case,
                order,
                || open(&p, &docs, case),
                |s, i| s.step(case, i)?.map(|answer| s.observe(answer)).transpose(),
            )
        })?
    }
}
impl Metered for Slice {
    fn measure(&mut self, case: &Case) -> Result<(Vec<Observed>, Metrics), String> {
        garns_decl::stack::run(depth(case), || {
            let p = Parser::embedded()?;
            let docs = documents(&p, case)?;
            let mut s = open(&p, &docs, case)?;
            let mut results = Vec::new();
            for i in 0..case.script.len() {
                results.extend(s.step(case, i)?);
            }
            let work = metrics::metrics(&s.db);
            Ok((results.into_iter().map(|a| s.observe(a)).collect::<Result<_, _>>()?, work))
        })?
    }
}
