//! Thin query adapter. Slice scripts use only empty-context aliases.
mod metrics;
mod render;
use crate::{
    Engine,
    growth::{Metered, Metrics},
};
use garns_cases::{
    Case, DiagnosticView, Observed, Rendered, Step,
    order::{Order, Run, replay},
};
use garns_decl::{
    cst::{after_token, position},
    declarations::Core,
};
use garns_engine::{catalogue::Site, db::Db};
use garns_kernel::{FaultKind, TermId};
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
type Answer = Result<TermId, (FaultKind, Site)>;
struct Session<'a> {
    db: Db<'a>,
    sites: Vec<Site>,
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
        let Step::Query { query, environment: None, .. } = step else {
            return Err("outside slice script".into());
        };
        let key = (
            query.alias.as_deref().ok_or("expected alias")?,
            (query.line as usize, query.column as usize),
            query.file.as_str(),
        );
        let &(at, scope) = names.get(&key).ok_or_else(|| format!("missing site {query:?}"))?;
        sites.push(db.site(at, scope));
    }
    Ok(Session { db, sites, classes: Vec::new() })
}
impl Session<'_> {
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
            Err((kind, at)) => {
                let loc = self.db.loc(at);
                let (line, column) = position(loc.at);
                view.result = Rendered::Error(DiagnosticView {
                    code: diagnostic(kind).into(),
                    message: format!("{kind:?}"),
                    file: self.db.core.scope_file(loc.scope).into(),
                    line: line as u32,
                    column: column as u32,
                    related: vec![],
                })
            }
        }
        Ok(view)
    }
}
impl Engine for Slice {
    fn run(&mut self, case: &Case, order: Order) -> Result<Run, String> {
        garns_decl::stack::run(case.session.max_depth as usize, || {
            let p = Parser::embedded()?;
            let docs = documents(&p, case)?;
            replay(
                case,
                order,
                || open(&p, &docs, case),
                |s, i| s.observe(s.db.resolve(s.sites[i])).map(Some),
            )
        })?
    }
}
impl Metered for Slice {
    fn measure(&mut self, case: &Case) -> Result<(Vec<Observed>, Metrics), String> {
        garns_decl::stack::run(case.session.max_depth as usize, || {
            let p = Parser::embedded()?;
            let docs = documents(&p, case)?;
            let mut s = open(&p, &docs, case)?;
            let results: Vec<_> = s.sites.iter().map(|&site| s.db.resolve(site)).collect();
            let work = metrics::metrics(&s.db);
            Ok((results.into_iter().map(|a| s.observe(a)).collect::<Result<_, _>>()?, work))
        })?
    }
}
