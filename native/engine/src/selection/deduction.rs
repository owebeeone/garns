//! Lower authored specialization arguments to the kernel's fixed slot list.
//! A variadic formal is represented by one sequence, even for the empty case.
use super::{Call, Data, failure, site};
use crate::{
    binding, catalogue as q,
    db::{Cx, Db, Eval, Fact, Stop, Uses},
};
use garns_decl::cst::{first_text, nodes};
use garns_kernel::{
    self as k, EnvironmentId, Facet, FaultKind, Slot, Term, TermId,
    declarations::{
        model::{Entity, SymbolId},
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

pub(super) async fn lower(
    cx: &Cx<'_, '_>,
    primary: SymbolId,
    id: SymbolId,
    outer: EnvironmentId,
    registering: bool,
) -> Eval<(Vec<k::Formal>, TermId)> {
    let db = cx.db();
    let symbol = db.symbol(id);
    let invalid = || db.fail(FaultKind::SpecializationFamily, site(db, id), Dep::default());
    let scope = symbol.members().ok_or_else(invalid)?;
    let header = symbol.origin.node().and_then(|node| db.g().first(node, "type_ref")).ok_or_else(invalid)?;
    let mut path = spine(db.g(), header).ok().flatten().ok_or_else(invalid)?;
    let Some(Step::Bracket { at, .. }) = path.steps.pop() else { return Err(invalid()) };
    if path.steps.iter().any(|p| !matches!(p, Step::Member { .. })) {
        return Err(invalid());
    }
    let sig = binding::signature_for(cx, id, outer, site(db, id)).await?;
    let formals = db.store().signature_of(sig).formals.clone();
    let env = variables(db, outer, &formals);
    let signature = binding::signature_for(cx, primary, outer, site(db, primary)).await?;
    let environment = match db.env(env) {
        q::Environment::Linked(n) if registering => q::Environment::Registering(n),
        other => other,
    };
    let args = super::patterns::request(cx, signature, db.site(at, scope), environment, false).await?;
    Ok((formals, db.intern(Term::Pack(args))))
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
// Repeated prototype edges have identical descendants, but each occurrence
// still observes its own input. Keep those coordinates as consecutive runs.
fn repeated(db: &mut k::dependence::Db, input: k::MatchInput<'_>) -> Option<Dep> {
    let count = input.child_count();
    if count < 2 || input.facets() != [Facet::Shape] || !matches!(db.input(input.path), k::InputPath::Root(_))
    {
        return None;
    }
    let first = input.child(db, 0)?;
    for i in 0..count {
        let child = input.child(db, i)?;
        if child.prototype != first.prototype || db.input(child.path) != k::InputPath::Element(input.path, i)
        {
            return None;
        }
    }
    let mut cause = Dep::default();
    let mut stack = vec![first];
    while let Some(row) = stack.pop() {
        if row.deferred().is_some() {
            return None;
        }
        for &facet in row.facets() {
            let atom = (row.path, facet);
            db.position(atom)?;
            let part = db.run(atom, count, false);
            cause = db.union(cause, part);
        }
        for i in 0..row.child_count() {
            let child = row.child(db, i)?;
            if !matches!(db.input(child.path),k::InputPath::Argument(p,0)|k::InputPath::Family(p) if p==row.path)
            {
                return None;
            }
            stack.push(child);
        }
    }
    Some(cause)
}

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
        // R10. An exact match of the shape and every element's value
        // depends on the pack's payload and shape. A suffix, partial match
        // or replay observes individual input paths instead.
        if record.matched
            && record.captures.is_empty()
            && !record.replay
            && input.facets() == [Facet::Shape]
            && input.child_count() > 0
            && (0..input.child_count()).all(|i| {
                input.child(&mut store.db, i).is_some_and(|child| {
                    child.facets() == [Facet::Value]
                        && child.child_count() == 0
                        && matches!(store.db.input(child.path),
                            k::InputPath::Element(parent, j) if parent == input.path && j == i)
                })
            })
        {
            let all = store.db.path(k::InputPath::Slice(input.path, 0, input.child_count()));
            let atom = store.db.atom(all, Facet::Value);
            cause = store.db.union(cause, atom);
            continue;
        }
        if record.matched
            && !record.replay
            && input.deferred().is_none()
            && let Some(part) = repeated(&mut store.db, input)
        {
            cause = store.db.union(cause, part);
            continue;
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
        let (slot, _) = binding::slot_for(cx, id, self.prefix, at).await.map_err(|err| match err {
            Stop::Failed(mut report) => {
                report.reported = db.seal(report.reported);
                report.reasons = db.store().db.close(&report.reasons);
                Stop::Failed(report)
            }
            pending => pending,
        })?;
        let actual = if let Some(value) = captured {
            value
        } else {
            let raw = binding::form_default(cx, formal, self.prefix).await;
            let value = db.project(raw, &self.data.uses)?;
            self.data.uses.push((id, value.deps));
            self.cause = db.union(self.cause, value.deps[Facet::Validity]);
            value
        };
        if let Err(error) = binding::admit(cx, &slot, actual, self.prefix, at).await {
            if let Stop::Failed(report) = &error
                && captured.is_some()
                && db.fault(&report.reported).captured_admission_rejects()
            {
                self.data.rejected = Some(report.reasons.clone());
                return Ok(());
            }
            return Err(error);
        }
        if let Slot::Fixed { constraint, .. } = slot {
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
    let (formals, pattern) = lower(cx, call.primary, id, call.outer, false).await?;
    let actual = db.intern(Term::Pack(call.args));
    let roots = &db.symbol(call.primary).formals;
    let result = db.store().deduce_recorded(pattern, actual, roots);
    let (deduction, record) =
        result.map_err(|(error, _)| db.fail(error.kind, site(db, id), Dep::default()))?;
    let mut data = Data { pattern: Some(pattern), ..Data::default() };
    let cause = proof(db, &record, &mut data)?;
    let Some(deduction) = deduction else {
        data.mismatch = true;
        data.rejected = Some(failure(db, FaultKind::NoSpecialization, cause));
        return Ok((call.outer, data, cause));
    };
    data.uses = record.captures.iter().map(|&(symbol, path)| (symbol, at_path(db, path))).collect();
    let mut frame = Frame { data, cause, prefix: call.outer, values: Vec::new() };
    let mut problems = Vec::new();
    let mut unavailable = k::intern::map();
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
        if captured.is_none() && !available(db, formal.symbol, &unavailable) {
            unavailable.insert(formal.symbol, ());
            continue;
        }
        let count = frame.values.len();
        if let Err(error) = frame.bind(cx, formal, captured).await {
            problems.push(error);
        }
        if frame.values.len() == count {
            unavailable.insert(formal.symbol, ());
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

// A rejected capture is a hole, not a symbolic value. Validate each
// independent later default without evaluating through that hole.
fn available(db: &Db<'_>, id: SymbolId, unavailable: &k::intern::Map<SymbolId, ()>) -> bool {
    if unavailable.is_empty() {
        return true;
    }
    let Entity::Formal(f) = &db.symbol(id).entity else { return false };
    let mut stack: Vec<_> = f.default.into_iter().collect();
    while let Some(node) = stack.pop() {
        if matches!(db.g().rule(node), "path" | "identifier")
            && let Some(name) = first_text(node)
            && let Some(referenced) = db.core.lookup(name, f.constraint_scope)
            && unavailable.contains_key(&referenced)
        {
            return false;
        }
        stack.extend(nodes(node));
    }
    true
}
