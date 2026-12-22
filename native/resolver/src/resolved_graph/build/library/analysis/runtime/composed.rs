//! Compose runtime results without evaluating a provider or scheduling a
//! runtime argument as a constant. All caches are local to the selection.
use super::*;
use crate::declarations::references::{Step, spine};
type Fields = BTreeMap<String, TermId>;
type Checked<'a, T> = Result<T, (&'a Value, &'static str)>;

impl<'a> Library<'a> {
    // Visit sibling dependencies in postorder. An explicit annotation must
    // not short-circuit cycle detection or hide an invalid body.
    pub(in crate::resolved_graph::build::library) fn check_derived(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
    ) {
        let mut todo = vec![(id, false)];
        let mut active = HashSet::new();
        while let Some((current, finish)) = todo.pop() {
            if self.derived.results.contains_key(&(current, env)) {
                continue;
            }
            let symbol = self.session.core.symbol(current);
            let site = symbol.origin.node().unwrap();
            if finish {
                active.remove(&current);
                self.derived.results.insert((current, env), None);
                self.derived_body(current, env);
                continue;
            }
            if !active.insert(current) {
                self.fail(
                    current,
                    site,
                    "E_COLLECTION_CYCLE",
                    "cyclic derived dependency",
                );
                continue;
            }
            todo.push((current, true));
            let mut nodes_left: Vec<_> = after_token(site, "=").into_iter().collect();
            while let Some(part) = nodes_left.pop() {
                if self.session.core.grammar().is(part, "path")
                    && nodes(part).count() == 1
                    && let Some(child) =
                        first_text(part).and_then(|n| self.session.core.names(symbol.scope).get(n))
                    && self.session.core.symbol(child).kind() == Kind::Derived
                    && calls::host_body(&self.session, child).is_none()
                {
                    todo.push((child, false));
                }
                nodes_left.extend(nodes(part));
            }
        }
    }

    pub(super) fn open_operand(&self, op: Operand) -> bool {
        matches!(op, Operand::Pending | Operand::NumericChoice)
            || matches!(op,Operand::Applied(_,t) if self.session.store.contains_dependent(t))
    }

    // Keep fixed outer constructors even when their payloads are unknown.
    pub(super) fn composed_operand(&mut self, t: TermId, env: EnvironmentId) -> Option<Operand> {
        let t = self.open_alias_target(t);
        let value = self.derived_operand(t, env)?;
        if value == Operand::Pending
            && let Some((symbol, _)) = self.builtin_application(t)
            && ["optional", "list", "set", "object"]
                .iter()
                .any(|n| self.session.core.intrinsic(n) == Some(symbol))
        {
            return Some(Operand::Applied(symbol, t));
        }
        Some(value)
    }

    // Pending applications have no published selection. A fixed transparent
    // type alias can still expose its outer constructor. Bind only the
    // already admitted fixed arguments and inspect its checked target.
    fn open_alias_target(&mut self, mut term: TermId) -> TermId {
        let mut seen = HashSet::new();
        while !self.selected && self.session.store.contains_dependent(term) {
            let store = &self.session.store;
            let t = store.unalias(term);
            if let Term::Declared {
                transparent: true,
                target,
                ..
            } = *store.term(t)
            {
                term = target;
                continue;
            }
            let Term::PendingApplication { family, segments } = store.term(t) else {
                break;
            };
            let [crate::templates::Segment::Known(args)] = segments.as_slice() else {
                break;
            };
            let Term::Family {
                symbol,
                environment,
                ..
            } = *store.term(*family)
            else {
                break;
            };
            let core = &self.session.core;
            let owner = core.symbol(symbol);
            // I[I[T]] revisits the family, but not the application. Growing
            // cycles can keep producing new terms, so bound expansion too.
            if !matches!(owner.kind(),Kind::Type|Kind::NameAlias)
                || seen.len() >= self.limit
                || !seen.insert(t)
                || owner.formals.len()!=store.len(*args)
                || owner.formals.iter().any(|&formal| {
                    !matches!(&core.symbol(formal).entity, Entity::Formal(f)
                        if f.role == FormalRole::Tagged(ParameterKind::Type) && f.constraint.is_none())
                })
                || core.symbols().any(|(_,s)| {
                    s.name==owner.name && s.origin.node().is_some_and(|n|core.grammar().is(n,"specialization_decl"))
                })
            {
                break;
            }
            let Some(site) = owner.origin.node() else {
                break;
            };
            if descendant_tokens(site).any(|token| token.text == "requires") {
                break;
            }
            let Some(body) = after_token(site, "=") else {
                break;
            };
            let scope = owner.members().unwrap_or(owner.scope);
            let bindings = owner
                .formals
                .iter()
                .copied()
                .zip(store.elements(*args))
                .collect();
            let bound = self
                .session
                .store
                .owned_environment(environment, symbol, bindings);
            let Ok(target) = self.session.resolve_scheduled(body, scope, bound) else {
                break;
            };
            term = target;
        }
        term
    }

    pub(super) fn compatible_applications(&self, a: TermId, b: TermId) -> bool {
        let store = &self.session.store;
        if self.selected || !(store.contains_dependent(a) || store.contains_dependent(b)) {
            return store.equivalent(a, b);
        }
        let mut todo = vec![(a, b)];
        let mut seen = HashSet::new();
        while let Some((left, right)) = todo.pop() {
            if !seen.insert((left, right)) || store.equivalent(left, right) {
                continue;
            }
            if !(store.contains_dependent(left) || store.contains_dependent(right)) {
                return false;
            }
            if self.open_constructor(left) || self.open_constructor(right) {
                continue;
            }
            let (Some((l, la)), Some((r, ra))) = (
                self.builtin_application(left),
                self.builtin_application(right),
            ) else {
                return false;
            };
            if l != r || store.len(la) != store.len(ra) {
                return false;
            }
            todo.extend(store.elements(la).zip(store.elements(ra)));
        }
        true
    }

    pub(super) fn conditional(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
        locals: &BTreeMap<&str, Operand>,
        facts: &mut Expression<'a>,
    ) -> Checked<'a, Operand> {
        let g = self.session.core.grammar();
        let mut parts = nodes(at);
        let guard = parts.next().ok_or((at, "E_TYPE"))?;
        let yes = parts.next().ok_or((at, "E_TYPE"))?;
        let no = parts.next().ok_or((at, "E_TYPE"))?;
        let condition = self.runtime_type(id, env, guard, locals, facts)?;
        if condition != Operand::Pending
            && condition.symbol() != self.session.core.intrinsic("Boolean")
        {
            return Err((guard, "E_TYPE"));
        }
        let mut inner = locals.clone();
        let test = self.default_atom(guard);
        if let Some(&target) = facts
            .annotations
            .targets
            .get(&(std::ptr::from_ref(test) as usize))
            && self.session.core.symbol(target).kind() == Kind::BuiltinFunction
            && first_text(test) == Some("present")
            && let Some(arg) = g
                .first(test, "postfix_part")
                .and_then(|p| g.first(p, "argument"))
            && let Some(value) = nodes(arg).last().map(|p| self.default_atom(p))
            && g.is(value, "path")
            && nodes(value).count() == 1
            && let Some(name) = first_text(value)
            && let Some(&original) = facts.presence.get(&(std::ptr::from_ref(test) as usize))
        {
            let narrowed = self.optional_operand(original, env).unwrap_or(original);
            inner.insert(name, narrowed);
        }
        let is_empty = |value| {
            let literal = self.default_atom(value);
            g.is(literal, "list_literal") && nodes(literal).next().is_none()
        };
        if is_empty(no) || is_empty(yes) {
            let t = if is_empty(no) {
                self.runtime_type(id, env, yes, &inner, facts)?
            } else {
                self.runtime_type(id, env, no, locals, facts)?
            };
            facts.annotations.unsupported = Some("contextual empty list");
            return match t {
                Operand::Applied(_, ty) if self.list_arm(ty) => Ok(t),
                Operand::Pending => Ok(t),
                _ => Err((at, "E_TYPE")),
            };
        }
        let y = self.runtime_type(id, env, yes, &inner, facts)?;
        let n = self.runtime_type(id, env, no, locals, facts)?;
        if self.compatible(y, n) {
            for (unknown, known, arm) in [(y, n, no), (n, y, yes)] {
                if unknown == Operand::Pending
                    && known.symbol() == self.session.core.intrinsic("Integer")
                    && let Some((token, negative)) = self.number_token(arm)
                    && Self::fits_float(token, negative)
                {
                    return Ok(Operand::NumericChoice);
                }
            }
            return Ok(if y == Operand::Pending { n } else { y });
        }
        for (source, other, literal) in [(y, n, no), (n, y, yes)] {
            if other.symbol() != self.session.core.intrinsic("Integer") {
                continue;
            }
            let Some((token, negative)) = self.number_token(literal) else {
                continue;
            };
            if source.symbol() == self.session.core.intrinsic("Float64")
                && Self::fits_float(token, negative)
            {
                facts.annotations.unsupported = Some("contextual binary64 literal");
                return Ok(source);
            }
            let nominal = match source {
                Operand::Applied(_, t) => Some(t),
                Operand::Known(symbol)
                    if self.session.core.symbol(symbol).kind() == Kind::Intent =>
                {
                    Some(self.session.store.intern(Term::Nominal {
                        symbol,
                        category: Category::Intent,
                    }))
                }
                _ => None,
            };
            if let Some(ty) = nominal
                && self
                    .proven_default(id, literal, self.session.core.symbol(id).scope, env, ty)
                    .is_some()
            {
                facts.annotations.unsupported = Some("contextual exact union literal");
                return Ok(source);
            }
        }
        Err((at, "E_TYPE"))
    }

    pub(super) fn composed_call(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
        locals: &BTreeMap<&str, Operand>,
        facts: &mut Expression<'a>,
    ) -> Checked<'a, Operand> {
        let core = &self.session.core;
        let g = core.grammar();
        let scope = core.symbol(id).scope;
        let name = first_text(at).ok_or((at, "E_NAME"))?;
        let target = core.lookup(name, scope).ok_or((at, "E_NAME"))?;
        let callee = core.symbol(target);
        let step = g.first(at, "postfix_part").ok_or((at, "E_TYPE"))?;
        if nodes(at).count() != 2 || first_text(step) != Some("(") {
            return Err((at, "E_TYPE"));
        }
        let args = g.named(step, "argument").collect::<Vec<_>>();
        let key = std::ptr::from_ref(at) as usize;
        facts.annotations.targets.insert(key, target);
        if callee.kind() == Kind::BuiltinFunction && name == "present" {
            let [arg] = args[..] else {
                return Err((at, "E_ARGUMENT_KIND"));
            };
            if after_token(arg, "=").is_some() {
                return Err((arg, "E_ARGUMENT_KIND"));
            }
            let value = self.runtime_type(
                id,
                env,
                nodes(arg).last().ok_or((arg, "E_TYPE"))?,
                locals,
                facts,
            )?;
            facts.presence.insert(key, value);
            if self.session.core.symbol(id).kind() == Kind::Derived {
                facts.annotations.unsupported = Some("presence guard in derived expression");
            }
            return Ok(Operand::Known(
                self.session.core.intrinsic("Boolean").unwrap(),
            ));
        }
        if callee.kind() != Kind::Host
            || !callee.origin.node().is_some_and(|site| {
                crate::cst::has_token(site, "pure") && crate::cst::has_token(site, "function")
            })
        {
            return Err((at, "E_TYPE"));
        }
        let outer = callee.scope;
        let result = callee
            .declaration()
            .and_then(|d| d.declared_type)
            .ok_or((at, "E_TYPE"))?;
        let shape = self.structural_input(target, env).transpose()?;
        let params = if shape.is_none() {
            self.parameters(target, env)
        } else {
            vec![]
        };
        if args.len() != params.len() + usize::from(shape.is_some()) {
            return Err((at, "E_ARGUMENT_KIND"));
        }
        let mut assigned = HashSet::new();
        for (i, arg) in args.iter().enumerate() {
            let label = after_token(arg, "=").and_then(|_| first_text(arg));
            let body = nodes(arg).last().ok_or((*arg, "E_TYPE"))?;
            let expected = if let Some((name, _)) = &shape {
                if label.is_some_and(|l| l != name) {
                    return Err((*arg, "E_NAME"));
                }
                None
            } else {
                let index = match label {
                    Some(n) => params
                        .iter()
                        .position(|(p, _)| p == n)
                        .ok_or((*arg, "E_NAME"))?,
                    None => i,
                };
                if !assigned.insert(index) {
                    return Err((*arg, "E_DUPLICATE"));
                }
                Some(params[index].1)
            };
            let atom = self.default_atom(body);
            if is_call(&self.session, atom)
                && let Some(query) =
                    first_text(atom).and_then(|n| self.session.core.lookup(n, scope))
                && self.session.core.symbol(query).kind() == Kind::Query
            {
                self.query_argument(
                    id,
                    env,
                    atom,
                    query,
                    locals,
                    facts,
                    expected,
                    shape.as_ref().map(|(_, fields)| fields),
                )?;
                continue;
            }
            let term = expected.ok_or((*arg, "E_ARGUMENT_KIND"))?;
            // A runtime sibling does not remove constant diagnostics. Apply the
            // same per-argument admission as for a direct host call.
            if !self.runtime_argument(body, scope)
                && let Some(Err(error)) = self.default_value(body, scope, env, term)
            {
                self.record(id, error);
                return Err((*arg, "E_ARGUMENT_KIND"));
            }
            let ty = self
                .composed_operand(term, env)
                .ok_or((*arg, "E_ARGUMENT_KIND"))?;
            let actual = self.runtime_type(id, env, body, locals, facts)?;
            facts.pending |= self.open_operand(ty);
            let carrier = self.carrier_for_call(id, actual, env);
            if !self.assignable(actual, ty, env) && !self.compatible(carrier, ty) {
                return Err((*arg, "E_ARGUMENT_KIND"));
            }
        }
        let term = self
            .checked_term(id, result, outer, env)
            .ok_or((at, "E_TYPE"))?;
        facts.rule_calls.push((target, at, step));
        facts.annotations.call_results.insert(key, term);
        self.composed_operand(term, env).ok_or((at, "E_TYPE"))
    }

    fn runtime_argument(
        &self,
        body: &'a Value,
        scope: crate::declarations::model::ScopeId,
    ) -> bool {
        let core = &self.session.core;
        let mut todo = vec![body];
        while let Some(node) = todo.pop() {
            if core.grammar().is(node, "path")
                && (is_call(&self.session, node)
                    || first_text(node)
                        .and_then(|n| core.lookup(n, scope))
                        .is_some_and(|s| {
                            matches!(
                                core.symbol(s).kind(),
                                Kind::Derived | Kind::Field | Kind::Value
                            )
                        }))
            {
                return true;
            }
            todo.extend(nodes(node));
        }
        false
    }

    // Ordinary direct calls still use call_sites for admission and usage.
    // Their declared result is available independently of visitation order.
    pub(super) fn sibling_result(&mut self, id: SymbolId, env: EnvironmentId) -> Option<Operand> {
        if let Some(&result) = self.derived.results.get(&(id, env)) {
            return result;
        }
        let site = calls::host_body(&self.session, id)?;
        let core = &self.session.core;
        let sym = core.symbol(id);
        let call = spine(core.grammar(), site).ok()??;
        if call.steps.len() != 1 {
            return None;
        }
        let host = core.symbol(core.lookup(call.name?, sym.scope)?);
        let term = self.checked_term(id, host.declaration()?.declared_type?, host.scope, env)?;
        self.composed_operand(term, env)
    }

    fn carrier_for_call(&mut self, id: SymbolId, value: Operand, env: EnvironmentId) -> Operand {
        if value
            .symbol()
            .is_some_and(|s| self.session.core.symbol(s).kind() == Kind::Intent)
        {
            self.carrier(id, value, env)
        } else {
            value
        }
    }
    // A projection list is a structural host parameter. Its field names are
    // labels, never references to declarations in the caller's scope.
    pub(in crate::resolved_graph::build::library) fn structural_input(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
    ) -> Option<Checked<'a, (String, Fields)>> {
        let core = &self.session.core;
        let g = core.grammar();
        let sym = core.symbol(id);
        let scope = sym.scope;
        if sym.kind() != Kind::Host {
            return None;
        }
        let params = g.first(sym.origin.node()?, "parameters")?;
        let mut items = g.named(params, "parameter");
        let param = items.next()?;
        if items.next().is_some() {
            return None;
        }
        let ty = after_token(param, ":")?;
        let path = spine(g, ty).ok()??;
        let [Step::Bracket { arguments, .. }] = &path.steps[..] else {
            return None;
        };
        let [item] = arguments[..] else {
            return None;
        };
        let record = self.default_atom(item);
        if path.name? != "list"
            || core.lookup(path.name?, scope) != core.intrinsic("list")
            || !g.is(record, "structural_type")
        {
            return None;
        }
        self.retained
            .runtime
            .entry((id, env))
            .or_default()
            .unsupported = Some("structural host parameter");
        let mut fields = Fields::new();
        if nodes(param).count() != 2 || crate::cst::has_token(param, "bounded") {
            self.fail(
                id,
                param,
                "E_TYPE",
                "unsupported structural parameter modifiers",
            );
            return Some(Err((param, "E_TYPE")));
        }
        for field in g.named(record, "field_decl") {
            let name = first_text(field)?;
            let site = after_token(field, ":")?;
            let Some(t) = self.checked_term(id, site, scope, env) else {
                return Some(Err((site, "E_TYPE")));
            };
            if g.first(field, "field_modifier").is_some()
                || self.composed_operand(t, env).is_none()
                || fields.insert(name.to_owned(), t).is_some()
            {
                self.fail(id, field, "E_TYPE", "invalid structural field");
                return Some(Err((field, "E_TYPE")));
            }
        }
        Some(Ok((first_text(param)?.to_owned(), fields)))
    }

    fn query_argument(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
        query: SymbolId,
        locals: &BTreeMap<&str, Operand>,
        facts: &mut Expression<'a>,
        expected: Option<TermId>,
        shape: Option<&Fields>,
    ) -> Checked<'a, ()> {
        let g = self.session.core.grammar();
        let step = g.first(at, "postfix_part").ok_or((at, "E_TYPE"))?;
        if nodes(at).count() != 2 || first_text(step) != Some("(") {
            return Err((at, "E_TYPE"));
        }
        let params = self.parameters(query, env);
        let args = g.named(step, "argument").collect::<Vec<_>>();
        if params.len() != args.len() {
            return Err((at, "E_ARGUMENT_KIND"));
        }
        for (arg, (name, term)) in args.iter().zip(params) {
            let site = nodes(arg).last().ok_or((*arg, "E_TYPE"))?;
            let scope = self.session.core.symbol(id).scope;
            if !self.runtime_argument(site, scope)
                && let Some(Err(error)) = self.default_value(site, scope, env, term)
            {
                self.record(id, error);
                return Err((*arg, "E_ARGUMENT_KIND"));
            }
            let actual = self.runtime_type(id, env, site, locals, facts)?;
            let required = self.composed_operand(term, env).ok_or((*arg, "E_TYPE"))?;
            facts.pending |= self.open_operand(required);
            if (after_token(arg, "=").is_some() && first_text(arg) != Some(name.as_str()))
                || !self.assignable(actual, required, env)
            {
                return Err((*arg, "E_ARGUMENT_KIND"));
            }
        }
        // Query clauses are also checked in their own visit. Only a single
        // from/show with a whole row or named direct projections has a known
        // list shape here. Retain the exact query selection for this use.
        facts.annotations.unsupported = Some("derived query argument");
        facts
            .annotations
            .targets
            .insert(std::ptr::from_ref(at) as usize, query);
        let fail = (at, "E_ARGUMENT_KIND");
        let body = g
            .first(
                self.session.core.symbol(query).origin.node().ok_or(fail)?,
                "read_body",
            )
            .ok_or(fail)?;
        let clause = g.first(body, "query_clauses").ok_or(fail)?;
        let path = g.first(clause, "path").ok_or(fail)?;
        let alias = g
            .first(clause, "name")
            .and_then(first_text)
            .unwrap_or("row");
        let (_, read) = match self.read_source(query, env, path, alias) {
            Err((_, "pending")) if !self.selected => {
                facts.pending = true;
                return Ok(());
            }
            other => other.map_err(|_| fail)?,
        };
        let items = g
            .named(
                g.first(clause, "projections").ok_or(fail)?,
                "projection_item",
            )
            .collect::<Vec<_>>();
        if let Some(fields) = shape {
            let mut seen = HashSet::new();
            for item in &items {
                let head = g.first(item, "path").ok_or(fail)?;
                let name = first_text(head).ok_or(fail)?;
                if nodes(head).count() != 1 || !seen.insert(name) {
                    return Err(fail);
                }
                let rhs = self.default_atom(after_token(item, "=").ok_or(fail)?);
                if !g.is(rhs, "path") || nodes(rhs).count() != 2 || first_text(rhs) != Some(alias) {
                    return Err(fail);
                }
                let suffix = nodes(rhs).nth(1).ok_or(fail)?;
                if first_text(suffix) != Some(".") {
                    return Err(fail);
                }
                let field = first_text(g.first(suffix, "name").ok_or(fail)?).ok_or(fail)?;
                let owner = self.session.core.symbol(read.row.0).members().ok_or(fail)?;
                let member = self.session.core.names(owner).get(field).ok_or(fail)?;
                let decl = self.session.core.symbol(member).origin.node().ok_or(fail)?;
                if g.named(decl, "field_modifier")
                    .any(|m| first_text(m) == Some("optional"))
                {
                    return Err(fail);
                }
                let term = self.field_term(query, read.row, field).ok_or(fail)?;
                let actual = self.composed_operand(term, read.row.1).ok_or(fail)?;
                let required = self
                    .composed_operand(*fields.get(name).ok_or(fail)?, env)
                    .ok_or(fail)?;
                facts.pending |= self.open_operand(required) || self.open_operand(actual);
                let carrier = self.carrier_for_call(id, actual, read.row.1);
                if !self.assignable(actual, required, env) && !self.compatible(carrier, required) {
                    return Err(fail);
                }
            }
            if fields.len() != seen.len() {
                return Err(fail);
            }
        } else {
            let [item] = items[..] else {
                return Err(fail);
            };
            if !descendant_tokens(item).map(|t| t.text.as_str()).eq([alias]) {
                return Err(fail);
            }
            let (list, args) = self
                .builtin_application(expected.ok_or(fail)?)
                .ok_or(fail)?;
            let ty = self.session.store.element(args, 0).ok_or(fail)?;
            if Some(list) != self.session.core.intrinsic("list")
                || self.transparent_row(ty, env) != Some(read.row)
            {
                return Err(fail);
            }
        }
        Ok(())
    }
}
