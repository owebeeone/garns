//! Check each source in its selection frame, including correlated reads.
//! Projection labels introduce names. Only their right sides read values.
use super::*;

pub(super) struct Read {
    pub(super) alias: String,
    source: (SymbolId, EnvironmentId),
    pub(super) row: (SymbolId, EnvironmentId),
}

impl<'a> Library<'a> {
    pub(in crate::resolved_graph::build::library) fn clauses(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        depth: usize,
        fact: &mut Json,
        clause: &'a Value,
        params: &[(String, TermId)],
    ) {
        let g = self.session.core.grammar();
        let selection = g.is(clause, "query_selection");
        if nodes(clause).any(|part| {
            !matches!(
                g.rule(part),
                "path" | "name" | "boolean_sequence" | "projections" | "ordering"
            )
        }) || crate::cst::child_tokens(clause).any(|t| {
            !matches!(
                t.text.as_str(),
                "from" | "as" | "where" | "show" | "order" | "bounded"
            ) && !t.text.bytes().all(|b| b.is_ascii_digit())
        }) {
            self.fail(
                id,
                clause,
                "E_NATIVE_REPORT_UNSUPPORTED",
                "unsupported query clauses",
            );
            return;
        }
        let Some(source) = nodes(clause).next() else {
            self.fail(id, clause, "E_TYPE", "missing read source");
            return;
        };
        let path = if selection && g.is(source, "boolean_sequence") && nodes(source).count() == 1 {
            g.first(source, "path")
        } else {
            g.first(clause, "path")
        };
        let Some(path) = path else {
            self.fail(id, clause, "E_TYPE", "missing read source");
            return;
        };
        if params
            .iter()
            .any(|(name, _)| first_text(path) == Some(name.as_str()))
        {
            self.fail(id, path, "E_MEMBER", "query parameter shadows the relation");
            return;
        }
        let alias = g
            .first(clause, "name")
            .and_then(first_text)
            .unwrap_or("row");
        let (term, read) = match self.read_source(id, env, path, alias) {
            Ok(source) => source,
            Err((_, "pending")) => {
                self.obligation(id, path, "selection", None, fact);
                return;
            }
            Err((site, code)) => {
                self.fail(id, site, code, "expected a resource with a declared row");
                return;
            }
        };
        self.observe(id, path, "selection", term, env, depth, fact);
        let mut locals = BTreeMap::new();
        for (name, t) in params {
            if name == alias || name == "row" {
                self.fail(
                    id,
                    clause,
                    "E_DUPLICATE",
                    "row alias conflicts with query parameter",
                );
                return;
            }
            let Some(operand) = self.runtime_operand(*t, env) else {
                self.fail(id, clause, "E_TYPE", "expected query parameter type");
                return;
            };
            locals.insert(name.as_str(), operand);
        }
        let mut retained = Expression::default();
        retained.query_parameters.extend(params.iter().cloned());
        retained.read = Some(read);
        let mut expressions = vec![];
        if let Some(condition) = after_token(clause, "where") {
            expressions.push((condition, true));
        }
        if let Some(show) = g.first(clause, "projections") {
            for item in g.named(show, "projection_item") {
                if let Some(expr) = nodes(item).last() {
                    expressions.push((expr, false));
                }
            }
        }
        if let Some(order) = g.first(clause, "ordering") {
            for item in g.named(order, "ordered_expr") {
                if let Some(expr) = nodes(item).next() {
                    expressions.push((expr, false));
                }
            }
        }
        for (expr, condition) in expressions {
            match self.runtime_type(id, env, expr, &locals, &mut retained) {
                Ok(t)
                    if condition
                        && t != Operand::Pending
                        && t.symbol() != self.session.core.intrinsic("Boolean") =>
                {
                    self.fail(id, expr, "E_TYPE", "expected a Boolean query condition");
                }
                Ok(_) => {}
                Err((_, "pending")) => retained.pending = true,
                Err((site, code)) => self.fail(id, site, code, "invalid query expression"),
            }
        }
        for (site, term) in retained.sources {
            self.observe(id, site, "selection", term, env, depth, fact);
        }
        if retained.pending {
            self.obligation(id, clause, "selection", None, fact);
        }
        if self.selected {
            let annotations = self.retained.runtime.entry((id, env)).or_default();
            annotations.targets.extend(retained.annotations.targets);
            annotations.strings.extend(retained.annotations.strings);
            annotations.types.extend(retained.annotations.types);
        }
    }

    // File creations have no world inventory. Keep the checked alias and
    // component transitions needed by this use, not the whole file scope.
    pub(super) fn checked_graph_source(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        path: &'a Value,
        resource: TermId,
    ) -> Option<()> {
        let scope = self.session.core.symbol(id).scope;
        let mut bindings = Vec::new();
        let root = self.session.core.lookup(first_text(path)?, scope);
        let mut parts = nodes(path).enumerate().peekable();
        let (_, head) = parts.next()?;
        let mut current = if parts.peek().is_none() {
            resource
        } else {
            self.checked_term(id, head, scope, env)?
        };
        // Lexical lookup identifies detached aliases only. An inherited
        // first component still has a checked receiver for later steps.
        if let Some(symbol) = root
            && let decl = self.session.core.symbol(symbol)
            && decl.kind() == Kind::NameAlias
            && matches!(self.session.core.scope(decl.scope).role, ScopeRole::File(_))
        {
            bindings.push(SourceBinding::Alias(0, None, symbol, current));
        } else if root.is_none()
            && let Term::Component { instance, .. } = *self.session.store.term(current)
        {
            // Multiple inherited creations may expose the same spelling.
            bindings.push(SourceBinding::Component(0, instance));
        }
        while let Some((index, part)) = parts.next() {
            let Term::Component { instance, .. } = *self.session.store.term(current) else {
                break;
            };
            let name = first_text(nodes(part).next()?)?;
            let mut root = instance;
            while let Some(parent) = self.session.store.instance_key(root).role_owner {
                root = parent;
            }
            let detached = self
                .session
                .core
                .symbol(self.session.store.instance_key(root).declaration)
                .kind()
                != Kind::World;
            let (raw, alias) = self
                .session
                .source_member(current, part, scope, env, name)
                .ok()?;
            let target = self.session.store.unalias(raw);
            let child = match *self.session.store.term(target) {
                Term::Component { instance, .. } => Some(instance),
                _ => None,
            };
            // Owner alone cannot distinguish aliases to two resources
            // on one module. Keep the selected declaration at this use.
            if let Some(alias) = alias
                && (detached || child.is_none())
            {
                bindings.push(SourceBinding::Alias(index, Some(instance), alias, target));
            } else if !detached {
                if let Some(selected) = child {
                    bindings.push(SourceBinding::Component(index, selected));
                }
            } else if let Some(selected) = child {
                if let Some(parent) = self.session.store.instance_key(selected).role_owner
                    && parent != instance
                {
                    bindings.push(SourceBinding::Shared(index, instance, parent));
                } else {
                    bindings.push(SourceBinding::Component(index, selected));
                }
            } else if let Some((_, bound)) = self.row(target, env)
                && let Some(provider) = self.session.store.environment_instance(bound)
                && provider != instance
            {
                bindings.push(SourceBinding::Shared(index, instance, provider));
            }
            current = target;
        }
        self.retained
            .sources
            .insert((id, env, std::ptr::from_ref(path) as usize), bindings);
        Some(())
    }

    pub(super) fn read_source(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        path: &'a Value,
        alias: &str,
    ) -> Result<(TermId, Read), (&'a Value, &'static str)> {
        let scope = self.session.core.symbol(id).scope;
        let term = self
            .checked_term(id, path, scope, env)
            .ok_or((path, "E_TYPE"))?;
        if self.session.store.contains_dependent(term) {
            return Err((path, "pending"));
        }
        let (source, bound) = self.row(term, env).ok_or((path, "E_TYPE"))?;
        let sym = self.session.core.symbol(source);
        let ty = sym
            .declaration()
            .and_then(|d| d.declared_type)
            .filter(|_| sym.kind() == Kind::Target)
            .ok_or((path, "E_NATIVE_REPORT_UNSUPPORTED"))?;
        let record = self
            .checked_term(id, ty, sym.scope, bound)
            .ok_or((path, "E_TYPE"))?;
        let row = self.row(record, bound).ok_or((path, "E_TYPE"))?;
        if self.session.core.symbol(row.0).kind() != Kind::Record {
            return Err((path, "E_TYPE"));
        }
        Ok((
            term,
            Read {
                alias: alias.to_owned(),
                source: (source, bound),
                row,
            },
        ))
    }

    pub(super) fn parameter_field(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
        local: Operand,
        facts: &mut Expression<'a>,
    ) -> Result<Operand, (&'a Value, &'static str)> {
        let Operand::Applied(_, term) = local else {
            if local == Operand::Pending {
                return Ok(Operand::Pending);
            }
            return Err((at, "E_TYPE"));
        };
        if nodes(at).count() > 2 && self.optional_payload(term).is_some() {
            return Err((at, "E_NATIVE_REPORT_UNSUPPORTED"));
        }
        let source = self.endpoint(term, env, false).ok_or((at, "E_TYPE"))?;
        let row = self.resource_record(source).ok_or((at, "E_TYPE"))?;
        let read = Read {
            alias: first_text(at).unwrap_or_default().to_owned(),
            source,
            row,
        };
        let result = self.row_operand(
            id,
            env,
            at,
            &read,
            &mut facts.sources,
            &mut facts.query_paths,
        )?;
        let term = self.session.store.intern(Term::Bound {
            symbol: source.0,
            environment: source.1,
            category: Category::Target,
        });
        facts.sources.push((at, term));
        Ok(result)
    }

    pub(super) fn row_operand(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
        read: &Read,
        sources: &mut Vec<(&'a Value, TermId)>,
        paths: &mut BTreeMap<usize, (TermId, EnvironmentId)>,
    ) -> Result<Operand, (&'a Value, &'static str)> {
        let g = self.session.core.grammar();
        let key = (id, env, std::ptr::from_ref(at) as usize);
        let mut parts = nodes(at).skip(1);
        let Some(step) = parts.next() else {
            if self.selected {
                self.retained.references.insert(key, read.source);
            }
            return Ok(Operand::Row(read.source.0, read.source.1));
        };
        let mut row = read.row;
        let mut step = step;
        loop {
            if first_text(step) != Some(".") {
                return Err((step, "E_NATIVE_REPORT_UNSUPPORTED"));
            }
            let name = g
                .first(step, "name")
                .and_then(first_text)
                .ok_or((step, "E_MEMBER"))?;
            let members = self
                .session
                .core
                .symbol(row.0)
                .members()
                .ok_or((step, "E_TYPE"))?;
            let field = self
                .session
                .core
                .names(members)
                .get(name)
                .ok_or((step, "E_MEMBER"))?;
            let term = self.field_term(id, row, name).ok_or((step, "E_MEMBER"))?;
            let decl = self
                .session
                .core
                .symbol(field)
                .origin
                .node()
                .ok_or((step, "E_TYPE"))?;
            // A name in a deletion or inverse path is not a field modifier.
            let modifiers = g.first(decl, "field_block").unwrap_or(decl);
            let optional =
                crate::cst::child_tokens(modifiers).any(|token| token.text == "optional");
            let Some(next) = parts.next() else {
                if self.selected {
                    self.retained.references.insert(key, read.source);
                    self.retained.projections.insert(key, (field, false));
                }
                // A required relationship may name its resource directly. In
                // comparisons use the identity of that exact selected row.
                if self
                    .session
                    .store
                    .category(self.session.store.unalias(term))
                    == Some(Category::Target)
                    && g.is(decl, "relationship_decl")
                    && !optional
                    && let Some((target, frame)) = self.endpoint(term, row.1, true)
                {
                    return Ok(Operand::Row(target, frame));
                }
                paths.insert(key.2, (term, row.1));
                return self.runtime_operand(term, row.1).ok_or((step, "E_TYPE"));
            };
            // Crossing an absent relationship needs separate presence evidence.
            if self.optional_payload(term).is_some() || optional {
                return Err((step, "E_NATIVE_REPORT_UNSUPPORTED"));
            }
            let target = self
                .endpoint(term, row.1, g.is(decl, "relationship_decl"))
                .ok_or((step, "E_TYPE"))?;
            row = self.resource_record(target).ok_or((step, "E_TYPE"))?;
            let source = self.session.store.intern(Term::Bound {
                symbol: target.0,
                environment: target.1,
                category: Category::Target,
            });
            sources.push((step, source));
            step = next;
        }
    }
}
