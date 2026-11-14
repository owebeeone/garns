//! Authored requirement-clause metadata. Condition execution is owned by the
//! source scheduler and shared retained Boolean/value services.
use super::resolve::Answer;
use super::*;
use crate::cst::nodes;
use crate::declarations::model::SymbolId;
use garns_syntax::Value;

impl<'a> Session<'a> {
    pub(super) fn guard_expression(
        &mut self,
        symbol: SymbolId,
        family: bool,
    ) -> Answer<Option<&'a Value>> {
        if let Some(&expression) = self.guard_syntax.get(&(symbol, family)) {
            return Ok(expression);
        }
        let view = self.core.symbol(symbol);
        let Some(syntax) = view.origin.node() else {
            return Ok(None);
        };
        let g = self.core.grammar();
        let role = if family {
            "template_requires_all_clause"
        } else {
            "template_requires_clause"
        };
        let mut guards = nodes(syntax).filter(|node| g.is(node, role));
        let first = guards.next();
        if let Some(extra) = guards.next() {
            return self.fail(
                "E_TEMPLATE_REQUIREMENT",
                "duplicate template requirement clause",
                extra,
                view.scope,
            );
        }
        let expression = first.and_then(|guard| nodes(guard).next());
        self.guard_syntax.insert((symbol, family), expression);
        Ok(expression)
    }
}
