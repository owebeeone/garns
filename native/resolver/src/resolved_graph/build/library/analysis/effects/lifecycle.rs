//! The queue and workflow control blocks own their local names. Validate
//! every branch even when the runtime condition is not known.
use super::*;

impl<'a> Library<'a> {
    pub(in crate::resolved_graph::build::library::analysis) fn workflow(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
    ) -> Check<()> {
        let g = self.session.core.grammar();
        let scope = self.session.core.symbol(id).scope;
        let params = self.parameters(id, env);
        let [key, digest, step, complete]: [&Value; 4] = g
            .named(at, "workflow_member")
            .collect::<Vec<_>>()
            .try_into()
            .map_err(|_| UNSUPPORTED)?;
        if nodes(at).count() != 6 {
            return Err(UNSUPPORTED);
        }
        let parts = words(key);
        let ["unique_active", "(", field, ")"] = parts.as_slice() else {
            return Err(UNSUPPORTED);
        };
        argument(&params, field)?;
        let parts = words(digest);
        let ["request_digest", "exact", "(", payload, ")"] = parts.as_slice() else {
            return Err(UNSUPPORTED);
        };
        argument(&params, payload)?;
        let local = g
            .first(step, "name")
            .and_then(first_text)
            .ok_or(UNSUPPORTED)?;
        if first_text(step) != Some("step") || nodes(step).count() != 3 {
            return Err(UNSUPPORTED);
        }
        if argument(&params, local).is_ok() {
            return Err("E_DUPLICATE");
        }
        let result = self
            .checked_term(id, after_token(step, ":").ok_or(UNSUPPORTED)?, scope, env)
            .ok_or("E_TYPE")?;
        let call = g.first(step, "expr_call").ok_or(UNSUPPORTED)?;
        let args = words(call);
        let [name, "(", "input", ".", param, ")"] = args.as_slice() else {
            return Err(UNSUPPORTED);
        };
        let source = argument(&params, param)?;
        let host = self.session.core.lookup(name, scope).ok_or("E_NAME")?;
        let s = self.session.core.symbol(host);
        if s.kind() != Kind::Host
            || !s
                .origin
                .node()
                .is_some_and(|site| crate::cst::has_token(site, "pure"))
        {
            return Err("E_TYPE");
        }
        let ty = s
            .declaration()
            .and_then(|d| d.declared_type)
            .ok_or("E_TYPE")?;
        let out = self.checked_term(id, ty, s.scope, env).ok_or("E_TYPE")?;
        if self.selected {
            self.query_calls.push((host, env, call, call));
        }
        let inputs = self.parameters(host, env);
        if inputs.len() != 1
            || !self.session.store.equivalent(source, inputs[0].1)
            || !self.session.store.equivalent(result, out)
        {
            return Err("E_TYPE");
        }
        let block = g.first(complete, "workflow_complete").ok_or(UNSUPPORTED)?;
        let [binding, publish, release]: [&Value; 3] = nodes(block)
            .collect::<Vec<_>>()
            .try_into()
            .map_err(|_| UNSUPPORTED)?;
        let row = g
            .first(binding, "name")
            .and_then(first_text)
            .ok_or(UNSUPPORTED)?;
        if row == local || argument(&params, row).is_ok() {
            return Err("E_DUPLICATE");
        }
        let new = g.first(binding, "new_effect").ok_or(UNSUPPORTED)?;
        if nodes(new).count() != 2 {
            return Err(UNSUPPORTED);
        }
        let target = self.effect_row(id, env, g.first(new, "type_ref").ok_or(UNSUPPORTED)?)?;
        self.mapped_row(
            id,
            target,
            g.first(new, "object_literal").ok_or(UNSUPPORTED)?,
            &[local, ".", "result"],
            result,
        )?;
        if words(publish) != ["publish", row, "and", "workflow_receipt", "atomically"]
            || words(release) != ["release", "active", "key"]
        {
            return Err(UNSUPPORTED);
        }
        Ok(())
    }
    pub(in crate::resolved_graph::build::library::analysis) fn coordination(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
    ) -> Check<()> {
        let g = self.session.core.grammar();
        let row = self.effect_row(id, env, g.first(at, "path").ok_or(UNSUPPORTED)?)?;
        if nodes(at).count() != 5 || g.named(at, "coordination_property").count() != 2 {
            return Err(UNSUPPORTED);
        }
        let mut seen = HashSet::new();
        for prop in g.named(at, "coordination_property") {
            if !seen.insert(first_text(prop)) {
                return Err("E_DUPLICATE");
            }
            match words(prop).as_slice() {
                ["request_identity", "(", name, ")"] => {
                    self.field_term(id, row, name).ok_or("E_MEMBER")?;
                }
                [
                    "active_unique",
                    "(",
                    name,
                    ")",
                    "when",
                    "present",
                    "(",
                    field,
                    ")",
                ] => {
                    self.field_term(id, row, name).ok_or("E_MEMBER")?;
                    self.field_term(id, row, field).ok_or("E_MEMBER")?;
                }
                _ => return Err(UNSUPPORTED),
            }
        }
        let transition = g.first(at, "queue_transition").ok_or(UNSUPPORTED)?;
        let branch = g
            .first(transition, "queue_instruction")
            .ok_or(UNSUPPORTED)?;
        if first_text(transition) != Some("reclaim")
            || nodes(transition).count() != 2
            || nodes(branch).count() != 3
            || !crate::cst::child_tokens(branch)
                .map(|t| t.text.as_str())
                .eq(["if", "{", "}", "else", "{", "}"])
            || words(nodes(branch).next().ok_or(UNSUPPORTED)?) != ["attempts_remaining"]
        {
            return Err(UNSUPPORTED);
        }
        let status = self.field_term(id, row, "status").ok_or("E_MEMBER")?;
        let (states, _) = self.row(status, row.1).ok_or("E_TYPE")?;
        if self.session.core.symbol(states).kind() != Kind::Enum {
            return Err("E_TYPE");
        }
        for arm in nodes(branch).skip(1) {
            let updates = g.first(arm, "queue_assignment_list").ok_or(UNSUPPORTED)?;
            if first_text(arm) != Some("set") || nodes(arm).count() != 1 {
                return Err(UNSUPPORTED);
            }
            let mut names = HashSet::new();
            for (i, update) in nodes(updates).enumerate() {
                let parts = words(update);
                if i == 0 {
                    let [variant] = parts.as_slice() else {
                        return Err(UNSUPPORTED);
                    };
                    let core = &self.session.core;
                    let state = core
                        .symbol(states)
                        .members()
                        .and_then(|m| core.names(m).get(variant))
                        .ok_or("E_MEMBER")?;
                    if core.symbol(state).kind() != Kind::EnumVariant {
                        return Err("E_MEMBER");
                    }
                    names.insert("status");
                    continue;
                }
                let (field, kind) = match parts.as_slice() {
                    [field, "=", "attempts_exhausted"] => (*field, "Text"),
                    [field, "=", "transaction_time", "(", ")"] => (*field, "Integer"),
                    _ => return Err(UNSUPPORTED),
                };
                if !names.insert(field) {
                    return Err("E_DUPLICATE");
                }
                let t = self.field_term(id, row, field).ok_or("E_MEMBER")?;
                if self.row(t, row.1).map(|r| r.0) != self.session.core.intrinsic(kind) {
                    return Err("E_TYPE");
                }
            }
        }
        Ok(())
    }
}
