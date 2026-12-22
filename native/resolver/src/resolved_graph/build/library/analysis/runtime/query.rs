//! Check each source in its selection frame, including correlated reads.
//! Projection labels introduce names. Only their right sides read values.
use super::*;

pub(super) struct Read {
    pub(super) alias: String,
    pub(super) source: (SymbolId, EnvironmentId),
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
                "path" | "name" | "boolean_sequence" | "projections" | "ordering" | "join_clause"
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
        let (term, read) = match self.clause_source(id, env, path, alias, true) {
            Ok(source) => source,
            Err((_, "pending")) => {
                self.obligation(id, path, "selection", None, fact);
                return;
            }
            Err((site, code)) => {
                self.fail(
                    id,
                    site,
                    code,
                    "expected a resource or source with a declared row",
                );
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
        // Authority precedes FROM. Only parameters and outer declarations
        // are visible here, never the selected row or any join alias.
        let at = self.session.core.symbol(id).origin.node().unwrap();
        if let Some(body) = g.first(at, "read_body") {
            for authority in g.named(body, "authority_section") {
                let block = g.first(authority, "condition_block").unwrap();
                for expr in nodes(block) {
                    self.query_expression(id, env, expr, true, &locals, &mut retained);
                }
            }
        }
        let mut rows = rows::Rows::new();
        let source_query = self.session.core.symbol(read.source.0).kind() == Kind::Source;
        rows.insert(alias, read.row);
        retained.read = Some(read);
        for join in g.named(clause, "join_clause") {
            let path = g.first(join, "path").unwrap();
            let name = g.first(join, "name").and_then(first_text).unwrap();
            let head = first_text(path).unwrap();
            if locals.contains_key(head)
                || rows.contains_key(head)
                || name == "row"
                || locals.contains_key(name)
            {
                self.fail(id, join, "E_COLLECTION_ALIAS", "conflicting join binding");
                return;
            }
            if self.join_row(id, env, join, &mut rows).is_none() {
                self.fail(
                    id,
                    join,
                    "E_COLLECTION_JOIN",
                    "expected a typed equality join covering a unique right key",
                );
                return;
            }
            let Ok((term, joined)) = self.clause_source(id, env, path, name, true) else {
                self.fail(
                    id,
                    path,
                    "E_NATIVE_REPORT_UNSUPPORTED",
                    "unsupported joined relation",
                );
                return;
            };
            self.observe(id, path, "selection", term, env, depth, fact);
            retained.nested.push(joined);
        }
        let mut expressions = vec![];
        if let Some(condition) = after_token(clause, "where") {
            expressions.push((condition, true));
        }
        if let Some(show) = g.first(clause, "projections") {
            let mut labels = HashSet::new();
            for item in g.named(show, "projection_item") {
                if (source_query || rows.len() > 1)
                    && !g.first(item, "path").is_some_and(|label| {
                        nodes(label).count() == 1
                            && first_text(label).is_some_and(|name| labels.insert(name))
                    })
                {
                    self.fail(
                        id,
                        item,
                        "E_COLLECTION_PROJECTION",
                        "expected distinct output fields",
                    );
                    return;
                }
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
            self.query_expression(id, env, expr, condition, &locals, &mut retained);
        }
        for (site, term) in retained.sources {
            self.observe(id, site, "selection", term, env, depth, fact);
        }
        if retained.pending {
            self.obligation(id, clause, "selection", None, fact);
        }
        if self.selected {
            let annotations = self.retained.runtime.entry((id, env)).or_default();
            if rows.len() > 1 {
                // The graph importer only knows the FROM alias. Publishing
                // unbound ON operands would lose the checked join identity.
                annotations.unsupported = Some("query join alias publication");
            }
            annotations.targets.extend(retained.annotations.targets);
            annotations.strings.extend(retained.annotations.strings);
            annotations.types.extend(retained.annotations.types);
            annotations
                .call_results
                .extend(retained.annotations.call_results);
        }
    }

    pub(super) fn query_call(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
        locals: &BTreeMap<&str, Operand>,
        facts: &mut Expression<'a>,
    ) -> Result<Operand, (&'a Value, &'static str)> {
        let scope = self.session.core.symbol(id).scope;
        let mut parts = nodes(at);
        let head = parts.next().ok_or((at, "E_NAME"))?;
        // This admission path covers declared pure functions only.
        if first_text(head)
            .and_then(|name| self.session.core.lookup(name, scope))
            .is_some_and(|symbol| self.session.core.symbol(symbol).kind() == Kind::BuiltinFunction)
        {
            return Err((at, "E_NATIVE_REPORT_UNSUPPORTED"));
        }
        let call = nodes(at).last().ok_or((at, "E_TYPE"))?;
        let mut term = self
            .checked_term(id, head, scope, env)
            .ok_or((head, "E_NAME"))?;
        for step in parts.take_while(|p| !std::ptr::eq(*p, call)) {
            if first_text(step) != Some(".") {
                return Err((step, "E_NATIVE_REPORT_UNSUPPORTED"));
            }
            let name = nodes(step)
                .next()
                .and_then(first_text)
                .ok_or((step, "E_MEMBER"))?;
            term = self
                .session
                .executable_member(term, step, scope, env, name)
                .map_err(|_| (step, "E_MEMBER"))?;
        }
        let (target, bound) = self.row(term, env).ok_or((at, "E_TYPE"))?;
        let host = self.session.core.symbol(target);
        if host.kind() != Kind::Host
            || !host.origin.node().is_some_and(|n| {
                descendant_tokens(n)
                    .take(3)
                    .map(|t| t.text.as_str())
                    .eq(["requires", "pure", "function"])
            })
        {
            return Err((at, "E_TYPE"));
        }
        let outer = host.scope;
        let result = host
            .declaration()
            .and_then(|d| d.declared_type)
            .ok_or((at, "E_TYPE"))?;
        if self.structural_input(target, bound).is_some() {
            return Err((at, "E_NATIVE_REPORT_UNSUPPORTED"));
        }
        let params = self.parameters(target, bound);
        let args = self
            .session
            .core
            .grammar()
            .named(call, "argument")
            .collect::<Vec<_>>();
        if args.len() != params.len() {
            return Err((at, "E_ARGUMENT_KIND"));
        }
        for (arg, (_, expected)) in args.into_iter().zip(params) {
            if after_token(arg, "=").is_some() {
                return Err((arg, "E_NATIVE_REPORT_UNSUPPORTED"));
            }
            let site = self.default_atom(nodes(arg).last().ok_or((arg, "E_ARGUMENT_KIND"))?);
            self.runtime_type(id, env, site, locals, facts)?;
            let (actual, _) = facts
                .query_paths
                .get(&(std::ptr::from_ref(site) as usize))
                .ok_or((site, "E_NATIVE_REPORT_UNSUPPORTED"))?;
            if !self.session.store.equivalent(*actual, expected) {
                return Err((site, "E_ARGUMENT_KIND"));
            }
        }
        let result = self
            .checked_term(id, result, outer, bound)
            .ok_or((at, "E_TYPE"))?;
        let key = std::ptr::from_ref(at) as usize;
        facts.annotations.targets.insert(key, target);
        facts.annotations.call_results.insert(key, result);
        if self.selected {
            self.query_calls.push((target, bound, at, call));
        }
        self.runtime_operand(result, bound).ok_or((at, "E_TYPE"))
    }

    fn query_expression(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        expr: &'a Value,
        condition: bool,
        locals: &BTreeMap<&str, Operand>,
        retained: &mut Expression<'a>,
    ) {
        match self.runtime_type(id, env, expr, locals, retained) {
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

    // File creations have no world inventory. Keep the checked alias and
    // component transitions needed by this use, not the whole file scope.
    pub(in crate::resolved_graph::build::library::analysis) fn checked_graph_source(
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
        self.clause_source(id, env, path, alias, false)
    }

    // Existential reads and structural query arguments retain their
    // resource-only contract. FROM and JOIN may also read declared sources.
    fn clause_source(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        path: &'a Value,
        alias: &str,
        allow_source: bool,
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
            .filter(|_| sym.kind() == Kind::Target || allow_source && sym.kind() == Kind::Source)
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
            // A bare row is an identity operand. Only field reads are
            // addressable on an occurrence without an identity.
            if self
                .session
                .core
                .symbol(read.source.0)
                .is_keyless_resource()
            {
                return Err((at, "E_TYPE"));
            }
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
