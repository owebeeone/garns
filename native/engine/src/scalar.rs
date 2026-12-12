//! R6 and R12. Ask the scheduler for immediate operands. The values service
//! owns literal decoding and arithmetic, and sees only the formed children.
pub(crate) use crate::requirements::requirement;
use crate::{
    catalogue as q,
    db::{Cx, Db, Eval, Fact, Located, Scalar, Stop, Uses},
    requirements::sequence,
};
use garns_decl::cst::{child_tokens, nodes};
use garns_kernel::{EnvironmentId, Facet, FaultKind};
use garns_syntax::Value;
use garns_values::{Constant, ErrorCode, EvalError, Evaluator, Host};

pub(crate) async fn expression(cx: &Cx<'_, '_>, site: q::Site, env: EnvironmentId) -> Eval<Fact> {
    let db = cx.db();
    let Located { at, scope } = db.loc(site);
    let rule = db.g().rule(at);
    match rule {
        "boolean_sequence" | "argument_boolean" => {
            if let Some(only) = singleton(at) {
                return cx.expr(db.site(only, scope), env).await;
            }
            return sequence(cx, site, env, None).await;
        }
        "grouped" | "type_expr" | "argument" | "argument_type_expr" | "type_ref" => {
            if let Some(only) = singleton(at) {
                return cx.expr(db.site(only, scope), env).await;
            }
        }
        "number" | "string" | "true" | "false" | "list_literal" | "negate" | "not_expr" | "sum"
        | "product" | "comparison" => return form(cx, site, env).await,
        "evaluate_expr" | "supports_expr" => {
            return requirement(cx, site, env, &db.owner(env)).await;
        }
        _ => {}
    }
    Err(db.fail(FaultKind::ConstantUnsupported, site, Default::default()))
}

pub(crate) fn singleton(at: &Value) -> Option<&Value> {
    let mut children = nodes(at);
    let first = children.next()?;
    children.next().is_none().then_some(first)
}

pub(crate) fn concrete(db: &Db<'_>, site: q::Site, fact: Fact) -> Eval<Scalar> {
    let term = db.unalias(fact.term);
    if db.store().contains_dependent(term) {
        return Err(db.pending());
    }
    db.scalar(term).ok_or_else(|| db.fail(FaultKind::ConstantRuntime, site, fact.deps[Facet::Kind]))
}

async fn form(cx: &Cx<'_, '_>, site: q::Site, env: EnvironmentId) -> Eval<Fact> {
    use Facet::{Member, Shape, Type, Validity, Value};
    let db = cx.db();
    let Located { at, scope } = db.loc(site);
    let rule = db.g().rule(at);
    let mut inputs = Vec::new();
    let mut operands = Vec::new();
    let mut failure = None;
    let mut deps = Uses::default();
    let mut fixed_type = false;
    for child in nodes(at) {
        let pos = db.site(child, scope);
        let operand = cx.expr(pos, env).await.and_then(|fact| {
            let value = match concrete(db, pos, fact)? {
                Scalar::Bool(v) => Constant::Boolean(v),
                Scalar::Int(v) => Constant::integer(v),
                Scalar::Text(v) => Constant::text(&v).map_err(|e| operator_error(db, pos, e, &fact.deps))?,
                Scalar::List(_) => {
                    return Err(db.fail(FaultKind::ConstantUnsupported, pos, Default::default()));
                }
            };
            Ok((fact, value))
        });
        match operand {
            Ok((fact, value)) => {
                deps = db.join(deps, fact.deps);
                fixed_type |= fact.deps[Type] == Default::default();
                inputs.push(fact);
                operands.push(value);
            }
            Err(stop) => {
                failure = Some(match failure {
                    Some(prior) => db.merge(prior, stop),
                    None => stop,
                });
            }
        }
    }
    if let Some(stop) = failure {
        return Err(stop);
    }

    let mut host = Operands { root: true, values: operands.into_iter() };
    let result = Evaluator::new(db.g().parser())
        .evaluate(at, &mut host, None)
        .map_err(|e| operator_error(db, site, e, &deps))?;

    deps[Facet::Kind] = Default::default();
    deps[Validity] = db.union(deps[Validity], deps[Type]);
    let overloaded = rule == "sum" && child_tokens(at).all(|token| token.text == "+");
    if !(overloaded || (rule == "list_literal" && !fixed_type)) {
        deps[Type] = Default::default();
    }
    deps[Member] = deps[Type];
    deps[Shape] = if matches!(rule, "list_literal" | "not_expr") { Default::default() } else { deps[Value] };
    let result = match result {
        Constant::List(_) => return db.list(inputs, deps),
        Constant::Boolean(v) => Scalar::Bool(v),
        Constant::Text(v) => Scalar::Text(v.as_str().to_owned()),
        Constant::Integer(v) => Scalar::Int(
            v.try_into().map_err(|_| db.fail(FaultKind::ConstantUnsupported, site, Default::default()))?,
        ),
    };
    Ok(Fact::new(db.constant(result)?, deps))
}

fn operator_error(db: &Db<'_>, site: q::Site, error: EvalError, deps: &Uses) -> Stop {
    let EvalError { code, .. } = error;
    match code {
        ErrorCode::Dependent => db.pending(),
        ErrorCode::OperandType => db.fail(FaultKind::ConstantOperandType, site, deps[Facet::Type]),
        ErrorCode::InvalidValue => db.fail(FaultKind::ConstantInvalidValue, site, deps[Facet::Value]),
        ErrorCode::Runtime => db.fail(FaultKind::ConstantRuntime, site, deps[Facet::Kind]),
        _ => db.fail(FaultKind::ConstantUnsupported, site, Default::default()),
    }
}

// The root is one operator node or a literal. Evaluator visits its
// immediate operands in order and extension() supplies each already-formed
// value, so the service never walks a reference or a nested operation.
struct Operands {
    root: bool,
    values: std::vec::IntoIter<Constant>,
}

impl<'a> Host<'a> for Operands {
    fn lookup(&mut self, _: &'a Value) -> Result<Constant, EvalError> {
        Err(EvalError::new(ErrorCode::Unsupported, "unexpected operator operand"))
    }

    fn extension(&mut self, syntax: &'a Value) -> Result<Option<Constant>, EvalError> {
        if std::mem::take(&mut self.root) {
            return Ok(None);
        }
        match self.values.next() {
            Some(value) => Ok(Some(value)),
            None => self.lookup(syntax).map(Some),
        }
    }
}
