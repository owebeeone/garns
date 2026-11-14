//! Authored references are continuations in the selection scheduler. Every
//! semantic dependency is requested before consuming its result; there is no
//! synchronous resolver fallback at this entry.
use super::*;
use crate::declarations::model::{Entity, FormalRole};
use crate::declarations::references::{Step, spine};
use crate::templates::reference_uses::FailureCause;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(in crate::templates) enum Source {
    Causal(super::source_uses::Demand),
    Entry(u32),
    /// A query after the caller has separately reported registration diagnostics.
    RegisteredEntry(u32),
    Registration(u32),
    Reference(u32, bool),
    Symbol(SymbolId, u32),
    Alias(SymbolId, u32),
    Creation(SymbolId, u32),
    Signature(SymbolId, u32),
    Apply(TermId, u32),
    Member(TermId, u32, u32),
    PatternArguments(SignatureId, u32, bool),
}
pub(in crate::templates) type SourceKey = (Source, EnvironmentId, bool);

impl Source {
    pub(super) fn site(self) -> u32 {
        match self {
            Self::Causal(demand) => demand.operation.site(),
            Self::Entry(s)
            | Self::RegisteredEntry(s)
            | Self::Registration(s)
            | Self::Reference(s, _)
            | Self::Symbol(_, s)
            | Self::Creation(_, s)
            | Self::Alias(_, s)
            | Self::Signature(_, s)
            | Self::Apply(_, s)
            | Self::Member(_, _, s)
            | Self::PatternArguments(_, s, _) => s,
        }
    }
    fn name(self) -> &'static str {
        match self {
            Self::Causal(_) => "causal",
            Self::Entry(_) => "entry",
            Self::RegisteredEntry(_) => "registered-entry",
            Self::Registration(_) => "registration",
            Self::Reference(_, false) => "reference",
            Self::Reference(_, true) => "pattern",
            Self::Symbol(_, _) => "symbol",
            Self::Alias(_, _) => "alias",
            Self::Creation(_, _) => "creation",
            Self::Signature(_, _) => "signature",
            Self::Apply(_, _) => "application",
            Self::Member(_, _, _) => "member",
            Self::PatternArguments(_, _, _) => "pattern-arguments",
        }
    }
}

impl<'a> Session<'a> {
    pub(in crate::templates) fn source_site(&mut self, node: &'a Value, scope: ScopeId) -> u32 {
        let pointer = node as *const Value as usize;
        if let Some(&id) = self.source_sites.get(&(pointer, scope)) {
            return id;
        }
        let id = u32::try_from(self.syntax_nodes.len()).expect("syntax arena exhausted");
        self.syntax_nodes.push((node, scope));
        self.source_sites.insert((pointer, scope), id);
        self.store.counters.source_syntax_entries += 1;
        id
    }

    /// A strict migration entry. It uses the same Runtime and selection nodes
    /// as retained guards; unsupported source dependencies return diagnostics.
    pub fn resolve_scheduled(
        &mut self,
        at: &'a Value,
        scope: ScopeId,
        environment: EnvironmentId,
    ) -> Answer<TermId> {
        let site = self.source_site(at, scope);
        let result = self.run_source(Source::Entry(site), environment);
        crate::templates::capture::query(self, None, at, scope, environment, &result);
        result
    }

    /// Complete an ordinary zero-written-argument application outside a running
    /// scheduler. Application consumers use this for concrete consumer headers.
    pub(crate) fn apply_scheduled(
        &mut self,
        receiver: TermId,
        at: &'a Value,
        scope: ScopeId,
        environment: EnvironmentId,
    ) -> Answer<TermId> {
        let site = self.source_site(at, scope);
        let result = self.run_source(Source::Apply(receiver, site), environment);
        crate::templates::capture::query(self, Some(receiver), at, scope, environment, &result);
        result
    }

    pub(in crate::templates) fn run_source(
        &mut self,
        source: Source,
        environment: EnvironmentId,
    ) -> Answer<TermId> {
        let effects = !matches!(
            source,
            Source::Registration(_) | Source::Signature(_, _) | Source::Alias(_, _)
        );
        if let Some(result) = self.source_results.get(&(source, environment, effects)) {
            return result.clone();
        }
        let empty = self.store.pack([]);
        let application = self.store.intern(Term::Pack(empty));
        self.source_depths.clear();
        self.source_depths.insert((source, environment, effects), 0);
        self.store.counters.retained_runs += 1;
        self.source_anchor = Some(application);
        let previous = std::mem::replace(&mut self.source_active, true);
        let result = self.run_graph(
            Key {
                effects,
                application,
                environment,
                operation: Operation::Source(source),
            },
            Rc::new(RefCell::new(crate::intern::map())),
        );
        self.source_active = previous;
        let Output::Term(result) = result.as_ref() else {
            unreachable!()
        };
        result.clone()
    }
    pub(in crate::templates) fn run_use(
        &mut self,
        operation: super::source_uses::UseOp,
        environment: EnvironmentId,
        context: super::super::reference_uses::UseContext,
    ) -> super::source_uses::UseAnswer {
        if self.source_active {
            let (at, scope) = self.syntax_nodes[operation.site() as usize];
            return Err(super::super::reference_uses::UseFailure {
                diagnostic: self.diagnostic(
                    Failure::new(
                        "E_INTERNAL",
                        "causal dependencies must be requested from the current scheduler",
                    ),
                    at,
                    scope,
                ),
                cause: FailureCause::Ordinary(self.uses.closed()),
            });
        }
        let source = Source::Causal(super::source_uses::Demand { operation, context });
        let pack = self.store.pack([]);
        let application = self.store.intern(Term::Pack(pack));
        self.source_depths.clear();
        self.source_depths.insert((source, environment, false), 0);
        self.source_active = true;
        self.source_anchor = Some(application);
        self.store.counters.retained_runs += 1;
        let output = self.run_graph(
            Key {
                effects: false,
                application,
                environment,
                operation: Operation::Source(source),
            },
            Rc::new(RefCell::new(crate::intern::map())),
        );
        self.source_active = false;
        let Output::Use(result) = output.as_ref() else {
            unreachable!()
        };
        result.clone()
    }
}

pub(super) async fn request<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    source: Source,
    environment: EnvironmentId,
    depth: usize,
) -> Answer<Rc<Output>> {
    let effects = key.effects
        && !matches!(
            source,
            Source::Alias(_, _)
                | Source::Signature(_, _)
                | Source::Registration(_)
                | Source::PatternArguments(_, _, _)
                | Source::Causal(super::source_uses::Demand {
                    operation: super::source_uses::UseOp::Probe(_)
                        | super::source_uses::UseOp::Describe(_),
                    ..
                })
        );
    if matches!(source, Source::Creation(_, _)) && !effects {
        let session = host.borrow();
        let (at, scope) = session.syntax_nodes[source.site() as usize];
        return session.fail(
            "E_SCHEDULER_UNSUPPORTED",
            "creation is unavailable in read-only source evaluation",
            at,
            scope,
        );
    }
    let (source, environment) = if let Source::Alias(symbol, site) = source {
        host.borrow_mut()
            .source_alias_key(symbol, site, environment)?
    } else if let Source::Creation(symbol, _) = source {
        let mut session = host.borrow_mut();
        let view = session.core.symbol(symbol);
        let at = view.origin.node().expect("authored creation");
        let scope = view.scope;
        let environment = session.declaration_environment(symbol, environment);
        (
            Source::Creation(symbol, session.source_site(at, scope)),
            environment,
        )
    } else {
        (source, environment)
    };
    {
        let owner = context.owner_key();
        let mut session = host.borrow_mut();
        let depth = if let Operation::Source(parent) = owner.operation {
            let parent_depth = session.source_depths[&(parent, owner.environment, owner.effects)];
            let syntax_child = source.site() != parent.site()
                && matches!(
                    source,
                    Source::Reference(_, _)
                        | Source::Causal(super::source_uses::Demand {
                            operation: super::source_uses::UseOp::Form(_, _)
                                | super::source_uses::UseOp::Reference(_)
                                | super::source_uses::UseOp::Describe(_),
                            ..
                        })
                );
            // Continuation adapters do not expand the language program.
            // Charge an alias producer or a nested syntax operand once.
            parent_depth
                + usize::from(
                    matches!(source, Source::Alias(_, _) | Source::Creation(_, _)) || syntax_child,
                )
        } else {
            depth
        };
        session
            .source_depths
            .entry((source, environment, effects))
            .or_insert(depth);
        session.store.counters.source_peak_dependency_keys = session
            .store
            .counters
            .source_peak_dependency_keys
            .max(session.source_depths.len() as u64);
    }
    let application = host.borrow().source_anchor.expect("source graph anchor");
    Ok(context
        .request(Key {
            effects,
            application,
            environment,
            operation: Operation::Source(source),
        })
        .await)
}

pub(super) async fn term<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    source: Source,
    environment: EnvironmentId,
    depth: usize,
) -> Answer<TermId> {
    let result = request(context, key, host, source, environment, depth).await?;
    let Output::Term(result) = result.as_ref() else {
        unreachable!()
    };
    result.clone()
}

pub(super) fn stalled(session: &Session<'_>, source: Source, cause: StallCause<Key>) -> Output {
    let (at, scope) = session.syntax_nodes[source.site() as usize];
    let code = if matches!(cause, StallCause::Cycle(_)) {
        "E_ALIAS_CYCLE"
    } else {
        "E_INTERNAL"
    };
    let error = session.diagnostic(Failure::new(code, "cyclic source dependency"), at, scope);
    failed(session, source, error)
}

fn failed(session: &Session<'_>, source: Source, error: Diagnostic) -> Output {
    if let Source::Causal(demand) = source {
        let failure = super::super::reference_uses::UseFailure {
            diagnostic: error,
            cause: FailureCause::Ordinary(session.uses.closed()),
        };
        return if matches!(demand.operation, super::source_uses::UseOp::Describe(_)) {
            Output::Description(Err(failure))
        } else {
            Output::Use(Err(failure))
        };
    }
    if matches!(source, Source::Signature(_, _)) {
        Output::Signature(Err(error))
    } else {
        Output::Term(Err(error))
    }
}

pub(super) async fn run<'run, 'a: 'run>(
    context: TaskContext<'run, Key, Output>,
    key: Key,
    host: Rc<RefCell<&'run mut Session<'a>>>,
    jobs: Jobs<'a>,
    source: Source,
) -> Output {
    let (at, scope, depth) = {
        let mut session = host.borrow_mut();
        *session
            .route_audit
            .scheduler
            .entry(source.name())
            .or_default() += 1;
        let (at, scope) = session.syntax_nodes[source.site() as usize];
        (
            at,
            scope,
            session.source_depths[&(source, key.environment, key.effects)],
        )
    };
    // Reusing a completed producer or joining an in-flight one does not
    // consume another expansion frame. The Runtime invokes this only for a
    // new key; consult the cross-run memo before enforcing its work budget.
    if let Some(value) = host
        .borrow()
        .source_results
        .get(&(source, key.environment, key.effects))
    {
        return Output::Term(value.clone());
    }
    let budget = host.borrow_mut().budget(depth, at, scope);
    if let Err(error) = budget {
        host.borrow_mut().store.counters.retained_context_limits += 1;
        return failed(&host.borrow(), source, error);
    }
    if let Source::Causal(demand) = source {
        if let super::source_uses::UseOp::Describe(site) = demand.operation {
            return Output::Description(
                super::source_uses::description::run(
                    &context,
                    key,
                    &host,
                    site,
                    demand.context,
                    depth,
                )
                .await,
            );
        }
        return Output::Use(
            super::source_uses::run(&context, key, &host, &jobs, demand, depth).await,
        );
    }
    if let Source::Signature(symbol, _) = source {
        return Output::Signature(
            super::source_signature::signature(&context, key, &host, symbol, source.site(), depth)
                .await,
        );
    }
    let result = match source {
        Source::RegisteredEntry(site) => {
            if !host.borrow().registered {
                Err(host.borrow().diagnostic(
                    Failure::new(
                        "E_INTERNAL",
                        "registered query requires completed registration",
                    ),
                    at,
                    scope,
                ))
            } else {
                term(
                    &context,
                    key,
                    &host,
                    Source::Reference(site, false),
                    key.environment,
                    depth,
                )
                .await
            }
        }
        Source::Entry(site) => {
            // List constant interning consumes this bounded intrinsic family;
            // its signature is a dependency rather than a recursive side effect.
            let (list, empty) = {
                let s = host.borrow();
                (
                    s.core.intrinsic("list").unwrap(),
                    s.store.empty_environment(),
                )
            };
            if let Err(error) = term(
                &context,
                key,
                &host,
                Source::Symbol(list, site),
                empty,
                depth + 1,
            )
            .await
            {
                return Output::Term(Err(error));
            }

            match term(
                &context,
                key,
                &host,
                Source::Registration(site),
                key.environment,
                depth,
            )
            .await
            {
                Ok(_) => {
                    term(
                        &context,
                        key,
                        &host,
                        Source::Reference(site, false),
                        key.environment,
                        depth,
                    )
                    .await
                }
                Err(error) => Err(error),
            }
        }
        Source::Registration(_) => {
            super::source_registration::register(&context, key, &host, depth, at, scope).await
        }
        Source::Reference(_, pattern) => {
            reference(&context, key, &host, source.site(), pattern, depth).await
        }
        Source::Symbol(symbol, site) => {
            evaluate_symbol(&context, key, &host, symbol, site, depth).await
        }
        Source::Creation(symbol, site) => {
            super::source_creation::produce(&context, key, &host, symbol, site, depth).await
        }
        Source::Alias(symbol, site) => {
            super::source_alias::produce(&context, key, &host, symbol, site, depth).await
        }
        Source::Apply(receiver, site) => {
            super::source_binding_task::apply(&context, key, &host, receiver, site, depth).await
        }
        Source::Member(receiver, name, site) => {
            member(&context, key, &host, receiver, name, site, depth).await
        }
        Source::PatternArguments(signature, site, defaults) => {
            super::source_registration::arguments(
                &context, key, &host, signature, site, depth, defaults,
            )
            .await
        }
        Source::Signature(_, _) | Source::Causal(_) => unreachable!(),
    };
    let reusable = match &result {
        // Environments are immutable identities. A pending result in this
        // environment remains pending; rebinding requests a different key.
        Ok(_) => true,
        Err(error) => {
            matches!(source, Source::Entry(_) | Source::RegisteredEntry(_))
                && !matches!(
                    error.code,
                    "E_ALIAS_LIMIT" | "E_CONCEPT_LIMIT" | "E_INTERNAL"
                )
        }
    };
    if reusable && !matches!(source, Source::Registration(_)) {
        let mut session = host.borrow_mut();
        if session
            .source_results
            .insert((source, key.environment, key.effects), result.clone())
            .is_none()
        {
            session.store.counters.source_cache_entries += 1;
        }
    }
    Output::Term(result)
}

pub(super) async fn reference<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    site: u32,
    pattern: bool,
    depth: usize,
) -> Answer<TermId> {
    let (at, scope, view) = {
        let session = host.borrow();
        let (at, scope) = session.syntax_nodes[site as usize];
        let view = spine(session.core.grammar(), at).map_err(|error| {
            session.diagnostic(Failure::new("E_INTERNAL", error.message), error.at, scope)
        })?;
        (at, scope, view)
    };
    let Some(view) = view else {
        return super::source_scalar::evaluate(context, key, host, at, scope, depth).await;
    };
    if view
        .steps
        .iter()
        .any(|step| matches!(step, Step::PackIndex { .. }))
    {
        return super::source_index::indexed(context, key, host, &view, at, scope, pattern, depth)
            .await;
    }
    segment(
        context,
        key,
        host,
        &view,
        &view.steps,
        None,
        at,
        scope,
        pattern,
        depth,
    )
    .await
}

pub(super) async fn segment<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    view: &crate::declarations::references::Spine<'a>,
    steps: &[Step<'a>],
    base: Option<TermId>,
    at: &'a Value,
    scope: ScopeId,
    pattern: bool,
    depth: usize,
) -> Answer<TermId> {
    let site = host.borrow_mut().source_site(at, scope);
    let mut value = if let Some(base) = base {
        base
    } else if let Some(name) = view.name {
        let symbol = {
            let session = host.borrow();
            session.core.lookup(name, scope).ok_or_else(|| {
                session.diagnostic(
                    Failure::new("E_NAME", format!("unresolved identifier {name}")),
                    view.root,
                    scope,
                )
            })?
        };
        term(
            context,
            key,
            host,
            Source::Symbol(symbol, site),
            key.environment,
            depth + 1,
        )
        .await?
    } else {
        let child = host.borrow_mut().source_site(view.root, scope);
        term(
            context,
            key,
            host,
            Source::Reference(child, pattern),
            key.environment,
            depth + 1,
        )
        .await?
    };
    let whole = at;
    for (step_index, step) in steps.iter().enumerate() {
        match step {
            Step::Member { at, name } => {
                let (name, site) = {
                    let mut session = host.borrow_mut();
                    (
                        session.retained_member_names.intern((*name).to_owned()).0,
                        session.source_site(at, scope),
                    )
                };
                value = term(
                    context,
                    key,
                    host,
                    Source::Member(value, name, site),
                    key.environment,
                    depth + 1,
                )
                .await?;
            }
            Step::Bracket { at, .. } => {
                let site = host.borrow_mut().source_site(at, scope);
                value = if pattern {
                    let (family, signature, category) = {
                        let session = host.borrow();
                        let family = session.store.unalias(value);
                        let (symbol, signature) = match *session.store.term(family) {
                            Term::Family {
                                symbol, signature, ..
                            }
                            | Term::FamilyVariable { symbol, signature } => (symbol, signature),
                            Term::FamilyView {
                                formal, signature, ..
                            } => (formal, signature),
                            _ => {
                                return session.fail(
                                    "E_SPECIALIZATION_PATTERN",
                                    "nested pattern requires a family receiver",
                                    at,
                                    scope,
                                );
                            }
                        };
                        (
                            family,
                            signature,
                            super::super::resolve::category(session.core.symbol(symbol).kind())
                                .unwrap_or(Category::Module),
                        )
                    };
                    let args = term(
                        context,
                        key,
                        host,
                        Source::PatternArguments(signature, site, true),
                        key.environment,
                        depth + 1,
                    )
                    .await?;
                    let (arguments, symbol) = {
                        let session = host.borrow();
                        let Term::Pack(arguments) = *session.store.term(args) else {
                            unreachable!()
                        };
                        let symbol = match *session.store.term(family) {
                            Term::Family { symbol, .. } | Term::FamilyVariable { symbol, .. } => {
                                symbol
                            }
                            Term::FamilyView { formal, .. } => formal,
                            _ => unreachable!(),
                        };
                        (arguments, symbol)
                    };
                    let _ = category;
                    super::source_patterns::application(
                        context,
                        key,
                        host,
                        family,
                        arguments,
                        symbol,
                        whole,
                        scope,
                        step_index + 1,
                        depth + 1,
                    )
                    .await?
                } else {
                    term(
                        context,
                        key,
                        host,
                        Source::Apply(value, site),
                        key.environment,
                        depth + 1,
                    )
                    .await?
                };
            }
            _ => {
                return host.borrow().fail(
                    "E_SCHEDULER_UNSUPPORTED",
                    "source reference step is not migrated",
                    at,
                    scope,
                );
            }
        }
    }
    let concept = {
        let s = host.borrow();
        !pattern
            && s.registered
            && matches!(s.store.term(s.store.unalias(value)),
            Term::Family { symbol, .. } if s.core.symbol(*symbol).kind() == Kind::Concept)
    };
    if concept {
        return term(
            context,
            key,
            host,
            Source::Apply(value, site),
            key.environment,
            depth + 1,
        )
        .await;
    }
    Ok(value)
}

async fn evaluate_symbol<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    symbol: SymbolId,
    site: u32,
    depth: usize,
) -> Answer<TermId> {
    {
        let mut session = host.borrow_mut();
        for (name, builtin) in [
            ("pack_length", PackBuiltin::Length),
            ("pack_element", PackBuiltin::Element),
        ] {
            if session.core.intrinsic(name) == Some(symbol) {
                return Ok(session.store.intern(Term::PackBuiltin(builtin)));
            }
        }
    }
    let bound = {
        let session = host.borrow();
        session.store.binding(key.environment, symbol).map(|value| {
            let family = matches!(&session.core.symbol(symbol).entity, Entity::Formal(formal) if matches!(formal.role, FormalRole::Family { .. }));
            (value, family)
        })
    };
    if let Some((value, family)) = bound {
        if !family {
            return Ok(value);
        }
        let output = request(
            context,
            key,
            host,
            Source::Signature(symbol, site),
            key.environment,
            depth + 1,
        )
        .await?;
        let Output::Signature(signature) = output.as_ref() else {
            unreachable!()
        };
        let signature = signature.clone()?;
        return Ok(host.borrow_mut().store.intern(Term::FamilyView {
            family: value,
            formal: symbol,
            signature,
            environment: key.environment,
        }));
    }
    let (environment, kind, role, formals, authored, at, scope) = {
        let mut session = host.borrow_mut();
        if let Some(value) = session.store.binding(key.environment, symbol) {
            return Ok(value);
        }
        let environment = session.declaration_environment(symbol, key.environment);
        let view = session.core.symbol(symbol);
        let role = match view.entity {
            Entity::Formal(ref formal) => Some(formal.role),
            _ => None,
        };
        let (at, scope) = session.syntax_nodes[site as usize];
        (
            environment,
            view.kind(),
            role,
            !view.formals.is_empty(),
            view.origin.node().is_some(),
            at,
            scope,
        )
    };
    if role == Some(FormalRole::Pack) {
        return Ok(host.borrow_mut().store.intern(Term::DependentPack(symbol)));
    }
    if let Some(role) = role {
        if !matches!(role, FormalRole::Family { .. }) {
            return Ok(host.borrow_mut().store.intern(Term::Variable {
                symbol,
                domain: super::super::resolve::domain(role),
            }));
        }
    }
    if formals || matches!(role, Some(FormalRole::Family { .. })) || kind == Kind::Concept {
        let output = request(
            context,
            key,
            host,
            Source::Signature(symbol, site),
            environment,
            depth + 1,
        )
        .await?;
        let Output::Signature(signature) = output.as_ref() else {
            unreachable!()
        };
        let signature = signature.clone()?;
        return Ok(host.borrow_mut().store.intern(if role.is_some() {
            Term::FamilyVariable { symbol, signature }
        } else {
            Term::Family {
                symbol,
                signature,
                environment,
            }
        }));
    }
    if kind == Kind::Instance {
        return term(
            context,
            key,
            host,
            Source::Creation(symbol, site),
            environment,
            depth + 1,
        )
        .await;
    }
    let category = super::super::resolve::category(kind).unwrap_or(Category::Module);
    let empty = host.borrow().store.empty_environment();
    let reference = host.borrow_mut().store.intern(if environment == empty {
        Term::Nominal { symbol, category }
    } else {
        Term::Bound {
            symbol,
            environment,
            category,
        }
    });
    if authored && matches!(kind, Kind::NameAlias | Kind::Type) {
        let (rhs, local) = host.borrow().alias_target(symbol, at, scope)?;
        let alias_site = host.borrow_mut().source_site(rhs, local);
        let target = term(
            context,
            key,
            host,
            Source::Alias(symbol, alias_site),
            environment,
            depth + 1,
        )
        .await?;
        let mut session = host.borrow_mut();
        return Ok(if kind == Kind::Type {
            session.declared_type(reference, target, symbol)
        } else {
            session.store.intern(Term::Alias { reference, target })
        });
    }
    if kind == Kind::Concept {
        return host.borrow().fail(
            "E_SCHEDULER_UNSUPPORTED",
            "bare source concept is not migrated",
            at,
            scope,
        );
    }
    Ok(reference)
}

async fn member<'run, 'a: 'run>(
    context: &TaskContext<'run, Key, Output>,
    key: Key,
    host: &Rc<RefCell<&'run mut Session<'a>>>,
    receiver: TermId,
    name: u32,
    site: u32,
    depth: usize,
) -> Answer<TermId> {
    if let Some(surface) = surface_member(&mut host.borrow_mut(), receiver, name, site)? {
        return Ok(surface);
    }
    let target = member_identity(&mut host.borrow_mut(), receiver, name, site)?;
    let Some((found, environment)) = target else {
        let mut session = host.borrow_mut();
        let name = session.retained_member_names.get(name).clone();
        return Ok(session.store.intern(Term::Member { receiver, name }));
    };
    term(
        context,
        key,
        host,
        Source::Symbol(found, site),
        environment,
        depth + 1,
    )
    .await
}

// The application-only cycle adapter cannot interpret source-anchor keys. A
// mixed SCC has one deterministic authored source origin, prepared once and
// shared by all typed terminal outputs. Pure retained SCCs keep their policy.
pub(super) fn cycle_error(
    session: &Session<'_>,
    jobs: &crate::intern::Map<TermId, Rc<Job<'_>>>,
    members: &[Key],
    visits: &mut u64,
) -> Option<Diagnostic> {
    let mut origin = None;
    let mut concept = false;
    let mut creation = false;
    for member in members {
        *visits += 1;
        if let Some(job) = jobs.get(&member.application) {
            concept |= session.core.symbol(job.plan.primary).kind() == Kind::Concept;
        }
        if let Operation::Source(source) = member.operation {
            creation |= matches!(source, Source::Creation(_, _));
            let (at, scope) = session.syntax_nodes[source.site() as usize];
            let rank = match source {
                Source::Apply(_, _) => 0,
                Source::Reference(_, _) => 1,
                _ => 2,
            };
            let order = (
                rank,
                session.core.scope_file(scope),
                crate::cst::position(at),
            );
            if origin
                .as_ref()
                .is_none_or(|(previous, _, _)| order < *previous)
            {
                origin = Some((order, at, scope));
            }
        }
    }
    let (_, at, scope) = origin?;
    Some(session.diagnostic(
        Failure::new(
            if creation {
                "E_INSTANCE_CYCLE"
            } else if concept {
                "E_CONCEPT_CYCLE"
            } else {
                "E_ALIAS_CYCLE"
            },
            "cyclic source dependency",
        ),
        at,
        scope,
    ))
}

pub(super) fn member_identity(
    session: &mut Session<'_>,
    receiver: TermId,
    name: u32,
    site: u32,
) -> Answer<Option<(SymbolId, EnvironmentId)>> {
    let (at, scope) = session.syntax_nodes[site as usize];
    let name = session.retained_member_names.get(name);
    let mut base = session.store.unalias(receiver);
    while let Term::Declared { reference, .. } = *session.store.term(base) {
        base = session.store.unalias(reference);
    }
    let (mut base, surface) = match *session.store.term(base) {
        Term::Surface(inner) => (inner, true),
        _ => (base, false),
    };
    let component = if let Term::Component {
        instance,
        definition,
    } = *session.store.term(base)
    {
        base = session.store.unalias(definition);
        Some(instance)
    } else {
        None
    };
    let (symbol, environment) = match *session.store.term(base) {
        Term::Application { .. } => session.selected.get(&base).copied().ok_or_else(|| {
            session.diagnostic(
                Failure::new(
                    "E_SCHEDULER_UNSUPPORTED",
                    "source member needs a completed selection",
                ),
                at,
                scope,
            )
        })?,
        Term::Nominal { symbol, .. } => {
            let empty = session.store.empty_environment();
            (
                symbol,
                session.store.owned_environment(empty, symbol, Vec::new()),
            )
        }
        Term::Family {
            symbol,
            environment,
            ..
        } => (
            symbol,
            session
                .store
                .owned_environment(environment, symbol, Vec::new()),
        ),
        Term::Bound {
            symbol,
            environment,
            ..
        } => (
            symbol,
            session
                .store
                .owned_environment(environment, symbol, Vec::new()),
        ),
        _ => {
            return Ok(None);
        }
    };
    let environment = if let Some(instance) = component {
        session
            .store
            .component_environment(environment, symbol, instance)
    } else {
        environment
    };
    let found = session
        .core
        .symbol(symbol)
        .members()
        .and_then(|members| session.core.names(members).get(name))
        .or_else(|| {
            let Term::Application { family, .. } = *session.store.term(base) else {
                return None;
            };
            let Term::Family {
                symbol: primary, ..
            } = *session.store.term(family)
            else {
                return None;
            };
            session
                .core
                .symbol(primary)
                .members()
                .and_then(|members| session.core.names(members).get(name))
                .filter(|&found| {
                    session.core.symbol(found).visibility == Visibility::Public
                        && matches!(session.core.symbol(found).entity, Entity::Formal(_))
                })
        })
        .ok_or_else(|| {
            session.diagnostic(
                Failure::new(
                    "E_MEMBER",
                    format!("{} has no member {name}", session.core.symbol(symbol).name),
                ),
                at,
                scope,
            )
        })?;
    if session.core.symbol(found).visibility != Visibility::Public {
        if surface {
            return session.fail(
                "E_MEMBER",
                format!(
                    "{} has no public member {name}",
                    session.core.symbol(symbol).name
                ),
                at,
                scope,
            );
        }
        let mut current = if surface { None } else { Some(scope) };
        let mut inside = false;
        while let Some(scope) = current {
            let view = session.core.scope(scope);
            if view.role == crate::declarations::model::ScopeRole::Owned(symbol) {
                inside = true;
                break;
            }
            current = view.parent;
        }
        if !inside {
            return session.fail(
                "E_VISIBILITY",
                format!("member {name} is not public"),
                at,
                scope,
            );
        }
    }
    Ok(Some((found, environment)))
}

// Surface is a projection of a module's public contract, not an authored
// member. Its identity does not require selecting or inspecting another body.
pub(super) fn surface_member(
    session: &mut Session<'_>,
    receiver: TermId,
    name: u32,
    site: u32,
) -> Answer<Option<TermId>> {
    if session.retained_member_names.get(name) != "Surface" {
        return Ok(None);
    }
    let base = session.store.unalias(receiver);
    let mut cursor = base;
    let symbol = loop {
        match *session.store.term(cursor) {
            Term::Component { definition, .. } => {
                cursor = definition;
            }
            Term::Application { family, .. } | Term::PendingApplication { family, .. } => {
                cursor = family
            }
            Term::Nominal { symbol, .. }
            | Term::Bound { symbol, .. }
            | Term::Family { symbol, .. } => break Some(symbol),
            _ => break None,
        }
    };
    let Some(symbol) = symbol else {
        return Ok(None);
    };
    if session.core.symbol(symbol).kind() != Kind::Module {
        return Ok(None);
    }
    if matches!(session.store.term(base), Term::Family { .. })
        && session
            .registries
            .get(&symbol)
            .is_some_and(|r| !r.candidates().is_empty())
    {
        let (at, scope) = session.syntax_nodes[site as usize];
        return session.fail(
            "E_FAMILY_SURFACE",
            "unspecialized family has no implicit common surface; require an explicit interface",
            at,
            scope,
        );
    }
    Ok(Some(session.store.intern(Term::Surface(base))))
}
