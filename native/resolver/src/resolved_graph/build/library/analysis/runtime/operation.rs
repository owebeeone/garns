//! Operation parameters are runtime values. Keep the full declared term for
//! assignment checks, including the selected owner of an identity.
use super::*;

impl<'a> Library<'a> {
    pub(in crate::resolved_graph::build::library::analysis) fn inline_input_field(
        &self,
        id: SymbolId,
        env: EnvironmentId,
        path: &'a Value,
    ) -> Option<Result<TermId, (&'a Value, &'static str)>> {
        let param = *self.inline_inputs.get(&(id, env, first_text(path)?))?;
        let fields = &self.retained.inline_fields[&(id, env, param)];
        let mut parts = nodes(path).skip(1);
        let Some(step) = parts.next() else {
            return Some(Err((path, "E_TYPE")));
        };
        if first_text(step) != Some(".") || parts.next().is_some() {
            return Some(Err((step, "E_NATIVE_REPORT_UNSUPPORTED")));
        }
        let field = nodes(step).next().and_then(first_text);
        Some(
            fields
                .iter()
                .find_map(|(label, ty)| (field == Some(label.as_str())).then_some(*ty))
                .ok_or((step, "E_MEMBER")),
        )
    }

    pub(in crate::resolved_graph::build::library::analysis) fn operation_guard(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        expr: &'a Value,
        params: &[(String, TermId)],
    ) {
        self.check_guard(id, env, expr, params, &mut Expression::default());
    }

    pub(in crate::resolved_graph::build::library::analysis) fn operation_condition(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        expr: &'a Value,
        op: &mut Operation<'_>,
    ) {
        let mut facts = Expression {
            operation_condition: true,
            ..Expression::default()
        };
        self.check_guard(id, env, expr, op.params, &mut facts);
        self.operation_reads(id, env, facts, op);
    }

    fn operation_reads(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        facts: Expression<'a>,
        op: &mut Operation<'_>,
    ) {
        for (site, term) in facts.sources {
            if let Some(resource) = self.row(term, env) {
                if self.selected {
                    self.retained
                        .references
                        .insert((id, env, std::ptr::from_ref(site) as usize), resource);
                }
                self.operation_access(id, env, site, resource, op);
            }
        }
    }

    fn check_guard(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        expr: &'a Value,
        params: &[(String, TermId)],
        facts: &mut Expression<'a>,
    ) {
        let locals = params
            .iter()
            .filter_map(|(n, t)| self.runtime_operand(*t, env).map(|v| (n.as_str(), v)))
            .collect();
        match self.runtime_type(id, env, expr, &locals, facts) {
            Ok(Operand::Pending) | Err((_, "pending")) => facts.pending = true,
            Ok(t) if t.symbol() == self.session.core.intrinsic("Boolean") => {}
            Ok(_) => self.fail(id, expr, "E_TYPE", "expected Boolean operation condition"),
            Err((site, code)) => self.fail(
                id,
                site,
                code,
                facts
                    .operator_error
                    .as_deref()
                    .unwrap_or("invalid operation condition"),
            ),
        }
        // Predicate dependencies need their own checked call edges.
        if facts
            .annotations
            .targets
            .values()
            .any(|&s| self.session.core.symbol(s).kind() == Kind::Predicate)
        {
            self.fail(
                id,
                expr,
                "E_NATIVE_REPORT_UNSUPPORTED",
                "predicate call in operation condition",
            );
        }
        if facts.pending {
            let note = self.session.core.note(id);
            self.obligation(
                id,
                expr,
                "operation condition",
                None,
                &json!({"file":note.file}),
            );
        }
        if self.selected {
            let target = self.retained.runtime.entry((id, env)).or_default();
            // A keyless filter can retain its own row and parameters. The
            // graph reader cannot yet validate other rows or called slots.
            if facts.read.is_some()
                && (!facts.sources.is_empty() || !facts.annotations.call_results.is_empty())
            {
                target.unsupported = Some("complex keyless filter publication");
            }
            let annotations = std::mem::take(&mut facts.annotations);
            target.targets.extend(annotations.targets);
            target.strings.extend(annotations.strings);
            target.types.extend(annotations.types);
            target.argument_terms.extend(annotations.argument_terms);
            target.call_results.extend(annotations.call_results);
        }
    }

    fn operation_projection(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        path: &'a Value,
        ty: TermId,
        op: &mut Operation<'_>,
    ) -> Option<TermId> {
        let mut facts = Expression::default();
        if nodes(path).count() != 2 {
            self.fail(
                id,
                path,
                "E_NATIVE_REPORT_UNSUPPORTED",
                "expected a direct field",
            );
            return None;
        }
        let Some(local) = self.runtime_operand(ty, env) else {
            self.fail(id, path, "E_TYPE", "expected identity");
            return None;
        };
        if self.optional_payload(ty).is_some() {
            self.fail(id, path, "E_TYPE", "expected a required identity");
            return None;
        }
        if let Err((at, code)) = self.parameter_field(id, env, path, local, &mut facts) {
            self.fail(id, at, code, "invalid operation projection");
            return None;
        }
        let Some(&(result, _)) = facts.query_paths.get(&(std::ptr::from_ref(path) as usize)) else {
            self.fail(id, path, "E_TYPE", "expected a field value");
            return None;
        };
        for (site, t) in facts.sources {
            if let Some((resource, bound)) = self.row(t, env) {
                self.operation_access(id, env, site, (resource, bound), op);
            }
        }
        Some(result)
    }

    fn operation_access(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        site: &'a Value,
        (resource, bound): rows::Row,
        op: &mut Operation<'_>,
    ) {
        if self.selected {
            self.schedule_relation(resource, bound, op.depth);
            op.walk.reads.push(Access {
                origin: self.selection(id, env),
                target: calls::key(&self.selection(resource, bound)),
                position: references::access_position(site),
            });
        }
    }

    pub(in crate::resolved_graph::build::library::analysis) fn filtered_mutation(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        effect: &'a Value,
        op: &mut Operation<'_>,
    ) {
        let g = self.session.core.grammar();
        let parts = nodes(effect).collect::<Vec<_>>();
        let (targets, condition, patch) = match parts.as_slice() {
            [targets, condition, value]
                if g.is(effect, "set_effect")
                    && !crate::cst::has_token(effect, "=")
                    && g.is(value, "object_literal") =>
            {
                (*targets, *condition, Some(*value))
            }
            [targets, condition]
                if g.is(effect, "remove_effect")
                    && !crate::cst::has_token(effect, "preserving") =>
            {
                (*targets, *condition, None)
            }
            _ => {
                self.fail(
                    id,
                    effect,
                    "E_NATIVE_REPORT_UNSUPPORTED",
                    "expected a filtered removal or update",
                );
                return;
            }
        };
        let Some(path) = nodes(targets)
            .next()
            .filter(|_| nodes(targets).count() == 1)
            .map(|n| self.default_atom(n))
            .filter(|n| g.is(n, "path"))
        else {
            self.fail(id, targets, "E_TYPE", "expected one keyless resource");
            return;
        };
        // The explicit filter selects all matching occurrences. No
        // address or uniqueness proof is produced for the selected row.
        if op
            .params
            .iter()
            .any(|(name, _)| Some(name.as_str()) == first_text(path))
        {
            self.fail(
                id,
                path,
                if patch.is_some() {
                    "E_NATIVE_REPORT_UNSUPPORTED"
                } else {
                    "E_TYPE"
                },
                "filtered mutation of an operation parameter",
            );
            return;
        }
        if op.params.iter().any(|(name, _)| name == "row")
            || self.inline_inputs.contains_key(&(id, env, "row"))
        {
            self.fail(
                id,
                path,
                "E_TYPE",
                "parameter conflicts with filtered mutation",
            );
            return;
        }
        let Ok((term, read)) = self.read_source(id, env, path, "row") else {
            self.fail(id, path, "E_TYPE", "expected a keyless resource");
            return;
        };
        if !self
            .session
            .core
            .symbol(read.source.0)
            .is_keyless_resource()
        {
            self.fail(
                id,
                path,
                "E_NATIVE_REPORT_UNSUPPORTED",
                "expected a keyless resource",
            );
            return;
        }
        if self.selected {
            if self.checked_graph_source(id, env, path, term).is_none() {
                self.fail(id, path, "E_MEMBER", "missing keyless mutation target");
                return;
            }
            self.retained
                .references
                .insert((id, env, std::ptr::from_ref(path) as usize), read.source);
        }
        self.operation_access(id, env, path, read.source, op);
        let row = read.row;
        let mut facts = Expression {
            read: Some(read),
            ..Expression::default()
        };
        self.check_guard(id, env, condition, op.params, &mut facts);
        for (site, t) in facts.sources {
            if let Some(resource) = self.row(t, env) {
                self.operation_access(id, env, site, resource, op);
            }
        }
        if let Some(value) = patch {
            self.assign_fields(id, env, row, value, &[], op);
        }
    }

    // Inspect a component formal through its public contract only during
    // library checking. Publication needs the actual selected creation.
    fn operation_patch_target(
        &mut self,
        id: SymbolId,
        resource: rows::Row,
        step: &'a Value,
    ) -> Option<(SymbolId, rows::Row)> {
        let g = self.session.core.grammar();
        let Some(name) = g
            .first(step, "name")
            .and_then(first_text)
            .filter(|_| first_text(step) == Some("."))
        else {
            self.fail(id, step, "E_NATIVE_REPORT_UNSUPPORTED", "expected a field");
            return None;
        };
        let Some(row) = self.resource_record(resource) else {
            self.fail(id, step, "E_TYPE", "missing resource record");
            return None;
        };
        let core = &self.session.core;
        let Some(field) = core
            .symbol(row.0)
            .members()
            .and_then(|scope| core.names(scope).get(name))
            .filter(|&f| core.symbol(f).kind() == Kind::Field)
        else {
            self.fail(id, step, "E_MEMBER", "unknown identity field");
            return None;
        };
        let required = core
            .symbol(field)
            .origin
            .node()
            .is_some_and(|decl| !crate::cst::has_token(self.field_modifiers(decl), "optional"));
        let target = self
            .field_term(id, row, name)
            .filter(|_| required)
            .and_then(|t| self.query_identity_target(t))
            .and_then(|term| {
                self.row(term, row.1).or_else(|| {
                    if self.selected {
                        return None;
                    }
                    self.query_contract_relation(term, row.1)
                        .map(|(_, row, _, _)| row)
                })
            });
        let Some(target) = target.filter(|&(symbol, _)| {
            let decl = self.session.core.symbol(symbol);
            decl.kind() == Kind::Target && !decl.is_keyless_resource()
        }) else {
            self.fail(
                id,
                step,
                "E_TYPE",
                "expected a required resource identity field",
            );
            return None;
        };
        Some((field, target))
    }

    pub(in crate::resolved_graph::build::library::analysis) fn operation_set(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        effect: &'a Value,
        op: &mut Operation<'_>,
    ) {
        let g = self.session.core.grammar();
        let parts = nodes(effect).collect::<Vec<_>>();
        let [targets, value] = parts[..] else {
            self.fail(
                id,
                effect,
                "E_NATIVE_REPORT_UNSUPPORTED",
                "unsupported set filter",
            );
            return;
        };
        let Some(path) = nodes(targets)
            .next()
            .filter(|_| nodes(targets).count() == 1)
            .map(|n| self.default_atom(n))
            .filter(|n| g.is(n, "path"))
        else {
            self.fail(id, targets, "E_TYPE", "expected one identity target");
            return;
        };
        let Some(&(_, ty)) = op
            .params
            .iter()
            .find(|(n, _)| Some(n.as_str()) == first_text(path))
        else {
            self.fail(id, path, "E_NAME", "expected operation parameter");
            return;
        };
        let Some(resource) = self
            .endpoint(ty, env, false)
            .filter(|_| self.optional_payload(ty).is_none())
        else {
            self.fail(id, path, "E_TYPE", "expected a required identity parameter");
            return;
        };
        if nodes(path).count() == 2
            && g.is(value, "object_literal")
            && !crate::cst::has_token(effect, "=")
        {
            let step = nodes(path).nth(1).unwrap();
            let Some((field, target)) = self.operation_patch_target(id, resource, step) else {
                return;
            };
            let Some(row) = self.resource_record(target) else {
                self.fail(id, path, "E_TYPE", "missing target record");
                return;
            };
            self.operation_access(id, env, path, resource, op);
            if self.selected {
                self.retained
                    .references
                    .insert((id, env, std::ptr::from_ref(path) as usize), resource);
                self.retained
                    .projections
                    .insert((id, env, std::ptr::from_ref(path) as usize), (field, false));
                self.retained
                    .references
                    .insert((id, env, std::ptr::from_ref(step) as usize), target);
            }
            self.operation_access(id, env, step, target, op);
            self.assign_fields(id, env, row, value, &[], op);
        } else if nodes(path).count() == 1 && g.is(value, "object_literal") {
            let Some(row) = self.resource_record(resource) else {
                self.fail(id, path, "E_TYPE", "missing resource record");
                return;
            };
            let before = self.retained.enum_values.len();
            self.assign_fields(id, env, row, value, &[], op);
            if self.selected && self.retained.enum_values.len() > before {
                self.retained.patch_inputs.insert((id,env,std::ptr::from_ref(path) as usize), ty);
            }
            self.operation_access(id, env, path, resource, op);
        } else if nodes(path).count() == 2 && after_token(effect, "=").is_some() {
            if let Some(field) = self.operation_projection(id, env, path, ty, op) {
                self.assignment(id, env, value, field, op);
            }
        } else {
            self.fail(
                id,
                path,
                "E_NATIVE_REPORT_UNSUPPORTED",
                "expected a record update or direct field assignment",
            );
        }
    }

    // Arithmetic on parameters is evaluated at execution, while pure
    // constants still receive the original range and constant checks.
    pub(in crate::resolved_graph::build::library::analysis) fn operation_value(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        expr: &'a Value,
        expected: TermId,
        op: &mut Operation<'_>,
        code: &'static str,
    ) -> bool {
        let path = self.default_atom(expr);
        let g = self.session.core.grammar();
        let is_constant = |name: &str| {
            let core = &self.session.core;
            core.lookup(name, core.symbol(id).scope)
                .and_then(|target| core.symbol(target).origin.node())
                .is_some_and(|n| g.is(n, "constant_decl"))
        };
        if (matches!(g.rule(path), "sum" | "product" | "negate")
            && descendant_tokens(path).any(|token| {
                op.params.iter().any(|(n, _)| n == &token.text) || is_constant(&token.text)
            })) || (g.is(path, "path") && nodes(path).count() == 1
                && first_text(path).is_some_and(|name| is_constant(name) && !op.params.iter().any(|(n,_)|n==name)))
        {
            let locals = op
                .params
                .iter()
                .filter_map(|(n, t)| self.runtime_operand(*t, env).map(|v| (n.as_str(), v)))
                .collect();
            let mut facts = Expression {
                assignment: true,
                ..Expression::default()
            };
            let destination = self.runtime_operand(expected, env);
            match self.runtime_type(id, env, expr, &locals, &mut facts) {
                Ok(actual)
                    if facts.pending
                        || actual == Operand::Pending
                        || destination == Some(Operand::Pending) =>
                {
                    let note = self.session.core.note(id);
                    self.obligation(
                        id,
                        expr,
                        "operation arithmetic",
                        None,
                        &json!({"file":note.file}),
                    );
                }
                Ok(actual) if destination.is_some_and(|t| self.assignable(actual, t, env)) => {}
                Ok(actual) => self.fail(
                    id,
                    expr,
                    code,
                    &format!(
                        "arithmetic produces {}, expected {}",
                        self.operator_type_name(actual),
                        destination
                            .map(|t| self.operator_type_name(t))
                            .unwrap_or_else(|| "declared destination".into())
                    ),
                ),
                Err((site, error)) => self.fail(
                    id,
                    site,
                    error,
                    facts
                        .operator_error
                        .as_deref()
                        .unwrap_or("invalid operation arithmetic"),
                ),
            }
            if self.selected {
                let target = self.retained.runtime.entry((id, env)).or_default();
                target
                    .types
                    .extend(std::mem::take(&mut facts.annotations.types));
            }
            self.operation_reads(id, env, facts, op);
            return true;
        }
        if !g.is(path, "path") {
            return false;
        }
        let Some(name) = first_text(path) else {
            return false;
        };
        let actual = if let Some(field) = self.inline_input_field(id, env, path) {
            match field {
                Ok(term) => term,
                Err((site, code)) => {
                    self.fail(id, site, code, "invalid structural input field");
                    return true;
                }
            }
        } else if let Some(&(_, ty)) = op.params.iter().find(|(n, _)| n == name) {
            if nodes(path).count() == 1 {
                ty
            } else if let Some(t) = self.operation_projection(id, env, path, ty, op) {
                t
            } else {
                return true;
            }
        } else if is_call(&self.session, path)
            && let Some(host) = self
                .session
                .core
                .lookup(name, self.session.core.symbol(id).scope)
            && self.session.core.symbol(host).kind() == Kind::Host
        {
            let parts = nodes(path).collect::<Vec<_>>();
            let [_, step, call] = parts[..] else {
                self.fail(
                    id,
                    path,
                    "E_NATIVE_REPORT_UNSUPPORTED",
                    "expected a context method",
                );
                return true;
            };
            let Some(method) = g
                .first(step, "name")
                .and_then(first_text)
                .filter(|_| first_text(step) == Some(".") && first_text(call) == Some("("))
            else {
                self.fail(id, path, "E_TYPE", "expected a context method");
                return true;
            };
            let Some((_, target, member, frame)) = self
                .host(host, env, op.walk)
                .into_iter()
                .find(|(n, _, _, _)| n == method)
            else {
                self.fail(id, step, "E_MEMBER", "unknown context method");
                return true;
            };
            let slot = self.session.core.symbol(member);
            let Some(site) = slot
                .declaration()
                .and_then(|d| d.declared_type)
                .filter(|_| {
                    slot.origin.node().is_some_and(|n| {
                        crate::cst::has_token(n, "function") && !crate::cst::has_token(n, "throws")
                    })
                })
            else {
                self.fail(id, step, "E_TYPE", "expected nonthrowing function");
                return true;
            };
            let scope = slot.scope;
            if nodes(call).next().is_some() || !self.parameters(member, frame).is_empty() {
                self.fail(id, call, "E_ARGUMENT_KIND", "expected zero arguments");
                return true;
            }
            let Some(result) = self.checked_term(id, site, scope, frame) else {
                return true;
            };
            self.retained.calls.insert(
                (id, env, std::ptr::from_ref(call) as usize),
                (member, frame),
            );
            op.walk.calls.edges.push(Access {
                origin: self.selection(id, env),
                target,
                position: references::access_position(path),
            });
            result
        } else {
            return false;
        };
        let mut target = expected;
        loop {
            if self.session.store.equivalent(actual, target) {
                break;
            }
            if let Some(payload) = self.optional_payload(target) {
                target = payload;
            } else {
                self.fail(id, path, code, "incompatible operation value");
                break;
            }
        }
        true
    }
}
