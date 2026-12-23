//! Product boundary for the query engine. The same store passes from graph
//! construction to each entry and back, so all published IDs remain valid.
use garns_decl::{
    cst::position,
    declarations::{
        Core,
        model::{Diagnostic, ScopeId, SymbolId},
    },
};
use garns_engine::db::{self, Db, Detail, Frame};
use garns_kernel::FaultKind;
use garns_syntax::Value;
use garns_values::Constant;
use std::{
    collections::BTreeMap,
    ops::{Deref, DerefMut},
};

pub use garns_kernel::{Category, Domain, EnvironmentId, InstanceId, PackId, Segment, Store, Term, TermId};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RouteAudit {
    pub root: BTreeMap<&'static str, u64>,
    pub in_task: BTreeMap<&'static str, u64>,
    pub scheduler: BTreeMap<&'static str, u64>,
    pub helpers: BTreeMap<&'static str, u64>,
}

#[derive(Debug)]
pub struct Failure {
    pub code: &'static str,
    pub message: String,
}

// Carry one query's complete report to its recording boundary. Consumers
// that inspect the deciding fault still see its code and source position.
#[derive(Debug)]
pub(crate) struct QueryDiagnostics {
    primary: Diagnostic,
    siblings: Vec<Diagnostic>,
}

impl QueryDiagnostics {
    fn from_query(db: &Db<'_>, error: db::Diagnostic, env: EnvironmentId) -> Self {
        let (primary, rest) = db.argument_diagnostics(error, env);
        Self {
            primary: report(db, primary),
            siblings: rest.into_iter().map(|d| report(db, d)).collect(),
        }
    }

    pub(crate) fn into_primary(self) -> Diagnostic {
        self.primary
    }

    pub(crate) fn diagnostics(self) -> impl Iterator<Item = Diagnostic> {
        std::iter::once(self.primary).chain(self.siblings)
    }
}

impl From<Diagnostic> for QueryDiagnostics {
    fn from(primary: Diagnostic) -> Self {
        Self { primary, siblings: Vec::new() }
    }
}

impl Deref for QueryDiagnostics {
    type Target = Diagnostic;

    fn deref(&self) -> &Diagnostic {
        &self.primary
    }
}

pub struct Session<'a> {
    frame: Option<Frame<'a>>,
    pub route_audit: RouteAudit,
    constants: db::Constants,
}

impl<'a> Deref for Session<'a> {
    type Target = Frame<'a>;
    fn deref(&self) -> &Self::Target {
        self.frame.as_ref().expect("session accessed during an exclusive query")
    }
}
impl DerefMut for Session<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.frame.as_mut().expect("session accessed during an exclusive query")
    }
}

impl<'a> Session<'a> {
    pub fn new(core: Core<'a>, max_depth: usize) -> Result<Self, Failure> {
        Self::start(Db::new(core, max_depth), max_depth)
    }

    pub(crate) fn library(core: Core<'a>, max_depth: usize) -> Result<Self, Failure> {
        Self::start(Db::library(core, max_depth), max_depth)
    }

    fn start(db: Result<Db<'a>, String>, max_depth: usize) -> Result<Self, Failure> {
        let db = db.map_err(|message| Failure {
            code: if max_depth == 0 {
                "E_USAGE"
            } else {
                "E_INTERNAL"
            },
            message,
        })?;
        Ok(Self {
            frame: Some(db.suspend()),
            route_audit: RouteAudit::default(),
            constants: db::Constants::default(),
        })
    }

    pub fn constant_value(&self, term: TermId) -> Option<&Constant> {
        self.constants.get(self.store.unalias(term))
    }

    pub fn resolve(
        &mut self,
        at: &'a Value,
        scope: ScopeId,
        env: EnvironmentId,
    ) -> Result<TermId, Diagnostic> {
        self.resolve_scheduled(at, scope, env)
    }

    pub fn resolve_scheduled(
        &mut self,
        at: &'a Value,
        scope: ScopeId,
        env: EnvironmentId,
    ) -> Result<TermId, Diagnostic> {
        self.resolve_checked(at, scope, env).map_err(QueryDiagnostics::into_primary)
    }

    pub(crate) fn resolve_checked(
        &mut self,
        at: &'a Value,
        scope: ScopeId,
        env: EnvironmentId,
    ) -> Result<TermId, QueryDiagnostics> {
        self.query(env, |db| db.resolve_in(db.site(at, scope), env))
    }

    pub(crate) fn condition(
        &mut self,
        at: &'a Value,
        scope: ScopeId,
        env: EnvironmentId,
    ) -> Result<TermId, QueryDiagnostics> {
        self.query(env, |db| db.condition_in(db.site(at, scope), env))
    }

    pub(crate) fn executable_member(
        &mut self,
        receiver: TermId,
        at: &'a Value,
        scope: ScopeId,
        env: EnvironmentId,
        name: &str,
    ) -> Result<TermId, QueryDiagnostics> {
        self.query(env, |db| db.member_in(receiver, db.site(at, scope), env, name))
    }

    pub(crate) fn source_member(
        &mut self,
        receiver: TermId,
        at: &'a Value,
        scope: ScopeId,
        env: EnvironmentId,
        name: &str,
    ) -> Result<(TermId, Option<SymbolId>), QueryDiagnostics> {
        let mut alias = None;
        let term = self.query(env, |db| {
            let (term, selected) = db.member_with_alias(receiver, db.site(at, scope), env, name)?;
            alias = selected;
            Ok(term)
        })?;
        Ok((term, alias))
    }

    pub(crate) fn validate_headers(&mut self) -> Vec<Diagnostic> {
        let db = self.resume();
        let issues = db
            .validate_headers()
            .into_iter()
            .flat_map(|d| QueryDiagnostics::from_query(&db, d, db.empty()).diagnostics())
            .collect();
        self.frame = Some(db.suspend());
        issues
    }

    pub(crate) fn field_default(
        &mut self,
        at: &'a Value,
        scope: ScopeId,
        env: EnvironmentId,
        ty: TermId,
    ) -> Result<TermId, QueryDiagnostics> {
        self.query(env, |db| db.field_default(db.site(at, scope), env, ty))
    }

    pub(crate) fn default_argument(
        &mut self,
        at: &'a Value,
        scope: ScopeId,
        env: EnvironmentId,
        formal: garns_decl::declarations::model::SymbolId,
    ) -> Result<TermId, QueryDiagnostics> {
        self.query(env, |db| db.default_argument(db.site(at, scope), env, formal))
    }

    pub(crate) fn apply_scheduled(
        &mut self,
        receiver: TermId,
        at: &'a Value,
        scope: ScopeId,
        env: EnvironmentId,
    ) -> Result<TermId, QueryDiagnostics> {
        self.query(env, |db| db.apply_in(receiver, db.site(at, scope), env))
    }

    fn resume(&mut self) -> Db<'a> {
        self.frame.take().expect("one active entry per session").resume()
    }

    /// Read the engine counters without starting a query or changing the route audit.
    pub fn metrics(&mut self) -> (garns_kernel::StoreMetrics, garns_kernel::execution::Metrics, [u64; 7]) {
        let db = self.resume();
        let metrics = db.metrics();
        self.frame = Some(db.suspend());
        metrics
    }

    fn query(
        &mut self,
        env: EnvironmentId,
        execute: impl FnOnce(&Db<'a>) -> Result<TermId, db::Diagnostic>,
    ) -> Result<TermId, QueryDiagnostics> {
        let db = self.resume();
        let before = db.metrics().1.unique_tasks;
        db.track_constants();
        let result = execute(&db).map_err(|error| QueryDiagnostics::from_query(&db, error, env));
        if db.metrics().1.unique_tasks != before {
            *self.route_audit.scheduler.entry("entry").or_default() += 1;
        }
        self.constants.publish(&db);
        self.frame = Some(db.suspend());
        result
    }
}

fn report(db: &Db<'_>, (kind, at, detail): db::Diagnostic) -> Diagnostic {
    let site = db.loc(at);
    let (line, column) = position(site.at);
    let notes = db.argument_notes(at, detail).or_else(|| db.capture_diagnostic(at, detail));
    let (message, related) = notes.unwrap_or_else(|| {
        let related = match detail {
            Detail::Duplicate(symbols) => symbols.into_iter().map(|s| db.core.note(s)).collect(),
            _ => Vec::new(),
        };
        let message = match detail {
            _ if kind == FaultKind::Limit => format!(
                "{} resolution exceeds limit {}. Use --max-template-depth to increase it.",
                if detail == Detail::ConceptLimit {
                    "Concept"
                } else {
                    "Template"
                },
                db.store().max_depth
            ),
            Detail::Explanation(id) => db.text(id),
            Detail::StaticPath(rule) => format!("{} requires a plain dotted name path", db.text(rule).replace('_', " ")),
            Detail::Name(name) => format!("unresolved name {}", db.text(name)),
            Detail::InheritedAmbiguity(name) => format!("ambiguous inherited member {}", db.text(name)),
            Detail::Member(owner, name) => {
                format!("{} has no member {}", db.symbol(owner).name, db.text(name))
            }
            Detail::NoMatch(owner) => format!("no matching implementation for {}", db.symbol(owner).name),
            Detail::Requirement { symbol, entry } => {
                let target = if entry { "family" } else { "template" };
                format!("{target} requirement is false for {}", db.symbol(symbol).name)
            }
            Detail::Text(message) => message.to_owned(),
            _ => db::explanation(kind).to_owned(),
        };
        (message, related)
    });
    Diagnostic {
        code: if matches!(detail, Detail::StaticPath(_)) {
            "E_STATIC_PATH"
        } else if matches!(detail, Detail::InheritedAmbiguity(_)) {
            "E_AMBIGUOUS"
        } else if detail == Detail::ConceptLimit {
            "E_CONCEPT_LIMIT"
        } else {
            diagnostic(kind)
        },
        message,
        file: db.core.scope_file(site.scope).to_owned(),
        line,
        column,
        related,
        source_node: Some(std::ptr::from_ref(site.at) as usize),
        cycle_origin: None,
    }
}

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
