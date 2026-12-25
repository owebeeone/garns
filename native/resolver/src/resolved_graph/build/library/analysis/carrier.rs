//! Outward use of scalar intents. No conversion into an intent or across siblings.
use super::*;

pub(super) struct Carrier {
    pub(super) scalar: SymbolId,
    term: TermId,
    layers: Vec<SymbolId>,
    constrained: bool,
}

impl<'a> Library<'a> {
    pub(in crate::resolved_graph::build::library) fn typed_constant(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
    ) {
        let symbol = self.session.core.symbol(id);
        let Some(site) = after_token(at, "=") else {
            return self.fail(id, at, "E_TYPE", "constant needs an initializer");
        };
        let Some(reference) = symbol.declaration().and_then(|d| d.declared_type) else {
            return self.fail(id, at, "E_TYPE", "missing constant type");
        };
        let Some(ty) = self.checked_term(id, reference, symbol.scope, env) else {
            return;
        };
        let Some(value) = self.signed_integer(site) else {
            return self.fail(id, site, "E_TYPE", "expected an integer constant");
        };
        let integer = self.session.core.intrinsic("Integer");
        let valid = self.transparent_row(ty, env).is_some_and(|(t, _)| {
            Some(t) == integer
                || self.session.core.symbol(t).kind() == Kind::Intent
                    && matches!(
                        self.integer_default_constraint(id, site, env, ty),
                        Ok(Some(_))
                    )
        });
        if !valid {
            return self.fail(
                id,
                site,
                "E_ARGUMENT_CONSTRAINT",
                "integer constant must provably satisfy its declared integer type",
            );
        }
        if self.selected {
            self.retained.constants.insert((id, env), (ty, value));
        }
    }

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
                .intent_carrier(id, actual.0, actual.1, false)
                .is_some_and(|base| base.scalar == target)
    }

    fn intent_carrier(
        &mut self,
        id: SymbolId,
        mut term: TermId,
        mut frame: EnvironmentId,
        stored: bool,
    ) -> Option<Carrier> {
        let mut seen = HashSet::new();
        let mut layers = Vec::new();
        let mut constrained = false;
        loop {
            term = self.session.store.unalias(term);
            if let Term::Declared {
                reference,
                target,
                transparent,
            } = *self.session.store.term(term)
            {
                if !transparent {
                    if !stored {
                        return None;
                    }
                    // Inspect both the wrapper and the wrapped intent for
                    // violations. A wrapper never grants new admission.
                    constrained = true;
                    layers.push(self.row(reference, frame)?.0);
                }
                term = target;
                continue;
            }
            if stored && let Some(payload) = self.optional_payload(term) {
                term = payload;
                continue;
            }
            let (owner, bound) = self.row(term, frame)?;
            if self.intrinsic_scalar(owner) && !seen.is_empty() {
                return Some(Carrier {
                    scalar: owner,
                    term,
                    layers,
                    constrained,
                });
            }
            let decl = self.session.core.symbol(owner);
            if decl.kind() != Kind::Intent || !seen.insert((owner, bound)) {
                return None;
            }
            layers.push(owner);
            let base = decl.declaration()?.declared_type?;
            frame = bound;
            term = self.checked_term(id, base, decl.members().unwrap_or(decl.scope), frame)?;
            if self.session.store.contains_dependent(term) {
                return None;
            }
        }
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
    // A disproved arm is local until the caller exhausts the union.
    pub(in crate::resolved_graph::build::library) fn integer_default_constraint(
        &mut self,
        id: SymbolId,
        site: &'a Value,
        env: EnvironmentId,
        ty: TermId,
    ) -> Result<Option<TermId>, ()> {
        let Some(actual) = self.signed_integer(site) else {
            return Ok(None);
        };
        let Some(chain) = self.intent_carrier(id, ty, env, true) else {
            return Ok(None);
        };
        if Some(chain.scalar) != self.session.core.intrinsic("Integer") {
            return Ok(None);
        }
        let mut proven = !chain.constrained;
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
                    Some(false) => return Err(()),
                    None => proven = false,
                }
            }
        }
        Ok(proven.then_some(chain.term))
    }
}
