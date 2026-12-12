//! Lower authored specialization arguments to the kernel's fixed slot list.
//! A variadic formal is represented by one sequence, even for the empty case.
use super::{Call, Data, failure, site};
use crate::{
    binding, catalogue as q,
    db::{Cx, Db, Eval, Fact, Stop, Uses},
};
use garns_decl::cst::nodes;
use garns_kernel::{
    self as k, EnvironmentId, Facet, FaultKind, Slot, Term, TermId,
    declarations::{
        model::SymbolId,
        references::{Step, spine},
    },
    dependence::Dep,
};

fn variables(db: &Db<'_>, outer: EnvironmentId, formals: &[k::Formal]) -> EnvironmentId {
    let pairs = formals
        .iter()
        .map(|formal| {
            let symbol = formal.symbol;
            let term = match formal.slot {
                Slot::Pack => Term::DependentPack(symbol),
                Slot::Fixed { family: Some(signature), .. } => Term::FamilyVariable { symbol, signature },
                Slot::Fixed { domain, .. } => Term::Variable { symbol, domain },
            };
            (symbol, db.intern(term))
        })
        .collect();
    db.store().extend_environment(outer, pairs)
}

fn pack(db: &Db<'_>, items: Vec<TermId>) -> TermId {
    let id = db.store().pack(items);
    db.intern(Term::Pack(id))
}

/// A dependent member or scalar expression is replayed from the original
/// syntax in the completed capture environment. Transparent aliases that
/// produce concrete structures stay visible to ordinary deduction.
async fn element(cx: &Cx<'_, '_>, at: q::Site, env: EnvironmentId) -> Eval<TermId> {
    let db = cx.db();
    let result = cx
        .read(
            q::Reference {
                site: at,
                environment: db.env(env),
                mode: q::ReferenceMode::Pattern,
                effects: false,
            },
            at,
        )
        .await;
    match result {
        Ok(value) => match db.node(db.unalias(value.term)) {
            Term::Member { .. }
            | Term::PendingValue { .. }
            | Term::PendingReference { .. }
            | Term::PendingPackIndex { .. } => {}
            _ => return Ok(value.term),
        },
        Err(Stop::Pending(_)) => {}
        Err(error) => return Err(error),
    }
    Ok(db.intern(Term::PendingValue { syntax: at.0, environment: env }))
}

async fn pattern(cx: &Cx<'_, '_>, call: Call, id: SymbolId, env: EnvironmentId) -> Eval<TermId> {
    let db = cx.db();
    let g = db.g();
    let symbol = db.symbol(id);
    let invalid = || db.fail(FaultKind::SpecializationPattern, site(db, id), Dep::default());
    let scope = symbol.members().ok_or_else(invalid)?;
    let syntax = symbol.origin.node().and_then(|node| g.first(node, "type_ref")).ok_or_else(invalid)?;
    let mut path = spine(g, syntax).ok().flatten().ok_or_else(invalid)?;
    let Some(Step::Bracket { arguments, .. }) = path.steps.pop() else {
        return Err(invalid());
    };
    let primary = binding::signature_for(cx, call.primary, call.outer, site(db, id)).await?;
    let fixed = db.store().signature_of(primary).fixed_len();
    let variadic = db.store().signature_of(primary).has_pack();
    let mut slots = Vec::new();
    let mut tail = None;
    for arg in arguments {
        if tail.is_some() {
            return Err(invalid());
        }
        if g.is(arg, "pack_expansion") {
            let inner = nodes(arg).next().ok_or_else(invalid)?;
            let value = element(cx, db.site(inner, scope), env).await?;
            if !variadic || !matches!(db.node(value), Term::DependentPack(_)) {
                return Err(invalid());
            }
            tail = Some(value);
        } else {
            slots.push(element(cx, db.site(arg, scope), env).await?);
        }
    }
    if slots.len() < fixed || (!variadic && slots.len() != fixed) {
        return Err(db.fail(FaultKind::SpecializationArity, site(db, id), Dep::default()));
    }
    if variadic {
        let rest = slots.split_off(fixed);
        let fixed = db.store().pack(rest);
        slots.push(db.intern(Term::Sequence { fixed, tail }));
    }
    Ok(pack(db, slots))
}

fn at_path(db: &Db<'_>, path: k::Path) -> Uses {
    let mut uses = Uses::default();
    let mut store = db.store();
    for facet in [Facet::Value, Facet::Type, Facet::Kind, Facet::Member, Facet::Shape, Facet::Validity] {
        uses[facet] = store.db.atom(path, facet);
    }
    uses
}

/// Walk every recorded occurrence. A shared semantic pair has one query
/// but each path contributes its own projection and replay cause.
fn proof(db: &Db<'_>, record: &k::MatchRecord, data: &mut Data) -> Eval<Dep> {
    let mut pending: Vec<_> = record.inputs().collect();
    pending.reverse();
    let mut cause = Dep::default();
    let mut store = db.store();
    while let Some(input) = pending.pop() {
        for &facet in input.facets() {
            let atom = store.db.atom(input.path, facet);
            cause = store.db.union(cause, atom);
        }
        if let Some((term, actual)) = input.deferred() {
            let syntax = match *store.term(term) {
                Term::PendingValue { syntax, .. }
                | Term::PendingReference { syntax, .. }
                | Term::PendingPackIndex { syntax, .. } => q::Site(syntax),
                _ => return Err(db.fail(FaultKind::SpecializationPattern, super::CALLER, Dep::default())),
            };
            data.replay.push((syntax, actual, input.path));
        }
        for index in (0..input.child_count()).rev() {
            if let Some(child) = input.child(&mut store.db, index) {
                pending.push(child);
            }
        }
    }
    Ok(cause)
}

struct Frame {
    prefix: EnvironmentId,
    values: Vec<(SymbolId, TermId)>,
    data: Data,
    cause: Dep,
}

impl Frame {
    async fn bind(&mut self, cx: &Cx<'_, '_>, formal: &k::Formal, captured: Option<Fact>) -> Eval<()> {
        let db = cx.db();
        let id = formal.symbol;
        let at = site(db, id);
        let actual = if let Some(value) = captured {
            value
        } else {
            let Slot::Fixed { default: Some(default), .. } = formal.slot else {
                return Err(db.fail(FaultKind::UnboundSpecializationParameter, at, Dep::default()));
            };
            let value = match db.node(default) {
                Term::PendingValue { syntax, .. } => {
                    let result = cx.expr(q::Site(syntax), self.prefix).await;
                    db.project(result, &self.data.uses)?
                }
                _ => Fact::closed(default),
            };
            self.data.uses.push((id, value.deps));
            self.cause = db.union(self.cause, value.deps[Facet::Validity]);
            value
        };
        if let Err(error) = binding::admit(cx, &formal.slot, actual, self.prefix, at).await {
            if let Stop::Failed(report) = &error
                && captured.is_some()
                && db.fault(&report.reported).captured_admission_rejects()
            {
                self.data.rejected = Some(report.reasons.clone());
                return Ok(());
            }
            return Err(error);
        }
        if let Slot::Fixed { constraint, .. } = formal.slot {
            self.cause = db.union(self.cause, actual.deps[Facet::Kind]);
            if constraint.is_some() {
                self.cause = db.union(self.cause, actual.deps[Facet::Type]);
            }
        }
        self.values.push((id, actual.term));
        self.prefix = db.store().extend_environment(self.prefix, vec![(id, actual.term)]);
        Ok(())
    }
}

pub(super) async fn prepare(cx: &Cx<'_, '_>, call: Call, id: SymbolId) -> Eval<(EnvironmentId, Data, Dep)> {
    let db = cx.db();
    let sig = binding::signature_for(cx, id, call.outer, site(db, id)).await?;
    let formals = db.store().signature_of(sig).formals.clone();
    let env = variables(db, call.outer, &formals);
    let pattern = pattern(cx, call, id, env).await?;
    let actual = db.intern(Term::Pack(call.args));
    let roots = &db.symbol(call.primary).formals;
    let result = db.store().deduce_recorded(pattern, actual, roots);
    let (deduction, record) =
        result.map_err(|(error, _)| db.fail(error.kind, site(db, id), Dep::default()))?;
    let mut data = Data { pattern: Some(pattern), ..Data::default() };
    let cause = proof(db, &record, &mut data)?;
    let Some(deduction) = deduction else {
        data.rejected = Some(failure(db, FaultKind::NoSpecialization, cause));
        return Ok((call.outer, data, cause));
    };
    data.uses = record.captures.iter().map(|&(symbol, path)| (symbol, at_path(db, path))).collect();
    let mut frame = Frame { data, cause, prefix: call.outer, values: Vec::new() };
    let mut problems = Vec::new();
    for formal in &formals {
        // The recorder sorts captures by symbol. Defaults append uses
        // after that prefix, and do not disturb the search order.
        let captured = if let Some(&term) = deduction.captures.get(&formal.symbol) {
            let at = record
                .captures
                .binary_search_by_key(&formal.symbol, |&(symbol, _)| symbol)
                .map_err(|_| db.fail(FaultKind::SpecializationPattern, site(db, id), Dep::default()))?;
            Some(Fact::new(term, frame.data.uses[at].1))
        } else {
            None
        };
        if let Err(error) = frame.bind(cx, formal, captured).await {
            problems.push(error);
        }
    }
    if let Some(error) = problems.into_iter().reduce(|a, b| db.merge(a, b)) {
        return Err(error);
    }
    let pairs = db.symbol(call.primary).formals.iter().copied().zip(db.store().elements(call.args)).collect();
    let primary = db.store().owned_environment(call.outer, call.primary, pairs);
    let environment = db.store().owned_environment(primary, id, frame.values);
    Ok((environment, frame.data, frame.cause))
}
