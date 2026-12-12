//! R7, R9–11. Resolve lexical packs once per expansion, then form the
//! authored pattern in an environment shadowing each pack by its element.
use crate::{
    catalogue as q,
    db::{Cx, Db, Eval, Fact, Scalar, Stop, Uses},
};
use garns_decl::cst::nodes;
use garns_kernel as k;
use garns_syntax::Value;
use k::{
    BindInput, EnvironmentId,
    Facet::{Kind, Member, Shape, Type, Validity, Value as Payload},
    FaultKind, Term,
    declarations::{
        model::{Entity, FormalRole, ScopeId, SymbolId},
        references::{Step, spine},
    },
    dependence::Dep,
};
use std::collections::BTreeSet;

mod arguments;
mod builtins;
mod indexed;
pub(crate) use arguments::{argument, operands, pattern, runtime_receiver};
pub(crate) use builtins::{builtin, builtin_symbol};
pub(crate) use indexed::indexed;

fn participants<'a>(db: &Db<'a>, scope: ScopeId, mut stack: Vec<&'a Value>) -> Vec<SymbolId> {
    let g = db.g();
    stack.reverse();
    let mut seen = BTreeSet::new();
    let mut symbols = Vec::new();
    while let Some(node) = stack.pop() {
        if g.is(node, "pack_expansion") {
            continue;
        }
        let Ok(Some(view)) = spine(g, node) else {
            stack.extend(nodes(node).collect::<Vec<_>>().into_iter().rev());
            continue;
        };
        // An indexed prefix or an inner expansion already consumed its packs.
        // Member names are never lexical references.
        let after_index = view.steps.iter().rposition(|step| matches!(step, Step::PackIndex { .. }));
        for step in view.steps.iter().skip(after_index.map_or(0, |i| i + 1)).rev() {
            if let Step::Bracket { arguments, .. } = step {
                stack.extend(arguments.iter().rev().copied());
            }
        }
        if let Some(last) = after_index {
            // The operand belongs to the enclosing pattern, outside
            // the prefix consumed by this index.
            if let Step::PackIndex { index, .. } = &view.steps[last] {
                stack.push(index);
            }
            continue;
        }
        let Some(name) = view.name else {
            stack.push(view.root);
            continue;
        };
        if let Some(id) = db.core.lookup(name, scope)
            && let Entity::Formal(formal) = &db.symbol(id).entity
            && formal.role == FormalRole::Pack
            && seen.insert(id)
        {
            symbols.push(id);
        }
    }
    symbols
}

struct Source {
    id: SymbolId,
    pack: k::PackId,
    fact: Fact,
}

struct Plan {
    sources: Vec<Source>,
    shape: Dep,
    length: Option<usize>,
}

// A later indexed segment can shadow the same pack with its selected scalar.
// An earlier index in the prefix still reads the original lexical pack.
fn binding(db: &Db<'_>, mut env: EnvironmentId, id: SymbolId) -> Option<(k::TermId, k::PackId)> {
    let store = db.store();
    loop {
        let term = store.binding(env, id)?;
        match *store.term(store.unalias(term)) {
            Term::Pack(pack) => return Some((term, pack)),
            Term::DependentPack(_) | Term::PendingExpansion { .. } => return None,
            _ => env = store.parent_environment(env)?,
        }
    }
}

fn plan(db: &Db<'_>, site: q::Site, env: EnvironmentId, symbols: Vec<SymbolId>) -> Eval<Plan> {
    if symbols.is_empty() {
        return Err(db.fail(FaultKind::ExpansionNotPack, site, Dep::default()));
    }
    let mut sources = Vec::new();
    let mut shape = Dep::default();
    let mut lengths = Vec::new();
    let mut pending = false;
    for id in symbols {
        let deps = db.root(id);
        shape = db.union(shape, deps[Shape]);
        let Some((term, pack)) = binding(db, env, id) else {
            pending = true;
            continue;
        };
        let len = db.store().len(pack);
        let len = u32::try_from(len).map_err(|_| db.fail(FaultKind::Limit, site, Dep::default()))?;
        lengths.push((len, deps[Shape]));
        sources.push(Source { id, pack, fact: Fact::new(term, deps) });
    }
    // D-17. A pending third pack cannot undo a known contradiction.
    if lengths.windows(2).any(|pair| pair[0].0 != pair[1].0) {
        let mut error = db.fail(FaultKind::PackLengthMismatch, site, shape);
        if let Stop::Failed(report) = &mut error {
            report.reasons = db.store().db.zip(report.reported.clone(), lengths);
        }
        return Err(error);
    }
    let length = lengths.first().filter(|_| !pending).map(|(len, _)| *len as usize);
    Ok(Plan { sources, shape, length })
}

// A scalar element substituted into an expansion is an environment binding.
// Keep it separate from the original pack, which may be indexed again in
// the same pattern. No index enters the shared expression query.
pub(crate) fn element_root(db: &Db<'_>, id: SymbolId) -> Uses {
    let id = db.sym(id).0;
    let mut store = db.store();
    let root = store.db.path(k::InputPath::Root(id));
    let binding = store.db.path(k::InputPath::Binding(root, id));
    let mut uses = Uses::default();
    for facet in [Payload, Kind, Type, Validity, Shape, Member] {
        uses[facet] = store.db.atom(binding, facet);
    }
    uses
}

fn bind_element(
    db: &Db<'_>,
    env: EnvironmentId,
    sources: &[Source],
    i: usize,
) -> (EnvironmentId, Vec<(SymbolId, Fact)>) {
    let mut bindings = Vec::with_capacity(sources.len());
    let mut uses = Vec::with_capacity(sources.len());
    for source in sources {
        let value = db.store().element(source.pack, i).expect("checked zip bounds");
        bindings.push((source.id, value));
        let selected = child(db, source.fact, i, value);
        let children = db.children_id(crate::projection::Children::Bindings(vec![(source.id, selected)]));
        uses.push((source.id, Fact { children, ..source.fact }));
    }
    (db.store().extend_environment(env, bindings), uses)
}

fn expansion(db: &Db<'_>, site: q::Site) -> Eval<Option<(q::Site, q::Site)>> {
    let loc = db.loc(site);
    let g = db.g();
    let at = if g.is(loc.at, "argument") { nodes(loc.at).last().unwrap_or(loc.at) } else { loc.at };
    if !g.is(at, "pack_expansion") {
        return Ok(None);
    }
    let pattern =
        nodes(at).next().ok_or_else(|| db.fail(FaultKind::ExpansionNotPack, site, Dep::default()))?;
    Ok(Some((db.site(at, loc.scope), db.site(pattern, loc.scope))))
}

fn layout(db: &Db<'_>, site: q::Site, pattern: q::Site, env: EnvironmentId) -> Eval<Plan> {
    let loc = db.loc(pattern);
    plan(db, site, env, participants(db, loc.scope, vec![loc.at]))
}

fn bare<'a>(db: &Db<'_>, pattern: q::Site, plan: &'a Plan) -> Option<&'a Source> {
    let [source] = plan.sources.as_slice() else { return None };
    let view = spine(db.g(), db.loc(pattern).at).ok()??;
    (view.steps.is_empty() && view.name.is_some()).then_some(source)
}

fn pending(db: &Db<'_>, at: q::Site, env: EnvironmentId, shape: Dep) -> (BindInput, Fact) {
    let mut deps = Uses::default();
    deps[Shape] = shape;
    let deferred = db.intern(Term::PendingExpansion { syntax: at.0, environment: env });
    (BindInput::Pending(deferred), Fact::new(deferred, deps))
}

async fn element(cx: &Cx<'_, '_>, pattern: q::Site, env: EnvironmentId, plan: &Plan, i: usize) -> Eval<Fact> {
    let db = cx.db();
    let (child, uses) = bind_element(db, env, &plan.sources, i);
    // Equal elements may reuse a query, but each occurrence has its own projection.
    db.substitute(arguments::written(cx, pattern, child).await, &uses)
}

pub(crate) async fn expand<'a>(
    cx: &Cx<'_, 'a>,
    site: q::Site,
    env: EnvironmentId,
) -> Eval<Option<(BindInput, Fact)>> {
    let db = cx.db();
    let Some((site, pattern)) = expansion(db, site)? else {
        return Ok(None);
    };
    let plan = layout(db, site, pattern, env)?;
    let Some(length) = plan.length else {
        return Ok(Some(pending(db, site, env, plan.shape)));
    };
    // Forward the captured view unchanged. Rebuilding each recursive tail
    // here would turn linear peeling into quadratic work.
    if let Some(source) = bare(db, pattern, &plan) {
        return Ok(Some((BindInput::Captured(source.pack), source.fact)));
    }
    let mut deps = Uses::default();
    let mut elements = Vec::with_capacity(length);
    let mut error = None;
    for i in 0..length {
        match element(cx, pattern, env, &plan, i).await {
            Ok(fact) => {
                elements.push(fact);
                deps = db.join(deps, fact.deps);
            }
            Err(e) => {
                error = Some(match error {
                    Some(prior) => db.merge(prior, e),
                    None => e,
                });
            }
        }
    }
    if let Some(error) = error {
        return Err(error);
    }
    deps[Shape] = plan.shape;
    let pack = db.store().pack(elements.iter().map(|v| v.term));
    let term = db.intern(Term::Pack(pack));
    Ok(Some((BindInput::Captured(pack), db.pack_fact(term, deps, elements))))
}

/// The selected term and its nested element or binding metadata travel together.
fn child(db: &Db<'_>, parent: Fact, i: usize, term: k::TermId) -> Fact {
    if let Some(crate::projection::Children::Elements(items)) = db.children(parent.children).as_deref()
        && let Some(item) = items.get(i)
    {
        return Fact { term, ..*item };
    }
    Fact::new(term, db.element(parent, i))
}

fn decorate(db: &Db<'_>, mut fact: Fact, selection: Dep) -> Fact {
    for facet in [Payload, Kind, Type, Validity, Shape, Member] {
        fact.deps[facet] = db.union(fact.deps[facet], selection);
    }
    fact
}

fn position(db: &Db<'_>, index: Fact, at: q::Site, suffix: q::Site, pack: bool) -> Eval<Option<usize>> {
    let term = db.unalias(index.term);
    match db.scalar(term) {
        Some(Scalar::Int(n)) => usize::try_from(n).map(Some).map_err(|_| {
            if pack {
                db.fail(FaultKind::PackIndex, at, index.deps[Payload])
            } else {
                db.fail(FaultKind::ConstantInvalidValue, suffix, index.deps[Payload])
            }
        }),
        Some(Scalar::Wide(garns_values::Constant::Integer(n))) => {
            if n < Default::default() {
                let (kind, anchor) =
                    if pack { (FaultKind::PackIndex, at) } else { (FaultKind::ConstantInvalidValue, suffix) };
                Err(db.fail(kind, anchor, index.deps[Payload]))
            } else {
                // Positive values beyond addressable storage exceed every concrete sequence.
                Ok(Some(usize::try_from(n).unwrap_or(usize::MAX)))
            }
        }
        None if db.store().contains_dependent(term) => Ok(None),
        _ if pack => Err(db.fail(FaultKind::PackIndex, at, db.union(index.deps[Kind], index.deps[Type]))),
        _ => Err(db.fail(FaultKind::IndexType, at, index.deps[Type])),
    }
}

fn operand(db: &Db<'_>, suffix: q::Site) -> Eval<q::Site> {
    let loc = db.loc(suffix);
    let g = db.g();
    let args: Vec<_> = g.first(loc.at, "bracket_arguments").into_iter().flat_map(nodes).collect();
    let kind = match args.as_slice() {
        [] => FaultKind::IndexEmpty,
        args if args.iter().any(|arg| g.is(arg, "pack_expansion")) => FaultKind::PackExpansionContext,
        [only] => return Ok(db.site(only, loc.scope)),
        _ => FaultKind::Arity,
    };
    Err(db.fail(kind, suffix, Dep::default()))
}

async fn list_operand(
    cx: &Cx<'_, '_>,
    suffix: q::Site,
    env: EnvironmentId,
    failed_receiver: bool,
    element: Option<q::Site>,
) -> Eval<(Fact, Option<usize>)> {
    let db = cx.db();
    let at = operand(db, suffix)?;
    let literal = crate::scalar::list_length(db, at);
    if literal == Some(0) {
        return Err(db.fail(FaultKind::IndexType, at, Dep::default()));
    }
    let formed = match element {
        Some(site) => arguments::list_index(cx, at, env, site).await,
        None => cx.expr(at, env).await,
    };
    if literal.is_some() {
        let error = db.fail(FaultKind::IndexType, at, Dep::default());
        return Err(match formed {
            Err(prior) => db.merge(prior, error),
            Ok(_) => error,
        });
    }
    let index = formed?;
    let anchor = if failed_receiver { suffix } else { at };
    Ok((index, position(db, index, anchor, suffix, false)?))
}

/// A failed element cannot change the number of written list positions.
pub(crate) async fn failed_list(
    cx: &Cx<'_, '_>,
    suffix: q::Site,
    env: EnvironmentId,
    length: usize,
) -> Eval<()> {
    let (index, offset) = list_operand(cx, suffix, env, true, None).await?;
    if offset.is_some_and(|i| i >= length) {
        return Err(cx.db().fail(FaultKind::ConstantInvalidValue, suffix, index.deps[Payload]));
    }
    Ok(())
}

pub(crate) async fn index(
    cx: &Cx<'_, '_>,
    receiver: Fact,
    suffix: q::Site,
    env: EnvironmentId,
    element: Option<q::Site>,
) -> Eval<Fact> {
    let db = cx.db();
    let scalar = db.scalar(receiver.term);
    let element = element.filter(|_| matches!(scalar, Some(Scalar::List(_))));
    let index = list_operand(cx, suffix, env, false, element).await;
    let list = match scalar {
        Some(Scalar::List(items)) => Some(items),
        None => None,
        Some(_) => {
            let error = db.fail(FaultKind::ConstantOperandType, suffix, receiver.deps[Type]);
            return Err(match index {
                Err(prior) => db.merge(prior, error),
                _ => error,
            });
        }
    };
    let (index, offset) = index?;
    let selection = db.union(receiver.deps[Shape], index.deps[Payload]);
    let mut result = if let (Some(i), Some(items)) = (offset, list) {
        let term = items
            .get(i)
            .copied()
            .ok_or_else(|| db.fail(FaultKind::ConstantInvalidValue, suffix, selection))?;
        child(db, receiver, i, term)
    } else {
        Fact::closed(db.intern(Term::PendingIndex { receiver: receiver.term, index: index.term }))
    };
    result.deps[Validity] =
        db.union(result.deps[Validity], db.union(receiver.deps[Validity], index.deps[Validity]));
    Ok(decorate(db, result, selection))
}
