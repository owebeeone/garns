//! Ordered, nominal binary dispatch before erasing integer carriers.
use super::*;

impl<'a> Library<'a> {
    pub(super) fn operator_type_name(&self, value: Operand) -> String {
        let Some(s) = value.symbol() else {
            return "unresolved operand".into();
        };
        let symbol = self.session.core.symbol(s);
        if let ScopeRole::Owned(owner) = self.session.core.scope(symbol.scope).role {
            return format!("{}.{}", self.session.core.symbol(owner).name, symbol.name);
        }
        symbol.name.clone()
    }

    fn intent_owner(&self, value: Operand) -> Option<(SymbolId, EnvironmentId)> {
        let symbol = value.symbol()?;
        if self.session.core.symbol(symbol).kind() != Kind::Intent {
            return None;
        }
        match value {
            Operand::Known(_) => Some((symbol, self.session.store.empty_environment())),
            Operand::Applied(_, t) => self.row(t, self.session.store.empty_environment()),
            _ => None,
        }
    }

    pub(super) fn operator_chain(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
        types: &[Operand],
        facts: &mut Expression<'a>,
    ) -> Result<Operand, (&'a Value, &'static str)> {
        let mut acc = types[0];
        let mut steps = Vec::new();
        for (op, &rhs) in crate::cst::child_tokens(at).zip(&types[1..]) {
            if acc == Operand::Pending || rhs == Operand::Pending {
                return Ok(Operand::Pending);
            }
            let mismatch = |this: &Self, reason: &str| {
                format!(
                    "{reason} for operator {}({}, {})",
                    op.text,
                    this.operator_type_name(acc),
                    this.operator_type_name(rhs)
                )
            };
            let (Some((left, frame)), Some((right, other))) =
                (self.intent_owner(acc), self.intent_owner(rhs))
            else {
                facts.operator_error = Some(mismatch(self, "no exact signature"));
                return Err((at, "E_TYPE"));
            };
            if frame != other {
                facts.operator_error = Some(mismatch(self, "different owner instances"));
                return Err((at, "E_TYPE"));
            }
            let token = op.text.as_str();
            let implicit = facts.operation_condition
                && left == right
                && token == "+"
                && self.carrier(id, acc, env).symbol() == self.session.core.intrinsic("Integer");
            let result = if implicit {
                left
            } else {
                let Some(&(_, _, _, result)) = self
                    .session
                    .core
                    .operators
                    .iter()
                    .find(|&&(a, sign, b, _)| (a, sign, b) == (left, token, right))
                else {
                    facts.operator_error = Some(mismatch(self, "no declared signature"));
                    return Err((at, "E_TYPE"));
                };
                result
            };
            steps.push((frame, left, token.to_owned(), right, result, !implicit));
            acc = if result == left {
                acc
            } else if result == right {
                rhs
            } else if matches!(acc, Operand::Known(_)) {
                Operand::Known(result)
            } else {
                let term = self.session.store.intern(Term::Bound {
                    symbol: result,
                    environment: frame,
                    category: Category::Intent,
                });
                Operand::Applied(result, term)
            };
        }
        if steps.len() + 1 != types.len() {
            return Err((at, "E_TYPE"));
        }
        if self.selected && steps.iter().any(|step| step.5) {
            self.retained
                .arithmetic
                .insert((id, env, std::ptr::from_ref(at) as usize), steps);
        }
        Ok(acc)
    }
}
