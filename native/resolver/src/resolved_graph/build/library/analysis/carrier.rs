//! Outward use of scalar intents. No conversion into an intent or across siblings.
use super::*;

pub(super) struct Carrier {
    pub(super) scalar: SymbolId,
    term: TermId,
    layers: Vec<SymbolId>,
}

impl<'a> Library<'a> {
    pub(super) fn intrinsic_scalar(&self, symbol: SymbolId) -> bool {
        ["Integer", "ExactNumber", "Float64", "Boolean", "Text"]
            .iter()
            .any(|name| self.session.core.intrinsic(name) == Some(symbol))
    }

    // row() also follows constrained declarations for member lookup. Such
    // declarations cannot authorize scalar projection or default admission.
    pub(super) fn transparent_row(
        &self,
        mut term: TermId,
        env: EnvironmentId,
    ) -> Option<rows::Row> {
        loop {
            term = self.session.store.unalias(term);
            match *self.session.store.term(term) {
                Term::Declared {
                    transparent: true,
                    target,
                    ..
                } => term = target,
                Term::Declared { .. } => return None,
                _ => return self.row(term, env),
            }
        }
    }

    pub(super) fn outward_scalar(
        &mut self,
        id: SymbolId,
        actual: (TermId, EnvironmentId),
        expected: (TermId, EnvironmentId),
    ) -> bool {
        let Some((target, _)) = self.transparent_row(expected.0, expected.1) else {
            return false;
        };
        self.intrinsic_scalar(target)
            && self
                .transparent_row(actual.0, actual.1)
                .and_then(|source| self.intent_carrier(id, source))
                .is_some_and(|c| c.scalar == target)
    }

    pub(super) fn intent_carrier(
        &mut self,
        id: SymbolId,
        (mut owner, mut frame): rows::Row,
    ) -> Option<Carrier> {
        let mut seen = HashSet::new();
        let mut layers = Vec::new();
        while seen.insert(owner) {
            let decl = self.session.core.symbol(owner);
            if decl.kind() != Kind::Intent {
                return None;
            }
            layers.push(owner);
            let base = decl.declaration()?.declared_type?;
            let term = self.checked_term(id, base, decl.members().unwrap_or(decl.scope), frame)?;
            if self.session.store.contains_dependent(term) {
                return None;
            }
            (owner, frame) = self.transparent_row(term, frame)?;
            if self.intrinsic_scalar(owner) {
                return Some(Carrier {
                    scalar: owner,
                    term,
                    layers,
                });
            }
        }
        None
    }

    pub(super) fn signed_integer(&self, site: &'a Value) -> Option<Constant> {
        let g = self.session.core.grammar();
        let mut atom = self.default_atom(site);
        let negative = g.is(atom, "negate");
        if negative {
            atom = self.default_atom(nodes(atom).next()?);
        }
        if !g.is(atom, "number") {
            return None;
        }
        let digits = first_text(atom)?;
        if !digits.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
        let mut value = Constant::Integer(digits.parse().ok()?);
        if negative && let Constant::Integer(n) = &mut value {
            *n = -&*n;
        }
        Some(value)
    }

    fn integer_requirement(&self, expression: &'a Value, actual: &Constant) -> Option<bool> {
        let expr = self.default_atom(expression);
        let g = self.session.core.grammar();
        let mut work = vec![expr];
        let mut satisfied = true;
        while let Some(node) = work.pop() {
            let part = self.default_atom(node);
            if g.is(part, "boolean_sequence") {
                for (i, item) in nodes(part).enumerate() {
                    if i % 2 == 0 {
                        work.push(item);
                    } else if !g.is(item, "boolean_operator") || first_text(item) != Some("and") {
                        return None;
                    }
                }
                continue;
            }
            if !g.is(part, "comparison") || nodes(part).count() != 2 {
                return None;
            }
            let mut sides = nodes(part);
            let a = self.default_atom(sides.next()?);
            let b = self.default_atom(sides.next()?);
            let input = |x| descendant_tokens(x).map(|t| t.text.as_str()).eq(["$"]);
            let (other, reversed) = if input(a) {
                (self.signed_integer(b)?, false)
            } else if input(b) {
                (self.signed_integer(a)?, true)
            } else {
                return None;
            };
            let (Constant::Integer(left), Constant::Integer(right)) = (actual, &other) else {
                return None;
            };
            let (left, right) = if reversed {
                (right, left)
            } else {
                (left, right)
            };
            let result = match crate::cst::child_tokens(part).next()?.text.as_str() {
                "==" => left == right,
                "!=" => left != right,
                "<" => left < right,
                "<=" => left <= right,
                ">" => left > right,
                ">=" => left >= right,
                _ => return None,
            };
            satisfied &= result;
        }
        Some(satisfied)
    }

    // Only the stored default entry point can admit a newly proven literal.
    // Never retry a union arm or turn an unknown predicate into success.
    pub(in crate::resolved_graph::build::library) fn integer_default_constraint(
        &mut self,
        id: SymbolId,
        site: &'a Value,
        env: EnvironmentId,
        mut ty: TermId,
    ) -> Result<Option<TermId>, ()> {
        let Some(actual) = self.signed_integer(site) else {
            return Ok(None);
        };
        while let Some(inner) = self.optional_payload(ty) {
            ty = inner;
        }
        let Some(start) = self.transparent_row(ty, env) else {
            return Ok(None);
        };
        let Some(chain) = self.intent_carrier(id, start) else {
            return Ok(None);
        };
        if Some(chain.scalar) != self.session.core.intrinsic("Integer") {
            return Ok(None);
        }
        let mut proven = true;
        for owner in chain.layers {
            let Some(node) = self.session.core.symbol(owner).origin.node() else {
                return Ok(None);
            };
            if crate::cst::has_token(node, "subset") {
                proven = false;
            }
            if let Some(req) = after_token(node, "requires") {
                match self.integer_requirement(req, &actual) {
                    Some(true) => {}
                    Some(false) => {
                        self.fail(
                            id,
                            site,
                            "E_CONSTRAINT",
                            "integer default violates intent requirement",
                        );
                        return Err(());
                    }
                    None => proven = false,
                }
            }
        }
        Ok(proven.then_some(chain.term))
    }
}
