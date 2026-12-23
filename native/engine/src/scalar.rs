//! R6, R12–16. Schedule each immediate operand through the catalogue.
//! Only the shallow, synchronous operator view reaches the values service.
mod operations;
mod operator;
mod types;

pub(crate) use crate::requirements::requirement;
use crate::{
    catalogue as q,
    db::{Cx, Db, Eval, Fact, Located, Scalar, Stop, Uses},
    requirements::sequence,
};
use garns_decl::cst::{child_tokens, nodes};
use garns_kernel::{
    EnvironmentId, Facet, FaultKind,
    declarations::references::spine,
    dependence::{ConditionKind, Dep, Fault},
};
use garns_syntax::{Parser, Value};
use garns_values::{Constant, ErrorCode, EvalError, Evaluator, Host, validity::{ValidType, Validity}};
use operations::{Input, apply, error};
use operator::OperatorSyntax;
use std::cell::OnceCell;

/// Retain grammar dispatch only. The values service gives each evaluation
/// and probe a fresh result cache, host and counters, even for local views.
pub(crate) struct Evaluators<'a> {
    pub(crate) parser: &'a Parser,
    value: OnceCell<Evaluator<'a>>,
    validity: OnceCell<Validity<'a>>,
}

impl<'a> Evaluators<'a> {
    pub(crate) fn new(parser: &'a Parser) -> Self {
        Self { parser, value: OnceCell::new(), validity: OnceCell::new() }
    }

    pub(crate) fn value(&self) -> &Evaluator<'a> {
        self.value.get_or_init(|| Evaluator::new(self.parser))
    }

    fn validity(&self) -> &Validity<'a> {
        self.validity.get_or_init(|| Validity::new(self.parser))
    }
}

impl Db<'_> {
    // Both value queries keep the child proof handle as part of the answer.
    pub(crate) fn encode_value(&self, result: Eval<Fact>) -> q::Outcome<q::ValueId> {
        match self.encode(result) {
            q::Outcome::Known { value, deps } => q::Outcome::Known { value: q::ValueId(value.0), deps },
            q::Outcome::Failed(report) => q::Outcome::Failed(report),
            q::Outcome::Pending(id) => q::Outcome::Pending(id),
        }
    }

    pub(crate) fn decode_value(&self, result: &q::Outcome<q::ValueId>) -> Eval<Fact> {
        match result {
            q::Outcome::Known { value, deps } => {
                self.decode(&q::Outcome::Known { value: q::Term(value.0), deps: *deps })
            }
            q::Outcome::Failed(report) => Err(Stop::Failed(report.clone())),
            q::Outcome::Pending(id) => Err(Stop::Pending(*id)),
        }
    }
}

impl Scalar {
    pub fn integer_text(&self) -> Option<String> {
        match self {
            Scalar::Int(i) => Some(i.to_string()),
            Scalar::Wide(Constant::Integer(i)) => Some(i.to_string()),
            _ => None,
        }
    }
}

pub(crate) fn singleton(at: &Value) -> Option<&Value> {
    let mut children = nodes(at);
    let first = children.next()?;
    children.next().is_none().then_some(first)
}

fn wrapper(rule: &str) -> bool {
    matches!(
        rule,
        "boolean_sequence"
            | "argument_boolean"
            | "grouped"
            | "type_expr"
            | "argument"
            | "argument_type_expr"
            | "type_ref"
    )
}

pub(crate) fn list_length(db: &Db<'_>, site: q::Site) -> Option<usize> {
    let mut at = db.loc(site).at;
    while wrapper(db.g().rule(at)) {
        at = singleton(at)?;
    }
    db.g().is(at, "list_literal").then(|| nodes(at).count())
}

pub(crate) fn concrete(db: &Db<'_>, site: q::Site, fact: Fact) -> Eval<Scalar> {
    let term = db.unalias(fact.term);
    if db.store().contains_dependent(term) {
        return Err(db.pending());
    }
    db.scalar(term).ok_or_else(|| db.fail(FaultKind::ConstantRuntime, site, fact.deps[Facet::Kind]))
}

pub(crate) async fn expression(cx: &Cx<'_, '_>, key: q::Reference) -> Eval<Fact> {
    let expected = match key.mode {
        q::ReferenceMode::Form(ty) => ty,
        _ => None,
    };
    let mode = q::ValueMode::Expression { expected, probe: key.mode == q::ReferenceMode::Probe };
    let query = q::Value { site: key.site, environment: key.environment, mode, effects: key.effects };
    let answer = cx.get(query, cx.label(key.site, q::Phase::Source)).await;
    cx.db().decode_value(&answer)
}

pub(crate) async fn value(cx: &Cx<'_, '_>, key: q::Value) -> Eval<Fact> {
    if !matches!(key.mode, q::ValueMode::Expression { .. }) {
        let db = cx.db();
        let env = db.eid(key.environment);
        let owned = match key.mode {
            q::ValueMode::ScalarCall(id) => crate::selection::roots(db, db.sid(q::Symbol(id))),
            _ => db.owner(env),
        };
        return requirement(cx, key.site, env, &owned).await;
    }
    let db = cx.db();
    let site = key.site;
    let env = db.eid(key.environment);
    let Located { at, scope } = db.loc(site);
    let rule = db.g().rule(at);
    let q::ValueMode::Expression { expected, probe } = key.mode else {
        return Err(db.fail(FaultKind::Internal, site, Dep::default()));
    };
    if probe {
        let input = describe(cx, site, env).await?;
        if input.pending {
            return Err(db.pending());
        }
        return Ok(Fact::new(db.constant(Scalar::Bool(true))?, input.deps));
    }
    if wrapper(rule)
        && let Some(only) = singleton(at)
    {
        return read(cx, db.site(only, scope), env, expected).await;
    }
    match rule {
        "boolean_sequence" | "argument_boolean" => sequence(cx, site, env, None).await,
        "evaluate_expr" | "supports_expr" => requirement(cx, site, env, &db.owner(env)).await,
        "number" | "string" | "true" | "false" => {
            let result = db.evaluators().value()
                .evaluate(at, &mut Literal, None)
                .map_err(|e| error(db, site, e, Dep::default()))?;
            Input::literal(result).finish(db, site, env)
        }
        "list_literal" => types::list(cx, site, env, expected).await,
        _ => form(cx, site, env, false).await?.finish(db, site, env),
    }
}

struct Literal;

impl<'a> Host<'a> for Literal {
    fn lookup(&mut self, _: &'a Value) -> Result<Constant, EvalError> {
        Err(EvalError::new(ErrorCode::Unsupported, "unexpected reference in literal"))
    }
}

async fn read(cx: &Cx<'_, '_>, site: q::Site, env: EnvironmentId, expected: Option<q::TypeId>) -> Eval<Fact> {
    if let Some(ty) = expected {
        let key = q::Reference {
            site,
            environment: cx.db().env(env),
            mode: q::ReferenceMode::Form(Some(ty)),
            effects: cx.effects(),
        };
        cx.read(key, site).await
    } else {
        cx.expr(site, env).await
    }
}

pub(crate) async fn description(cx: &Cx<'_, '_>, key: q::Description) -> q::Outcome<q::DescriptionId> {
    let db = cx.db();
    let site = key.site;
    let env = db.eid(key.environment);
    let Located { at, scope } = db.loc(site);
    let rule = db.g().rule(at);
    let path = spine(db.g(), at).ok().flatten();
    let result = if wrapper(rule)
        && let Some(child) = singleton(at)
    {
        describe(cx, db.site(child, scope), env).await
    } else if path.as_ref().is_some_and(|path|
        matches!(path.steps.last(), Some(garns_kernel::declarations::references::Step::Runtime { .. })))
    {
        cx.probe(site, env).await.map(|result| types::call_result(db, result))
    } else if path.is_some()
        || matches!(rule, "number" | "string" | "true" | "false")
    {
        // A scalar operand can project away a selected receiver just as
        // the outer supports expression can. Preserve that probe boundary.
        let answer = if db.checks_library() && path.as_ref().is_some_and(|p| !p.steps.is_empty()) {
            cx.probe(site, env).await
        } else {
            cx.expr(site, env).await
        };
        match answer {
            Ok(fact) => types::describe_fact(cx, fact).await,
            Err(e) => Err(e),
        }
    } else {
        form(cx, site, env, true).await
    };
    match result {
        Ok(input) => {
            q::Outcome::Known { value: db.description_id(input.ty, input.pending), deps: input.deps }
        }
        Err(Stop::Failed(f)) => q::Outcome::Failed(f),
        Err(Stop::Pending(id)) => q::Outcome::Pending(id),
    }
}

// Callable probes consume expression descriptions, including nested calls.
// Neither the callable nor arithmetic in a supplied argument is executed.
pub(crate) async fn probe_argument(
    cx: &Cx<'_, '_>, site: q::Site, env: EnvironmentId,
) -> Eval<(ValidType, Uses)> {
    let input = describe(cx, site, env).await?;
    if input.pending {
        return Err(cx.db().pending());
    }
    Ok((input.ty, input.deps))
}

pub(crate) fn signature_type(db: &Db<'_>, fact: Fact, site: q::Site) -> Eval<ValidType> {
    use garns_kernel::Category;
    let input = types::call_result(db, fact);
    if input.pending {
        return Err(db.pending());
    }
    if !matches!(db.store().category(fact.term), Some(Category::Type | Category::Record | Category::Intent)) {
        return Err(db.fail(FaultKind::ArgumentKind, site, fact.deps[Facet::Kind]));
    }
    Ok(input.ty)
}

async fn describe(cx: &Cx<'_, '_>, site: q::Site, env: EnvironmentId) -> Eval<Input> {
    let db = cx.db();
    let key = q::Description { site, environment: db.env(env) };
    let response = cx.get(key, cx.label(site, q::Phase::Source)).await;
    match response.as_ref() {
        q::Outcome::Known { value, deps } => {
            let (ty, pending) = db.description_data(*value);
            Ok(Input { ty, deps: *deps, pending, value: None })
        }
        q::Outcome::Failed(f) => Err(Stop::Failed(f.clone())),
        q::Outcome::Pending(id) => Err(Stop::Pending(*id)),
    }
}

// Validate later mandatory siblings after a dependent failure. A fixed
// prefix ends the demand before any later concept or cyclic alias is read.
fn gather(db: &Db<'_>, failed: &mut Option<Stop>, error: Stop) -> Eval<()> {
    let error = match failed.take() {
        Some(prior) => db.merge(prior, error),
        None => error,
    };
    if let Stop::Failed(report) = &error
        && report.reasons.conditions().iter().all(|c| {
            !c.fault.permits_rejection() || matches!(c.kind, ConditionKind::AnyOf(d) if d == Dep::default())
        })
    {
        return Err(error);
    }
    *failed = Some(error);
    Ok(())
}

fn collect(db: &Db<'_>, failed: &mut Option<Stop>, answer: Eval<Input>) -> Eval<Input> {
    match answer {
        Ok(input) => Ok(input),
        Err(stop) => {
            gather(db, failed, stop)?;
            Ok(Input { ty: ValidType::UNKNOWN, deps: Uses::default(), pending: true, value: None })
        }
    }
}

async fn form(cx: &Cx<'_, '_>, site: q::Site, env: EnvironmentId, probe: bool) -> Eval<Input> {
    let db = cx.db();
    let Located { at, scope } = db.loc(site);
    let rule = db.g().rule(at);
    let binary = matches!(rule, "sum" | "product" | "concatenation" | "comparison");
    let logical = matches!(rule, "boolean_sequence" | "argument_boolean");
    let parts: Vec<_> = nodes(at).step_by(if logical { 2 } else { 1 }).collect();
    let mut tokens = child_tokens(at);
    let mut inputs = Vec::new();
    let mut failed = None;
    let mut comparison = None;
    for (i, part) in parts.iter().enumerate() {
        let pos = db.site(part, scope);
        let answer = if probe {
            describe(cx, pos, env).await
        } else {
            cx.expr(pos, env).await.and_then(|f| types::operand(db, pos, f))
        };
        let right = collect(db, &mut failed, answer)?;
        if !binary || i == 0 {
            inputs.push(right);
            continue;
        }
        let Some(token) = tokens.next() else {
            return Err(db.fail(FaultKind::Internal, site, Dep::default()));
        };
        let syntax = OperatorSyntax::Binary { left: parts[i - 1], token, right: part };
        let pair = [&inputs[0], &right];
        let answer = apply(db, site, syntax, &pair, probe);
        let current = collect(db, &mut failed, answer)?;
        if rule == "comparison" {
            comparison = Some(match comparison {
                None => current,
                Some(previous) => operations::chain(db, previous, current),
            });
            inputs[0] = right;
        } else {
            inputs[0] = current;
        }
    }
    let args: Vec<_> = inputs.iter().collect();
    let result = match rule {
        "list_literal" => apply(db, site, OperatorSyntax::List, &args, true),
        _ if logical => apply(db, site, OperatorSyntax::Boolean { operands: &parts }, &args, true),
        "negate" | "not_expr" if parts.len() == 1 => {
            apply(db, site, OperatorSyntax::Unary { operand: parts[0] }, &args, probe)
        }
        _ if binary => comparison
            .or_else(|| inputs.pop())
            .ok_or_else(|| db.fail(FaultKind::Internal, site, Dep::default())),
        // DR-9. Validate the operands, but a condition inside supports
        // has no scalar description. Its body must not be evaluated here.
        "evaluate_expr" | "supports_expr" if probe => {
            Err(db.fail(FaultKind::SchedulerUnsupported, site, Dep::default()))
        }
        _ => Err(db.fail(FaultKind::ConstantUnsupported, site, Dep::default())),
    };
    match (failed, result) {
        (Some(e), Err(other)) => Err(db.merge(e, other)),
        (Some(e), _) => Err(e),
        (_, answer) => answer,
    }
}
