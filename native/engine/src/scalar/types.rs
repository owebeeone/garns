//! List values keep their applied element type even when there are no elements.
//! The validity service can also represent partially known lists without a value.
use crate::db::ValidityEntity;
use super::{Cx, Db, Eval, Fact, Input, OperatorSyntax, Scalar, apply, collect, error, list_length, q, read};
use garns_decl::cst::{first_text, nodes};
use garns_kernel::{
    Category, EnvironmentId, Facet, FaultKind, Segment, Term, TermId, declarations::kinds::Kind,
    dependence::Dep,
};
use garns_values::{
    Constant,
    validity::{Leaf, ValidType},
};

fn transparent(db: &Db<'_>, term: TermId) -> TermId {
    let mut term = db.unalias(term);
    while let Term::Declared { transparent: true, target, .. } = db.node(term) {
        term = db.unalias(target);
    }
    term
}

fn element(db: &Db<'_>, term: TermId) -> Option<TermId> {
    let (family, arguments) = match db.node(term) {
        Term::Application { family, arguments, .. } => (family, arguments),
        Term::PendingApplication { family, segments } => match segments.as_slice() {
            [Segment::Known(pack)] => (family, *pack),
            _ => return None,
        },
        _ => return None,
    };
    let Term::Family { symbol, .. } = db.node(family) else {
        return None;
    };
    if db.core.intrinsic("list") != Some(symbol) || db.store().len(arguments) != 1 {
        return None;
    }
    db.store().element(arguments, 0)
}

fn validity(db: &Db<'_>, ty: TermId) -> ValidType {
    identity(db, ty).0
}

// A value declaration can share a record's representation without being
// a record. Keep that boundary for callable probes, which check structural
// compatibility after scalar and list classification.
fn declared_validity(db: &Db<'_>, declared: TermId) -> ValidType {
    let (mut validity, root) = identity(db, declared);
    if validity.lists == 0
        && declared != root
        && matches!(validity.leaf, Some(Leaf::Entity(_)))
        && db.store().category(root) == Some(Category::Record)
    {
        let target = crate::compatible::record_target(db, declared);
        validity.leaf = Some(Leaf::Entity(db.validity_id(ValidityEntity::ValueOf(target))));
    }
    validity
}

fn identity(db: &Db<'_>, mut ty: TermId) -> (ValidType, TermId) {
    let mut lists = 0;
    let leaf = loop {
        ty = transparent(db, ty);
        if let Some(inner) = element(db, ty) {
            ty = inner;
            lists += 1;
        } else if let Term::Nominal { symbol, .. } = db.node(ty) {
            break Some(if db.core.intrinsic("Integer") == Some(symbol) {
                Leaf::Integer
            } else if db.core.intrinsic("Boolean") == Some(symbol) {
                Leaf::Boolean
            } else if db.core.intrinsic("Text") == Some(symbol) {
                Leaf::Text
            } else {
                Leaf::Entity(db.validity_id(ValidityEntity::ValueOf(ty)))
            });
        } else if db.store().contains_dependent(ty) {
            break None;
        } else {
            break Some(Leaf::Entity(db.validity_id(ValidityEntity::ValueOf(ty))));
        }
    };
    (ValidType { lists, leaf }, ty)
}

fn pending(db: &Db<'_>, term: TermId) -> ValidType {
    if let Term::PendingApplication { family, .. } = db.node(term)
        && matches!(db.node(db.unalias(family)), Term::PackBuiltin(garns_kernel::PackBuiltin::Length))
    {
        return ValidType::INTEGER;
    }
    if let Term::PendingValue { syntax, .. } = db.node(term) {
        let loc = db.loc(q::Site(syntax));
        let name = first_text(loc.at).and_then(|name| db.core.lookup(name, loc.scope));
        if name.is_some() && name == db.core.intrinsic("pack_length") {
            return ValidType::INTEGER;
        }
    }
    ValidType::UNKNOWN
}

pub(super) fn call_result(db: &Db<'_>, result: Fact) -> Input {
    Input {
        ty: declared_validity(db, result.term),
        pending: db.store().contains_dependent(result.term),
        deps: result.deps,
        value: None,
    }
}

pub(super) async fn describe_fact(cx: &Cx<'_, '_>, fact: Fact) -> Eval<Input> {
    let db = cx.db();
    let term = db.unalias(fact.term);
    let mut deps = fact.deps;
    let (ty, pending) = if let Term::Constant { ty, .. } = db.node(term) {
        (validity(db, ty), false)
    } else if db.store().contains_dependent(term) {
        (pending(db, term), true)
    } else {
        let field = match db.node(term) {
            Term::Bound { symbol, environment, .. } => Some((symbol, environment)),
            Term::Nominal { symbol, .. } => Some((symbol, db.empty())),
            _ => None,
        };
        deps[Facet::Type] = deps[Facet::Kind];
        if let Some((symbol, env)) = field
            && let decl = db.symbol(symbol)
            && matches!(decl.kind(), Kind::Field | Kind::Value)
            && let Some(at) = decl.declaration().and_then(|d| d.declared_type)
        {
            let site = db.site(at, decl.members().unwrap_or(decl.scope));
            let declared = cx.expr(site, env).await?;
            deps[Facet::Type] = db.union(deps[Facet::Kind], declared.deps[Facet::Value]);
            (declared_validity(db, declared.term), db.store().contains_dependent(declared.term))
        } else {
            (ValidType { lists: 0, leaf: Some(Leaf::Entity(db.validity_id(ValidityEntity::Declaration(term)))) }, false)
        }
    };
    Ok(Input { ty, pending, deps, value: None })
}

pub(super) fn operand(db: &Db<'_>, site: q::Site, fact: Fact) -> Eval<Input> {
    let term = db.unalias(fact.term);
    let deps = fact.deps;
    if db.store().contains_dependent(term) {
        return Ok(Input { ty: pending(db, term), deps, pending: true, value: None });
    }
    let value = match db.scalar(term) {
        Some(Scalar::Int(v)) => Constant::integer(v),
        Some(Scalar::Wide(v)) => v,
        Some(Scalar::Bool(v)) => Constant::Boolean(v),
        Some(Scalar::Text(v)) => Constant::text(&v).map_err(|e| error(db, site, e, deps[Facet::Value]))?,
        Some(Scalar::List(_)) => {
            // No scalar operation accepts a list payload. Validate its shape and
            // type directly, without copying a recursively nested constant.
            let Term::Constant { ty, .. } = db.node(term) else {
                return Err(db.fail(FaultKind::Internal, site, Dep::default()));
            };
            return Ok(Input { ty: validity(db, ty), deps, pending: false, value: None });
        }
        None => return Err(db.fail(FaultKind::ConstantRuntime, site, deps[Facet::Kind])),
    };
    Ok(Input { deps, ..Input::literal(value) })
}

pub(super) async fn list(
    cx: &Cx<'_, '_>,
    site: q::Site,
    env: EnvironmentId,
    expected: Option<q::TypeId>,
) -> Eval<Fact> {
    let db = cx.db();
    let loc = db.loc(site);
    let context = expected.map(|id| transparent(db, db.tid(q::Term(id.0))));
    let mut element_type = context.and_then(|ty| element(db, ty));
    // Only a missing outer type can supply a list constructor later.
    // A known object[Text,T] stays an object regardless of the binding of T.
    let open = context.is_some_and(|ty| {
        matches!(
            db.node(ty),
            Term::Variable { .. }
                | Term::Member { .. }
                | Term::PendingReference { .. }
                | Term::PendingValue { .. }
                | Term::PendingPackIndex { .. }
        )
    });
    let mut failed = None;
    let mut items = Vec::new();
    let mut inputs = Vec::new();
    for child in nodes(loc.at) {
        let pos = db.site(child, loc.scope);
        let ty = element_type.map(|t| db.type_id(t)).or_else(|| expected.filter(|_| open));
        let child = read(cx, pos, env, ty).await.and_then(|item| {
            let mut input = operand(db, pos, item)?;
            if input.pending && input.ty == ValidType::UNKNOWN && list_length(db, pos).is_some() {
                // Even an empty literal of unsettled element type cannot
                // become a scalar after substitution.
                input.ty = ValidType::UNKNOWN.list();
            }
            if let Term::Constant { ty, .. } = db.node(db.unalias(item.term)) {
                element_type.get_or_insert(ty);
            }
            items.push(item);
            Ok(input)
        });
        inputs.push(collect(db, &mut failed, child)?);
    }
    let args: Vec<_> = inputs.iter().collect();
    let checked = apply(db, site, OperatorSyntax::List, &args, true);
    if let Some(error) = failed {
        return Err(match checked {
            Err(other) => db.merge(error, other),
            Ok(_) => error,
        });
    }
    let checked = checked?;
    if checked.pending
        || (open && element_type.is_none())
        || element_type.is_some_and(|t| db.store().contains_dependent(t))
    {
        let term = db.intern(Term::PendingValue { syntax: site.0, environment: env });
        return Ok(Fact::new(term, checked.deps));
    }
    let Some(element_type) = element_type else {
        debug_assert_eq!(list_length(db, site), Some(0));
        // With a known scalar expectation the problem is the list
        // constructor itself, independent of the missing element type.
        if context.is_some_and(|ty| {
            matches!(validity(db, ty).leaf, Some(Leaf::Integer | Leaf::Text | Leaf::Boolean))
        }) {
            return Err(db.fail_with(
                FaultKind::ConstantInvalidValue,
                site,
                Dep::default(),
                crate::db::Detail::Text("a list literal requires a list type, but a scalar was expected"),
            ));
        }
        return Err(db.fail(FaultKind::ConstantInvalidValue, site, Dep::default()));
    };
    let (identity, leaf) = identity(db, element_type);
    if !items.is_empty() && checked.ty != identity.list() {
        return Err(db.fail(FaultKind::ConstantOperandType, site, checked.deps[Facet::Type]));
    }
    let invalid = || db.fail(FaultKind::Internal, site, Dep::default());
    let symbol = db.core.intrinsic("list").ok_or_else(invalid)?;
    let environment = db.empty();
    let signature = crate::binding::signature_for(cx, symbol, environment, site).await?;
    let family = db.intern(Term::Family { symbol, environment, signature });
    // A declaration may supply the expected list type. The constant itself
    // always has the same identity as a literal of that underlying type.
    let (mut ty, inner) = if let Some(item) = items.first() {
        let Term::Constant { ty, .. } = db.node(db.unalias(item.term)) else {
            return Err(invalid());
        };
        (ty, 0)
    } else {
        (leaf, identity.lists)
    };
    for _ in 0..=inner {
        let arguments = db.store().pack([ty]);
        ty = db.intern(Term::Application { family, arguments, category: Category::Type });
    }
    let mut result = db.list(items, checked.deps)?;
    let Term::Constant { value, .. } = db.node(result.term) else {
        return Err(invalid());
    };
    result.term = db.intern(Term::Constant { value, ty });
    Ok(result)
}
