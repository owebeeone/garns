//! Whole-library effect checking. Bindings are lexical. In particular,
//! neither workflow steps nor mapped items enter the module name table.
use super::contracts::words;
use super::*;
use crate::declarations::kinds::Modifier;
mod lifecycle;
type Check<T> = Result<T, &'static str>;
type Parameters = [(String, TermId)];
const UNSUPPORTED: &str = "E_NATIVE_REPORT_UNSUPPORTED";

fn argument(params: &Parameters, name: &str) -> Check<TermId> {
    params
        .iter()
        .find_map(|(n, t)| (n == name).then_some(*t))
        .ok_or("E_NAME")
}
fn input(params: &Parameters, expr: &Value) -> Check<TermId> {
    match words(expr).as_slice() {
        ["input", ".", name] => argument(params, name),
        _ => Err("E_TYPE"),
    }
}

impl<'a> Library<'a> {
    fn effect_row(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        path: &'a Value,
    ) -> Check<rows::Row> {
        let scope = self.session.core.symbol(id).scope;
        let t = self.checked_term(id, path, scope, env).ok_or("E_NAME")?;
        let target = self.row(t, env).ok_or("E_TYPE")?;
        let owner = self.session.core.symbol(target.0);
        if owner.kind() != Kind::Target
            || owner.is_keyless_resource()
            || owner
                .declaration()
                .is_some_and(|d| d.modifiers.contains(Modifier::Extern))
        {
            return Err("E_TYPE");
        }
        if self.selected && self.session.core.symbol(id).kind() != Kind::Coordination {
            let site = self.default_atom(path);
            let site = self
                .session
                .core
                .grammar()
                .first(site, "path")
                .unwrap_or(site);
            self.observations
                .push(("selection".to_owned(), t, references::access_position(site)));
            self.retained
                .references
                .insert((id, env, std::ptr::from_ref(site) as usize), target);
        }
        self.resource_record(target).ok_or("E_TYPE")
    }
    fn bindings(&self, object: &'a Value) -> Check<BTreeMap<&'a str, &'a Value>> {
        let g = self.session.core.grammar();
        let mut result = BTreeMap::new();
        if !g.is(object, "object_literal") {
            return Err(UNSUPPORTED);
        }
        for binding in nodes(object) {
            let head = g.first(binding, "binding_head").ok_or(UNSUPPORTED)?;
            let expr = g.first(binding, "boolean_sequence").ok_or(UNSUPPORTED)?;
            let parts = words(head);
            let [name, "="] = parts.as_slice() else {
                return Err(UNSUPPORTED);
            };
            if nodes(binding).count() != 2 || result.insert(*name, expr).is_some() {
                return Err("E_DUPLICATE");
            }
        }
        Ok(result)
    }

    // Only full mappings of plain required fields are checked here.
    fn mapped_row(
        &mut self,
        id: SymbolId,
        row: rows::Row,
        object: &'a Value,
        local: &[&str],
        term: TermId,
    ) -> Check<()> {
        let bindings = self.bindings(object)?;
        let core = &self.session.core;
        let scope = core.symbol(row.0).members().ok_or("E_TYPE")?;
        for (name, field) in core.names(scope).iter() {
            let s = core.symbol(field);
            if s.kind() != Kind::Field
                || !s.origin.node().is_some_and(|n| {
                    core.grammar().is(n, "field_decl")
                        && nodes(n).count() == 2
                        && crate::cst::child_tokens(n)
                            .map(|t| t.text.as_str())
                            .eq([":"])
                })
            {
                return Err(UNSUPPORTED);
            }
            if !bindings.contains_key(name) {
                return Err("E_MEMBER");
            }
        }
        for (name, expr) in bindings {
            let expected = self.field_term(id, row, name).ok_or("E_MEMBER")?;
            if words(expr) != local {
                return Err("E_NAME");
            }
            if !self.session.store.equivalent(term, expected) {
                return Err("E_TYPE");
            }
        }
        Ok(())
    }

    fn release_objects(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        effect: &'a Value,
        params: &Parameters,
    ) -> Check<()> {
        let g = self.session.core.grammar();
        if first_text(effect) != Some("release_objects") || nodes(effect).count() != 1 {
            return Err(UNSUPPORTED);
        }
        let bindings = self.bindings(g.first(effect, "object_literal").ok_or(UNSUPPORTED)?)?;
        if bindings.len() != 2 {
            return Err("E_ARITY");
        }
        let term = input(params, bindings.get("row").ok_or("E_MEMBER")?)?;
        let target = self.endpoint(term, env, false).ok_or("E_TYPE")?;
        if self.selected
            && let Some((_, args)) = self.builtin_application(self.session.store.unalias(term))
            && let Some(resource) = self.session.store.element(args, 0)
        {
            self.observations.push((
                "selection".to_owned(),
                resource,
                references::access_position(effect),
            ));
        }
        let row = self.resource_record(target).ok_or("E_TYPE")?;
        let roles = if let Some(expr) = bindings.get("roles") {
            let set = self.default_atom(expr);
            if !g.is(set, "set_literal") {
                return Err("E_TYPE");
            }
            nodes(set).collect::<Vec<_>>()
        } else {
            vec![*bindings.get("role").ok_or("E_MEMBER")?]
        };
        if roles.is_empty() {
            return Err("E_OBJECT_ROLE");
        }
        let mut seen = HashSet::new();
        for role in roles {
            let name = first_text(role).ok_or("E_MEMBER")?;
            if descendant_tokens(role).count() != 1 || !seen.insert(name) {
                return Err("E_OBJECT_ROLE");
            }
            let field = self.field_term(id, row, name).ok_or("E_MEMBER")?;
            let (object, _) = self.endpoint(field, row.1, false).ok_or("E_OBJECT_ROLE")?;
            let core = &self.session.core;
            let child = core
                .symbol(row.0)
                .members()
                .and_then(|m| core.names(m).get(name))
                .ok_or("E_MEMBER")?;
            if !core
                .symbol(object)
                .declaration()
                .is_some_and(|d| d.modifiers.contains(Modifier::Extern))
                || !core
                    .symbol(child)
                    .origin
                    .node()
                    .is_some_and(|n| g.is(n, "relationship_decl"))
            {
                return Err("E_OBJECT_ROLE");
            }
        }
        Ok(())
    }

    fn replace_rows(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        effect: &'a Value,
        params: &Parameters,
    ) -> Check<()> {
        if !crate::cst::child_tokens(effect)
            .map(|t| t.text.as_str())
            .eq(["replace", "where", "with", "mapped"])
        {
            return Err(UNSUPPORTED);
        }
        let [path, condition, source, object]: [&Value; 4] = nodes(effect)
            .collect::<Vec<_>>()
            .try_into()
            .map_err(|_| UNSUPPORTED)?;
        let row = self.effect_row(id, env, path)?;
        self.predicate(id, condition, &BTreeMap::from([("row", row)]));
        let term = input(params, source)?;
        let (family, args) = self.builtin_application(term).ok_or("E_TYPE")?;
        if Some(family) != self.session.core.intrinsic("set") {
            return Err("E_TYPE");
        }
        let element = self.session.store.element(args, 0).ok_or("E_TYPE")?;
        self.mapped_row(id, row, object, &["item"], element)
    }
    fn remove_rows(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        binding: &'a Value,
        iteration: &'a Value,
    ) -> Check<()> {
        let g = self.session.core.grammar();
        let saved = g
            .first(binding, "name")
            .and_then(first_text)
            .ok_or(UNSUPPORTED)?;
        let filter = g.first(binding, "filtered_expr").ok_or(UNSUPPORTED)?;
        let row = self.effect_row(id, env, nodes(filter).next().ok_or(UNSUPPORTED)?)?;
        if nodes(filter).count() != 2 || nodes(binding).count() != 2 {
            return Err(UNSUPPORTED);
        }
        self.predicate(
            id,
            after_token(filter, "where").ok_or(UNSUPPORTED)?,
            &BTreeMap::from([("row", row)]),
        );
        let item = g
            .first(iteration, "name")
            .and_then(first_text)
            .ok_or(UNSUPPORTED)?;
        if words(iteration) != ["for", "each", item, "in", saved, "{", "remove", item, "}"] {
            return Err("E_NAME");
        }
        if item == saved {
            return Err("E_DUPLICATE");
        }
        Ok(())
    }

    pub(super) fn extra_effects(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        body: &'a Value,
        params: &Parameters,
        walk: &mut Walk,
    ) -> Option<Check<()>> {
        let g = self.session.core.grammar();
        let parts = nodes(body).collect::<Vec<_>>();
        let [first, tail @ ..] = parts.as_slice() else {
            return None;
        };
        if g.is(first, "authority_section") && tail.is_empty() {
            let block = g.first(first, "condition_block")?;
            for expr in nodes(block) {
                use crate::declarations::references::{Step, spine};
                // A direct predicate guard contributes a call edge to
                // the consumer, including transitive host dependencies.
                if let Ok(Some(path)) = spine(g, self.default_atom(expr))
                    && let [Step::Runtime { at: call }] = path.steps.as_slice()
                    && first_text(call) == Some("(")
                    && nodes(call).next().is_none()
                    && let Some(name) = path.name
                    && !params.iter().any(|(p, _)| p == name)
                    && !self.inline_inputs.contains_key(&(id, env, name))
                    && let Some(predicate) = self.session.core.lookup(name, self.session.core.symbol(id).scope)
                    && self.session.core.symbol(predicate).kind() == Kind::Predicate
                {
                    if !self.parameters(predicate, env).is_empty() {
                        return Some(Err("E_ARGUMENT_KIND"));
                    }
                    self.retained.calls.insert(
                        (id, env, std::ptr::from_ref(*call) as usize), (predicate, env),
                    );
                    walk.calls.edges.push(Access {
                        origin: self.selection(id, env),
                        target: calls::key(&self.selection(predicate, env)),
                        position: references::access_position(expr),
                    });
                } else {
                    self.operation_guard(id, env, expr, params);
                }
            }
            return Some(Ok(()));
        }
        let result = |section| {
            g.first(section, "result_block")
                .filter(|b| nodes(b).count() == 1)
                .and_then(|b| nodes(b).next())
        };
        if first_text(first) == Some("returns") && tail.is_empty() {
            let expr = result(first)?;
            let path = self.default_atom(expr);
            if g.is(path, "path")
                && let Some(field) = self.inline_input_field(id, env, path)
            {
                if let Err((site, code)) = field {
                    self.fail(id, site, code, "invalid structural input field");
                }
                return Some(Ok(()));
            }
            if descendant_tokens(expr).count() == 1 && g.is(path, "path") {
                return Some(argument(params, first_text(expr)?).map(|_| ()));
            }
            return None;
        }
        if first_text(first) != Some("effects") {
            return None;
        }
        let block = g.first(first, "effects_block")?;
        let effects = nodes(block).collect::<Vec<_>>();
        match effects.as_slice() {
            [single] if tail.is_empty() && g.is(single, "object_effect") => {
                Some(self.release_objects(id, env, single, params))
            }
            [single] if tail.is_empty() && g.is(single, "replace_effect") => {
                Some(self.replace_rows(id, env, single, params))
            }
            [binding, iteration]
                if tail.is_empty()
                    && g.is(binding, "let_effect")
                    && g.is(iteration, "for_effect") =>
            {
                Some(self.remove_rows(id, env, binding, iteration))
            }
            [binding]
                if tail.len() == 1
                    && g.is(binding, "let_effect")
                    && first_text(tail[0]) == Some("returns") =>
            {
                let enqueue = g.first(binding, "enqueue_effect")?;
                let receipt = g.first(binding, "name").and_then(first_text)?;
                let expr = result(tail[0])?;
                if argument(params, receipt).is_ok() || self.inline_inputs.contains_key(&(id, env, receipt)) {
                    return Some(Err("E_DUPLICATE"));
                }
                if words(expr) != [receipt] {
                    return Some(Err("E_NAME"));
                }
                Some(self.enqueue(id, env, enqueue, params, walk))
            }
            _ => None,
        }
    }
    fn enqueue(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        enqueue: &'a Value,
        params: &Parameters,
        walk: &mut Walk,
    ) -> Check<()> {
        let g = self.session.core.grammar();
        let path = g.first(enqueue, "path").ok_or(UNSUPPORTED)?;
        if nodes(enqueue).count() != 2 {
            return Err(UNSUPPORTED);
        }
        let t = self
            .checked_term(id, path, self.session.core.symbol(id).scope, env)
            .ok_or("E_NAME")?;
        let (target, frame) = self.row(t, env).ok_or("E_TYPE")?;
        if !matches!(
            self.session.core.symbol(target).kind(),
            Kind::Task | Kind::Workflow
        ) {
            return Err("E_TYPE");
        }
        if self.selected {
            if self.session.core.symbol(target).kind() == Kind::Task {
                self.bound_rule_call(id, env, (target, frame), path, enqueue, walk);
            }
            self.retained.references.insert(
                (id, env, std::ptr::from_ref(path) as usize),
                (target, frame),
            );
        }
        let inputs = self.parameters(target, frame);
        let bindings = self.bindings(g.first(enqueue, "object_literal").ok_or(UNSUPPORTED)?)?;
        if inputs.len() != bindings.len() {
            return Err("E_ARITY");
        }
        for (name, expr) in bindings {
            let actual = input(params, expr)?;
            let expected = argument(&inputs, name)?;
            if !self.session.store.equivalent(actual, expected) {
                return Err("E_TYPE");
            }
        }
        Ok(())
    }
}
