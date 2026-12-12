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

fn participants<'a>(db: &Db<'a>, scope: ScopeId, pattern: &'a Value) -> Vec<SymbolId> {
    let g = db.g();
    let mut stack = vec![pattern];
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
        if after_index.is_some() {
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
        let bound = db.store().binding(env, id);
        let Some((term, Term::Pack(pack))) = bound.map(|t| (t, db.node(db.unalias(t)))) else {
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

async fn form_element<'a>(
    cx: &Cx<'_, 'a>,
    site: q::Site,
    env: EnvironmentId,
    sources: &[Source],
    i: usize,
) -> Eval<Fact> {
    let db = cx.db();
    let mut bindings = Vec::with_capacity(sources.len());
    let mut uses = Vec::with_capacity(sources.len());
    for source in sources {
        let value = db.store().element(source.pack, i).expect("checked zip bounds");
        bindings.push((source.id, value));
        uses.push((source.id, db.element(source.fact, i)));
    }
    let child = db.store().extend_environment(env, bindings);
    let result = cx.expr(site, child).await;
    // Repeated terms may share a query. Rebase both successes and failures
    // separately at each position, including two equal elements.
    db.project(result, &uses)
}

pub(crate) async fn expand<'a>(
    cx: &Cx<'_, 'a>,
    site: q::Site,
    env: EnvironmentId,
) -> Eval<Option<(BindInput, Fact)>> {
    let db = cx.db();
    let loc = db.loc(site);
    let g = db.g();
    let at = if g.is(loc.at, "argument") { nodes(loc.at).last().unwrap_or(loc.at) } else { loc.at };
    if !g.is(at, "pack_expansion") {
        return Ok(None);
    }
    let pattern =
        nodes(at).next().ok_or_else(|| db.fail(FaultKind::ExpansionNotPack, site, Dep::default()))?;
    let site = db.site(at, loc.scope);
    let plan = plan(db, site, env, participants(db, loc.scope, pattern))?;
    let mut deps = Uses::default();
    let Some(length) = plan.length else {
        deps[Shape] = plan.shape;
        let deferred = db.intern(Term::PendingExpansion { syntax: site.0, environment: env });
        return Ok(Some((BindInput::Pending(deferred), Fact::new(deferred, deps))));
    };
    // Forward the captured view unchanged. Rebuilding each recursive tail
    // here would turn linear peeling into quadratic work.
    if let [source] = plan.sources.as_slice()
        && let Ok(Some(view)) = spine(g, pattern)
        && view.steps.is_empty()
        && view.name.is_some()
    {
        return Ok(Some((BindInput::Captured(source.pack), source.fact)));
    }
    let pattern = db.site(pattern, loc.scope);
    let mut elements = Vec::with_capacity(length);
    let mut error = None;
    for i in 0..length {
        match form_element(cx, pattern, env, &plan.sources, i).await {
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

fn operand(db: &Db<'_>, suffix: q::Site, pack: bool) -> Eval<q::Site> {
    let loc = db.loc(suffix);
    let g = db.g();
    let args = if pack { Some(loc.at) } else { g.first(loc.at, "bracket_arguments") };
    let args: Vec<_> = args.into_iter().flat_map(nodes).collect();
    let kind = match args.as_slice() {
        [] => FaultKind::IndexEmpty,
        args if args.iter().any(|arg| g.is(arg, "pack_expansion")) => FaultKind::PackExpansionContext,
        [only] => return Ok(db.site(only, loc.scope)),
        _ => FaultKind::Arity,
    };
    Err(db.fail(kind, suffix, Dep::default()))
}

enum Sequence {
    List(Vec<k::TermId>),
    Pack(k::PackId),
    Pending,
}

fn sequence(db: &Db<'_>, receiver: Fact, suffix: q::Site, pack: bool) -> Eval<Sequence> {
    let term = db.unalias(receiver.term);
    if pack {
        return match db.node(term) {
            Term::Pack(id) => Ok(Sequence::Pack(id)),
            Term::DependentPack(_) | Term::PendingExpansion { .. } => Ok(Sequence::Pending),
            _ => Err(db.fail(FaultKind::ExpansionNotPack, suffix, Dep::default())),
        };
    }
    match db.scalar(term) {
        Some(Scalar::List(items)) => Ok(Sequence::List(items)),
        Some(_) => Err(db.fail(FaultKind::ConstantOperandType, suffix, receiver.deps[Type])),
        None => Ok(Sequence::Pending),
    }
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
        None if db.store().contains_dependent(term) => Ok(None),
        _ if pack => Err(db.fail(FaultKind::PackIndex, at, db.union(index.deps[Kind], index.deps[Type]))),
        _ => Err(db.fail(FaultKind::IndexType, at, index.deps[Type])),
    }
}

pub(crate) async fn index(
    cx: &Cx<'_, '_>,
    receiver: Fact,
    suffix: q::Site,
    env: EnvironmentId,
    pack: bool,
) -> Eval<Fact> {
    let db = cx.db();
    let at = operand(db, suffix, pack)?;
    let index = cx
        .expr(at, env)
        .await
        .and_then(|fact| position(db, fact, at, suffix, pack).map(|offset| (fact, offset)));
    // The index may carry a zip condition. An independent receiver type
    // error still belongs in the conjunction before any boundary decides.
    let (index, offset, sequence) = match (index, sequence(db, receiver, suffix, pack)) {
        (Err(a), Err(b)) => return Err(db.merge(a, b)),
        (Err(e), _) | (_, Err(e)) => return Err(e),
        (Ok((index, offset)), Ok(sequence)) => (index, offset, sequence),
    };
    let selection = db.union(receiver.deps[Shape], index.deps[Payload]);
    let (term, mut deps) = match (offset, sequence) {
        (Some(i), Sequence::Pack(id)) => {
            let item = db.store().element(id, i);
            let term = item.ok_or_else(|| db.fail(FaultKind::PackIndex, at, selection))?;
            (term, db.element(receiver, i))
        }
        (Some(i), Sequence::List(items)) => {
            let term = items
                .get(i)
                .copied()
                .ok_or_else(|| db.fail(FaultKind::ConstantInvalidValue, suffix, selection))?;
            (term, db.element(receiver, i))
        }
        _ => {
            let term = if pack {
                Term::PendingPackIndex { syntax: suffix.0, environment: env }
            } else {
                Term::PendingIndex { receiver: receiver.term, index: index.term }
            };
            (db.intern(term), Uses::default())
        }
    };
    for facet in [Payload, Kind, Type, Validity, Shape, Member] {
        deps[facet] = db.union(deps[facet], selection);
    }
    deps[Validity] = db.union(deps[Validity], db.union(receiver.deps[Validity], index.deps[Validity]));
    Ok(Fact::new(term, deps))
}
