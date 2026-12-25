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
            // A non-integral bound triggers the unsupported-token check
            // before the ordinary read dependency can be recorded.
            if self.session.core.symbol(id).kind() == Kind::Question
                && crate::cst::has_token(clause, "bounded")
                && !positive_bound(clause)
                && self.concrete(id, env)
                && self.live_selection(id, env, clause, params)
            {
                self.check_live_bound(id);
                return;
            }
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
                if self.selected
                    || self
                        .prove_selection(id, env, clause, path, alias, params)
                        .is_none()
                {
                    self.obligation(id, path, "selection", None, fact);
                }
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
            if let Err((site, message)) = self.join_row(id, env, join, &mut rows) {
                self.fail(id, site, "E_COLLECTION_JOIN", message);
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
        if let Some(body) = g.first(at, "read_body") {
            for filter in g.named(body, "filter_section") {
                if let Some(block) = g.first(filter, "condition_block") {
                    expressions.extend(nodes(block).map(|expr| (expr, true)));
                }
            }
        }
        if let Some(condition) = after_token(clause, "where") {
            expressions.push((condition, true));
        }
        if let Some(show) = g.first(clause, "projections") {
            let mut labels = HashSet::new();
            for item in g.named(show, "projection_item") {
                if (source_query || rows.len() > 1) && !self.unique_query_label(item, &mut labels) {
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
            annotations.argument_terms.extend(retained.annotations.argument_terms);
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
        let already_pending = retained.pending;
        match self.runtime_type(id, env, expr, locals, retained) {
            Ok(Operand::Pending) if !self.selected && !already_pending && !condition => {
                let key = std::ptr::from_ref(self.default_atom(expr)) as usize;
                if let Some(&(term, frame)) = retained.query_paths.get(&key)
                    && self.public_identity_member(term, frame).is_some()
                {
                    // Direct projection of a declared identity needs no choice
                    // of actual provider. A computed expression still does.
                    retained.pending = false;
                }
            }
            Ok(t)
                if condition
                    && t != Operand::Pending
                    && t.symbol() != self.session.core.intrinsic("Boolean") =>
            {
                self.fail(id, expr, "E_TYPE", "expected a Boolean query condition");
            }
            Ok(_) => {}
            Err((_, "pending")) => retained.pending = true,
            Err((site, "E_TYPE")) if self.session.core.grammar().is(site, "comparison") => {
                self.fail(id, site, "E_TYPE", "query comparison requires compatible operand types, including nominal types and selected component identities");
            }
            Err((site, code)) => self.fail(id, site, code, retained.operator_error.take().as_deref().unwrap_or("invalid query expression")),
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
        if (facts.operation_condition || nodes(at).count() > 2) && self.optional_payload(term).is_some() {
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
            // A component formal has no selected resource identity. Inspect
            // its public contract only for a terminal, scalar guard field.
            if !self.selected && self.session.core.symbol(id).kind() == Kind::Operation
                && self.session.store.contains_dependent(term)
                && let Some(member) = self.query_identity_target(term)
                && let Some((_, resource, _, _)) = self.query_contract_relation(member, row.1)
                && self.session.core.symbol(resource.0).kind() == Kind::Target
                && !self.session.core.symbol(resource.0).is_keyless_resource()
            {
                let contract = self.resource_record(resource).ok_or((step, "E_TYPE"))?;
                if parts.next().is_some() || first_text(next) != Some(".") {
                    return Err((next, "pending"));
                }
                let label = g.first(next, "name").and_then(first_text).ok_or((next, "E_MEMBER"))?;
                let field = self.field_term(id, contract, label).ok_or((next, "E_MEMBER"))?;
                let value = self.runtime_operand(field, contract.1).ok_or((next, "pending"))?;
                if !value.symbol().is_some_and(|s| {
                    matches!(self.session.core.symbol(s).kind(), Kind::BuiltinType | Kind::Intent)
                }) || self.carrier(id, value, contract.1).symbol() != self.session.core.intrinsic("Integer") {
                    return Err((next, "pending"));
                }
                return Ok(value);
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

impl<'a> Library<'a> {
    fn unique_query_label(&self, item: &'a Value, labels: &mut HashSet<&'a str>) -> bool {
        self.session
            .core
            .grammar()
            .first(item, "path")
            .is_some_and(|label| {
                nodes(label).count() == 1
                    && first_text(label).is_some_and(|name| labels.insert(name))
            })
    }

    // A promised identity is well formed only for a keyed public resource.
    // Keep its symbolic receiver: two formals can have the same contract.
    pub(in crate::resolved_graph::build::library::analysis) fn public_identity_member(
        &mut self,
        term: TermId,
        env: EnvironmentId,
    ) -> Option<(TermId, SymbolId)> {
        let member = self.query_identity_target(term)?;
        let Term::Member { receiver, .. } = *self.session.store.term(member) else {
            return None;
        };
        let id = self.public_constraint_member(member, env)?;
        let target = self.session.core.symbol(id);
        (target.kind() == Kind::Target
            && !target.is_keyless_resource()
            && target.formals.is_empty())
        .then_some((receiver, id))
    }

    pub(in crate::resolved_graph::build::library::analysis) fn query_identity_target(&self, term: TermId) -> Option<TermId> {
        let (family, args) = self.builtin_application(term)?;
        if Some(family) != self.session.core.intrinsic("identity")
            || self.session.store.len(args) != 1
        {
            return None;
        }
        self.session.store.element(args, 0)
    }

    // Resolve a member of the formal's contract for inspection only. A
    // concrete public creation has its own selected frame. The caller must
    // still compare the symbolic receivers before comparing two resources.
    pub(in crate::resolved_graph::build::library::analysis) fn query_contract_relation(
        &mut self,
        term: TermId,
        env: EnvironmentId,
    ) -> Option<(TermId, rows::Row, SymbolId, TermId)> {
        let store = &self.session.store;
        let Term::Member { receiver, name } = *store.term(term) else {
            return None;
        };
        let member = store.name_text(name).to_owned();
        let (root, creation) = match *store.term(receiver) {
            Term::Member { receiver, name } => (receiver, Some(store.name_text(name).to_owned())),
            _ => (receiver, None),
        };
        let Term::Variable { symbol, .. } = *store.term(root) else {
            return None;
        };
        let Entity::Formal(formal) = &self.session.core.symbol(symbol).entity else {
            return None;
        };
        let (site, scope) = (formal.constraint?, formal.constraint_scope);
        let contract = self.session.resolve_scheduled(site, scope, env).ok()?;
        let contract = self.session.store.unalias(contract);
        let nominal = match *self.session.store.term(contract) {
            Term::Surface(inner) if creation.is_some() => inner,
            _ => contract,
        };
        let Term::Nominal { symbol, .. } = *self.session.store.term(nominal) else {
            return None;
        };
        let module = self.session.core.symbol(symbol);
        if module.kind() != Kind::Module
            || !module.formals.is_empty()
            || !matches!(
                self.session.core.scope(module.scope).role,
                ScopeRole::File(_)
            )
        {
            return None;
        }
        let empty = self.session.store.empty_environment();
        let (target, frame) = if let Some(name) = creation {
            let instance = self.public_constraint_member(receiver, env)?;
            if self.session.core.symbol(instance).kind() != Kind::Instance {
                return None;
            }
            let component = self
                .session
                .executable_member(contract, site, scope, env, &name)
                .ok()?;
            if !matches!(self.session.store.term(component), Term::Component { .. }) {
                return None;
            }
            let resource = self
                .session
                .executable_member(component, site, scope, env, &member)
                .ok()?;
            if self.session.store.contains_dependent(resource) {
                return None;
            }
            self.row(resource, empty)?
        } else {
            (self.public_constraint_member(term, env)?, empty)
        };
        let decl = self.session.core.symbol(target);
        if !matches!(decl.kind(), Kind::Target | Kind::Source)
            || decl.visibility != crate::declarations::kinds::Visibility::Public
            || !decl.formals.is_empty()
        {
            return None;
        }
        Some((receiver, (target, frame), symbol, contract))
    }

    // Restrict the proof to direct paths and equalities. Reuse row_operand for
    // relationship and optional handling. Unsupported shapes stay pending.
    fn contract_operand(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        path: &'a Value,
        read: &Read,
    ) -> Option<Operand> {
        let path = self.default_atom(path);
        if !self.session.core.grammar().is(path, "path")
            || first_text(path)? != read.alias
            || nodes(path).count() > 2
            || (nodes(path).count() == 1
                && self.session.core.symbol(read.source.0).kind() == Kind::Source)
        {
            return None;
        }
        let operand = self
            .row_operand(id, env, path, read, &mut Vec::new(), &mut BTreeMap::new())
            .ok()?;
        (!self.open_operand(operand)).then_some(operand)
    }

    fn prove_selection(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        clause: &'a Value,
        path: &'a Value,
        alias: &str,
        params: &[(String, TermId)],
    ) -> Option<()> {
        let query = self.session.core.symbol(id);
        let scope = query.scope;
        let g = self.session.core.grammar();
        if !g.is(clause, "query_clauses")
            || g.first(clause, "join_clause").is_some()
            || g.first(
                g.first(query.origin.node()?, "read_body")?,
                "authority_section",
            )
            .is_some()
            || params.iter().any(|(n, _)| n == alias || n == "row")
        {
            return None;
        }
        let source = self.session.resolve_scheduled(path, scope, env).ok()?;
        let (receiver, source, ..) = self.query_contract_relation(source, env)?;
        let row = self.resource_record(source)?;
        if self.session.core.symbol(row.0).kind() != Kind::Record {
            return None;
        }
        let read = Read {
            alias: alias.into(),
            source,
            row,
        };
        enum Input {
            Identity(Read),
            Scalar(Operand),
        }
        let mut inputs = BTreeMap::new();
        for (name, ty) in params {
            let input = if self.session.store.contains_dependent(*ty) {
                let member = self.query_identity_target(*ty)?;
                let (owner, source, ..) = self.query_contract_relation(member, env)?;
                let resource = self.session.core.symbol(source.0);
                if owner != receiver
                    || resource.kind() != Kind::Target
                    || resource.is_keyless_resource()
                {
                    return None;
                }
                let row = self.resource_record(source)?;
                if self.session.core.symbol(row.0).kind() != Kind::Record {
                    return None;
                }
                Input::Identity(Read {
                    alias: name.clone(),
                    source,
                    row,
                })
            } else {
                let operand = self.runtime_operand(*ty, env)?;
                let Operand::Known(s) = operand else {
                    return None;
                };
                if self.session.core.symbol(s).kind() != Kind::BuiltinType {
                    return None;
                }
                Input::Scalar(operand)
            };
            if inputs.insert(name.as_str(), input).is_some() {
                return None;
            }
        }
        if let Some(condition) = after_token(clause, "where") {
            if !g.is(condition, "boolean_sequence") {
                return None;
            }
            for cmp in nodes(condition) {
                if g.is(cmp, "boolean_operator") && first_text(cmp) == Some("and") {
                    continue;
                }
                if !g.is(cmp, "comparison")
                    || !crate::cst::child_tokens(cmp)
                        .map(|t| t.text.as_str())
                        .eq(["=="])
                {
                    return None;
                }
                let mut sides = nodes(cmp);
                let actual = self.contract_operand(id, env, sides.next()?, &read)?;
                let rhs = self.default_atom(sides.next()?);
                if sides.next().is_some() || !g.is(rhs, "path") {
                    return None;
                }
                let expected = match inputs.get(first_text(rhs)?)? {
                    Input::Identity(other) => self.contract_operand(id, env, rhs, other)?,
                    Input::Scalar(value) if nodes(rhs).count() == 1 => *value,
                    _ => return None,
                };
                if !self.compatible(actual, expected) {
                    return None;
                }
            }
        }
        let source_query = self.session.core.symbol(source.0).kind() == Kind::Source;
        let mut labels = HashSet::new();
        for (section, item) in [
            ("projections", "projection_item"),
            ("ordering", "ordered_expr"),
        ] {
            if let Some(body) = g.first(clause, section) {
                for site in g.named(body, item) {
                    let value = if section == "ordering" {
                        nodes(site).next()?
                    } else {
                        if source_query && !self.unique_query_label(site, &mut labels) {
                            return None;
                        }
                        nodes(site).last()?
                    };
                    self.contract_operand(id, env, value, &read)?;
                }
            }
        }
        Some(())
    }
}

impl<'a> Library<'a> {
    // Composite selections can be unsupported before a read dependency
    // is published. Resolve only the branch sources to classify that failure.
    pub(in crate::resolved_graph::build::library) fn live_composite(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        block: &'a Value,
        params: &[(String, TermId)],
    ) -> bool {
        let g = self.session.core.grammar();
        let Some(composite) = g
            .first(block, "query_union")
            .or_else(|| crate::cst::has_token(block, "first_of").then_some(block))
        else {
            return false;
        };
        if !self.concrete(id, env) {
            return false;
        }
        for selection in g.named(composite, "query_selection") {
            if self.live_selection(id, env, selection, params) {
                self.check_live_bound(id);
                return true;
            }
        }
        false
    }

    fn live_selection(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        selection: &'a Value,
        params: &[(String, TermId)],
    ) -> bool {
        let Some(expr) = nodes(selection).next() else {
            return false;
        };
        if params
            .iter()
            .any(|(name, _)| first_text(self.default_atom(expr)) == Some(name.as_str()))
        {
            return false;
        }
        let scope = self.session.core.symbol(id).scope;
        self.session
            .resolve_scheduled(expr, scope, env)
            .ok()
            .and_then(|term| self.row(term, env))
            .is_some_and(|(source, _)| {
                matches!(
                    self.session.core.symbol(source).kind(),
                    Kind::Source | Kind::View
                )
            })
    }

    pub(in crate::resolved_graph::build::library::analysis) fn check_live_bound(
        &mut self,
        id: SymbolId,
    ) {
        let g = self.session.core.grammar();
        let Some(body) = self
            .session
            .core
            .symbol(id)
            .origin
            .node()
            .and_then(|at| g.first(at, "read_body"))
        else {
            return;
        };
        let block = g.first(body, "query_block").unwrap_or(body);
        if crate::cst::has_token(block, "first_of") || g.first(block, "query_union").is_some() {
            self.fail(
                id,
                body,
                "E_COLLECTION_LIVE_BOUND",
                "composite live collection reads are not admitted",
            );
            return;
        }
        let selection = g
            .first(block, "query_selection")
            .or_else(|| g.first(block, "query_clauses"));
        if !selection.is_some_and(positive_bound) {
            self.fail(
                id,
                body,
                "E_COLLECTION_LIVE_BOUND",
                "live collection reads require a positive bounded limit",
            );
        }
    }
}

fn positive_bound(site: &Value) -> bool {
    let mut tokens = crate::cst::child_tokens(site);
    tokens.any(|token| token.text == "bounded")
        && tokens.next().is_some_and(|n| {
            n.text.bytes().all(|b| b.is_ascii_digit()) && n.text.bytes().any(|b| b != b'0')
        })
}
