//! Field modifiers share a declaration frame, including the modifiers
//! nested in relationship and use blocks.
use super::*;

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

    fn policy_expression(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        site: &'a Value,
        expected: Operand,
        role: &str,
        fact: &Json,
    ) {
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
            if g.is(atom, "conditional") {
                let mut parts = nodes(atom);
                let guard = parts.next().unwrap();
                let boolean = Operand::Known(self.session.core.intrinsic("Boolean").unwrap());
                self.policy_expression(id, env, guard, boolean, role, fact);
                let yes = parts.next().unwrap();
                let no = parts.next().unwrap();
                todo.push((no, required));
                todo.push((yes, required));
                continue;
            }
            if let Some(mut ty) = required {
                if g.is(atom, "set_literal") {
                    while let Some(inner) = self.optional_payload(ty) {
                        ty = inner;
                    }
                    if let Some((family, args)) = self.builtin_application(ty)
                        && Some(family) == self.session.core.intrinsic("set")
                        && let Some(item) = self.session.store.element(args, 0)
                    {
                        let start = todo.len();
                        todo.extend(nodes(atom).map(|n| (n, Some(item))));
                        todo[start..].reverse();
                    } else if self.session.store.contains_dependent(ty) {
                        self.obligation(id, site, role, None, fact);
                    } else {
                        self.fail(id, site, "E_TYPE", "set literal requires a set destination");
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
                        self.policy_expression(id, env, site, expected, role, fact);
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
