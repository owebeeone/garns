//! A single kernel schedule drives written arguments, expansions, formal
//! defaults, and rebinding a completed family view to its supplied family.
use crate::{
    catalogue as q,
    compatible::check,
    db::{Cx, Db, Detail, Eval, Fact, Stop, Uses},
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
    let args = expansion::operands(db, loc.at);
    if let Some(args) = args {
        for arg in nodes(args) {
            let at = db.site(arg, loc.scope);
            let input = match expansion::expand(cx, at, caller).await {
                Ok(None) => Input { at, kind: BindInput::Written, value: None },
                Ok(Some((kind, value))) => Input { at, kind, value: Some(value) },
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

// A concrete module declaration admits an explicit empty application.
// Preserve its defining environment even when it owns no formals.
async fn as_family(cx: &Cx<'_, '_>, term: TermId, site: q::Site) -> Eval<TermId> {
    let db = cx.db();
    let (symbol, environment) = match db.node(term) {
        Term::Nominal { symbol, category: k::Category::Module } => (symbol, db.empty()),
        Term::Bound { symbol, environment, category: k::Category::Module } => (symbol, environment),
        _ => return Ok(term),
    };
    let signature = signature_for(cx, symbol, environment, site).await?;
    Ok(db.intern(Term::Family { symbol, environment, signature }))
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
    family = as_family(cx, family, site).await?;
    // D-16. Hold the original receiver across forwarding. A declared
    // family view fixes the signature independently of its supplied family.
    let receiver = db.signature_receiver(family);
    let mut contracts = Vec::new();
    loop {
        let (symbol, outer, signature) = match db.node(family) {
            Term::Family { symbol, environment, signature } => (symbol, environment, signature),
            Term::FamilyView { formal, environment, signature, .. } => (formal, environment, signature),
            Term::FamilyVariable { symbol, signature } => (symbol, caller, signature),
            _ => return Err(db.fail(FaultKind::ArgumentKind, site, Dep::default())),
        };
        let mut progress = BindProgress::new(&db.store(), signature, inputs.iter().map(|i| i.kind).collect())
            .map_err(|e| db.fail(e.kind, site, Dep::default()))?;
        let sig = db.store().signature_of(signature).clone();
        let mut frame = Frame {
            site,
            prefix: outer,
            caller,
            assigned: Vec::new(),
            projection: Default::default(),
            default: None,
        };
        let mut shape = Dep::default();
        for input in &inputs {
            if !matches!(input.kind, BindInput::Written)
                && let Some(pack) = input.value
            {
                shape = db.union(shape, pack.deps[Facet::Shape]);
            }
        }
        if let Err(failure) = progress.check_arity() {
            let (order, cause) = arity(db, &sig, &inputs, shape);
            // Only this binder's own arity failure sees its signature.
            let cause = receiver.map_or(cause, |id| db.union(cause, db.root(id)[Facet::Type]));
            let mut error = db.fail(failure.kind, site, cause);
            if failure.kind == FaultKind::Arity && order == 0
                && let Some((source, actual)) = forwarded_excess(db, &inputs, sig.fixed_len())
                && let Stop::Failed(report) = &mut error
            {
                let detail = db.admission_detail(failure.kind, symbol, Some(actual), None, Some(source), site);
                db.reposition(report, site, detail);
            }
            errors.push((order, error));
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
        if inputs.iter().all(|i| matches!(i.kind, BindInput::Written)) {
            db.group_argument_errors(&mut errors);
        }
        if let Some(error) = errors.drain(..).map(|(_, error)| error).reduce(|a, b| db.merge(a, b)) {
            return Err(error);
        }
        let binding = progress.finish(&mut db.store()).map_err(|e| db.fail(e.kind, site, shape))?;
        let (arguments, environment) = match binding {
            k::Binding::Bound { arguments, environment } => (arguments, environment),
            k::Binding::Pending(k::ArgumentList::Pending(segments)) => {
                // Keep each unknown expansion in place. The prefix has been
                // admitted, and no suffix position has been guessed.
                let term = db.intern(Term::PendingApplication { family, segments });
                let mut deps = Uses::default();
                for value in inputs.iter().filter_map(|i| i.value) {
                    deps = db.join(deps, value.deps);
                }
                deps[Facet::Shape] = shape;
                return Ok(Fact::new(term, deps));
            }
            k::Binding::Pending(k::ArgumentList::Concrete(_)) => return Err(db.pending()),
        };
        let bindings = db.store().bindings(environment).to_vec();
        let env = db.store().owned_environment(outer, symbol, bindings);
        if let Some(formal) = sig.formals.last().filter(|f| f.slot == Slot::Pack) {
            let tail = db.store().binding(env, formal.symbol).expect("bound variadic formal");
            let mut pack = tail_use(db, tail, &inputs, sig.fixed_len(), shape);
            pack.capture = capture_sites(db, &inputs, sig.fixed_len(), site);
            frame.assigned.push((formal.symbol, pack));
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
        if matches!(db.node(family), Term::FamilyVariable { .. }) {
            let term = db.intern(Term::Application { family, arguments, category: k::Category::Module });
            let children = db.children_id(crate::projection::Children::Bindings(frame.assigned));
            return Ok(Fact { children, ..Fact::closed(term) });
        }
        let result = reference::complete(cx, family, arguments, env, frame.assigned, site).await?;
        if db.symbol(symbol).kind() == garns_decl::declarations::kinds::Kind::Concept {
            let application = db.intern(Term::Application {
                family,
                arguments,
                category: k::Category::Concept,
            });
            db.retain_concept(site, caller, application, result.term);
        } else if db.symbol(symbol).kind() == garns_decl::declarations::kinds::Kind::NameAlias {
            db.forward_concept(site, caller, symbol, env);
        }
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

// A known excess is diagnosed before slot admission. Missing formals are
// diagnosed after supplied arguments. The binder still visits every operand.
// D-16 allows only widths that can account for this excess to contribute.
fn arity(db: &Db<'_>, signature: &k::Signature, inputs: &[Input], shape: Dep) -> (usize, Dep) {
    let mut known = 0;
    let mut closed = 0;
    let mut expanded = Dep::default();
    for input in inputs {
        let (len, cause) = match input.kind {
            BindInput::Written => (1, Dep::default()),
            BindInput::Captured(pack) => {
                let cause = input.value.expect("captured argument").deps[Facet::Shape];
                let width = db.store().len(pack);
                (width, cause)
            }
            BindInput::Pending(_) => continue,
        };
        known += len;
        if cause == Dep::default() {
            closed += len;
        } else if len > 0 {
            expanded = db.union(expanded, cause);
        }
    }
    let fixed = signature.fixed_len();
    if signature.has_pack() || known <= fixed {
        (inputs.len(), shape)
    } else if closed > fixed {
        (0, Dep::default())
    } else {
        (0, expanded)
    }
}

// Use the first provable excess in a forwarded range. A pending
// expansion before it leaves the element index unknown.
fn forwarded_excess(db: &Db<'_>, inputs: &[Input], mut remaining: usize) -> Option<((SymbolId, usize), TermId)> {
    for input in inputs {
        match input.kind {
            BindInput::Pending(_) => return None,
            BindInput::Written => remaining = remaining.checked_sub(1)?,
            BindInput::Captured(pack) => {
                let width = db.store().len(pack);
                if remaining < width {
                    let source = db.segment(input.value?.capture, remaining)?.source?;
                    let actual = db.store().element(pack, remaining)?;
                    return Some((source, actual));
                }
                remaining -= width;
            }
        }
    }
    None
}

struct Frame {
    site: q::Site,
    prefix: EnvironmentId,
    caller: EnvironmentId,
    assigned: UsesBySymbol,
    projection: crate::projection::BindingIndex,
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
        let site = self.site;
        let internal = |e: k::Failure| db.fail(e.kind, site, Dep::default());
        match request {
            BindRequest::Written { segment, formal } => {
                let input = &mut inputs[segment];
                let mut value = if let Some(value) = input.value {
                    value
                } else {
                    let slot = formal.map(|i| &signature.formals[i].slot);
                    let result = form(cx, input.at, self.caller, slot, self.prefix).await;
                    if matches!(slot, Some(Slot::Pack))
                        && let Err(Stop::Failed(report)) = &result
                        && db.fault(&report.reported) == FaultKind::ConstantInvalidValue
                        && crate::scalar::list_length(db, input.at) == Some(0)
                    {
                        let (kind, at) = db.issue(&report.reported);
                        let fault = kind.pack_element_error_kind(k::faults::Detail::UntypedEmptyList);
                        let cause = db.store().db.causes(&report.reasons);
                        let parameter = signature.formals[formal.expect("pack slot")].symbol;
                        let detail = db.admission_detail(fault, parameter, None, None, None, at);
                        return Err(db.fail_with(fault, at, cause, detail));
                    }
                    result?
                };
                // Tail elements skip the fixed-slot admission that otherwise
                // strips aliases. Preserve the original child evidence.
                if formal.is_some_and(|i| signature.formals[i].slot == Slot::Pack) {
                    value.term = db.unalias(value.term);
                }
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
                if let Err(mut error) = admit(cx, &formal.slot, value, self.prefix, self.site).await {
                    if let Stop::Failed(report) = &mut error
                        && let (kind, at, detail) = db.diagnostic(&report.reported)
                        && at == self.site
                        && !matches!(detail, Detail::Captured(_))
                        && matches!(
                            kind,
                            FaultKind::ArgumentKind | FaultKind::Constraint | FaultKind::ConstantOperandType
                        )
                    {
                        let origin = match origin {
                            BindOrigin::Written(i) => Some((inputs[i].at, None)),
                            BindOrigin::Captured { segment, offset } => inputs[segment]
                                .value
                                .and_then(|input| db.segment(input.capture, offset))
                                .map(|s| (if s.source.is_some() { self.site } else { s.site }, s.source)),
                            BindOrigin::Default => None,
                        };
                        if let Some((primary, source)) = origin {
                            let hint = if kind == FaultKind::ArgumentKind
                                && source.is_some()
                                && matches!(formal.slot, Slot::Fixed { domain, .. } if domain.accepts(k::Category::Module))
                                && let Term::Family { signature, .. } = db.node(db.unalias(actual))
                            {
                                Some(accepts_empty(db, signature))
                            } else {
                                None
                            };
                            let detail = db.admission_detail(
                                kind,
                                formal.symbol,
                                Some(actual),
                                hint,
                                source,
                                self.site,
                            );
                            let detail = match db.diagnostic(&report.reported).2 {
                                Detail::RequiredMember(member) if source.is_none() => {
                                    db.missing_input(member, formal.symbol, actual, primary).unwrap_or(detail)
                                }
                                Detail::FamilyMember(member) => Detail::FamilyMember(member),
                                _ => detail,
                            };
                            db.reposition(report, primary, detail);
                        }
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

    fn project(&mut self, db: &Db<'_>, value: Eval<Fact>) -> Eval<Fact> {
        self.projection.project(db, value, &self.assigned)
    }
}

// Recommend the same empty application that a written scalar permits.
fn accepts_empty(db: &Db<'_>, signature: k::SignatureId) -> bool {
    db.store().signature_of(signature).formals.iter().all(|f| {
        matches!(f.slot, Slot::Pack | Slot::Fixed { default: Some(_), .. })
    })
}

// Only a relationship declaration can abbreviate optional[identity[R]]
// as optional R. The same resource in an ordinary type argument is invalid.
fn optional_relationship(db: &Db<'_>, at: q::Site) -> bool {
    let loc = db.loc(at);
    let g = db.g();
    let is_shorthand = |field| {
        let symbol = db.symbol(field);
        let Some(node) = symbol.origin.node() else {
            return false;
        };
        if !g.is(node, "relationship_decl") {
            return false;
        }
        let Some(mut ty) = symbol.declaration().and_then(|d| d.declared_type) else {
            return false;
        };
        while g.is(ty, "boolean_sequence") {
            let Some(child) = crate::scalar::singleton(ty) else {
                return false;
            };
            ty = child;
        }
        matches!(g.rule(ty), "prefix_optional" | "optional_generic")
            && expansion::operands(db, ty)
                .is_some_and(|args| nodes(args).any(|n| std::ptr::eq(n, loc.at)))
    };
    if let k::declarations::model::ScopeRole::Owned(owner) = db.core.scope(loc.scope).role
        && db.symbol(owner).kind() == k::declarations::kinds::Kind::Field
    {
        return is_shorthand(owner);
    }
    db.core
        .names(loc.scope)
        .iter()
        .any(|(_, field)| is_shorthand(field))
}

/// Only a written argument or an omitted default can be formed under an
/// expected type or implicitly applied. Captured inputs skip both operations.
pub(crate) async fn form(
    cx: &Cx<'_, '_>,
    at: q::Site,
    env: EnvironmentId,
    slot: Option<&Slot>,
    prefix: EnvironmentId,
) -> Eval<Fact> {
    let db = cx.db();
    if let Some(value) = expansion::argument(cx, at, env, matches!(slot, Some(Slot::Pack))).await {
        return value;
    }
    let Some(Slot::Fixed { domain, constraint, .. }) = slot else { return cx.expr(at, env).await };
    if domain.accepts(k::Category::Record) && reference::recursive::empty_literal(db, db.loc(at).at) {
        return Ok(reference::recursive::empty_record(db));
    }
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
    if domain.accepts(k::Category::Type)
        && db.store().category(actual.term) == Some(k::Category::Target)
        && optional_relationship(db, at)
    {
        let id = db
            .core
            .intrinsic("identity")
            .ok_or_else(|| db.fail(FaultKind::Internal, at, Dep::default()))?;
        let family = reference::symbol(cx, id, env, at).await?;
        let args = db.store().pack([actual.term]);
        let request = q::Apply {
            receiver: db.term(family.term),
            site: at,
            environment: db.env(env),
            formed: Some(db.pack_id(args)),
            effects: cx.effects(),
        };
        return db.through(actual, cx.read(request, at).await);
    }
    // Project only at a written module slot. Re-creation uses the
    // applied definition, while a component slot retains the instance.
    if *domain == k::Domain::only(k::Category::Module)
        && let Term::Component { definition, .. } = db.node(db.unalias(actual.term))
    {
        return Ok(Fact::new(definition, actual.deps));
    }
    if domain.accepts(k::Category::Module)
        && let Term::Family { signature, .. } = db.node(db.unalias(actual.term))
        && accepts_empty(db, signature)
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

/// Keep field defaults separate from arguments recorded in instance identities.
pub(crate) async fn admit(
    cx: &Cx<'_, '_>,
    slot: &Slot,
    actual: Fact,
    context: EnvironmentId,
    site: q::Site,
) -> Eval<()> {
    check_slot(cx, slot, actual, context, site).await?;
    let db = cx.db();
    if !db.publishable_argument(actual.term) {
        return Err(db.fail(FaultKind::ConstantOperandType, site, actual.deps[Facet::Type]));
    }
    Ok(())
}

/// Check the kind and nested signature before requesting semantic compatibility.
/// Captures already denote terms and must never be implicitly applied here.
pub(crate) async fn check_slot(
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
    // Resource kind markers are constraints, never actual target declarations.
    if domain == k::Domain::only(k::Category::Target)
        && let Term::Nominal { symbol, .. } = db.node(db.unalias(actual.term))
        && db.symbol(symbol).kind() == k::declarations::kinds::Kind::ResourceKind
    {
        return Err(db.fail(FaultKind::ArgumentKind, site, actual.deps[Facet::Kind]));
    }
    let kind = Slot::Fixed { domain, family, constraint: None, default: None };
    let admission = db.store().admit(&kind, actual.term);
    admission.map_err(|e| {
        let facet = e.kind.admission_failure_facet(k::faults::AdmissionContext::General);
        if e.kind == FaultKind::ArgumentKind
            && domain.accepts(k::Category::Module)
            && db.store().category(actual.term) == Some(k::Category::Family)
        {
            let hint = "argument has incompatible kind; use an explicit empty application F[] before capturing the family";
            return db.fail_with(e.kind, site, actual.deps[facet], Detail::Text(hint));
        }
        db.fail_with(e.kind, site, actual.deps[facet], Detail::Explanation(db.name(&e.message)))
    })?;
    if let Some(term) = constraint
        && family.is_none()
    {
        if domain == k::Domain::only(k::Category::Policy)
            && let Term::PendingValue { syntax, .. } = db.node(term)
            && let Some(target) = policy_target(db, q::Site(syntax))
        {
            let required = cx.expr(target, context).await?;
            return policy_contract(cx, actual, required, site).await;
        }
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

// Record the same input ranges consumed by the binder, including a fixed
// prefix that ends partway through a spread. Never flatten a recursive pack.
fn capture_sites(db: &Db<'_>, inputs: &[Input], fixed: usize, call: q::Site) -> u32 {
    use crate::db::capture::Segment;
    let mut segments = Vec::new();
    let mut cursor = 0;
    for input in inputs {
        let width = match input.kind {
            BindInput::Written => 1,
            BindInput::Captured(pack) => db.store().len(pack),
            BindInput::Pending(_) => continue,
        };
        if width > 0 && cursor + width > fixed {
            let start = cursor.saturating_sub(fixed);
            let source = match input.kind {
                BindInput::Captured(_) => input
                    .value
                    .and_then(|value| db.segment(value.capture, fixed.saturating_sub(cursor)))
                    .and_then(|s| s.source),
                _ => None,
            };
            let site = if source.is_some() { call } else { input.at };
            segments.push(Segment { start, site, source });
        }
        cursor += width;
    }
    db.segments(segments)
}

fn tail_use(db: &Db<'_>, term: TermId, inputs: &[Input], mut skip: usize, shape: Dep) -> Fact {
    if skip == 0
        && let [Input { kind: BindInput::Captured(_), value: Some(v), .. }] = inputs
    {
        return Fact { term, ..*v };
    }
    let mut deps = Uses::default();
    let mut elements = Vec::new();
    for (index, input) in inputs.iter().enumerate() {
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
                    // A complete trailing capture keeps its own coordinates.
                    // Fixed arguments consumed above are outside this view.
                    if skip == 0 && index + 1 == inputs.len() {
                        deps[Facet::Shape] = shape;
                        // Prior expansions can affect total length even
                        // when all their elements went to fixed parameters.
                        let children = if elements.is_empty() && deps == value.deps {
                            value.children
                        } else {
                            db.children_id(crate::projection::Children::Elements(elements, Some(value)))
                        };
                        return Fact { term, deps, children, capture: 0 };
                    }
                    for i in skip..length {
                        let item = db.store().element(pack, i).expect("in pack bounds");
                        elements.push(Fact::new(item, db.element(value, i)));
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

#[cfg(test)]
mod tests {
    use super::{Db, Facet, Input, Term, tail_use};
    use crate::{catalogue::Site, db::Scalar};
    use garns_decl::declarations::Core;
    use garns_kernel::InputPath;
    use garns_syntax::Parser;

    #[test]
    fn consumed_pack_affects_length_but_not_a_later_elements_shape() {
        let parser = Parser::embedded().unwrap();
        let docs = vec![("/p/test.garns".into(), parser.parse("module Test {}").ok().unwrap().0)];
        let mut core = Core::new(&parser, &docs).unwrap();
        core.link_all();
        let db = Db::new(core, 64).unwrap();
        let Ok(item) = db.constant(Scalar::Int(0)) else { panic!("integer") };
        let pack = db.store().pack([item]);
        let term = db.intern(Term::Pack(pack));
        let segment = |id| {
            let path = db.store().db.path(InputPath::Root(id));
            let mut deps = super::Uses::default();
            deps[Facet::Shape] = db.store().db.atom(path, Facet::Shape);
            Input::captured(&db, Site(0), pack, deps)
        };
        let inputs = [segment(10), segment(20)];
        let last = inputs[1].value.unwrap();
        let shape = db.union(inputs[0].value.unwrap().deps[Facet::Shape], last.deps[Facet::Shape]);
        let tail = tail_use(&db, term, &inputs, 1, shape);
        assert_eq!(tail.deps[Facet::Shape], shape);
        assert_eq!(db.element(tail, 0), db.element(last, 0));
    }
}

// A policy port describes the identity its callable receives. It is not
// a runtime call during header construction. Resolve the target in the
// receiving prefix and the parameter in the provider's captured instance.
fn policy_target(db: &Db<'_>, site: q::Site) -> Option<q::Site> {
    use k::declarations::references::{Step, spine};
    let loc = db.loc(site);
    let path = spine(db.g(), loc.at).ok()??;
    let [Step::Runtime { at }] = path.steps.as_slice() else {
        return None;
    };
    if !matches!(path.name?, "context" | "row")
        || db.core.lookup(path.name?, loc.scope) != db.core.intrinsic(path.name?)
        || garns_decl::cst::first_text(at) != Some("(")
    {
        return None;
    }
    let mut args = nodes(at);
    let arg = args.next()?;
    if args.next().is_some() || !db.g().is(arg, "argument") || nodes(arg).count() != 1 {
        return None;
    }
    Some(db.site(nodes(arg).next()?, loc.scope))
}
async fn policy_contract(cx: &Cx<'_, '_>, actual: Fact, required: Fact, site: q::Site) -> Eval<()> {
    use k::declarations::kinds::Kind;
    let db = cx.db();
    let fail = || {
        db.fail(
            FaultKind::Constraint,
            site,
            db.join(actual.deps, required.deps)[Facet::Type],
        )
    };
    let (id, frame) = match db.node(db.unalias(actual.term)) {
        Term::Bound {
            symbol,
            environment,
            ..
        } => (symbol, environment),
        Term::Nominal { symbol, .. } => (symbol, db.empty()),
        _ => return Err(fail()),
    };
    let decl = db.symbol(id);
    if decl.kind() != Kind::Policy {
        return Err(fail());
    }
    let params = db
        .g()
        .first(decl.origin.node().ok_or_else(fail)?, "parameters")
        .ok_or_else(fail)?;
    let mut items = nodes(params);
    let arg = items.next().ok_or_else(fail)?;
    if items.next().is_some() {
        return Err(fail());
    }
    let ty = garns_decl::cst::after_token(arg, ":").ok_or_else(fail)?;
    let ty = cx.expr(db.site(ty, decl.scope), frame).await?.term;
    let Term::Application {
        family, arguments, ..
    } = db.node(db.unalias(ty))
    else {
        return Err(fail());
    };
    let Term::Family { symbol, .. } = db.node(family) else {
        return Err(fail());
    };
    let resource = db.store().element(arguments, 0).ok_or_else(fail)?;
    if Some(symbol) != db.core.intrinsic("identity")
        || !db.store().equivalent(resource, required.term)
    {
        return Err(fail());
    }
    Ok(())
}
