//! A single kernel schedule drives written arguments, expansions, formal
//! defaults, and rebinding a completed family view to its supplied family.
use crate::{
    catalogue as q,
    compatible::check,
    db::{Cx, Db, Eval, Fact, Stop, Uses},
    expansion, reference,
};
use garns_decl::cst::nodes;
use garns_kernel::{
    self as k, BindInput, BindOrigin, BindProgress, BindRequest, EnvironmentId, Facet, FaultKind, PackId,
    Slot, Term, TermId, declarations::model::SymbolId, dependence::Dep,
};

mod signature;
pub(crate) use signature::{form_default, signature, signature_for, slot, slot_for};

struct Input {
    at: q::Site,
    kind: BindInput,
    value: Option<Fact>,
}

impl Input {
    fn captured(db: &Db<'_>, at: q::Site, pack: PackId, deps: Uses) -> Self {
        let value = Fact::new(db.intern(Term::Pack(pack)), deps);
        Self { at, kind: BindInput::Captured(pack), value: Some(value) }
    }
}

type UsesBySymbol = Vec<(SymbolId, Fact)>;

pub(crate) async fn apply(cx: &Cx<'_, '_>, key: q::Apply) -> Eval<Fact> {
    let db = cx.db();
    let family = db.unalias(db.tid(key.receiver));
    if let Some(pack) = key.formed {
        return bind_formed(cx, family, db.pid(pack), key.site).await;
    }
    let loc = db.loc(key.site);
    let caller = db.eid(key.environment);
    let mut inputs = Vec::new();
    let mut errors = Vec::new();
    if let Some(args) = db.g().first(loc.at, "bracket_arguments") {
        for arg in nodes(args) {
            let at = db.site(arg, loc.scope);
            let input = match expansion::expand(cx, at, caller).await {
                Ok(None) => Input { at, kind: BindInput::Written, value: None },
                Ok(Some((kind @ BindInput::Captured(_), value))) => Input { at, kind, value: Some(value) },
                Ok(Some((kind, _))) => Input { at, kind, value: None },
                Err(error) => {
                    // Its unknown width must not shift the remaining arguments
                    // into invented receiving slots. Still form each sibling.
                    errors.push((inputs.len(), error));
                    let term = db.intern(Term::PendingExpansion { syntax: at.0, environment: caller });
                    Input { at, kind: BindInput::Pending(term), value: None }
                }
            };
            inputs.push(input);
        }
    }
    drive(cx, family, caller, key.site, inputs, errors).await
}

pub(crate) async fn bind_formed(
    cx: &Cx<'_, '_>,
    family: TermId,
    arguments: PackId,
    site: q::Site,
) -> Eval<Fact> {
    let db = cx.db();
    let input = Input::captured(db, site, arguments, Uses::default());
    drive(cx, db.unalias(family), db.empty(), site, vec![input], Vec::new()).await
}

async fn drive(
    cx: &Cx<'_, '_>,
    mut family: TermId,
    caller: EnvironmentId,
    site: q::Site,
    mut inputs: Vec<Input>,
    mut errors: Vec<(usize, Stop)>,
) -> Eval<Fact> {
    let db = cx.db();
    let mut contracts = Vec::new();
    loop {
        let (symbol, outer, signature) = match db.node(family) {
            Term::Family { symbol, environment, signature } => (symbol, environment, signature),
            Term::FamilyView { formal, environment, signature, .. } => (formal, environment, signature),
            Term::FamilyVariable { .. } => return Err(db.pending()),
            _ => return Err(db.fail(FaultKind::ArgumentKind, site, Dep::default())),
        };
        let mut progress = BindProgress::new(&db.store(), signature, inputs.iter().map(|i| i.kind).collect())
            .map_err(|e| db.fail(e.kind, site, Dep::default()))?;
        let sig = db.store().signature_of(signature).clone();
        let mut frame = Frame { site, prefix: outer, caller, assigned: Vec::new(), default: None };
        let mut shape = Dep::default();
        for input in &inputs {
            if let BindInput::Captured(_) = input.kind
                && let Some(pack) = input.value
            {
                shape = db.union(shape, pack.deps[Facet::Shape]);
            }
        }
        if let Err(failure) = progress.check_arity() {
            errors.push((inputs.len(), db.fail(failure.kind, site, shape)));
        }
        loop {
            let request = progress.next(&mut db.store());
            let Some(request) = request else { break };
            if let Err(error) = frame.answer(cx, &mut progress, request, &sig, &mut inputs).await {
                let order = match request {
                    BindRequest::Written { segment, .. }
                    | BindRequest::Admit {
                        origin: BindOrigin::Written(segment) | BindOrigin::Captured { segment, .. },
                        ..
                    } => segment,
                    _ => inputs.len(),
                };
                errors.push((order, error));
                progress.skip_failed().map_err(|e| db.fail(e.kind, site, Dep::default()))?;
            }
        }
        errors.sort_by_key(|(index, _)| *index);
        if let Some(error) = errors.drain(..).map(|(_, error)| error).reduce(|a, b| db.merge(a, b)) {
            return Err(error);
        }
        let binding = progress.finish(&mut db.store()).map_err(|e| db.fail(e.kind, site, shape))?;
        let k::Binding::Bound { arguments, environment } = binding else {
            return Err(db.pending());
        };
        let bindings = db.store().bindings(environment).to_vec();
        let env = db.store().owned_environment(outer, symbol, bindings);
        if let Some(formal) = sig.formals.last().filter(|f| f.slot == Slot::Pack) {
            let tail = db.store().binding(env, formal.symbol).expect("bound variadic formal");
            frame.assigned.push((formal.symbol, tail_use(db, tail, &inputs, sig.fixed_len(), shape)));
        }
        if let Term::FamilyView { family: next, .. } = db.node(family) {
            if let k::declarations::model::Entity::Formal(f) = &db.symbol(symbol).entity
                && let Some(node) = f.constraint
            {
                contracts.push((db.site(node, f.constraint_scope), env));
            }
            family = db.unalias(next);
            inputs = forward(db, site, &frame.assigned, sig.fixed_len());
            continue;
        }
        let result = reference::complete(cx, family, arguments, env, frame.assigned, site).await?;
        // The actual family must finish selection before its completed result
        // is checked against each enclosing formal's bound surface.
        for (at, env) in contracts.into_iter().rev() {
            let expected = cx.expr(at, env).await?;
            let checked = check(cx, result, expected, k::Domain::only(k::Category::Module), site).await;
            if let Err(Stop::Failed(report)) = &checked
                && db.issue(&report.reported) == (FaultKind::Constraint, site)
            {
                return Err(db.fail(FaultKind::FamilyResultSurface, site, Dep::default()));
            }
            checked?;
        }
        return Ok(result);
    }
}

struct Frame {
    site: q::Site,
    prefix: EnvironmentId,
    caller: EnvironmentId,
    assigned: UsesBySymbol,
    default: Option<Fact>,
}

impl Frame {
    async fn answer(
        &mut self,
        cx: &Cx<'_, '_>,
        progress: &mut BindProgress,
        request: BindRequest,
        signature: &k::Signature,
        inputs: &mut [Input],
    ) -> Eval<()> {
        let db = cx.db();
        let internal = |e: k::Failure| db.fail(e.kind, self.site, Dep::default());
        match request {
            BindRequest::Written { segment, formal } => {
                let input = &mut inputs[segment];
                let value = if let Some(value) = input.value {
                    value
                } else {
                    form(cx, input.at, self.caller, formal.map(|i| &signature.formals[i].slot), self.prefix)
                        .await?
                };
                input.value = Some(value);
                progress.supply(&mut db.store(), value.term).map_err(internal)
            }
            BindRequest::Default { formal, .. } => {
                let result = form_default(cx, &signature.formals[formal], self.prefix).await;
                let value = self.project(db, result)?;
                self.default = Some(value);
                progress.supply(&mut db.store(), value.term).map_err(internal)
            }
            BindRequest::Admit { formal, actual, origin, .. } => {
                let formal = &signature.formals[formal];
                let mut value = match origin {
                    BindOrigin::Written(segment) => inputs[segment].value.expect("supplied written operand"),
                    BindOrigin::Captured { segment, offset } => {
                        let captured = inputs[segment].value.expect("expanded pack");
                        Fact::new(actual, db.element(captured, offset))
                    }
                    BindOrigin::Default => self.default.take().expect("supplied default"),
                };
                value.term = actual;
                let at = match origin {
                    BindOrigin::Written(i) if matches!(formal.slot,Slot::Fixed{domain,..} if domain==k::Domain::only(k::Category::Value)) => {
                        inputs[i].at
                    }
                    _ => self.site,
                };
                if let Err(error) = admit(cx, &formal.slot, value, self.prefix, self.site).await {
                    if let Stop::Failed(report) = &error
                        && db.issue(&report.reported) == (FaultKind::ConstantOperandType, self.site)
                        && at != self.site
                    {
                        return Err(db.fail(FaultKind::ConstantOperandType, at, value.deps[Facet::Type]));
                    }
                    return self.project(db, Err(error)).map(|_| ());
                }
                progress.accept(&mut db.store()).map_err(internal)?;
                self.prefix = db.store().extend_environment(self.prefix, vec![(formal.symbol, actual)]);
                self.assigned.push((formal.symbol, value));
                Ok(())
            }
        }
    }

    fn project(&self, db: &Db<'_>, value: Eval<Fact>) -> Eval<Fact> {
        db.substitute(value, &self.assigned)
    }
}

/// Only a written argument or an omitted default can be formed under an
/// expected type or implicitly applied. Captured inputs skip both operations.
async fn form(
    cx: &Cx<'_, '_>,
    at: q::Site,
    env: EnvironmentId,
    slot: Option<&Slot>,
    prefix: EnvironmentId,
) -> Eval<Fact> {
    let db = cx.db();
    let Some(Slot::Fixed { domain, constraint, .. }) = slot else { return cx.expr(at, env).await };
    if domain.accepts(k::Category::Value)
        && let Some(term) = constraint
    {
        let expected = evaluate(cx, *term, prefix).await?;
        let request = q::Reference {
            site: at,
            environment: db.env(env),
            mode: q::ReferenceMode::Form(Some(db.type_id(expected.term))),
            effects: cx.effects(),
        };
        return cx.read(request, at).await;
    }
    let actual = cx.expr(at, env).await?;
    if domain.accepts(k::Category::Module)
        && let Term::Family { signature, .. } = db.node(db.unalias(actual.term))
        && db
            .store()
            .signature_of(signature)
            .formals
            .iter()
            .all(|f| matches!(f.slot, Slot::Pack | Slot::Fixed { default: Some(_), .. }))
    {
        let empty = db.store().pack([]);
        let request = q::Apply {
            receiver: db.term(actual.term),
            site: at,
            environment: db.env(env),
            formed: Some(db.pack_id(empty)),
            effects: cx.effects(),
        };
        return db.through(actual, cx.read(request, at).await);
    }
    Ok(actual)
}

async fn evaluate(cx: &Cx<'_, '_>, term: TermId, env: EnvironmentId) -> Eval<Fact> {
    if let Term::PendingValue { syntax, .. } = cx.db().node(term) {
        cx.expr(q::Site(syntax), env).await
    } else {
        Ok(Fact::closed(term))
    }
}

/// Check the kind and nested signature before requesting semantic compatibility.
/// Captures already denote terms and must never be implicitly applied here.
pub(crate) async fn admit(
    cx: &Cx<'_, '_>,
    slot: &Slot,
    actual: Fact,
    context: EnvironmentId,
    site: q::Site,
) -> Eval<()> {
    let db = cx.db();
    let Slot::Fixed { domain, family, constraint, .. } = *slot else {
        return Ok(());
    };
    let kind = Slot::Fixed { domain, family, constraint: None, default: None };
    db.store().admit(&kind, actual.term).map_err(|e| {
        let facet = e.kind.admission_failure_facet(k::faults::AdmissionContext::General);
        db.fail(e.kind, site, actual.deps[facet])
    })?;
    if let Some(term) = constraint
        && family.is_none()
    {
        let expected = evaluate(cx, term, context).await?;
        check(cx, actual, expected, domain, site).await?;
    }
    Ok(())
}

/// A family view applies defaults according to the public signature first.
/// Pass its fixed slots through as already formed inputs and splice the
/// variadic slot as a single pack, preserving the original argument uses.
fn forward(db: &Db<'_>, at: q::Site, values: &[(SymbolId, Fact)], fixed: usize) -> Vec<Input> {
    values
        .iter()
        .enumerate()
        .map(|(index, (_, value))| {
            let kind = if index == fixed
                && let Term::Pack(pack) = db.node(value.term)
            {
                BindInput::Captured(pack)
            } else {
                BindInput::Written
            };
            Input { at, kind, value: Some(*value) }
        })
        .collect()
}

fn tail_use(db: &Db<'_>, term: TermId, inputs: &[Input], mut skip: usize, shape: Dep) -> Fact {
    if skip == 0
        && let [Input { kind: BindInput::Captured(_), value: Some(v), .. }] = inputs
    {
        return Fact { term, ..*v };
    }
    let mut deps = Uses::default();
    let mut elements = Vec::new();
    for input in inputs {
        let value = input.value.expect("successful concrete binding");
        match input.kind {
            BindInput::Written if skip > 0 => skip -= 1,
            BindInput::Written => {
                let mut scalar = value.deps;
                scalar[Facet::Shape] = Dep::default();
                deps = db.join(deps, scalar);
                elements.push(value);
            }
            BindInput::Captured(pack) => {
                let length = db.store().len(pack);
                if skip < length {
                    deps = db.join(deps, value.deps);
                    // Only a complete, sole capture can use the original
                    // element coordinates without rebasing a suffix.
                    if inputs.len() != 1 || skip != 0 {
                        for i in skip..length {
                            let item = db.store().element(pack, i).expect("in pack bounds");
                            elements.push(Fact::new(item, db.element(value, i)));
                        }
                    }
                }
                skip = skip.saturating_sub(length);
            }
            BindInput::Pending(_) => {}
        }
    }
    deps[Facet::Shape] = shape;
    db.pack_fact(term, deps, elements)
}
