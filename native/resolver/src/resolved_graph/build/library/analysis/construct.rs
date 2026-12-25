//! Checked record construction. Dotted assignments traverse the actual
//! specialized field types. An unsupported effect never counts as access.
use super::*;

impl<'a> Library<'a> {
    pub(super) fn event_remove(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        effect: &'a Value,
    ) -> Option<(rows::Row, &'a Value)> {
        self.event_target(id, env, effect, true)
    }

    // The event supplies the record's own key. Only accept a direct
    // assignment to that row, without a filter or additional effects.
    pub(super) fn clock_update(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        effect: &'a Value,
    ) -> Option<(rows::Row, &'a Value)> {
        self.event_target(id, env, effect, false)
    }

    fn event_target(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        effect: &'a Value,
        remove: bool,
    ) -> Option<(rows::Row, &'a Value)> {
        let core = &self.session.core;
        let scope = core.symbol(id).members()?;
        let g = core.grammar();
        if nodes(effect).count() != if remove { 1 } else { 2 } {
            return None;
        }
        let list = g.first(effect, "expr_list")?;
        if nodes(list).count() != 1 {
            return None;
        }
        let expression = nodes(list).next()?;
        if !g.is(expression, "boolean_sequence") || nodes(expression).count() != 1 {
            return None;
        }
        let selector = g.first(expression, "selector_expr")?;
        let mut paths = g.named(selector, "path");
        let relation = paths.next()?;
        let key = paths.next()?;
        if nodes(key).count() != 1 {
            return None;
        }
        let name = first_text(key)?;
        let record = core.symbol(id).origin.node()?;
        let extent = g.first(record, "record_extent")?;
        let handler = g
            .named(g.first(extent, "record_body")?, "change_handler")
            .find(|handler| {
                nodes(handler).any(|part| {
                    std::ptr::eq(part, effect)
                        || (g.is(part, "effects_block")
                            && nodes(part).any(|e| std::ptr::eq(e, effect)))
                })
            })?;
        let events = g.first(handler, "event_list")?;
        if !nodes(events).all(|event| {
            g.first(event, "name_list")
                .is_some_and(|names| nodes(names).any(|n| first_text(n) == Some(name)))
        }) {
            return None;
        }
        let term = self.checked_term(id, relation, scope, env)?;
        let target = self.row(term, env)?;
        let resource = self.session.core.symbol(target.0);
        if resource.kind() != Kind::Target {
            return None;
        }
        let at = resource.origin.node()?;
        let body = g.first(g.first(at, "resource_extent")?, "resource_body")?;
        let keys = g.first(g.first(body, "identity_clause")?, "path_list")?;
        if !descendant_tokens(keys).map(|t| t.text.as_str()).eq([name]) {
            return None;
        }
        let row = self.checked_term(
            id,
            resource.declaration()?.declared_type?,
            resource.scope,
            target.1,
        )?;
        let selected = self.row(row, target.1)?;
        if selected != (id, env) {
            return None;
        }
        if remove {
            // The only supported keyed removal uses the enclosing record,
            // its single identity column and the matching event payload.
            if nodes(selector).count() != 2 || nodes(events).next().is_none() {
                return None;
            }
            let expected = self.field_term(id, selected, name)?;
            for event in nodes(events) {
                let names = g.first(event, "name_list")?;
                if nodes(names).count() != 1 {
                    return None;
                }
                let core = &self.session.core;
                let symbol = core.lookup(first_text(event)?, scope)?;
                let decl = core.symbol(symbol);
                if decl.kind() != Kind::ValueType
                    || !decl.formals.is_empty()
                    || core.names(decl.members()?).iter().count() != 1
                {
                    return None;
                }
                let actual = self.field_term(id, (symbol, env), name)?;
                if !self.session.store.equivalent(actual, expected) {
                    return None;
                }
            }
            return Some((target, relation));
        }
        let core = &self.session.core;
        let body = g.first(effect, "object_literal")?;
        if nodes(body).count() != 1 {
            return None;
        }
        let binding = g.first(body, "binding")?;
        let field = g.first(g.first(binding, "binding_head")?, "path")?;
        if nodes(field).count() != 1 {
            return None;
        }
        let value = nodes(binding).nth(1)?;
        let mut words = descendant_tokens(value).map(|v| v.text.as_str());
        if words.next() != Some("transaction_time")
            || !words.eq(["(", ")"])
            || core.symbol(core.lookup("transaction_time", scope)?).kind() != Kind::BuiltinFunction
        {
            return None;
        }
        let expected = self.field_term(id, selected, first_text(field)?)?;
        self.clock_result(id, value, env, expected);
        Some((target, relation))
    }

    pub(super) fn construct(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        effect: &'a Value,
        created: &[(&str, rows::Row)],
        op: &mut Operation<'_>,
    ) -> Option<rows::Row> {
        let before = self.errors.as_slice().len();
        let scope = self.session.core.symbol(id).members().unwrap();
        let g = self.session.core.grammar();
        if crate::cst::has_token(effect, "from") {
            self.fail(
                id,
                effect,
                "E_NATIVE_REPORT_UNSUPPORTED",
                "source and selector must be checked before constructing from a row",
            );
            return None;
        }
        let Some(ty) = g.first(effect, "type_ref") else {
            return None;
        };
        let Some(body) = g.first(effect, "object_literal") else {
            self.fail(
                id,
                effect,
                "E_NATIVE_REPORT_UNSUPPORTED",
                "unchecked construction source",
            );
            return None;
        };
        let Some(t) = self.checked_term(id, ty, scope, env) else {
            return None;
        };
        let target = self.row(t, env);
        let mut resource = None;
        let root = match target {
            Some((symbol, bound)) if self.session.core.symbol(symbol).kind() == Kind::Target => {
                resource = target;
                let relation = self.session.core.symbol(symbol);
                let scope = relation.scope;
                relation
                    .declaration()
                    .and_then(|d| d.declared_type)
                    .and_then(|shape| self.checked_term(id, shape, scope, bound))
                    .and_then(|t| self.row(t, bound))
            }
            Some((symbol, _))
                if matches!(
                    self.session.core.symbol(symbol).kind(),
                    Kind::Source | Kind::View
                ) =>
            {
                self.fail(
                    id,
                    effect,
                    "E_COLLECTION_READ_ONLY",
                    "source/view relations cannot be mutation targets",
                );
                return None;
            }
            _ => target,
        };
        let Some(root) = root.filter(|(r, _)| self.session.core.symbol(*r).kind() == Kind::Record)
        else {
            self.fail(
                id,
                ty,
                "E_NATIVE_REPORT_UNSUPPORTED",
                "expected a record constructor",
            );
            return None;
        };
        if resource
            .is_some_and(|(symbol, _)| self.session.core.symbol(symbol).is_keyless_resource())
        {
            self.check_append(id, root, body);
            if self.selected
                && !g
                    .first(ty, "path")
                    .is_some_and(|path| self.checked_graph_source(id, env, path, t).is_some())
            {
                self.fail(id, ty, "E_MEMBER", "missing keyless append target");
                return None;
            }
        }
        self.assign_fields(id, env, root, body, created, op);
        if self.errors.as_slice().len() != before {
            return None;
        }
        if let Some(target) = resource
            && let Some(path) = g.first(ty, "path")
        {
            self.retained
                .references
                .insert((id, env, std::ptr::from_ref(path) as usize), target);
        }
        resource
    }

    // An append creates a complete occurrence. Unlike a patch, it cannot
    // rely on previous field values, or on a generated identity.
    fn check_append(&mut self, id: SymbolId, row: rows::Row, body: &'a Value) {
        let g = self.session.core.grammar();
        let mut supplied = std::collections::BTreeSet::new();
        for binding in nodes(body) {
            if let Some(path) = g
                .first(binding, "binding_head")
                .and_then(|h| g.first(h, "path"))
                && nodes(path).count() == 1
                && let Some(name) = first_text(path)
            {
                supplied.insert(name);
            } else {
                self.fail(
                    id,
                    binding,
                    "E_NATIVE_REPORT_UNSUPPORTED",
                    "expected direct append fields",
                );
                return;
            }
        }
        let Some(scope) = self.session.core.symbol(row.0).members() else {
            self.fail(id, body, "E_TYPE", "expected append row fields");
            return;
        };
        let fields = self
            .session
            .core
            .names(scope)
            .iter()
            .filter(|(name, field)| {
                !supplied.contains(name) && self.session.core.symbol(*field).kind() == Kind::Field
            })
            .map(|(name, field)| (name.to_owned(), field))
            .collect::<Vec<_>>();
        for (name, field) in fields {
            let at = self.session.core.symbol(field).origin.node().unwrap();
            let modifiers = g.first(at, "field_block").unwrap_or(at);
            if crate::cst::has_token(modifiers, "optional")
                || g.named(modifiers, "field_modifier")
                    .any(|m| crate::cst::has_token(m, "default"))
                || self
                    .field_term(id, row, &name)
                    .and_then(|t| self.optional_payload(t))
                    .is_some()
            {
                continue;
            }
            self.fail(
                id,
                body,
                "E_MEMBER",
                &format!("missing append field {name}"),
            );
        }
    }

    pub(super) fn assign_fields(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        root: rows::Row,
        body: &'a Value,
        created: &[(&str, rows::Row)],
        op: &mut Operation<'_>,
    ) {
        let g = self.session.core.grammar();
        let mut assigned = std::collections::BTreeSet::new();
        for binding in nodes(body) {
            let Some(path) = g
                .first(binding, "binding_head")
                .and_then(|h| g.first(h, "path"))
            else {
                self.fail(
                    id,
                    binding,
                    "E_NATIVE_REPORT_UNSUPPORTED",
                    "expected a static field binding",
                );
                continue;
            };
            if !plain_path(g, path) {
                continue;
            }
            let names = descendant_tokens(path)
                .map(|t| t.text.as_str())
                .collect::<Vec<_>>();
            let mut row = Some(root);
            let mut target = None;
            for &name in names.iter().step_by(2) {
                target = row.and_then(|r| self.field_term(id, r, name));
                row = target.and_then(|t| self.row(t, env));
            }
            let Some(target) = target else {
                self.fail(id, path, "E_MEMBER", "unknown record field");
                continue;
            };
            if assigned
                .iter()
                .any(|p: &Vec<&str>| p.starts_with(&names) || names.starts_with(p))
            {
                self.fail(id, path, "E_DUPLICATE", "overlapping record assignments");
                continue;
            }
            assigned.insert(names);
            if let Some(expr) = nodes(binding).nth(1) {
                let value = self.default_atom(expr);
                if g.is(value, "path")
                    && let Some((_, resource)) = created
                        .iter()
                        .find(|(name, _)| first_text(value) == Some(*name))
                {
                    // A bound construction yields the identity of this exact
                    // selection, even when another resource shares its record.
                    let destination = self.optional_payload(target).unwrap_or(target);
                    if nodes(value).count() != 1
                        || self
                            .query_identity_target(destination)
                            .and_then(|t| self.row(t, root.1))
                            != Some(*resource)
                    {
                        self.fail(id, value, "E_TYPE", "incompatible created identity");
                    } else if self.selected {
                        for site in std::iter::once(value).chain(nodes(value)) {
                            self.retained
                                .references
                                .insert((id, env, std::ptr::from_ref(site) as usize), *resource);
                        }
                    }
                } else {
                    self.assignment(id, env, expr, target, op);
                }
            } else {
                self.fail(
                    id,
                    binding,
                    "E_NATIVE_REPORT_UNSUPPORTED",
                    "expected a field expression",
                );
            }
        }
    }
    pub(super) fn assignment(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        expr: &'a Value,
        target: TermId,
        op: &mut Operation<'_>,
    ) {
        if self.operation_value(id, env, expr, target, op, "E_TYPE") {
            return;
        }
        let scope = self.session.core.symbol(id).members().unwrap();
        let g = self.session.core.grammar();
        if self.enum_destination(target).is_some() && g.is(self.default_atom(expr), "path") {
            let note = self.session.core.note(id);
            if let Some(value) = self.contextual_default(
                id, expr, scope, env, target, &json!({"file":note.file}),
            ) {
                if let Some(actual) = value {
                    self.retain_variant(id, env, self.default_atom(expr), actual);
                }
                return;
            }
        }
        if let Some(Err(d)) = self.default_value(expr, scope, env, target) {
            self.record(id, d);
        }
    }
}
