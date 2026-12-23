//! Noncomputing expression validity. Flat list identities refine unknown element
//! shapes in O(1); reference dispatch and causal rejection belong to the host.
use crate::syntax::{self as cst, Kinds};
use crate::{ConstantType, Dependence, ErrorCode, EvalError, Scalar};
use garns_syntax::{Parser, Value};
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, DefaultHasher};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Leaf {
    Integer,
    Boolean,
    Text,
    Entity(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ValidType {
    pub lists: u32,
    pub leaf: Option<Leaf>,
}

/// Admissible homogeneous operand types for addition. Type selection is
/// independent of when an operand becomes available. Runtime numeric types
/// beyond the constant domain retain their own precision and promotion rules.
pub fn addition_types(operator: &str) -> &'static [ValidType] {
    match operator {
        "+" => &[ValidType::INTEGER, ValidType::TEXT],
        "++" => &[ValidType::TEXT],
        _ => &[],
    }
}

impl ValidType {
    pub const UNKNOWN: Self = Self {
        lists: 0,
        leaf: None,
    };
    pub const INTEGER: Self = Self {
        lists: 0,
        leaf: Some(Leaf::Integer),
    };
    pub const BOOLEAN: Self = Self {
        lists: 0,
        leaf: Some(Leaf::Boolean),
    };
    pub const TEXT: Self = Self {
        lists: 0,
        leaf: Some(Leaf::Text),
    };
    pub fn constant(ty: ConstantType) -> Self {
        Self {
            lists: ty.lists,
            leaf: Some(match ty.scalar {
                Scalar::Integer => Leaf::Integer,
                Scalar::Boolean => Leaf::Boolean,
                Scalar::Text => Leaf::Text,
            }),
        }
    }
    pub fn list(self) -> Self {
        Self {
            lists: self.lists + 1,
            leaf: self.leaf,
        }
    }
    /// `list[?]` can refine to `list[list[Integer]]`, without recursive shape walks.
    fn refine(self, other: Self) -> Option<Self> {
        if self.leaf.is_none() && self.lists <= other.lists {
            return Some(other);
        }
        if other.leaf.is_none() && other.lists <= self.lists {
            return Some(self);
        }
        (self == other).then_some(self)
    }
}

#[derive(Clone, Debug)]
pub struct Description {
    pub ty: ValidType,
    pub dependent: Dependence,
    pub pending: bool,
    pub type_proof: Option<u32>,
    pub validity_proof: Option<u32>,
}

impl Description {
    pub fn closed(ty: ValidType) -> Self {
        Self {
            ty,
            dependent: Dependence::new(),
            pending: false,
            type_proof: None,
            validity_proof: None,
        }
    }
}

pub trait ValidityHost<'a> {
    fn describe(&mut self, node: &'a Value) -> Result<Description, EvalError>;
    fn described(&mut self, _node: &'a Value, _description: &Description) {}
    /// A host opting into proof identities supplies their constant-time DAG join.
    fn join_proof(&mut self, _left: Option<u32>, _right: Option<u32>) -> Option<u32> {
        None
    }
}

#[derive(Clone)]
pub struct Validity<'a> {
    parser: &'a Parser,
    kinds: Arc<Kinds>,
}
type Cache = HashMap<usize, Result<Description, EvalError>, BuildHasherDefault<DefaultHasher>>;

impl<'a> Validity<'a> {
    pub fn new(parser: &'a Parser) -> Self {
        Self {
            parser,
            kinds: Arc::new(Kinds::new(parser)),
        }
    }
    pub fn probe(
        &self,
        node: &'a Value,
        host: &mut impl ValidityHost<'a>,
    ) -> Result<Description, EvalError> {
        self.probe_measured(node, host).0
    }
    pub fn probe_measured(
        &self,
        node: &'a Value,
        host: &mut impl ValidityHost<'a>,
    ) -> (Result<Description, EvalError>, u64) {
        let mut cache = Cache::default();
        let mut count = 0;
        let result = self.visit(node, host, &mut cache, &mut count);
        (result, count)
    }
    fn visit(
        &self,
        node: &'a Value,
        host: &mut impl ValidityHost<'a>,
        cache: &mut Cache,
        count: &mut u64,
    ) -> Result<Description, EvalError> {
        let key = node as *const Value as usize;
        if let Some(result) = cache.get(&key) {
            return result.clone();
        }
        *count += 1;
        let result = self.compute(node, host, cache, count).map_err(|mut error| {
            if error.origin.is_none() {
                error.origin = cst::origin(node);
            }
            error
        });
        if let Ok(description) = &result {
            host.described(node, description);
        }
        cache.insert(key, result.clone());
        result
    }
    fn compute(
        &self,
        node: &'a Value,
        host: &mut impl ValidityHost<'a>,
        cache: &mut Cache,
        count: &mut u64,
    ) -> Result<Description, EvalError> {
        let k = &self.kinds;
        let kind = cst::kind(node);
        let chain = cst::boolean_chain(k, node)?;
        if let Some(chain) = &chain
            && chain.operators.is_empty()
        {
            return self.visit(chain.operands[0], host, cache, count);
        }
        if kind == k.argument {
            let scalar = cst::scalar(k, node)?;
            if !std::ptr::eq(scalar, node) {
                return self.visit(scalar, host, cache, count);
            }
        }
        if cst::reference_spine(k, node)?.is_some() || k.is_reference(kind) {
            return host.describe(node);
        }
        if kind == k.true_ || kind == k.false_ {
            return Ok(Description::closed(ValidType::BOOLEAN));
        }
        if kind == k.string {
            return Ok(Description::closed(ValidType::TEXT));
        }
        if kind == k.number {
            if !cst::first_text(node)
                .bytes()
                .all(|byte| byte.is_ascii_digit())
            {
                return Err(unsupported("unsupported numeric validity type"));
            }
            return Ok(Description::closed(ValidType::INTEGER));
        }
        let unary = kind == k.not_expr || kind == k.negate;
        let logical = chain.is_some() || k.flat_boolean(kind).is_some();
        let concatenate = kind == k.concatenation;
        let arithmetic = kind == k.sum || kind == k.product;
        let comparison = kind == k.comparison;
        let grouped = kind == k.grouped || kind == k.argument;
        let list = kind == k.list_literal;
        if !(unary || logical || arithmetic || concatenate || comparison || grouped || list) {
            return Err(unsupported(format!(
                "unsupported validity expression {}",
                self.parser.symbol(kind)
            )));
        }
        let operators: Vec<_> = cst::tokens(node).map(|token| token.text.as_str()).collect();
        if comparison
            && operators
                .iter()
                .any(|op| !matches!(*op, "==" | "!=" | "<" | "<=" | ">" | ">="))
        {
            return Err(unsupported("unsupported validity comparison"));
        }
        if concatenate && operators.iter().any(|op| *op != "++") {
            return Err(unsupported("unsupported validity concatenation"));
        }
        if arithmetic
            && operators
                .iter()
                .any(|op| !matches!(*op, "+" | "-" | "*" | "/" | "%"))
        {
            return Err(unsupported("unsupported validity operator"));
        }
        let parts: Vec<_> = if let Some(chain) = chain {
            chain.operands
        } else {
            cst::nodes(node).collect()
        };
        let mut types = Vec::with_capacity(parts.len());
        let mut errors = Vec::new();
        for child in parts {
            match self.visit(child, host, cache, count) {
                Ok(ty) => {
                    types.push(ty);
                }
                Err(error) => {
                    types.push(Description {
                        ty: ValidType::UNKNOWN,
                        dependent: error.dependent.clone().unwrap_or_default(),
                        pending: true,
                        type_proof: error.proof,
                        validity_proof: error.proof,
                    });
                    errors.push(error);
                }
            }
        }
        let mut dependent = Dependence::new();
        let pending = types.iter().any(|ty| ty.pending);
        let mut type_proof = None;
        let mut validity_proof = None;
        for ty in &types {
            dependent.extend(&ty.dependent);
            type_proof = host.join_proof(type_proof, ty.type_proof);
            validity_proof = host.join_proof(validity_proof, ty.validity_proof);
            validity_proof = host.join_proof(validity_proof, ty.type_proof);
        }
        let mut result = Description {
            ty: ValidType::UNKNOWN,
            dependent,
            pending,
            type_proof,
            validity_proof,
        };
        if grouped && types.len() == 1 {
            result = types[0].clone();
        } else if unary && types.len() == 1 {
            result.ty = if kind == k.not_expr {
                ValidType::BOOLEAN
            } else {
                ValidType::INTEGER
            };
            require(
                &types[0],
                &[result.ty],
                "invalid unary operand type",
                &mut errors,
            );
        } else if logical && !types.is_empty() {
            result.ty = ValidType::BOOLEAN;
            for ty in &types {
                require(
                    ty,
                    &[ValidType::BOOLEAN],
                    "logical operand requires Boolean",
                    &mut errors,
                );
            }
        } else if (arithmetic || concatenate || comparison)
            && !types.is_empty()
            && operators.len() + 1 == types.len()
        {
            let mut left = types[0].clone();
            for (&op, right) in operators.iter().zip(&types[1..]) {
                let accepted = if concatenate || op == "+" {
                    addition_types(op)
                } else if comparison {
                    &[ValidType::INTEGER, ValidType::TEXT][..]
                } else {
                    &[ValidType::INTEGER][..]
                };
                require(
                    &left,
                    accepted,
                    &format!("invalid operand type for {op}"),
                    &mut errors,
                );
                require(
                    right,
                    accepted,
                    &format!("invalid operand type for {op}"),
                    &mut errors,
                );
                if left.ty != ValidType::UNKNOWN
                    && right.ty != ValidType::UNKNOWN
                    && left.ty != right.ty
                {
                    let mut evidence = left.dependent.clone();
                    evidence.extend(&right.dependent);
                    errors.push(
                        EvalError::new(
                            ErrorCode::OperandType,
                            format!("matching operand types required for {op}"),
                        )
                        .with_dependent(evidence)
                        .with_proof(host.join_proof(left.type_proof, right.type_proof)),
                    );
                }
                if comparison {
                    left = right.clone();
                } else {
                    if left.ty == ValidType::UNKNOWN {
                        left.ty = right.ty;
                    }
                    left.dependent.extend(&right.dependent);
                    left.type_proof = host.join_proof(left.type_proof, right.type_proof);
                    left.pending |= right.pending;
                }
            }
            if comparison {
                result.ty = ValidType::BOOLEAN;
            } else {
                result = left;
            }
        } else if list {
            let independent = merge(
                types.iter().filter(|ty| ty.dependent.is_empty()),
                &mut errors,
                host,
            );
            let combined = merge(types.iter(), &mut errors, host);
            result.ty = combined.ty.list();
            result.type_proof = combined.type_proof;
            if types.iter().any(|ty| ty.dependent.is_empty()) && independent.ty == combined.ty {
                result.dependent = Dependence::new();
                result.type_proof = independent.type_proof;
            }
        } else {
            errors.push(unsupported("malformed validity expression"));
        }
        // These constructors have a fixed result type whenever they are valid.
        // Operand validity remains in `errors`; it cannot make that type vary.
        if concatenate {
            result.ty = ValidType::TEXT;
            result.dependent = Dependence::new();
            result.type_proof = None;
        } else if unary || logical || comparison {
            result.dependent = Dependence::new();
            result.type_proof = None;
        } else if arithmetic && operators.iter().any(|&operator| operator != "+") {
            result.ty = ValidType::INTEGER;
            result.dependent = Dependence::new();
            result.type_proof = None;
        }
        result.validity_proof = validity_proof;
        let hard = errors.iter().position(|error| {
            error.code == ErrorCode::Unsupported
                || (error.code != ErrorCode::Dependent
                    && error.dependent.as_ref().is_none_or(Dependence::is_empty))
        });
        if let Some(index) = hard {
            return Err(errors.swap_remove(index));
        }
        if !errors.is_empty() {
            return Err(errors.remove(0));
        }
        Ok(result)
    }
}

fn unsupported(message: impl Into<String>) -> EvalError {
    EvalError::new(ErrorCode::Unsupported, message)
}
fn require(ty: &Description, accepted: &[ValidType], message: &str, errors: &mut Vec<EvalError>) {
    if !accepted.contains(&ty.ty) && !(ty.pending && ty.ty == ValidType::UNKNOWN) {
        errors.push(
            EvalError::new(ErrorCode::OperandType, message)
                .with_dependent(ty.dependent.clone())
                .with_proof(ty.type_proof),
        );
    }
}
fn merge<'d, 'a>(
    types: impl Iterator<Item = &'d Description>,
    errors: &mut Vec<EvalError>,
    host: &mut impl ValidityHost<'a>,
) -> Description {
    let mut result = Description::closed(ValidType::UNKNOWN);
    for ty in types {
        if let Some(refined) = result.ty.refine(ty.ty) {
            result.ty = refined;
        } else {
            let mut evidence = result.dependent.clone();
            evidence.extend(&ty.dependent);
            errors.push(
                EvalError::new(
                    ErrorCode::OperandType,
                    "list elements require matching types",
                )
                .with_dependent(evidence)
                .with_proof(host.join_proof(result.type_proof, ty.type_proof)),
            );
        }
        result.dependent.extend(&ty.dependent);
        result.type_proof = host.join_proof(result.type_proof, ty.type_proof);
        result.pending |= ty.pending;
    }
    result
}
