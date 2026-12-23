//! Local list operands shadow declarations. Validate each index without
//! computing runtime expressions or interpreting them as generic applications.
use super::*;

impl<'a> Library<'a> {
    pub(super) fn literal_element(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
        locals: &BTreeMap<&str, Operand>,
        facts: &mut Expression<'a>,
    ) -> Result<Operand, (&'a Value, &'static str)> {
        let mut items = nodes(at);
        let first = self.runtime_type(
            id,
            env,
            items.next().ok_or((at, "E_INDEX_EMPTY"))?,
            locals,
            facts,
        )?;
        for item in items {
            let ty = self.runtime_type(id, env, item, locals, facts)?;
            if !self.compatible(first, ty) {
                return Err((item, "E_TYPE"));
            }
        }
        Ok(first)
    }
    pub(super) fn index_element(&self, receiver: Operand, env: EnvironmentId) -> Option<Operand> {
        let Operand::Applied(_, term) = receiver else {
            return None;
        };
        let (family, args) = self.builtin_application(term)?;
        if Some(family) != self.session.core.intrinsic("list") {
            return None;
        }
        self.runtime_operand(self.session.store.element(args, 0)?, env)
    }
    pub(super) fn index_steps(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        parts: impl Iterator<Item = &'a Value>,
        mut item: Operand,
        locals: &BTreeMap<&str, Operand>,
        facts: &mut Expression<'a>,
    ) -> Result<Operand, (&'a Value, &'static str)> {
        let g = self.session.core.grammar();
        for (i, part) in parts.enumerate() {
            let args = g
                .first(part, "bracket_arguments")
                .ok_or((part, "E_NATIVE_REPORT_UNSUPPORTED"))?;
            if i > 0 {
                item = self
                    .index_element(item, env)
                    .ok_or((part, "E_INDEX_TYPE"))?;
            }
            let mut values = nodes(args);
            let index = values.next().ok_or((part, "E_ARITY"))?;
            if values.next().is_some() {
                return Err((part, "E_ARITY"));
            }
            let ty = self.runtime_type(id, env, index, locals, facts)?;
            if ty.symbol() != self.session.core.intrinsic("Integer") {
                return Err((index, "E_INDEX_TYPE"));
            }
        }
        Ok(item)
    }
}
