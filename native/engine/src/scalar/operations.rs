//! The values interface accepts local proof numbers. Each number below names
//! the exact dependency set for a single call, including the empty set.
use super::{
    Db, Eval, Fact, Scalar, Stop, Uses,
    operator::{OperatorOperand, OperatorSyntax, combine_operator, validate_operator},
    q,
};
use crate::db::Detail;
use garns_kernel::{
    EnvironmentId,
    Facet::{Kind, Member, Shape, Type, Validity, Value},
    FaultKind, Term,
    dependence::Dep,
};
use garns_values::{
    Constant, Dependence, ErrorCode, EvalError,
    validity::{Description, ValidType},
};

pub(super) struct Input {
    pub ty: ValidType,
    pub deps: Uses,
    pub pending: bool,
    pub value: Option<Constant>,
}

impl Input {
    pub fn literal(value: Constant) -> Self {
        Self {
            ty: ValidType::constant(value.type_identity()),
            deps: Uses::default(),
            pending: false,
            value: Some(value),
        }
    }

    pub fn finish(self, db: &Db<'_>, site: q::Site, environment: EnvironmentId) -> Eval<Fact> {
        let scalar = match self.value {
            Some(Constant::Integer(i)) => match i64::try_from(&i) {
                Ok(n) => Scalar::Int(n),
                Err(_) => Scalar::Wide(Constant::Integer(i)),
            },
            Some(Constant::Text(v)) => Scalar::Text(v.as_str().to_owned()),
            Some(Constant::Boolean(v)) => Scalar::Bool(v),
            None if self.pending => {
                let term = db.intern(Term::PendingValue { syntax: site.0, environment });
                return Ok(Fact::new(term, self.deps));
            }
            _ => return Err(db.fail(FaultKind::Internal, site, Dep::default())),
        };
        Ok(Fact::new(db.constant(scalar)?, self.deps))
    }

    fn slot(&self, proofs: &mut Proofs) -> OperatorOperand {
        let dependent = |d: Dep| -> Dependence { (d != Dep::default()).then_some(0).into_iter().collect() };
        OperatorOperand {
            value: self.value.clone().ok_or_else(|| EvalError::new(ErrorCode::Dependent, "unformed operand")),
            description: Ok(Description {
                ty: self.ty,
                dependent: dependent(self.deps[Type]),
                pending: self.pending,
                type_proof: proofs.record(self.deps[Type]),
                validity_proof: proofs.record(self.deps[Validity]),
            }),
            dependent: dependent(self.deps[Value]),
            value_proof: proofs.record(self.deps[Value]),
        }
    }
}

#[derive(Default)]
struct Proofs(Vec<Dep>);
impl Proofs {
    fn record(&mut self, proof: Dep) -> Option<u32> {
        if proof == Dep::default() {
            return None;
        }
        self.0.push(proof);
        Some(self.0.len() as u32 - 1)
    }
    fn read(&self, proof: Option<u32>) -> Dep {
        proof.map(|i| self.0[i as usize]).unwrap_or_default()
    }
    fn join(&mut self, db: &Db<'_>, a: Option<u32>, b: Option<u32>) -> Option<u32> {
        match (a, b) {
            (Some(_), Some(_)) => self.record(db.union(self.read(a), self.read(b))),
            _ => a.or(b),
        }
    }
}

pub(super) fn error(db: &Db<'_>, site: q::Site, err: EvalError, evidence: Dep) -> Stop {
    let Some(kind) = fault_kind(err.code) else { return db.pending() };
    db.fail_with(kind, site, evidence, Detail::Explanation(db.name(&err.message)))
}

fn fault_kind(code: ErrorCode) -> Option<FaultKind> {
    Some(match code {
        ErrorCode::Dependent => return None,
        ErrorCode::InvalidValue => FaultKind::ConstantInvalidValue,
        ErrorCode::OperandType => FaultKind::ConstantOperandType,
        ErrorCode::Runtime => FaultKind::ConstantRuntime,
        ErrorCode::IndexType => FaultKind::IndexType,
        ErrorCode::IndexEmpty => FaultKind::IndexEmpty,
        ErrorCode::Arity => FaultKind::Arity,
        ErrorCode::PackExpansionContext => FaultKind::PackExpansionContext,
        ErrorCode::Unsupported => FaultKind::ConstantUnsupported,
    })
}

pub(super) fn apply(
    db: &Db<'_>,
    site: q::Site,
    syntax: OperatorSyntax<'_>,
    inputs: &[&Input],
    describe: bool,
) -> Eval<Input> {
    let node = db.loc(site).at;
    let evaluators = db.evaluators();
    let mut proofs = Proofs::default();
    let slots: Vec<_> = inputs.iter().map(|v| v.slot(&mut proofs)).collect();
    let mut join = |left, right| proofs.join(db, left, right);
    let malformed = |_| db.fail(FaultKind::Internal, site, Dep::default());
    let mut deps = Uses::default();
    let mut value = None;
    let list = matches!(syntax, OperatorSyntax::List);
    let description = if describe || inputs.iter().any(|v| v.value.is_none()) {
        let (result, _) = validate_operator(&evaluators, node, syntax, &slots, &mut join).map_err(malformed)?;
        for input in inputs {
            deps[Value] = db.union(deps[Value], input.deps[Value]);
        }
        result
    } else {
        let result =
            combine_operator(&evaluators, node, syntax, &slots, None, |_| true, &mut join).map_err(malformed)?;
        debug_assert_eq!(result.work.view_nodes, inputs.len() as u64 + 1);
        debug_assert!(result.work.view_tokens >= inputs.len() as u64);
        let computation = result.value;
        let description = match result.description {
            Some(Err(e)) => {
                let cause = proofs.read(e.proof);
                // Keep validity's proof. For the same operand error the value
                // evaluator can name the actual expected operand type.
                let mut diagnostic = e;
                if let Err(actual) = computation
                    && let (Some(FaultKind::ConstantOperandType), Some(FaultKind::ConstantOperandType)) =
                        (fault_kind(diagnostic.code), fault_kind(actual.code))
                {
                    diagnostic.message = actual.message;
                }
                return Err(error(db, site, diagnostic, cause));
            }
            Some(Ok(ty)) => ty,
            None => {
                let failure =
                    computation.err().ok_or_else(|| db.fail(FaultKind::Internal, site, Dep::default()))?;
                return Err(error(db, site, failure, Dep::default()));
            }
        };
        deps[Value] = proofs.read(result.value_proof);
        value = Some(computation.map_err(|e| error(db, site, e, deps[Value]))?);
        Ok(description)
    }
    .map_err(|e| error(db, site, e.clone(), proofs.read(e.proof)))?;
    deps[Type] = proofs.read(description.type_proof);
    deps[Validity] = proofs.read(description.validity_proof);
    deps[Member] = deps[Type];
    if !list && !db.g().is(node, "not_expr") {
        deps[Shape] = deps[Value];
    }
    if db.g().is(node, "not_expr") {
        deps[Validity] = inputs[0].deps[Validity];
    }
    deps[Kind] = Dep::default();
    Ok(Input { ty: description.ty, deps, pending: description.pending, value })
}

// A flat comparison tests successive pairs. There is no short circuit:
// every pair contributes to the final truth and its proof.
pub(super) fn chain(db: &Db<'_>, left: Input, mut right: Input) -> Input {
    right.deps = db.join(left.deps, right.deps);
    right.pending |= left.pending;
    right.value = match (left.value, right.value) {
        (Some(Constant::Boolean(a)), Some(Constant::Boolean(b))) => Some(Constant::Boolean(a && b)),
        _ => None,
    };
    right
}
