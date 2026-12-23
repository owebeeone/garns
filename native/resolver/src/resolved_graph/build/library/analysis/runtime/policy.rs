//! Field modifiers share a declaration frame, including the modifiers
//! nested in relationship and use blocks.
use super::*;
use crate::declarations::references::{Step, spine};

impl<'a> Library<'a> {
    pub(super) fn policy_input(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
        name: &str,
    ) -> Result<Operand, (&'a Value, &'static str)> {
        let core = &self.session.core;
        let scope = core.symbol(id).scope;
        let (term, env) = if let Some(target) = core.lookup(name, scope) {
            let source = core.symbol(target);
            if !matches!(source.kind(), Kind::Field | Kind::Value)
                && !(source.kind() == Kind::Host
                    && source
                        .origin
                        .node()
                        .is_some_and(|n| crate::cst::has_token(n, "context")))
            {
                return Err((at, "E_TYPE"));
            }
            let ty = source
                .declaration()
                .and_then(|d| d.declared_type)
                .ok_or((at, "E_TYPE"))?;
            (
                self.checked_term(id, ty, source.scope, env)
                    .ok_or((at, "E_TYPE"))?,
                env,
            )
        } else {
            // Resource extensions can read their declared row in its
            // selected provider frame without inventing a lexical sibling.
            let ScopeRole::Owned(owner) = core.scope(scope).role else {
                return Err((at, "E_NAME"));
            };
            let owner = core.symbol(owner);
            if owner.kind() != Kind::Target {
                return Err((at, "E_NAME"));
            }
            let ty = owner
                .declaration()
                .and_then(|d| d.declared_type)
                .ok_or((at, "E_NAME"))?;
            let row = self
                .checked_term(id, ty, owner.scope, env)
                .and_then(|t| self.row(t, env))
                .ok_or((at, "E_NAME"))?;
            (self.field_term(id, row, name).ok_or((at, "E_NAME"))?, row.1)
        };
        self.rule_operand(id, term, env)
            .or_else(|| self.runtime_operand(term, env))
            .ok_or((at, "E_TYPE"))
    }

    // Read the result in the signature frame to type the enclosing
    // expression. The executable worklist checks the arguments and retains
    // the call exactly once, including any calls inside its arguments.
    pub(super) fn policy_call_operand(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
        facts: &mut Expression<'a>,
    ) -> Result<Operand, (&'a Value, &'static str)> {
        let core = &self.session.core;
        let path = spine(core.grammar(), at)
            .ok()
            .flatten()
            .ok_or((at, "E_MEMBER"))?;
        let host = path
            .name
            .and_then(|name| core.lookup(name, core.symbol(id).scope))
            .ok_or((at, "E_NAME"))?;
        let source = core.symbol(host);
        if source.kind() != Kind::Host {
            return Err((at, "E_TYPE"));
        }
        let context = source
            .origin
            .node()
            .is_some_and(|n| crate::cst::has_token(n, "context"));
        let (callable, bound) = match path.steps.as_slice() {
            [Step::Runtime { .. }] if !context => (host, env),
            [Step::Member { name, .. }, Step::Runtime { .. }] if context => {
                let ty = source
                    .declaration()
                    .and_then(|d| d.declared_type)
                    .ok_or((at, "E_MEMBER"))?;
                let (owner, bound) = self
                    .checked_term(id, ty, source.scope, env)
                    .and_then(|t| self.row(t, env))
                    .ok_or((at, "E_MEMBER"))?;
                let core = &self.session.core;
                let signature = core.symbol(owner);
                if signature.kind() != Kind::Signature {
                    return Err((at, "E_MEMBER"));
                }
                let member = signature
                    .members()
                    .and_then(|m| core.names(m).get(name))
                    .ok_or((at, "E_MEMBER"))?;
                (member, bound)
            }
            _ => return Err((at, "E_MEMBER")),
        };
        let method = self.session.core.symbol(callable);
        let site = method
            .declaration()
            .and_then(|d| d.declared_type)
            .ok_or((at, "E_TYPE"))?;
        let actual = self
            .checked_term(id, site, method.scope, bound)
            .ok_or((at, "E_TYPE"))?;
        facts.policy_calls.push((at, Some(actual)));
        self.rule_operand(id, actual, bound)
            .or_else(|| self.runtime_operand(actual, bound))
            .ok_or((at, "E_TYPE"))
    }

    // Leave constant collections on their existing contextual path. A row
    // input or executable slot needs element-by-element runtime admission.
    pub(in crate::resolved_graph::build::library::analysis) fn policy_inputs(&self, scope: ScopeId, root: &'a Value) -> (bool, bool) {
        let core = &self.session.core;
        let g = core.grammar();
        let mut todo = vec![root];
        let mut dynamic = false;
        while let Some(part) = todo.pop() {
            if g.is(part, "path") {
                if calls::runtime_default(&self.session, scope, part) {
                    return (true, true);
                }
                dynamic |= first_text(part)
                    .and_then(|n| core.lookup(n, scope))
                    .is_none_or(|s| {
                        matches!(
                            core.symbol(s).kind(),
                            Kind::Field | Kind::Host | Kind::Value
                        )
                    });
            } else if g.is(part, "conditional") {
                dynamic = true;
            }
            todo.extend(nodes(part));
        }
        (dynamic, false)
    }

    // Absence and empty descendants need the declared item type. Keep
    // ordinary homogeneous constants on the scalar evaluator path.
    fn contextual_items(&self, scope: ScopeId, list: &'a Value, ty: TermId) -> bool {
        let core = &self.session.core;
        let g = core.grammar();
        if !g.is(list, "list_literal")
            || !self.builtin_application(self.collection_payload(ty))
                .is_some_and(|(family, _)| Some(family) == core.intrinsic("list"))
        {
            return false;
        }
        let mut work: Vec<_> = nodes(list).collect();
        while let Some(item) = work.pop() {
            let atom = self.default_atom(item);
            if self.absent_policy(atom, scope) {
                return true;
            }
            if matches!(g.rule(atom), "list_literal" | "object_literal" | "set_literal") {
                if nodes(atom).next().is_none() {
                    return true;
                }
                if g.is(atom, "object_literal") {
                    work.extend(nodes(atom).filter_map(|entry| nodes(entry).nth(1)));
                } else {
                    work.extend(nodes(atom));
                }
            }
        }
        false
    }

    // In an open family optional[T] can still be a pending application.
    // Only a known singleton argument proves the promotion. Do not strip
    // constraints from the destination or infer equality of unknown terms.
    fn policy_optional_payload(&self, ty: TermId) -> Option<TermId> {
        let store = &self.session.store;
        if !matches!(
            store.term(store.unalias(ty)),
            Term::Application { .. } | Term::PendingApplication { .. }
        ) {
            return None;
        }
        let (family, args) = self.builtin_application(ty)?;
        if Some(family) != self.session.core.intrinsic("optional") {
            return None;
        }
        let mut params = store.elements(args);
        let inner = params.next()?;
        params.next().is_none().then_some(inner)
    }

    pub(in crate::resolved_graph::build::library::analysis) fn collection_payload(&self, mut ty: TermId) -> TermId {
        while let Some(inner) = self.policy_optional_payload(ty) {
            ty = inner;
        }
        ty
    }

    // Both traversals visit both arms even for a literal guard. Only the
    // executable policy walk checks the guard and records its call edges.
    fn policy_choice(&self, atom: &'a Value) -> Option<(&'a Value, &'a Value, &'a Value)> {
        if !self.session.core.grammar().is(atom, "conditional") {
            return None;
        }
        let mut parts = nodes(atom);
        Some((parts.next()?, parts.next()?, parts.next()?))
    }

    // Before a conditional colon the lexer may spell the null literal as
    // a one-part field path. Never reinterpret a bound name or member.
    fn absent_policy(&self, atom: &Value, scope: ScopeId) -> bool {
        let core = &self.session.core;
        let g = core.grammar();
        g.is(atom, "null")
            || (g.is(atom, "path")
                && nodes(atom).count() == 1
                && first_text(atom) == Some("null")
                && core.lookup("null", scope) == core.intrinsic("null"))
    }

    // The declaration proof and policy worklist must agree, even when
    // publication visits the uninstantiated family before a concrete row.
    pub(in crate::resolved_graph::build::library) fn proven_policy_inputs(
        &mut self,
        id: SymbolId,
        site: &'a Value,
        scope: ScopeId,
        env: EnvironmentId,
        ty: TermId,
    ) -> bool {
        // Prove only payload independence here. The field worklist still
        // validates object labels, duplicate keys and every concrete use.
        let g = self.session.core.grammar();
        let mut work = vec![(site, ty)];
        while let Some((value, expected)) = work.pop() {
            let atom = self.default_atom(value);
            if let Some((_, yes, no)) = self.policy_choice(atom) {
                work.push((no, expected));
                work.push((yes, expected));
                continue;
            }
            if self.absent_policy(atom, scope) {
                if self.policy_optional_payload(expected).is_none()
                    || symbolic_record_field(&self.session, id, expected, Some(env)).is_none()
                {
                    return false;
                }
                continue;
            }
            if self.proven_sibling(atom, scope, env, expected) {
                continue;
            }
            let core = &self.session.core;
            let constructor = match g.rule(atom) {
                "list_literal" => "list",
                "set_literal" => "set",
                "object_literal" => "object",
                _ => return false,
            };
            let store = &self.session.store;
            let Some((family, args)) = self.builtin_application(self.collection_payload(expected)) else {
                return false;
            };
            if Some(family) != core.intrinsic(constructor)
                || (nodes(atom).next().is_none()
                    && symbolic_record_field(&self.session, id, expected, Some(env)).is_none()) {
                return false;
            }
            let object = constructor == "object";
            let mut params = store.elements(args);
            if object && !params.next().is_some_and(|key| {
                matches!(store.term(store.unalias(key)), Term::Nominal { symbol, .. }
                    if Some(*symbol) == core.intrinsic("Text"))
            }) {
                return false;
            }
            let (Some(item), None) = (params.next(), params.next()) else {
                return false;
            };
            for entry in nodes(atom) {
                let element = if object {
                    let Some(value) = nodes(entry).nth(1) else {
                        return false;
                    };
                    value
                } else {
                    entry
                };
                work.push((element, item));
            }
        }
        true
    }

    fn proven_sibling(
        &mut self,
        atom: &'a Value,
        scope: ScopeId,
        env: EnvironmentId,
        ty: TermId,
    ) -> bool {
        let core = &self.session.core;
        if !self.session.store.contains_dependent(ty)
            || !core.grammar().is(atom, "path")
            || nodes(atom).count() != 1
        {
            return false;
        }
        let Some(source) = first_text(atom).and_then(|name| core.names(scope).get(name)) else {
            return false;
        };
        let field = core.symbol(source);
        if field.kind() != Kind::Field {
            return false;
        }
        let Some(site) = field.declaration().and_then(|d| d.declared_type) else {
            return false;
        };
        let Ok(term) = self.session.resolve_scheduled(site, scope, env) else {
            return false;
        };
        let term = field_aliases(&mut self.session, term);
        let actual = self.session.store.unalias(term);
        let mut destination = ty;
        while actual != self.session.store.unalias(destination) {
            let Some(inner) = self.policy_optional_payload(destination) else {
                return false;
            };
            destination = inner;
        }
        true
    }

    fn policy_expression(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        site: &'a Value,
        expected: Operand,
        role: &str,
        fact: &Json,
    ) -> Vec<(&'a Value, Option<TermId>)> {
        let mut facts = Expression::default();
        match self.runtime_type(id, env, site, &BTreeMap::new(), &mut facts) {
            Err((at, code)) => self.fail(id, at, code, "invalid field policy expression"),
            Ok(actual) if !self.assignable(actual, expected, env) => {
                self.fail(
                    id,
                    site,
                    "E_TYPE",
                    "field policy expression has the wrong type",
                );
            }
            Ok(_) if facts.pending || self.open_operand(expected) => {
                self.obligation(id, site, role, None, fact);
            }
            Ok(_) => {}
        }
        facts.policy_calls
    }

    pub(in crate::resolved_graph::build::library) fn field_policy(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        depth: usize,
        root: &'a Value,
        role: &str,
        field_type: Option<TermId>,
        fact: &mut Json,
    ) -> Vec<(&'a Value, Option<TermId>)> {
        // The caller owns the executable worklist. Returning calls here
        // keeps nested assignments and their arguments off the call stack.
        let mut calls = Vec::new();
        let g = self.session.core.grammar();
        let decl = self.session.core.symbol(id);
        let scope = decl.scope;
        let direct_default =
            role == "field default" && decl.origin.node().is_some_and(|n| g.is(n, "field_decl"));
        if direct_default
            && (if self.selected {
                is_call(&self.session, root)
            } else {
                calls::runtime_default(&self.session, scope, root)
            })
        {
            // The normal executable walk retains these default call edges.
            return calls;
        }

        // Each branch and collection item inherits its own required type.
        // A successful arm never hides an invalid sibling.
        let mut todo = vec![(root, field_type)];
        while let Some((site, required)) = todo.pop() {
            let atom = self.default_atom(site);
            if calls::runtime_default(&self.session, scope, atom) {
                calls.push((atom, required));
                continue;
            }
            if let Some((guard, yes, no)) = self.policy_choice(atom) {
                let boolean = Operand::Known(self.session.core.intrinsic("Boolean").unwrap());
                calls.extend(self.policy_expression(id, env, guard, boolean, role, fact));
                todo.push((no, required));
                todo.push((yes, required));
                continue;
            }
            if let Some(mut ty) = required {
                if self.absent_policy(atom, scope) && g.is(atom, "path") {
                    self.null_default(id, site, ty, env, fact);
                    continue;
                }
                if self.proven_sibling(atom, scope, env, ty) {
                    continue;
                }
                let (dynamic, embedded_call) = self.policy_inputs(scope, atom);
                let dynamic = dynamic || self.contextual_items(scope, atom, ty);
                if g.is(atom, "set_literal")
                    || (dynamic && matches!(g.rule(atom), "list_literal" | "object_literal"))
                {
                    ty = self.collection_payload(ty);
                }
                if dynamic && g.is(atom, "object_literal")
                    && self.policy_object(id, atom, scope, env, ty, fact, &mut todo)
                {
                    continue;
                }
                if g.is(atom, "set_literal") || (g.is(atom, "list_literal") && dynamic) {
                    let constructor = if g.is(atom, "list_literal") {
                        "list"
                    } else {
                        "set"
                    };
                    if let Some((family, args)) = self.builtin_application(ty)
                        && Some(family) == self.session.core.intrinsic(constructor)
                        && let Some(item) = self.session.store.element(args, 0)
                    {
                        let start = todo.len();
                        todo.extend(nodes(atom).map(|n| (n, Some(item))));
                        todo[start..].reverse();
                    } else if self.session.store.contains_dependent(ty) {
                        self.obligation(id, site, role, None, fact);
                    } else {
                        self.fail(
                            id,
                            site,
                            "E_TYPE",
                            "collection literal requires a matching destination",
                        );
                    }
                    continue;
                }
                if embedded_call {
                    if let Some(expected) = self
                        .rule_operand(id, ty, env)
                        .or_else(|| self.runtime_operand(ty, env))
                    {
                        calls.extend(self.policy_expression(id, env, site, expected, role, fact));
                    } else {
                        self.fail(id, site, "E_TYPE", "invalid field policy result type");
                    }
                    continue;
                }
                let result = if self.required_default(id, site, scope, env, ty, fact) {
                    continue;
                } else if let Some(value) = self.contextual_default(id, site, scope, env, ty, fact)
                {
                    let Some(value) = value else { continue };
                    Ok(value)
                } else {
                    let Some(constraint) = self.default_constraint(id, site, env, ty, fact) else {
                        continue;
                    };
                    let Some(result) = self.default_value(site, scope, env, constraint) else {
                        continue;
                    };
                    result
                };
                match result {
                    Ok(value) if role == "callback argument" => {
                        if !self.selected && self.session.store.contains_dependent(value) {
                            self.obligation(id, site, role, None, fact);
                        }
                    }
                    Ok(value) => self.observe(id, site, role, value, env, depth, fact),
                    Err(d)
                        if d.code == "E_CONSTANT_RUNTIME"
                            || (d.code == "E_NAME"
                                && matches!(self.session.core.scope(scope).role,ScopeRole::Owned(owner) if self.session.core.symbol(owner).kind()==Kind::Target)
                                && matches!(
                                    g.rule(atom),
                                    "path"
                                        | "concatenation"
                                        | "sum"
                                        | "product"
                                        | "negate"
                                        | "comparison"
                                        | "boolean_sequence"
                                ))
                            || (d.code == "E_ARGUMENT_KIND"
                                && g.is(atom, "path")
                                && nodes(atom).count() == 1) =>
                    {
                        let Some(expected) = self
                            .rule_operand(id, ty, env)
                            .or_else(|| self.runtime_operand(ty, env))
                        else {
                            self.record(id, d);
                            continue;
                        };
                        calls.extend(self.policy_expression(id, env, site, expected, role, fact));
                    }
                    Err(d) => self.record(id, d),
                }
            } else if !g.is(atom, "null") {
                // Keep independent name diagnostics after a missing field type.
                if let Err(d) = self.session.resolve_scheduled(site, scope, env) {
                    self.record(id, d);
                }
            }
        }
        calls
    }
}
