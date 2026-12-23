//! Validate declarations in collection order, even for an entry unrelated
//! to the declared families. Only the registration producer owns this pass.
use super::{deduction, site};
use crate::{
    catalogue as q,
    db::{Cx, Db, Detail, Eval, Header, Stop},
};
use garns_decl::cst::{child_tokens, children};
use garns_kernel::{
    self as k, FaultKind, Term, TermId,
    declarations::{
        kinds::Kind,
        model::{Entity, Origin, SymbolId},
    },
    dependence::Dep,
    intern::{Map, map},
};
use garns_syntax::Value;
use std::rc::Rc;

pub(crate) async fn register(cx: &Cx<'_, '_>, at: q::Site) -> Eval<()> {
    if cx.db().headers.is_empty() {
        return Ok(());
    }
    let value = cx.get(q::Registration { family: None }, cx.label(at, q::Phase::Source)).await;
    if let Some(reasons) = value.diagnostics.first() {
        let reported = reasons.conditions()[0].fault.clone();
        return Err(Stop::Failed(q::FailureReport { reasons: reasons.clone(), reported }));
    }
    Ok(())
}

// Prefix excludes the final pattern bracket. The ordinary reference
// producer owns alias bodies, cycle diagnostics and member visibility.
async fn resolve<'a>(cx: &Cx<'_, 'a>, header: Header<'a>) -> Result<(SymbolId, SymbolId), q::Failure> {
    let db = cx.db();
    if header.prefix.is_none()
        && let Some(pair) = header.candidate
    {
        return Ok(pair);
    }
    let site = db.site(header.location.at, header.location.scope);
    if let Some(count) = header.prefix {
        let request = q::Reference {
            site,
            environment: db.env(db.empty()),
            mode: q::ReferenceMode::Prefix(count),
            effects: false,
        };
        match cx.read(request, site).await {
            Err(Stop::Failed(report)) => return Err(report.reasons),
            Ok(value)
                if let Some((id, primary)) = header.candidate
                    && matches!(db.node(db.unalias(value.term)),Term::Family{symbol,..} if symbol==primary) =>
            {
                return Ok((id, primary));
            }
            _ => {}
        }
    }
    let diagnostic = (FaultKind::SpecializationFamily, site, Detail::Plain);
    Err(db.failure(diagnostic, Dep::default()).reasons)
}

pub(crate) async fn registration(cx: &Cx<'_, '_>, key: q::Registration) -> q::RegistrationRecord {
    let db = cx.db();
    if let Some(family) = key.family {
        let id = db.sid(family.symbol);
        let all = cx.get(q::Registration { family: None }, cx.label(site(db, id), q::Phase::Source)).await;
        let families = all
            .families
            .iter()
            .filter(|(k, _)| k.symbol == family.symbol)
            .map(|(_, v)| (family, v.clone()))
            .collect();
        return q::RegistrationRecord { families, diagnostics: all.diagnostics.clone() };
    }
    let mut order = Vec::new();
    let mut registries: Map<SymbolId, k::Registry> = map();
    let mut diagnostics = Vec::new();
    for &header in &db.headers {
        let (id, primary) = match resolve(cx, header).await {
            Ok(pair) => pair,
            Err(error) => {
                diagnostics.push(error);
                continue;
            }
        };
        let registry = registries.entry(primary).or_insert_with(|| {
            order.push(primary);
            k::Registry::default()
        });
        if let Err(error) = validate(cx, primary, id, registry).await {
            match error {
                Stop::Failed(report) => diagnostics.push(report.reasons),
                Stop::Pending(_) => {
                    let at = site(db, id);
                    if let Stop::Failed(report) =
                        db.fail(FaultKind::SpecializationPattern, at, Dep::default())
                    {
                        diagnostics.push(report.reasons);
                    }
                }
            }
        }
    }
    let environment = db.env(db.empty());
    let families = order
        .into_iter()
        .map(|primary| {
            let ids: Rc<[_]> =
                registries[&primary].candidates().iter().map(|item| q::Symbol(item.id)).collect();
            (q::Family { symbol: db.sym(primary), environment }, ids)
        })
        .collect();
    q::RegistrationRecord { families, diagnostics: diagnostics.into() }
}

async fn validate(cx: &Cx<'_, '_>, primary: SymbolId, id: SymbolId, registry: &mut k::Registry) -> Eval<()> {
    let db = cx.db();
    let decl = db.symbol(id);
    let source = site(db, id);
    let node = db.loc(source).at;
    let owner = db.symbol(primary);
    let kind = child_tokens(node).find_map(|token| match token.text.as_str() {
        "alias" => Some(Kind::NameAlias),
        "value" => Some(Kind::ValueType),
        name => Kind::parse(name),
    });
    if kind != Some(owner.kind()) || owner.formals.is_empty() {
        let at = db.g().first(node, "type_ref").map_or(source, |n| db.site(n, decl.scope));
        return Err(db.fail(FaultKind::SpecializationFamily, at, Dep::default()));
    }
    if !matches!((decl.origin,owner.origin),
        (Origin::Node{file:a,..},Origin::Node{file:b,..}) if a == b)
    {
        return Err(db.fail(FaultKind::SpecializationOwner, source, Dep::default()));
    }
    if db.g().first(node, "template_requires_all_clause").is_some() {
        return Err(db.fail(FaultKind::TemplateRequirement, source, Dep::default()));
    }
    if let Some(extra) = db.g().named(node, "template_requires_clause").nth(1) {
        return Err(db.fail(FaultKind::TemplateRequirement, db.site(extra, decl.scope), Dep::default()));
    }
    let (_, pattern) = deduction::lower(cx, primary, id, db.empty(), true).await?;
    let captured = deducible(db, pattern);
    for &formal in &decl.formals {
        if let Entity::Formal(f) = &db.symbol(formal).entity
            && f.default.is_none()
            && !captured.contains_key(&formal)
        {
            return Err(db.fail(FaultKind::UnboundSpecializationParameter, source, Dep::default()));
        }
    }
    let result = db.store().pattern_key_with_variables(pattern);
    let (shape, variables) = result.map_err(|e| db.fail(e.kind, source, Dep::default()))?;
    let guards = guard_key(db, node, &decl.formals, variables);
    let candidate = k::Candidate { id: db.sym(id).0, pattern };
    if let Some(first) = registry.register_normalized(candidate, shape, guards) {
        return Err(db.duplicate(source, db.sid(q::Symbol(first)), primary));
    }
    Ok(())
}

// Replay syntax mentions variables but does not deduce them.
pub(super) fn deducible(db: &Db<'_>, root: TermId) -> Map<SymbolId, ()> {
    let mut used = map();
    let mut seen = map();
    let mut work = vec![root];
    let store = db.store();
    while let Some(term) = work.pop() {
        if seen.insert(term, ()).is_some() {
            continue;
        }
        match *store.term(term) {
            Term::Variable { symbol, .. }
            | Term::FamilyVariable { symbol, .. }
            | Term::DependentPack(symbol) => {
                used.insert(symbol, ());
            }
            Term::Declared { reference, target, transparent } => {
                work.push(if transparent { target } else { reference })
            }
            Term::Alias { target, .. } | Term::Surface(target) => work.push(target),
            Term::Application { family, arguments, .. } => {
                work.push(family);
                work.extend(store.elements(arguments));
            }
            Term::Sequence { fixed, tail } => {
                work.extend(store.elements(fixed));
                work.extend(tail);
            }
            Term::Pack(items) => work.extend(store.elements(items)),
            Term::PendingReference { .. } => work.extend(super::patterns::projected_owner(&store, term)),
            _ => {}
        }
    }
    used
}

// DR-10 retains token spelling. Only roots of references are alpha renamed.
// A member spelling identical to a formal remains a member spelling.
fn guard_key<'a>(
    db: &Db<'a>,
    node: &'a Value,
    free: &[SymbolId],
    mut variables: Map<SymbolId, u32>,
) -> Vec<(usize, String)> {
    let mut names = map();
    let mut constraints = Vec::new();
    for &formal in free {
        let symbol = db.symbol(formal);
        let next = variables.len() as u32;
        let index = *variables.entry(formal).or_insert(next);
        names.insert(symbol.name.as_str(), index);
        if let Entity::Formal(f) = &symbol.entity
            && let Some(expr) = f.constraint
        {
            constraints.push((index, expr));
        }
    }
    constraints.sort_unstable_by_key(|&(index, _)| index);
    let mut output = Vec::new();
    let guard = db.g().first(node, "template_requires_clause").map(|expr| (None, expr));
    for (ordinal, root) in guard.into_iter().chain(constraints.into_iter().map(|(i, expr)| (Some(i), expr))) {
        if let Some(index) = ordinal {
            output.push((usize::MAX, index.to_string()));
        }
        let mut stack = vec![(root, false)];
        while let Some((item, head)) = stack.pop() {
            if let Value::Token(t) = item {
                let text = if head && let Some(index) = names.get(t.text.as_str()) {
                    format!("<formal:{index}>")
                } else {
                    t.text.clone()
                };
                output.push((t.kind, text));
            } else {
                let reference = matches!(db.g().rule(item), "path" | "identifier");
                for (i, child) in children(item).iter().enumerate().rev() {
                    stack.push((child, head || (reference && i == 0)));
                }
            }
        }
    }
    output
}
